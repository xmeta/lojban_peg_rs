#!/usr/bin/env python3
"""Four-layout exploratory pilot; never changes the registered admission set."""
import argparse
import gzip
import hashlib
import json
import math
import os
from pathlib import Path
import shutil
import statistics
import subprocess
import tempfile

from bench_parser import ROOT, command, summarize
from bench_memo_blocks import rows
from memo_measurement_provenance import capture, require_same, timestamp
from summarize_memo_frontier import check_semantic
from wasm_stack_access_probe import instrument_access

LAYOUTS = {"default": "", "soa": "compact-memo", "packed": "compact-memo-packed",
           "tag": "compact-memo-tag"}
CAPACITIES = {"default":32768,"soa":24576,"packed":24576,"tag":16384}
NAMES = tuple(LAYOUTS)
ORDERS = [[NAMES[(i+j)%4] for j in (0,1,3,2)] for i in range(4)]
BUILD = ["cargo","+stable","build","--release","--locked","--target-dir","target"]
SOURCES = ("scripts/bench_tag_pilot.py","scripts/parser_bench/native_tag_blocks.rs",
           "scripts/parser_bench/wasm_blocks.mjs","scripts/parser_bench/wasm_stack_access.mjs",
           "scripts/wasm_stack_access_probe.py","scripts/wasm_resource_probe.py",
           "scripts/bench_memo_blocks.py")


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def aggregate(report, timing):
    refs=rows(timing)
    if report["rows"]!=refs or report["orders"]!=ORDERS or report.get("complete") is not True:
        raise ValueError("incomplete or wrong experiment")
    if len(report["blocks"])!=4 or set(report["layouts"])!=set(LAYOUTS):
        raise ValueError("missing block/layout")
    output={}
    for n in LAYOUTS:
        item=report["layouts"][n]
        resource=item["wasm_resources"]
        if resource["memo_bytes"]!=CAPACITIES[n] or len(resource["rows"])!=len(refs):
            raise ValueError("wrong resource inventory")
        if type(resource["memory_bytes"]) is not int or resource["memory_bytes"]<=0:
            raise ValueError("wrong memory size")
        base=report["layouts"]["default"]["wasm_resources"]
        times={t+"_"+m:[] for t in ("native","wasm") for m in ("parse","ast")}
        instructions={m:[] for m in ("parse","ast")}
        stack=[]
        sizes=[]
        rss=[]
        for i,ref in enumerate(refs):
            data=bytes.fromhex(ref["input_hex"])
            rr=resource["rows"][i]; br=base["rows"][i]
            if any(rr[k]!=ref[k] for k in ("case","rule","mode","input_hex")) or len(rr["runs"])!=3:
                raise ValueError("wrong resource row")
            for x in rr["runs"]:
                check_semantic(x["semantic"],ref["semantic"],len(data))
                if (type(x["instructions"]) is not int or x["instructions"]<=0
                    or type(x["combined_stack_region_bytes"]) is not int
                    or x["combined_stack_region_bytes"]!=max(x["linear_stack_bytes"],x["stack_region_access_bytes"])
                    or not 0<=x["combined_stack_region_bytes"]<=resource["stack_top"]):
                    raise ValueError("wrong stack/count measurement")
                stack.append(x["combined_stack_region_bytes"])
            instructions[ref["mode"]].append(statistics.median(x["instructions"] for x in rr["runs"])/
                                               statistics.median(x["instructions"] for x in br["runs"]))
            for t in ("native","wasm"):
                ratios=[]
                for b,order in zip(report["blocks"],ORDERS):
                    if b["order"]!=order or set(b["targets"][t])!=set(LAYOUTS):
                        raise ValueError("wrong order/layout")
                    r=b["targets"][t][n]
                    if len(r["rows"])!=len(refs):
                        raise ValueError("missing timing row")
                    v=r["rows"][i]
                    check_semantic(v["semantic"],ref["semantic"],len(data))
                    if v["memo_bytes"]!=CAPACITIES[n] or len(v["elapsed_ns"])!=7 or any(type(x) is not int or x<=0 for x in v["elapsed_ns"]):
                        raise ValueError("invalid timing sample")
                    if t=="native":
                        sizes.append(v["parser_bytes"])
                        rss.append(r["peak_rss_bytes"])
                    elif v["memory_bytes"]!=resource["memory_bytes"]:
                        raise ValueError("Wasm memory mismatch")
                    baseline=b["targets"][t]["default"]["rows"][i]
                    ratios.append(statistics.median(v["elapsed_ns"])/statistics.median(baseline["elapsed_ns"]))
                times[t+"_"+ref["mode"]].append(statistics.median(ratios))
        if len(set(sizes))!=1 or min(sizes)<=0 or min(rss)<=0:
            raise ValueError("inconsistent native memory")
        def summary(v):
            return {"geomean":math.exp(statistics.mean(map(math.log,v))),"worst":max(v)}
        output[n]={"memo_bytes":CAPACITIES[n],"native_parser_bytes":sizes[0],
                   "observed_process_rss_bytes":max(rss),"wasm_linear_bytes":resource["memory_bytes"],
                   "wasm_bytes":item["wasm_bytes"],"observed_wasm_stack_region_bytes":max(stack),
                   "time_point_ratios":{k:summary(v) for k,v in times.items()},
                   "wasm_opcode_point_ratios":{k:summary(v) for k,v in instructions.items()}}
    return {"layouts":output,"timing_batch_samples":4*4*2*len(refs)*7,
            "timing_semantic_rows":4*4*2*len(refs),"wasm_resource_calls":4*3*len(refs),
            "formal_admission":"hold","limitations":["exploratory four blocks, no confidence bounds",
               "separate block harness, timer/loop overhead, process RSS not exact peak",
               "Wasm observed stack-region extent only, no engine stack or Native instructions/stack",
               "historical admission registry remains unchanged; new candidate not adopted"]}


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--revision",required=True);p.add_argument("--timing",type=Path,required=True)
    p.add_argument("--report",type=Path,required=True);p.add_argument("--cpu",type=int,default=2)
    a=p.parse_args()
    rev=command("git","rev-parse","--verify",a.revision+"^{commit}")
    if rev!=command("git","rev-parse","HEAD"):
        raise ValueError("checkout exact revision")
    raw=gzip.decompress(a.timing.read_bytes());timing=json.loads(raw);refs=rows(timing)
    prov=capture(rev,a.cpu)
    inventory={}
    for name in SOURCES:
        content=subprocess.check_output(["git","show",rev+":"+name],cwd=ROOT)
        if content!=(ROOT/name).read_bytes():
            raise ValueError("dirty runner: "+name)
        inventory[name]=sha(content)
    report={"schema":1,"revision":rev,"source_hashes":inventory,"provenance":prov,
            "timing_raw_sha256":sha(raw),"started_at":timestamp(),"rows":refs,"orders":ORDERS,
            "layouts":{},"blocks":[],"complete":False}
    payloads={t:("".join(f"{r['rule']}\t{r['mode']}\t{r['batches'][t]}\t{r['input_hex']}\n" for r in refs)).encode() for t in ("native","wasm")}
    requests=[{k:r[k] for k in ("case","rule","mode","input_hex")} for r in refs]
    with tempfile.TemporaryDirectory() as tmp:
        runners={}
        for n,feature in LAYOUTS.items():
            folder=Path(tmp,n);folder.mkdir()
            subprocess.run(["git","archive","-o",folder/"source.tar",rev],cwd=ROOT,check=True)
            subprocess.run(["tar","-xf",folder/"source.tar"],cwd=folder,check=True)
            shutil.copyfile(ROOT/SOURCES[1],folder/"examples/memo_tag_blocks.rs")
            flags=["--features",feature] if feature else []
            subprocess.run(BUILD+flags+["--example","memo_tag_blocks"],cwd=folder,check=True)
            subprocess.run(BUILD+flags+["--target","wasm32-unknown-unknown","--lib"],cwd=folder,check=True)
            suffix=Path("wasm32-unknown-unknown/release/lojban_peg_rs.wasm")
            witness=["cargo","+stable","rustc","--release","--locked","--target-dir","witness",
                     "--target","wasm32-unknown-unknown","--lib",*flags,"--","-C","link-arg=--export=__stack_pointer"]
            subprocess.run(witness,cwd=folder,check=True)
            exe=folder/"target/release/examples/memo_tag_blocks"
            wasm=folder/"target"/suffix; proof=folder/"witness"/suffix
            probe,top=instrument_access(wasm.read_bytes(),proof.read_bytes())
            target=folder/"probe.wasm";target.write_bytes(probe)
            result=json.loads(subprocess.check_output(["node","--no-liftoff",ROOT/SOURCES[3],wasm,target,str(top)],
                              input=json.dumps(requests).encode(),timeout=180))
            report["layouts"][n]={"features":feature,"native_sha256":sha(exe.read_bytes()),
                "wasm_sha256":sha(wasm.read_bytes()),"wasm_bytes":wasm.stat().st_size,
                "witness_sha256":sha(proof.read_bytes()),"probe_sha256":sha(probe),"wasm_resources":result}
            runners[n]={"native":[exe],"wasm":["node","--no-liftoff",ROOT/SOURCES[2],wasm]}
            print("built and traced",n,flush=True)
        os.sched_setaffinity(0,{a.cpu})
        for i,order in enumerate(ORDERS):
            b={"order":order,"targets":{}}
            for t in (("native","wasm") if i%2==0 else ("wasm","native")):
                b["targets"][t]={}
                for n in order:
                    rss=Path(tmp,"rss")
                    cmd=runners[n][t]
                    if t=="native":
                        cmd=["/usr/bin/time","-f","%M","-o",rss,*cmd]
                    out=subprocess.check_output(cmd,input=payloads[t],timeout=180)
                    measured=[json.loads(x) for x in out.splitlines()]
                    if len(measured)!=len(refs):
                        raise ValueError("wrong row count")
                    result=[]
                    for v,ref in zip(measured,refs):
                        mem={k:v.pop(k) for k in ("elapsed_ns","individual_ns","memo_bytes","parser_bytes","memory_bytes") if k in v}
                        mem["semantic"]=summarize(v,len(bytes.fromhex(ref["input_hex"])))
                        check_semantic(mem["semantic"],ref["semantic"],len(bytes.fromhex(ref["input_hex"])))
                        result.append(mem)
                    b["targets"][t][n]={"rows":result}
                    if t=="native":
                        b["targets"][t][n]["peak_rss_bytes"]=int(rss.read_text().strip())*1024
            report["blocks"].append(b)
            a.report.write_text(json.dumps(report,separators=(",",":"))+"\n")
            print("block",i+1,flush=True)
    require_same(prov,capture(rev,a.cpu,prov["nonce"]))
    report["complete"]=True;report["finished_at"]=timestamp()
    report["summary"]=aggregate(report,timing)
    a.report.write_text(json.dumps(report,separators=(",",":"))+"\n")
    print(json.dumps(report["summary"],indent=2));print("SHA256",sha(a.report.read_bytes()))


if __name__=="__main__":
    main()
