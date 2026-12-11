#!/usr/bin/env python3
"""Separate concrete v3: matched parse-only retained pools and dual-mode linkage."""
import argparse
from collections import Counter
from datetime import datetime
import gzip
import itertools
import json
import os
from pathlib import Path
import re
import statistics as st
import subprocess
import tempfile

from bench_recognition_core_v3 import ROOT, PATHS, transform, sha, once, BUILD
from bench_parser import command, summarize
from bench_memo_blocks import rows
from memo_measurement_provenance import capture, require_same, timestamp, validate_provenance
from summarize_memo_frontier import check_semantic

SCOPE="isolated v3 recognition resource screen v1"
CONFIGS=("baseline","separate_full","recognition")
COUNTS=(0,64,256,1024)
PLAN=[list(p) for p in itertools.permutations(CONFIGS)]*2
DRIVERS=("scripts/bench_recognition_resources.py","scripts/parser_bench/native_pool_rss.rs",
         "scripts/parser_bench/native_recognition_dual.rs","scripts/bench_recognition_core_v3.py",
         "scripts/bench_recognition_core_v2.py","scripts/bench_recognition_core.py",
         "scripts/bench_memo_blocks.py","scripts/bench_parser.py",
         "scripts/summarize_memo_frontier.py","scripts/memo_measurement_provenance.py")
OBJECT={"baseline":144792,"separate_full":144792,"recognition":13720}
SIZES=("baseline_pool","separate_full_pool","recognition_pool","baseline_dual","separate_full_dual","recognition_dual")

def pool_source(raw,n):
    s=raw.decode()
    s=once(s,"assert_eq!(rows.len(),56);","assert_eq!(rows.len(),28);")
    s=once(s,'let ast = match f[1] {"parse" => false, "ast" => true, _ => panic!("mode")};',
           'assert_eq!(f[1],"parse");')
    if s.count("(rule,ast,bytes)")!=3:raise ValueError("bad row tuple anchor")
    s=s.replace("(rule,ast,bytes)","(rule,bytes)")
    a="if *ast {p.parse_bytes_ast(bytes,*rule)} else {p.parse_bytes(bytes,*rule)}"
    if s.count(a)!=2:raise ValueError("bad pool parse anchor")
    s=s.replace(a,"p.parse_bytes(bytes,*rule)")
    if n=="recognition":
        s=once(s,"{LojbanParser, ParseLimit, StartRule}","{RecognitionParser as LojbanParser, ParseLimit, StartRule}")
    return s.encode()

def dual_source(raw,n):
    s=raw.decode()
    if n=="recognition":
        s=once(s,"LojbanParser as ParseOnly","RecognitionParser as ParseOnly")
    return s.encode()

def summary(d,refs):
    parse=[r for r in refs if r["mode"]=="parse"]
    if d.get("complete") is not True or d["plan"]!=PLAN or d["counts"]!=list(COUNTS) or d["rows"]!=refs:
        raise ValueError("wrong fixed plan")
    if set(d["binaries"])!=set(SIZES) or len(d["blocks"])!=len(PLAN) or set(d["dual_semantics"])!=set(CONFIGS):
        raise ValueError("wrong resource inventory")
    for n,b in d["binaries"].items():
        if type(b["file_bytes"]) is not int or b["file_bytes"]<=0 or not re.fullmatch(r"[0-9a-f]{64}",b["sha256"]):
            raise ValueError("wrong binary geometry")
    for n,sem in d["dual_semantics"].items():
        for actual,ref in zip(sem,refs,strict=True):
            check_semantic(actual,ref["semantic"],len(bytes.fromhex(ref["input_hex"])))
    deltas={n:[] for n in CONFIGS};rss={n:[] for n in CONFIGS}
    for b,order in zip(d["blocks"],PLAN,strict=True):
        if b["order"]!=order or set(b["configs"])!=set(CONFIGS):raise ValueError("wrong block")
        for n,r in b["configs"].items():
            snapshots=r["snapshots"]
            if [x["count"] for x in snapshots]!=list(COUNTS):raise ValueError("wrong snapshot counts")
            for j,x in enumerate(snapshots):
                if set(x)!={"count","rss"}|({"parser_bytes","memo_bytes"} if j else set()):raise ValueError("wrong fields")
                v=x["rss"]
                if len(v)!=3 or any(type(z) is not int or z<=0 or z%1024 for z in v) or v[1]>v[0] or v[2]>v[0]:raise ValueError("bad smaps")
                if j and (x["parser_bytes"]!=OBJECT[n] or x["memo_bytes"]!=12288):raise ValueError("bad object")
            delta=snapshots[-1]["rss"][1]-snapshots[0]["rss"][1]
            if delta<0.8*1024*OBJECT[n]:raise ValueError("pool not observed")
            deltas[n].append(delta)
            rss[n].append(snapshots[-1]["rss"][0]-snapshots[0]["rss"][0])
            if len(r["semantics"])!=1024:raise ValueError("missing reuse outputs")
            for i,sem in enumerate(r["semantics"]):
                ref=parse[i%len(parse)]
                check_semantic(sem,ref["semantic"],len(bytes.fromhex(ref["input_hex"])))
    out={}
    for n in CONFIGS:
        ratios=[a/b for a,b in zip(deltas[n],deltas["baseline"],strict=True)]
        out[n]={"parser_bytes":OBJECT[n],"pool_file_bytes":d["binaries"][n+"_pool"]["file_bytes"],
                "dual_file_bytes":d["binaries"][n+"_dual"]["file_bytes"],
                "median_anon_increment_bytes":st.median(deltas[n]),
                "median_anon_per_parser_bytes":st.median(deltas[n])/1024,
                "median_rss_increment_bytes":st.median(rss[n]),
                "paired_anon_ratio_median":st.median(ratios),
                "paired_anon_ratio_range":[min(ratios),max(ratios)]}
    return {"configs":out,"blocks":len(PLAN),"processes":len(PLAN)*3,
            "retained_reuse_checks":len(PLAN)*3*1024,"dual_semantic_checks":len(refs)*3,
            "formal_admission":"hold","limitations":["descriptive block medians/ranges, no confidence or independence claim",
            "whole-process incremental smaps snapshots, not peak or parser-exclusive memory",
            "linked stripped example executables only, not universal binary sizes",
            "pool contains only parse-only calls; dual executable includes both AST and parse types",
            "no elapsed time, stack or production integration"]}

def replay(d,raw):
    if d.get("schema")!=1 or d.get("scope")!=SCOPE or d["timing_sha256"]!=sha(raw) or d["build"]!=BUILD:raise ValueError("wrong scope")
    rev=d["revision"]
    if not re.fullmatch(r"[0-9a-f]{40}",rev):raise ValueError("wrong revision")
    def blob(k):return subprocess.check_output(["git","show",rev+":"+k],cwd=ROOT)
    p=d["provenance"];validate_provenance(p)
    if set(d["drivers"])!=set(DRIVERS):raise ValueError("bad drivers")
    for k,h in d["drivers"].items():
        if k in p["files"] and h!=p["files"][k]:raise ValueError("conflicting hash")
    for k,h in {**p["files"],**d["drivers"]}.items():
        if sha(blob(k))!=h:raise ValueError("bad source digest")
    orig={k:blob(k) for k in PATHS};patched=transform(orig)
    if d["source_hashes"]!={n:{k:sha(v) for k,v in (orig if n=="baseline" else patched).items()} for n in CONFIGS}:raise ValueError("bad transform")
    for n in CONFIGS:
        for kind,source in (("pool",pool_source(blob(DRIVERS[1]),n)),("dual",dual_source(blob(DRIVERS[2]),n))):
            if d["binaries"][n+"_"+kind]["harness_sha256"]!=sha(source):raise ValueError("bad harness")
    def dt(s):
        v=datetime.fromisoformat(s)
        if v.tzinfo is None:raise ValueError("missing timezone")
        return v
    last=dt(d["started_at"])
    for b in d["blocks"]:
        start,end=dt(b["started_at"]),dt(b["finished_at"])
        if not last<=start<=end:raise ValueError("bad block chronology")
        last=end
    if last>dt(d["finished_at"]):raise ValueError("bad end")
    r=summary(d,rows(json.loads(raw)))
    if r!=d["summary"]:raise ValueError("summary mismatch")
    return r

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--revision");p.add_argument("--timing",type=Path,required=True);p.add_argument("--report",type=Path,required=True)
    p.add_argument("--cpu",type=int,default=2);p.add_argument("--replay",action="store_true")
    a=p.parse_args();raw=gzip.decompress(a.timing.read_bytes())
    if a.replay:
        print(json.dumps(replay(json.loads(gzip.decompress(a.report.read_bytes())),raw),indent=2));return
    rev=command("git","rev-parse","--verify",a.revision+"^{commit}")
    if rev!=command("git","rev-parse","HEAD"):raise ValueError("checkout exact revision")
    def blob(k):return subprocess.check_output(["git","show",rev+":"+k],cwd=ROOT)
    orig={k:blob(k) for k in PATHS};patched=transform(orig);drivers={}
    for k in DRIVERS:
        b=blob(k)
        if b!=(ROOT/k).read_bytes():raise ValueError("dirty driver")
        drivers[k]=sha(b)
    prov=capture(rev,a.cpu);refs=rows(json.loads(raw));parse=[r for r in refs if r["mode"]=="parse"]
    def payload(rs):return "".join(f"{r['rule']}\t{r['mode']}\t{r['input_hex']}\n" for r in rs).encode()
    d={"schema":1,"scope":SCOPE,"revision":rev,"provenance":prov,"drivers":drivers,"build":BUILD,
       "timing_sha256":sha(raw),"source_hashes":{n:{k:sha(v) for k,v in (orig if n=="baseline" else patched).items()} for n in CONFIGS},
       "plan":PLAN,"counts":list(COUNTS),"rows":refs,"binaries":{},"dual_semantics":{},"blocks":[],"started_at":timestamp(),"complete":False}
    with tempfile.TemporaryDirectory() as tmp:
        exes={}
        for n in CONFIGS:
            folder=Path(tmp,n);folder.mkdir()
            subprocess.run(["git","archive","-o",folder/"src.tar",rev],cwd=ROOT,check=True)
            subprocess.run(["tar","-xf",folder/"src.tar"],cwd=folder,check=True)
            for k,v in (orig if n=="baseline" else patched).items():
                (folder/k).parent.mkdir(parents=True,exist_ok=True);(folder/k).write_bytes(v)
            for kind,source in (("pool",pool_source(blob(DRIVERS[1]),n)),("dual",dual_source(blob(DRIVERS[2]),n))):
                (folder/"examples"/("recognition_"+kind+".rs")).write_bytes(source)
            subprocess.run(BUILD+["--example","recognition_pool","--example","recognition_dual"],cwd=folder,check=True)
            for kind in ("pool","dual"):
                exe=folder/"target/release/examples"/("recognition_"+kind);exes[n,kind]=exe
                b=exe.read_bytes()
                d["binaries"][n+"_"+kind]={"sha256":sha(b),"file_bytes":len(b),
                    "harness_sha256":sha((folder/"examples"/("recognition_"+kind+".rs")).read_bytes())}
            print("built",n,flush=True)
        affinity=os.sched_getaffinity(0)
        try:
            os.sched_setaffinity(0,{a.cpu})
            for n in CONFIGS:
                sem=[]
                for line,ref in zip(subprocess.check_output([exes[n,"dual"]],input=payload(refs),timeout=120).splitlines(),refs,strict=True):
                    x=summarize(json.loads(line),len(bytes.fromhex(ref["input_hex"])))
                    check_semantic(x,ref["semantic"],len(bytes.fromhex(ref["input_hex"])));sem.append(x)
                d["dual_semantics"][n]=sem
            for i,order in enumerate(PLAN):
                b={"order":order,"started_at":timestamp(),"configs":{}}
                for n in order:
                    lines=[json.loads(x) for x in subprocess.check_output([exes[n,"pool"]],input=payload(parse),timeout=180).splitlines()]
                    if len(lines)!=4+1024:raise ValueError("wrong output count")
                    sem=[]
                    for j,r in enumerate(lines[4:]):
                        if r.pop("index")!=j:raise ValueError("wrong retained index")
                        ref=parse[j%len(parse)];x=summarize(r,len(bytes.fromhex(ref["input_hex"])))
                        check_semantic(x,ref["semantic"],len(bytes.fromhex(ref["input_hex"])));sem.append(x)
                    b["configs"][n]={"snapshots":lines[:4],"semantics":sem}
                b["finished_at"]=timestamp();d["blocks"].append(b)
                a.report.write_text(json.dumps(d,separators=(",",":"))+"\n")
                print("block",i+1,"/",len(PLAN),flush=True)
        finally:os.sched_setaffinity(0,affinity)
    require_same(prov,capture(rev,a.cpu,prov["nonce"]))
    d["finished_at"]=timestamp();d["complete"]=True;d["summary"]=summary(d,refs);replay(d,raw)
    a.report.write_text(json.dumps(d,separators=(",",":"))+"\n")
    print(json.dumps(d["summary"],indent=2))
if __name__=="__main__":main()
