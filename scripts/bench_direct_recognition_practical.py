#!/usr/bin/env python3
"""Paired practical synthetic workload screen; no formal admission."""
import argparse
from datetime import datetime
import gzip
import json
import os
from pathlib import Path
import random
import re
import statistics as st
import subprocess
import tempfile

from bench_direct_recognition import ROOT, TARGET, PKG, blob, inventory, sha
from bench_direct_recognition_expanded import validate
from bench_parser import command
from memo_measurement_provenance import capture, require_same, timestamp, validate_provenance
from pareto_median_bounds import simultaneous_median_bounds, aggregate

DRIVER = "scripts/bench_direct_recognition_practical.py"
HARNESS = "scripts/parser_bench/native_recognition_practical.rs"
REF = "benchmarks/memo-layouts-20261209/post-pr62/direct-recognition-expanded-6612b95.json.gz"
REF_SHA = "f348977f76fc960b82c269f44b67bbf7619cf5e096ede43f33dde0bc64c306ec"
CONFIGS = {"12k": ("", 12288, 13720), "bitmap": ("memo-key-bitmap", 8320, 9752)}
GROUPS = ("short-composition", "morphology", "long-text", "editor-edits")
METRICS = ("construct-drop",) + tuple(g+"-"+m for g in GROUPS for m in ("reuse", "fresh"))
BLOCKS = 24
SEED = 202612120945
COUNTS = (0,64,256,1024)
BUILD = ["cargo","+stable","build","--release","--locked","--offline","--target",TARGET,
         "--target-dir","target","--example","practical_probe"]


def schedule():
    rng = random.Random(SEED)
    out = [["12k","bitmap"],["bitmap","12k"]]*12
    rng.shuffle(out)
    return out


def historical():
    raw = (ROOT/REF).read_bytes()
    if sha(raw)!=REF_SHA: raise ValueError("wrong historical expanded evidence")
    return json.loads(gzip.decompress(raw))


def workload():
    d = historical()
    c = d["cases"]
    rng = random.Random(SEED)
    def sample(group,n):
        matches = [r for r in c if r["group"]==group and 0<len(bytes.fromhex(r["input_hex"]))<=256]
        return [{"rule":r["rule"],"input_hex":r["input_hex"]} for r in rng.sample(matches,n)]
    short = sample("composition",48)
    morph = sample("morphology",48)
    long = []
    for n in (4,8,16,32,64,128):
        for s in ("mi viska lo blanu mlatu .i do tavla fi lo skami", "lo prenu poi tavla ku'o cu djuno lo nu do cadzu kei"):
            long.append({"rule":0,"input_hex":(" .i ".join([s]*n)).encode().hex()})
    editor = []
    for s in ("mi viska lo blanu mlatu", "do djuno lo nu mi klama kei", "mi cusku lu do tavla li'u", "lo prenu poi tavla ku'o cu cadzu"):
        for t in [s[:i] for i in range(1,len(s)+1)] + [s[:-i] for i in range(1,5)] + [s.replace("mi","do",1), s+" .i mi cadzu",s]:
            editor.append({"rule":0,"input_hex":t.encode().hex()})
    return [short,morph,long,editor]


def source(rev,n):
    raw = blob(rev,HARNESS)
    if n=="standard": return raw
    old=b"LojbanParser as Parser"
    if raw.count(old)!=1: raise ValueError("wrong harness anchor")
    return raw.replace(old,b"RecognitionParser as Parser")


def sources(rev):
    return {**inventory(rev),**{p:sha(blob(rev,p)) for p in (DRIVER,HARNESS,REF,"scripts/bench_direct_recognition_expanded.py")}}


def recipe(n):
    f = CONFIGS[n][0] if n!="standard" else ""
    return BUILD+(["--features",f] if f else [])


def check_ref(rows,sem):
    if len(sem)!=len(rows): raise ValueError("wrong group coverage")
    for group, values in zip(rows,sem,strict=True):
        if len(group)!=len(values): raise ValueError("wrong row coverage")
        for r,v in zip(group,values,strict=True):
            validate(v,len(bytes.fromhex(r["input_hex"])))
    # Cross-check previously measured standard semantics for exact matches.
    from bench_direct_recognition_expanded import plan
    d=historical()
    ref={(c["rule"],c["input_hex"]): d["configs"]["standard"]["results"][j][0]
         for j,(i,lim) in enumerate(plan(d["cases"])) if lim==128 for c in [d["cases"][i]]}
    for group,values in zip(rows,sem,strict=True):
        for r,v in zip(group,values,strict=True):
            key=r["rule"],r["input_hex"]
            if key in ref and ref[key]!=v: raise ValueError("historical control differs")


def summary(d):
    rows=workload()
    sem=d["standard_semantics"]
    check_ref(rows,sem)
    flat=[v for g in sem for v in g]
    if d["complete"] is not True or d["rows"]!=rows or d["schedule"]!=schedule() or len(d["blocks"])!=BLOCKS:
        raise ValueError("wrong fixed plan")
    family={k:[] for k in METRICS}
    pool={n:[] for n in CONFIGS}
    for block,order in zip(d["blocks"],schedule(),strict=True):
        if block["order"]!=order or set(block["configs"])!=set(CONFIGS): raise ValueError("wrong block")
        med={}
        for n,(_,cap,obj) in CONFIGS.items():
            v=block["configs"][n]
            if v["geometry"]!={"memo_bytes":cap,"parser_bytes":obj} or v["semantics"]!=sem:
                raise ValueError("candidate semantic or geometry mismatch")
            if len(v["timings"])!=len(METRICS): raise ValueError("missing metric")
            med[n]={}
            for m,samples in zip(METRICS,v["timings"],strict=True):
                if len(samples)!=7 or any(type(x) is not int or x<=0 for x in samples):
                    raise ValueError("wrong timing samples")
                med[n][m]=st.median(samples)
            if v["pool_semantics"]!=[flat[(i+1)%len(flat)] for i in range(1024)]:
                raise ValueError("pool reuse mismatch")
            ss=v["snapshots"]
            if len(ss)!=len(COUNTS) or any(len(x)!=3 or any(type(z) is not int or z<=0 or z%1024 for z in x) or max(x[1:])>x[0] for x in ss):
                raise ValueError("wrong smaps observations")
            inc=[[x[j]-ss[0][j] for j in range(3)] for x in ss[1:]]
            if inc[-1][1]<0.8*obj*1024: raise ValueError("pool not retained")
            pool[n].append(inc)
        for m in METRICS:
            family[m].append(med["bitmap"][m]/med["12k"][m])
    bounds=simultaneous_median_bounds(family,METRICS)
    if bounds is None: raise ValueError("insufficient blocks")
    return {"blocks":BLOCKS,"group_sizes":dict(zip(GROUPS,map(len,rows))),
            "timing_samples":BLOCKS*2*len(METRICS)*7,"pool_reuse_checks":BLOCKS*2*1024,
            "ratios_bitmap_vs_12k":bounds,
            "reuse_equal_group_geomean":aggregate([bounds[g+"-reuse"] for g in GROUPS]),
            "fresh_equal_group_geomean":aggregate([bounds[g+"-fresh"] for g in GROUPS]),
            "pool_median_increment_bytes":{n:{str(count):[st.median(a[i][j] for a in vals) for j in range(3)]
                 for i,count in enumerate(COUNTS[1:])} for n,vals in pool.items()},
            "pool_anonymous_1024_ratio_median":st.median(a[-1][1]/b[-1][1] for a,b in zip(pool["bitmap"],pool["12k"],strict=True)),
            "formal_admission":"HOLD","simultaneous_bounds_verified":False,
            "limitations":["synthetic mixed workloads, not observed editor activity; full reparse, no incremental algorithm",
                           "single host; intervals conditional on IID paired blocks, not established",
                           "fresh includes heap construction/drop; constructor only excludes parsing",
                           "timed semantic checks included equally; no process-start latency",
                           "pool smaps increments descriptive, not peak or parser-exclusive",
                           "no independent review or owner-approved guard"]}


def verify(d):
    rev=d["revision"]
    if d["schema"]!=1 or d["target"]!=TARGET or d["reference_sha256"]!=REF_SHA or not re.fullmatch(r"[0-9a-f]{40}",rev):
        raise ValueError("wrong experiment identity")
    if d["source_sha256"]!=sources(rev): raise ValueError("wrong source inventory")
    p=d["provenance"]
    validate_provenance(p)
    if p["architecture"]!="x86_64" or any(sha(blob(rev,k))!=v for k,v in p["files"].items()):
        raise ValueError("wrong provenance")
    if set(d["binaries"])!={"standard",*CONFIGS}: raise ValueError("wrong binaries")
    for n,v in d["binaries"].items():
        if v["build"]!=recipe(n) or v["harness_sha256"]!=sha(source(rev,n)) or not re.fullmatch(r"[0-9a-f]{64}",v["sha256"]):
            raise ValueError("wrong build identity")
    def dt(x):
        t=datetime.fromisoformat(x)
        if t.tzinfo is None: raise ValueError("missing timezone")
        return t
    last=dt(d["started_at"])
    for b in d["blocks"]:
        a,z=dt(b["started_at"]),dt(b["finished_at"])
        if not last<=a<=z: raise ValueError("wrong chronology")
        last=z
    if last>dt(d["finished_at"]): raise ValueError("wrong finish time")
    s=summary(d)
    if s!=d["summary"]: raise ValueError("summary mismatch")
    return s


def run(args):
    rev=command("git","rev-parse","HEAD")
    if command("git","status","--porcelain") or args.report.exists(): raise ValueError("clean checkout and new output required")
    hashes=sources(rev)
    if any(sha((ROOT/p).read_bytes())!=h for p,h in hashes.items()): raise ValueError("dirty sources")
    prov=capture(rev,args.cpu)
    rows=workload()
    payload="".join(f"{i}\t{r['rule']}\t{r['input_hex']}\n" for i,g in enumerate(rows) for r in g).encode()
    d={"schema":1,"revision":rev,"target":TARGET,"reference_sha256":REF_SHA,"source_sha256":hashes,
       "provenance":prov,"started_at":timestamp(),"rows":rows,"schedule":schedule(),"binaries":{},"blocks":[],"complete":False}
    with tempfile.TemporaryDirectory() as tmp:
        exes={}
        for n in ("standard",*CONFIGS):
            stage=Path(tmp,n)
            stage.mkdir()
            archive=stage/"source.tar"
            subprocess.run(["git","archive","-o",archive,rev],cwd=ROOT,check=True)
            subprocess.run(["tar","-xf",archive],cwd=stage,check=True)
            folder=stage if n=="standard" else stage/PKG
            (folder/"examples").mkdir(exist_ok=True)
            h=source(rev,n)
            (folder/"examples/practical_probe.rs").write_bytes(h)
            subprocess.run(recipe(n),cwd=folder,check=True)
            exe=folder/"target"/TARGET/"release/examples/practical_probe"
            exes[n]=exe
            d["binaries"][n]={"build":recipe(n),"harness_sha256":sha(h),"sha256":sha(exe.read_bytes())}
            print("Built",n,flush=True)
        def probe(n,mode):
            return [json.loads(l) for l in subprocess.check_output([exes[n],mode],input=payload,timeout=180).splitlines()]
        affinity=os.sched_getaffinity(0)
        try:
            os.sched_setaffinity(0,{args.cpu})
            ref=probe("standard","reference")
            if len(ref)!=2 or ref[0]!={"memo_bytes":32768,"parser_bytes":165280}: raise ValueError("wrong standard geometry")
            d["standard_semantics"]=ref[1]
            check_ref(rows,ref[1])
            for i,order in enumerate(schedule()):
                b={"order":order,"started_at":timestamp(),"configs":{}}
                for n in order:
                    v=probe(n,"timing")
                    if len(v)!=2+len(METRICS) or v[1]!=ref[1]: raise ValueError("timing semantic difference")
                    b["configs"][n]={"geometry":v[0],"semantics":v[1],"timings":v[2:]}
                for n in order:
                    v=probe(n,"pool")
                    if len(v)!=6 or v[0]!=b["configs"][n]["geometry"]: raise ValueError("pool geometry difference")
                    b["configs"][n].update(snapshots=v[1:5],pool_semantics=v[5])
                b["finished_at"]=timestamp()
                d["blocks"].append(b)
                print("Block",i+1,"/",BLOCKS,flush=True)
        finally:
            os.sched_setaffinity(0,affinity)
    require_same(prov,capture(rev,args.cpu,nonce=prov["nonce"]))
    d["finished_at"]=timestamp()
    d["complete"]=True
    d["summary"]=summary(d)
    verify(d)
    with args.report.open("xb") as f:
        f.write(gzip.compress((json.dumps(d,sort_keys=True,separators=(",",":"))+"\n").encode(),mtime=0))
    print(json.dumps(d["summary"],indent=2),flush=True)


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--report",type=Path,required=True)
    p.add_argument("--cpu",type=int,default=2)
    p.add_argument("--replay",action="store_true")
    a=p.parse_args()
    if a.replay: print(json.dumps(verify(json.loads(gzip.decompress(a.report.read_bytes()))),indent=2))
    else: run(a)


if __name__=="__main__":
    main()
