#!/usr/bin/env python3
"""Targeted deterministic instruction screening, not a Pareto admission test."""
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

LAYOUTS={"default":"","packed":"compact-memo-packed","half":"compact-memo-half",
         "half_selective":"compact-memo-half,selective-memo-rafsi"}
SOURCES=("scripts/bench_half_memo.py","scripts/parser_bench/native_instructions.rs",
         "scripts/parser_bench/wasm_stack_access.mjs","scripts/wasm_stack_access_probe.py",
         "scripts/wasm_resource_probe.py","scripts/bench_memo_blocks.py")
BUILD=["cargo","+stable","build","--release","--locked","--target-dir","target"]


def sha(data):
    return hashlib.sha256(data).hexdigest()


def counter(sample):
    if (len(sample)!=3 or any(type(x) is not int or x<=0 for x in sample)
            or sample[1]!=sample[2]):
        raise ValueError("invalid or multiplexed hardware counter")
    return sample[0]


def aggregate(report, timing):
    refs=rows(timing)
    if report.get("complete") is not True or report["rows"]!=refs or set(report["layouts"])!=set(LAYOUTS):
        raise ValueError("incomplete screening")
    out={}
    for n,item in report["layouts"].items():
        cal=[counter(x) for x in item["calibration"]["calibration"]]
        if len(cal)!=2 or not 5*cal[0]<cal[1]<20*cal[0]:
            raise ValueError("wrong calibration")
        if len(item["native"])!=len(refs) or len(item["wasm"]["rows"])!=len(refs):
            raise ValueError("missing row")
        if item["wasm"]["memo_bytes"]!=dict(default=32768,packed=24576,half=12288,half_selective=12288)[n]:
            raise ValueError("wrong memo capacity")
        data={t+"_"+m:[] for t in ("native","wasm") for m in ("parse","ast")}
        old={k:[] for k in data}
        for i,ref in enumerate(refs):
            native=item["native"][i]
            wasm=item["wasm"]["rows"][i]
            count=statistics.median(counter(x) for x in native["counts"])
            if len(native["counts"])!=3 or native["batch"]!=ref["batches"]["native"]:
                raise ValueError("wrong native batch")
            check_semantic(native["semantic"],ref["semantic"],len(bytes.fromhex(ref["input_hex"])))
            for k in ("case","rule","mode","input_hex"):
                if wasm[k]!=ref[k] or native[k]!=ref[k]:
                    raise ValueError("wrong row identity")
            if len(wasm["runs"])!=3:
                raise ValueError("wrong wasm sample count")
            for x in wasm["runs"]:
                check_semantic(x["semantic"],ref["semantic"],len(bytes.fromhex(ref["input_hex"])))
                if type(x["instructions"]) is not int or x["instructions"]<=0:
                    raise ValueError("wrong wasm count")
                sp,access,combined=(x[k] for k in ("linear_stack_bytes","stack_region_access_bytes","combined_stack_region_bytes"))
                if any(type(v) is not int or not 0<=v<=item["wasm"]["stack_top"] for v in (sp,access,combined)) or combined!=max(sp,access):
                    raise ValueError("wrong stack observation")
            w=statistics.median(x["instructions"] for x in wasm["runs"])
            for name,ratios in (("default",data),("half",old)):
                base=report["layouts"][name]
                ratios["native_"+ref["mode"]].append(count/statistics.median(counter(x) for x in base["native"][i]["counts"]))
                ratios["wasm_"+ref["mode"]].append(w/statistics.median(x["instructions"] for x in base["wasm"]["rows"][i]["runs"]))
        def summary(d):
            return {k:{"geomean":math.exp(statistics.mean(map(math.log,v))),"worst":max(v)} for k,v in d.items()}
        out[n]={"vs_default":summary(data),"vs_half":summary(old),
                "memo_bytes":item["wasm"]["memo_bytes"],"wasm_bytes":item["wasm_bytes"],
                "wasm_linear_bytes":item["wasm"]["memory_bytes"],
                "observed_wasm_stack_region_bytes":max(x["combined_stack_region_bytes"] for r in item["wasm"]["rows"] for x in r["runs"])}
    return {"layouts":out,"native_counter_samples":4*len(refs)*3,
            "wasm_resource_calls":4*len(refs)*3,"formal_admission":"hold",
            "limitations":["deterministic-work screening only; Native counter includes loop/check overhead",
                           "Wasm opcodes unweighted, observed linear stack only; no engine stack",
                           "no time, Native stack/RSS, formal frontier or simultaneous bounds"]}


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
    for path in SOURCES:
        data=subprocess.check_output(["git","show",rev+":"+path],cwd=ROOT)
        if data!=(ROOT/path).read_bytes():
            raise ValueError("dirty source "+path)
        inventory[path]=sha(data)
    report={"schema":1,"revision":rev,"source_hashes":inventory,"provenance":prov,
            "timing_raw_sha256":sha(raw),"started_at":timestamp(),"rows":refs,
            "layouts":{},"complete":False}
    requests=[{k:r[k] for k in ("case","rule","mode","input_hex")} for r in refs]
    original_affinity=os.sched_getaffinity(0)
    with tempfile.TemporaryDirectory() as tmp:
        for n,feature in LAYOUTS.items():
            folder=Path(tmp,n);folder.mkdir()
            subprocess.run(["git","archive","-o",folder/"source.tar",rev],cwd=ROOT,check=True)
            subprocess.run(["tar","-xf",folder/"source.tar"],cwd=folder,check=True)
            shutil.copyfile(ROOT/SOURCES[1],folder/"examples/memo_instructions.rs")
            flags=["--features",feature] if feature else []
            subprocess.run(BUILD+flags+["--example","memo_instructions"],cwd=folder,check=True)
            subprocess.run(BUILD+flags+["--target","wasm32-unknown-unknown","--lib"],cwd=folder,check=True)
            witness=["cargo","+stable","rustc","--release","--locked","--target-dir","witness","--target",
                     "wasm32-unknown-unknown","--lib",*flags,"--","-C","link-arg=--export=__stack_pointer"]
            subprocess.run(witness,cwd=folder,check=True)
            suffix=Path("wasm32-unknown-unknown/release/lojban_peg_rs.wasm")
            exe=folder/"target/release/examples/memo_instructions"
            wasm=folder/"target"/suffix;proof=folder/"witness"/suffix
            probe,top=instrument_access(wasm.read_bytes(),proof.read_bytes())
            target=folder/"probe.wasm";target.write_bytes(probe)
            os.sched_setaffinity(0,{a.cpu})
            w=json.loads(subprocess.check_output(["node","--no-liftoff",ROOT/SOURCES[2],wasm,target,str(top)],
                         input=json.dumps(requests).encode(),timeout=180))
            cal=json.loads(subprocess.check_output([exe,"calibrate"],timeout=30))
            native=[]
            for ref in refs:
                data=bytes.fromhex(ref["input_hex"])
                batch=ref["batches"]["native"]
                r=json.loads(subprocess.check_output([exe,ref["mode"],str(batch),"3",str(ref["rule"])],
                             input=data,timeout=60))
                counts=r.pop("counts")
                semantic=summarize(r,len(data))
                check_semantic(semantic,ref["semantic"],len(data))
                native.append({**{k:ref[k] for k in ("case","rule","mode","input_hex")},
                               "counts":counts,"semantic":semantic,"batch":batch})
            os.sched_setaffinity(0,original_affinity)
            report["layouts"][n]={"features":feature,"native_sha256":sha(exe.read_bytes()),
                "wasm_sha256":sha(wasm.read_bytes()),"wasm_bytes":wasm.stat().st_size,
                "witness_sha256":sha(proof.read_bytes()),"probe_sha256":sha(probe),
                "calibration":cal,"native":native,"wasm":w}
            a.report.write_text(json.dumps(report,separators=(",",":"))+"\n")
            print("screened",n,flush=True)
    require_same(prov,capture(rev,a.cpu,prov["nonce"]))
    report["complete"]=True;report["finished_at"]=timestamp()
    report["summary"]=aggregate(report,timing)
    a.report.write_text(json.dumps(report,separators=(",",":"))+"\n")
    print(json.dumps(report["summary"],indent=2));print("SHA256",sha(a.report.read_bytes()))


if __name__=="__main__":
    main()
