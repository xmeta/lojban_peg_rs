#!/usr/bin/env python3
"""Prospective v3 paired timing, isolated sources; not formal admission."""
import argparse
from datetime import datetime
import gzip
import itertools
import json
import math
import os
from pathlib import Path
import random
import re
import statistics as st
import subprocess
import tempfile
from bench_recognition_core_v3 import ROOT, PATHS, transform, sha, once, BUILD
from bench_parser import command, summarize
from bench_memo_blocks import rows, percentile
from memo_measurement_provenance import capture, require_same, timestamp, validate_provenance
from summarize_memo_frontier import check_semantic
from pareto_median_bounds import simultaneous_median_bounds, aggregate

SCOPE="isolated v3 paired Native recognition timing v1"
CONFIGS=("baseline","separate_full","recognition")
MODES={"parse":CONFIGS,"ast":CONFIGS[:2]}
PAIRS={m:tuple((a,b) for b,a in itertools.combinations(ns,2)) for m,ns in MODES.items()}
BLOCKS=24
SEED=20261211
DRIVERS=("scripts/bench_recognition_timing.py","scripts/parser_bench/native_blocks.rs",
         "scripts/bench_recognition_core_v3.py","scripts/bench_recognition_core_v2.py",
         "scripts/bench_recognition_core.py","scripts/bench_memo_blocks.py","scripts/bench_parser.py",
         "scripts/summarize_memo_frontier.py","scripts/memo_measurement_provenance.py",
         "scripts/pareto_median_bounds.py")

def schedule():
    rng=random.Random(SEED);out=[]
    for _ in range(4):
        orders=list(itertools.permutations(CONFIGS));rng.shuffle(orders)
        ast=[CONFIGS[:2],CONFIGS[:2][::-1]]*3;rng.shuffle(ast)
        modes=[("parse","ast"),("ast","parse")]*3;rng.shuffle(modes)
        out.extend({"modes":list(m),"parse":list(p),"ast":list(a)} for m,p,a in zip(modes,orders,ast,strict=True))
    return out

def runner_source(raw,n,m):
    if n not in MODES[m]:raise ValueError("unsupported configuration")
    s=raw.decode()
    s=once(s,'let ast = fields[1] == "ast";\n        assert!(ast || fields[1] == "parse");',
           f'assert_eq!(fields[1],"{m}");')
    old='''            if ast {
                parser.parse_bytes_ast(black_box(input.as_slice()), rule)
            } else {
                parser.parse_bytes(black_box(input.as_slice()), rule)
            }'''
    method="parse_bytes_ast" if m=="ast" else "parse_bytes"
    s=once(s,old,f"            parser.{method}(black_box(input.as_slice()), rule)")
    s=once(s,"    for line in io::stdin().lock().lines() {","    for (row,line) in io::stdin().lock().lines().enumerate() {")
    s=once(s,'r#"{{"elapsed_ns":','r#"{{"row":{row},"batch":{batch},"elapsed_ns":')
    if n=="recognition":
        s=once(s,"{LojbanParser, ParseLimit, StartRule}","{RecognitionParser as LojbanParser, ParseLimit, StartRule}")
    return s.encode()

def validate_sample(r,ref,i):
    if set(r)!={"row","batch","elapsed_ns","individual_ns","memo_bytes","semantic"}:raise ValueError("bad sample fields")
    if type(r["row"]) is not int or r["row"]!=i or r["batch"]!=ref["batches"]["native"] or r["memo_bytes"]!=12288:
        raise ValueError("bad sample identity")
    if len(r["elapsed_ns"])!=7 or any(type(x) is not int or x<=0 for x in r["elapsed_ns"]):
        raise ValueError("bad batch samples")
    if len(r["individual_ns"])!=64 or any(type(x) is not int or x<0 for x in r["individual_ns"]):
        raise ValueError("bad individual samples")
    check_semantic(r["semantic"],ref["semantic"],len(bytes.fromhex(ref["input_hex"])))
    return st.median(r["elapsed_ns"])/r["batch"]

def summary(d,refs):
    plan=schedule()
    if d.get("complete") is not True or d["schedule"]!=plan or d["rows"]!=refs or len(d["blocks"])!=BLOCKS:
        raise ValueError("bad fixed plan")
    rs={m:[r for r in refs if r["mode"]==m] for m in MODES}
    keys=[(m,a,b,i) for m in MODES for a,b in PAIRS[m] for i in range(len(rs[m]))]
    family={k:[] for k in keys}
    individual={(m,n,i):[] for m,ns in MODES.items() for n in ns for i in range(len(rs[m]))}
    for block,order in zip(d["blocks"],plan,strict=True):
        if block["order"]!=order or set(block["modes"])!=set(MODES):raise ValueError("bad block")
        for m,ns in MODES.items():
            data=block["modes"][m]
            if set(data)!=set(ns) or any(len(data[n])!=len(rs[m]) for n in ns):raise ValueError("bad configuration rows")
            for i,ref in enumerate(rs[m]):
                med={}
                for n in ns:
                    med[n]=validate_sample(data[n][i],ref,i)
                    individual[m,n,i].extend(data[n][i]["individual_ns"])
                for a,b in PAIRS[m]:family[m,a,b,i].append(med[a]/med[b])
    bounds=simultaneous_median_bounds(family,keys)
    if bounds is None:raise ValueError("insufficient fixed blocks")
    out={}
    for m in MODES:
        out[m]={}
        for a,b in PAIRS[m]:
            v=[bounds[m,a,b,i] for i in range(len(rs[m]))]
            tails={}
            for p in (50,95,99):
                q=[(percentile(individual[m,a,i],p),percentile(individual[m,b,i],p)) for i in range(len(rs[m]))]
                ratios=[x/y for x,y in q] if all(x>0 and y>0 for x,y in q) else None
                tails[str(p)]={"geomean":math.exp(st.mean(map(math.log,ratios))) if ratios else None,
                               "worst":max(ratios) if ratios else None}
            wi=max(range(len(v)),key=lambda i:v[i][1])
            out[m][a+"_vs_"+b]={**aggregate(v),"row_bounds":v,
                "worst_point_row":{k:rs[m][wi][k] for k in ("case","rule","mode")},
                "individual_point_ratios":tails}
    process_rows=sum(len(rs[m])*len(ns) for m,ns in MODES.items())*BLOCKS
    return {"comparisons":out,"blocks":BLOCKS,"processes":BLOCKS*sum(map(len,MODES.values())),
        "family_size":len(keys),"batch_samples":7*process_rows,"individual_samples":64*process_rows,
        "individual_zero_observations":sum(v.count(0) for v in individual.values()),
        "simultaneous_bounds_verified":False,"formal_admission":"hold",
        "limitations":["conditional 95% simultaneous order-statistic intervals require IID blocks; not established",
                       "one host, reused parser within each fresh process, fixed corpus only",
                       "clock/loop overhead included, individual tails descriptive",
                       "no Wasm timing, construction latency or stack measurement",
                       "no owner-approved resource/guard policy"]}

def replay(d,raw):
    if d.get("schema")!=1 or d.get("scope")!=SCOPE or d["timing_sha256"]!=sha(raw) or d["build"]!=BUILD:
        raise ValueError("wrong scope")
    rev=d["revision"]
    if not re.fullmatch(r"[0-9a-f]{40}",rev):raise ValueError("bad revision")
    def blob(k):return subprocess.check_output(["git","show",rev+":"+k],cwd=ROOT)
    p=d["provenance"];validate_provenance(p)
    if set(d["drivers"])!=set(DRIVERS):raise ValueError("bad drivers")
    for k,h in d["drivers"].items():
        if k in p["files"] and h!=p["files"][k]:raise ValueError("conflicting hash")
    for k,h in {**p["files"],**d["drivers"]}.items():
        if sha(blob(k))!=h:raise ValueError("bad source digest")
    orig={k:blob(k) for k in PATHS};patched=transform(orig)
    if d["source_hashes"]!={n:{k:sha(v) for k,v in (orig if n=="baseline" else patched).items()} for n in CONFIGS}:raise ValueError("bad transformation")
    expected={n+"_"+m for m,ns in MODES.items() for n in ns}
    if set(d["binaries"])!=expected:raise ValueError("bad binary inventory")
    for m,ns in MODES.items():
        for n in ns:
            b=d["binaries"][n+"_"+m]
            if b["harness_sha256"]!=sha(runner_source(blob(DRIVERS[1]),n,m)) or not re.fullmatch(r"[0-9a-f]{64}",b["sha256"]):
                raise ValueError("bad runner identity")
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
    prov=capture(rev,a.cpu);refs=rows(json.loads(raw));rs={m:[r for r in refs if r["mode"]==m] for m in MODES}
    payload={m:"".join(f"{r['rule']}\t{m}\t{r['batches']['native']}\t{r['input_hex']}\n" for r in rr).encode() for m,rr in rs.items()}
    plan=schedule()
    d={"schema":1,"scope":SCOPE,"revision":rev,"provenance":prov,"drivers":drivers,"build":BUILD,
       "timing_sha256":sha(raw),"source_hashes":{n:{k:sha(v) for k,v in (orig if n=="baseline" else patched).items()} for n in CONFIGS},
       "schedule":plan,"rows":refs,"binaries":{},"blocks":[],"started_at":timestamp(),"complete":False}
    with tempfile.TemporaryDirectory() as tmp:
        exes={}
        for n in CONFIGS:
            folder=Path(tmp,n);folder.mkdir()
            subprocess.run(["git","archive","-o",folder/"src.tar",rev],cwd=ROOT,check=True)
            subprocess.run(["tar","-xf",folder/"src.tar"],cwd=folder,check=True)
            for k,v in (orig if n=="baseline" else patched).items():
                (folder/k).parent.mkdir(parents=True,exist_ok=True);(folder/k).write_bytes(v)
            modes=[m for m,ns in MODES.items() if n in ns];cmd=list(BUILD)
            for m in modes:
                (folder/"examples"/("recognition_timing_"+m+".rs")).write_bytes(runner_source(blob(DRIVERS[1]),n,m))
                cmd+=["--example","recognition_timing_"+m]
            subprocess.run(cmd,cwd=folder,check=True)
            for m in modes:
                exe=folder/"target/release/examples"/("recognition_timing_"+m);exes[n,m]=exe
                d["binaries"][n+"_"+m]={"sha256":sha(exe.read_bytes()),"harness_sha256":sha((folder/"examples"/("recognition_timing_"+m+".rs")).read_bytes())}
            print("built",n,flush=True)
        affinity=os.sched_getaffinity(0)
        try:
            os.sched_setaffinity(0,{a.cpu})
            for i,order in enumerate(plan):
                b={"order":order,"started_at":timestamp(),"modes":{}}
                for m in order["modes"]:
                    b["modes"][m]={}
                    for n in order[m]:
                        data=[]
                        lines=subprocess.check_output([exes[n,m]],input=payload[m],timeout=180).splitlines()
                        for j,(line,ref) in enumerate(zip(lines,rs[m],strict=True)):
                            x=json.loads(line)
                            rec={k:x.pop(k) for k in ("row","batch","elapsed_ns","individual_ns","memo_bytes")}
                            rec["semantic"]=summarize(x,len(bytes.fromhex(ref["input_hex"])))
                            validate_sample(rec,ref,j);data.append(rec)
                        b["modes"][m][n]=data
                b["finished_at"]=timestamp();d["blocks"].append(b)
                a.report.write_text(json.dumps(d,separators=(",",":"))+"\n")
                print("block",i+1,"/",BLOCKS,flush=True)
        finally:os.sched_setaffinity(0,affinity)
    require_same(prov,capture(rev,a.cpu,prov["nonce"]))
    d["finished_at"]=timestamp();d["complete"]=True;d["summary"]=summary(d,refs);replay(d,raw)
    a.report.write_text(json.dumps(d,separators=(",",":"))+"\n")
    print(json.dumps({m:{k:{x:y for x,y in v.items() if x!="row_bounds"} for k,v in z.items()} for m,z in d["summary"]["comparisons"].items()},indent=2))
if __name__=="__main__":main()
