#!/usr/bin/env python3
"""Prospective retained parser pool memory study; Linux smaps_rollup snapshots."""
import argparse
from datetime import datetime
import gzip
import hashlib
import itertools
import json
import os
from pathlib import Path
import re
import shutil
import statistics as st
import subprocess
import tempfile

from bench_parser import ROOT, command, summarize as semantic_summary
from bench_memo_blocks import rows
from bench_all_memo import LAYOUTS,CAPACITY
from bench_all_memo_blocks import schedule
from memo_measurement_provenance import capture,require_same,timestamp,validate_provenance
from replay_all_memo import verify as verify_screen
from summarize_memo_frontier import check_semantic
from pareto_median_bounds import simultaneous_median_bounds

COUNTS=(0,64,256,1024)
PLAN=schedule()[:14]
PAIRS=tuple((a,b) for b,a in itertools.combinations(LAYOUTS,2))
BUILD=["cargo","+stable","build","--release","--locked","--target-dir","target"]
SCOPE="seven-layout retained native parser pool smaps"
DRIVERS=("scripts/bench_memo_pool_rss.py","scripts/parser_bench/native_pool_rss.rs",
         "scripts/bench_all_memo_blocks.py","scripts/bench_all_memo.py",
         "scripts/bench_memo_blocks.py","scripts/pareto_median_bounds.py",
         "scripts/replay_all_memo.py","scripts/bench_parser.py",
         "scripts/audit_memo_layout_limits.py","scripts/summarize_memo_frontier.py")

def sha(b):return hashlib.sha256(b).hexdigest()

def validate_snapshots(s,n,screen):
    if [r["count"] for r in s]!=list(COUNTS):raise ValueError("wrong pool sizes")
    for i,r in enumerate(s):
        if set(r)!={"count","rss"}|({"memo_bytes","parser_bytes"} if i else set()):
            raise ValueError("wrong snapshot fields")
        v=r["rss"]
        if len(v)!=3 or any(type(x) is not int or x<=0 or x%1024 for x in v) or v[1]>v[0] or v[2]>v[0]:
            raise ValueError("invalid smaps geometry")
        if i and (r["memo_bytes"]!=CAPACITY[n] or r["parser_bytes"]!=screen["layouts"][n]["native_parser_bytes"]):
            raise ValueError("wrong parser geometry")
    # The retained allocation must be visible. A broad preregistered check,
    # not an assumption that allocator overhead or page rounding is zero.
    delta=s[-1]["rss"][1]-s[0]["rss"][1]
    if delta < COUNTS[-1]*screen["layouts"][n]["native_parser_bytes"]*0.8:
        raise ValueError("resident pool not observed")
    return delta

def summarize(report,timing,screen):
    refs=rows(timing)
    if report.get("complete") is not True or report["plan"]!=PLAN or report["counts"]!=list(COUNTS) or report["rows"]!=refs or len(report["blocks"])!=len(PLAN):
        raise ValueError("wrong or incomplete fixed plan")
    ds={n:[] for n in LAYOUTS}
    snapshots={n:[] for n in LAYOUTS}
    for block,order in zip(report["blocks"],PLAN,strict=True):
        if block["order"]!=order or set(block["layouts"])!=set(LAYOUTS):
            raise ValueError("wrong layout order/inventory")
        for n,rec in block["layouts"].items():
            s=rec["snapshots"]
            ds[n].append(validate_snapshots(s,n,screen))
            snapshots[n].append(s)
            sem=rec["semantics"]
            if len(sem)!=COUNTS[-1]:raise ValueError("missing retained parser outputs")
            for i,r in enumerate(sem):
                ref=refs[i%len(refs)]
                if r["index"]!=i:raise ValueError("wrong retained index")
                check_semantic(r["semantic"],ref["semantic"],len(bytes.fromhex(ref["input_hex"])))
    family={(a,b):[x/y for x,y in zip(ds[a],ds[b],strict=True)] for a,b in PAIRS}
    bounds=simultaneous_median_bounds(family,PAIRS)
    if bounds is None:raise ValueError("insufficient blocks")
    result={}
    for n in LAYOUTS:
        v=ds[n]
        result[n]={"parser_bytes":screen["layouts"][n]["native_parser_bytes"],
                   "anon_delta_bytes":v,"median_anon_delta_bytes":st.median(v),
                   "median_anon_delta_per_parser_bytes":st.median(v)/COUNTS[-1],
                   "median_anon_increment_per_parser_by_count":{str(c):st.median(
                       (s[j]["rss"][1]-s[0]["rss"][1])/c for s in snapshots[n])
                       for j,c in enumerate(COUNTS) if c},
                   "median_rss_increment_bytes":st.median(s[-1]["rss"][0]-s[0]["rss"][0] for s in snapshots[n]),
                   "median_pss_increment_bytes":st.median(s[-1]["rss"][2]-s[0]["rss"][2] for s in snapshots[n])}
    return {"layouts":result,"blocks":len(PLAN),"processes":len(PLAN)*len(LAYOUTS),
            "retained_instances_checked":len(PLAN)*len(LAYOUTS)*COUNTS[-1],
            "conditional_paired_anon_increment_bounds":{a+"_vs_"+b:bounds[a,b] for a,b in PAIRS},
            "simultaneous_bounds_verified":False,"formal_admission":"hold",
            "limitations":["smaps_rollup snapshots, not peak RSS or parser-exclusive allocation",
            "within-process baseline subtraction includes allocator and runner overhead",
            "all instances initialized and revisited; snapshots taken before final revisit",
            "conditional median bounds require IID blocks, not established",
            "separate use case from single-parser experiment; cannot replace single-parser resource gate"]}

def replay(report,raw,screen_raw):
    timing=json.loads(raw);sd=json.loads(screen_raw);screen=verify_screen(sd,raw)
    if report.get("schema")!=1 or report.get("scope")!=SCOPE or report["build"]!=BUILD or report["timing_sha256"]!=sha(raw) or report["screen_sha256"]!=sha(screen_raw):
        raise ValueError("wrong evidence scope")
    p=report["provenance"];validate_provenance(p)
    rev=report["revision"]
    if not re.fullmatch(r"[0-9a-f]{40}",rev) or set(report["sources"])!=set(DRIVERS) or set(report["binaries"])!=set(LAYOUTS):
        raise ValueError("bad evidence inventory")
    for n,v in report["binaries"].items():
        if v["feature"]!=LAYOUTS[n] or not re.fullmatch(r"[0-9a-f]{64}",v["sha256"]):raise ValueError("wrong binary identity")
    for path,h in p["files"].items():
        if path in report["sources"] and report["sources"][path]!=h:raise ValueError("conflicting hash")
    for path,h in {**p["files"],**report["sources"]}.items():
        if sha(subprocess.check_output(["git","show",rev+":"+path],cwd=ROOT))!=h:raise ValueError("wrong source hash")
    subprocess.run(["git","diff","--quiet",sd["revision"],rev,"--","src","grammar","Cargo.toml","Cargo.lock","build.rs"],cwd=ROOT,check=True)
    def dt(s):
        v=datetime.fromisoformat(s)
        if v.tzinfo is None:raise ValueError("missing timezone")
        return v
    last=dt(report["started_at"])
    for b in report["blocks"]:
        start,end=dt(b["started_at"]),dt(b["finished_at"])
        if not last<=start<=end:raise ValueError("nonmonotonic blocks")
        last=end
    if last>dt(report["finished_at"]):raise ValueError("wrong end")
    result=summarize(report,timing,screen)
    if result!=report["summary"]:raise ValueError("summary mismatch")
    return result

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--revision");p.add_argument("--timing",type=Path,required=True)
    p.add_argument("--screen",type=Path,required=True);p.add_argument("--report",type=Path,required=True)
    p.add_argument("--cpu",type=int,default=2);p.add_argument("--replay",action="store_true")
    a=p.parse_args()
    raw=gzip.decompress(a.timing.read_bytes());screen_raw=gzip.decompress(a.screen.read_bytes())
    if a.replay:
        result=replay(json.loads(gzip.decompress(a.report.read_bytes())),raw,screen_raw)
    else:
        rev=command("git","rev-parse","--verify",a.revision+"^{commit}")
        if rev!=command("git","rev-parse","HEAD"):raise ValueError("checkout exact revision")
        timing=json.loads(raw);refs=rows(timing);sd=json.loads(screen_raw);screen=verify_screen(sd,raw)
        subprocess.run(["git","diff","--quiet",sd["revision"],rev,"--","src","grammar","Cargo.toml","Cargo.lock","build.rs"],cwd=ROOT,check=True)
        prov=capture(rev,a.cpu);sources={}
        for path in DRIVERS:
            b=subprocess.check_output(["git","show",rev+":"+path],cwd=ROOT)
            if b!=(ROOT/path).read_bytes():raise ValueError("dirty driver")
            sources[path]=sha(b)
        report={"schema":1,"scope":SCOPE,"revision":rev,"provenance":prov,"sources":sources,
                "build":BUILD,"timing_sha256":sha(raw),"screen_sha256":sha(screen_raw),
                "plan":PLAN,"counts":list(COUNTS),"rows":refs,"started_at":timestamp(),
                "binaries":{},"blocks":[],"complete":False}
        payload="".join(f"{r['rule']}\t{r['mode']}\t{r['input_hex']}\n" for r in refs).encode()
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp);exes={}
            for n,feature in LAYOUTS.items():
                folder=root/n;folder.mkdir()
                subprocess.run(["git","archive","-o",folder/"src.tar",rev],cwd=ROOT,check=True)
                subprocess.run(["tar","-xf",folder/"src.tar"],cwd=folder,check=True)
                shutil.copyfile(ROOT/DRIVERS[1],folder/"examples/memo_pool_rss.rs")
                flags=["--features",feature] if feature else []
                subprocess.run(BUILD+flags+["--example","memo_pool_rss"],cwd=folder,check=True)
                exe=folder/"target/release/examples/memo_pool_rss";exes[n]=exe
                report["binaries"][n]={"feature":feature,"sha256":sha(exe.read_bytes())}
            affinity=os.sched_getaffinity(0)
            try:
                os.sched_setaffinity(0,{a.cpu})
                for i,order in enumerate(PLAN):
                    b={"order":order,"started_at":timestamp(),"layouts":{}}
                    for n in order["layouts"]:
                        output=subprocess.check_output([exes[n]],input=payload,timeout=180)
                        parsed=[json.loads(x) for x in output.splitlines()]
                        ss=parsed[:len(COUNTS)];validate_snapshots(ss,n,screen)
                        sem=[]
                        for j,r in enumerate(parsed[len(COUNTS):]):
                            if r.pop("index")!=j:raise ValueError("wrong index")
                            ref=refs[j%len(refs)];s=semantic_summary(r,len(bytes.fromhex(ref["input_hex"])))
                            check_semantic(s,ref["semantic"],len(bytes.fromhex(ref["input_hex"])))
                            sem.append({"index":j,"semantic":s})
                        if len(sem)!=COUNTS[-1]:raise ValueError("missing outputs")
                        b["layouts"][n]={"snapshots":ss,"semantics":sem}
                    b["finished_at"]=timestamp();report["blocks"].append(b)
                    a.report.write_text(json.dumps(report,separators=(",",":"))+"\n")
                    print("pool block",i+1,"/",len(PLAN),flush=True)
            finally:os.sched_setaffinity(0,affinity)
        require_same(prov,capture(rev,a.cpu,prov["nonce"]))
        report["finished_at"]=timestamp();report["complete"]=True
        report["summary"]=summarize(report,timing,screen)
        result=replay(report,raw,screen_raw)
        a.report.write_text(json.dumps(report,separators=(",",":"))+"\n")
    print(json.dumps(result,indent=2))

if __name__=="__main__":main()
