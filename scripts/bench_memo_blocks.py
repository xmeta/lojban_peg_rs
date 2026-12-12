#!/usr/bin/env python3
"""Prospectively fixed fresh-process paired-block timing experiment.

24 blocks, not 24 independently verified hosts. Conditional simultaneous
median bounds require an i.i.d. block assumption; never certify that assumption
or admission automatically. Individual-call tails are descriptive.
"""
import argparse
from datetime import datetime, timezone
import gzip
import hashlib
import itertools
import json
import math
import os
from pathlib import Path
import random
import shutil
import statistics
import subprocess
import tempfile

from bench_parser import ROOT, command, summarize as semantic_summary
from bench_memo_frontier import cases, LAYOUTS
from memo_measurement_provenance import capture, require_same
from pareto_median_bounds import simultaneous_median_bounds, aggregate
from summarize_memo_frontier import check_semantic, summarize as validate_timing

BLOCKS = 24
SEED = 20261210
SOURCES = ("scripts/bench_memo_blocks.py", "scripts/parser_bench/native_blocks.rs",
           "scripts/parser_bench/wasm_blocks.mjs", "scripts/pareto_median_bounds.py")
BUILD = ["cargo", "+stable", "build", "--release", "--locked", "--target-dir", "target"]
TARGETS = ("native", "wasm")
PAIRS = (("soa","default"), ("packed","default"), ("packed","soa"))


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def now():
    return datetime.now(timezone.utc).isoformat()


def schedule():
    rng = random.Random(SEED)
    orders = list(itertools.permutations(LAYOUTS)) * 4
    rng.shuffle(orders)
    targets = [TARGETS, TARGETS[::-1]] * 12
    rng.shuffle(targets)
    return [{"layouts": list(a), "targets": list(b)} for a,b in zip(orders,targets)]


def rows(timing):
    validate_timing(timing)
    data = {(n,r):b for n,r,b in cases()}
    return [{"case":r["case"],"rule":r["rule"],"mode":r["mode"],
             "input_hex":data[r["case"],r["rule"]].hex(),"semantic":r["semantic"],
             "batches":{t:max(8,r["targets"][t]["batch"]//4) for t in TARGETS}}
            for r in timing["cases"]]


def validate_samples(m,ref,target,layout):
    batch=ref["batches"][target]
    if len(m["elapsed_ns"])!=7 or len(m["individual_ns"])!=64:
        raise ValueError("wrong sample count")
    if any(type(x) is not int or x<=0 for x in m["elapsed_ns"]):
        raise ValueError(f"invalid batch samples: {layout} {target} {ref['case']} {ref['rule']} {ref['mode']} {m['elapsed_ns']}")
    if any(type(x) is not int or x<0 for x in m["individual_ns"]):
        raise ValueError(f"invalid individual samples: {layout} {target} {ref['case']} {ref['rule']} {ref['mode']} {m['individual_ns']}")
    # Zero is a measured clock-resolution observation, not a zero-cost call.
    # Keep it verbatim and never divide by it or fabricate a positive latency.
    if m["memo_bytes"]!=(32768 if layout=="default" else 24576):
        raise ValueError("memo capacity mismatch")
    if target=="wasm" and m["memory_bytes"]!=1507328:
        raise ValueError("Wasm linear memory mismatch")
    check_semantic(m["semantic"],ref["semantic"],len(bytes.fromhex(ref["input_hex"])))
    return statistics.median(m["elapsed_ns"])/batch


def percentile(values,percent):
    # Nearest-rank observed latency; includes clock/loop overhead.
    return sorted(values)[math.ceil(len(values)*percent/100)-1]


def summarize(report,timing):
    if report.get("complete") is not True or report["schedule"]!=schedule():
        raise ValueError("incomplete or unexpected sample plan")
    expected=rows(timing)
    if report["rows"]!=expected or len(report["blocks"])!=BLOCKS:
        raise ValueError("corpus or block count mismatch")
    family={}
    latency={(n,t,i):[] for n in LAYOUTS for t in TARGETS for i in range(len(expected))}
    for b,order in zip(report["blocks"],schedule()):
        if b["order"]!=order or set(b["targets"])!=set(TARGETS):
            raise ValueError("block order/targets mismatch")
        for target in TARGETS:
            if set(b["targets"][target])!=set(LAYOUTS):
                raise ValueError("missing layout")
            data=b["targets"][target]
            if any(len(data[n])!=len(expected) for n in LAYOUTS):
                raise ValueError("missing row")
            for i,ref in enumerate(expected):
                medians={}
                for n in LAYOUTS:
                    m=data[n][i]
                    medians[n]=validate_samples(m,ref,target,n)
                    latency[n,target,i].extend(m["individual_ns"])
                for a,c in PAIRS:
                    family.setdefault((a,c,target,i),[]).append(medians[a]/medians[c])
    keys=[(a,c,t,i) for a,c in PAIRS for t in TARGETS for i in range(len(expected))]
    bounds=simultaneous_median_bounds(family,keys)
    if bounds is None:
        raise ValueError("insufficient planned blocks")
    groups={}
    for a,c in PAIRS:
        pair=a+"_vs_"+c
        groups[pair]={}
        for t in TARGETS:
            for mode in ("parse","ast"):
                indices=[i for i,r in enumerate(expected) if r["mode"]==mode]
                values=[bounds[a,c,t,i] for i in indices]
                tails={}
                for p in (50,95,99):
                    pairs=[(percentile(latency[a,t,i],p),percentile(latency[c,t,i],p)) for i in indices]
                    if any(x<=0 or y<=0 for x,y in pairs):
                        tails[str(p)]={"geomean_ratio":None,"worst_ratio":None,
                                       "reason":"zero observed quantile; ratio unresolved"}
                    else:
                        ratios=[x/y for x,y in pairs]
                        tails[str(p)]={"geomean_ratio":math.exp(statistics.mean(map(math.log,ratios))),
                                       "worst_ratio":max(ratios)}
                groups[pair][t+"_"+mode]={**aggregate(values),"individual_latency_point_ratios":tails}
    return {"blocks":BLOCKS,"family_size":len(keys),
            "batch_samples":BLOCKS*len(expected)*len(TARGETS)*len(LAYOUTS)*7,
            "individual_samples":BLOCKS*len(expected)*len(TARGETS)*len(LAYOUTS)*64,
            "conditional_median_ratio_bounds":groups,
            "individual_zero_observations":{n:{t:sum(v.count(0) for (layout,target,_),v in latency.items()
                                                if layout==n and target==t) for t in TARGETS} for n in LAYOUTS},
            "simultaneous_bounds_verified":False,
            "formal_admission":"hold",
            "limitations":["95% family-wise order-statistic intervals conditional on i.i.d. blocks",
                           "fresh processes and balanced order do not prove block independence",
                           "individual call timing includes timer/loop overhead; tails descriptive",
                           "zero individual observations retained; zero quantiles produce unresolved ratios",
                           "not total memory or final admission evidence"]}


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--revision",required=True)
    p.add_argument("--timing",type=Path,required=True)
    p.add_argument("--report",type=Path,required=True)
    p.add_argument("--cpu",type=int,default=2)
    a=p.parse_args()
    rev=command("git","rev-parse","--verify",a.revision+"^{commit}")
    if rev!=command("git","rev-parse","HEAD"):
        raise ValueError("checkout exact revision")
    raw=gzip.decompress(a.timing.read_bytes())
    timing=json.loads(raw)
    inputs=rows(timing)
    subprocess.run(["git","diff","--quiet",timing["revision"],rev,"--","src","grammar","Cargo.toml","Cargo.lock","build.rs"],cwd=ROOT,check=True)
    prov=capture(rev,a.cpu,timing["provenance"]["nonce"])
    hashes={}
    for name in SOURCES:
        content=subprocess.check_output(["git","show",rev+":"+name],cwd=ROOT)
        if content!=(ROOT/name).read_bytes():
            raise ValueError("dirty runner: "+name)
        hashes[name]=sha(content)
    report={"schema":1,"revision":rev,"sources":hashes,"provenance":prov,"same_timing_environment":prov==timing["provenance"],"timing_raw_sha256":sha(raw),
            "build":BUILD,"schedule":schedule(),"rows":inputs,"started_at":now(),"binaries":{},
            "blocks":[],"complete":False}
    payloads={t:("".join(f"{r['rule']}\t{r['mode']}\t{r['batches'][t]}\t{r['input_hex']}\n" for r in inputs)).encode() for t in TARGETS}
    with tempfile.TemporaryDirectory() as root:
        runners={}
        for n,feature in LAYOUTS.items():
            folder=Path(root,n);folder.mkdir()
            subprocess.run(["git","archive","-o",folder/"source.tar",rev],cwd=ROOT,check=True)
            subprocess.run(["tar","-xf",folder/"source.tar"],cwd=folder,check=True)
            shutil.copyfile(ROOT/SOURCES[1],folder/"examples/memo_blocks.rs")
            flags=["--features",feature] if feature else []
            subprocess.run(BUILD+flags+["--example","memo_blocks"],cwd=folder,check=True)
            subprocess.run(BUILD+flags+["--target","wasm32-unknown-unknown","--lib"],cwd=folder,check=True)
            exe=folder/"target/release/examples/memo_blocks"
            wasm=folder/"target/wasm32-unknown-unknown/release/lojban_peg_rs.wasm"
            if sha(wasm.read_bytes())!=timing["binaries"][n]["wasm_sha256"]:
                raise ValueError("original Wasm binary mismatch")
            report["binaries"][n]={"native_sha256":sha(exe.read_bytes()),"wasm_sha256":sha(wasm.read_bytes())}
            runners[n]={"native":[exe],"wasm":["node","--no-liftoff",ROOT/SOURCES[2],wasm]}
        os.sched_setaffinity(0,{a.cpu})
        for i,order in enumerate(schedule()):
            b={"order":order,"started_at":now(),"targets":{}}
            for target in order["targets"]:
                b["targets"][target]={}
                for n in order["layouts"]:
                    output=subprocess.check_output(runners[n][target],input=payloads[target],timeout=180)
                    measured=[json.loads(line) for line in output.splitlines()]
                    if len(measured)!=len(inputs):
                        raise ValueError("runner row count mismatch")
                    result=[]
                    for m,ref in zip(measured,inputs):
                        values={k:m.pop(k) for k in ("elapsed_ns","individual_ns","memo_bytes")}
                        if target=="wasm":
                            values["memory_bytes"]=m.pop("memory_bytes")
                        values["semantic"]=semantic_summary(m,len(bytes.fromhex(ref["input_hex"])))
                        validate_samples(values,ref,target,n)
                        result.append(values)
                    b["targets"][target][n]=result
            b["finished_at"]=now();report["blocks"].append(b)
            a.report.write_text(json.dumps(report,separators=(",",":"))+"\n")
            print("block",i+1,"/",BLOCKS,flush=True)
    require_same(prov,capture(rev,a.cpu,prov["nonce"]))
    report["finished_at"]=now()
    report["complete"]=True
    report["summary"]=summarize(report,timing)
    a.report.write_text(json.dumps(report,separators=(",",":"))+"\n")
    print(json.dumps(report["summary"],indent=2))
    print("SHA256",sha(a.report.read_bytes()))


if __name__=="__main__":
    main()
