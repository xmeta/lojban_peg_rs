#!/usr/bin/env python3
"""Prospective repeated fresh-process Native RSS, conditional block-max inference."""
import argparse
from datetime import datetime
import gzip
import hashlib
import itertools
import json
import math
import os
from pathlib import Path
import shutil
import statistics as st
import subprocess
import tempfile

from bench_parser import ROOT, command, summarize as semantic_summary
from bench_memo_blocks import rows
from bench_all_memo import LAYOUTS, CAPACITY
from bench_all_memo_blocks import schedule
from memo_measurement_provenance import capture, require_same, timestamp, validate_provenance
from replay_all_memo import verify as verify_screen
from summarize_memo_frontier import check_semantic
from pareto_median_bounds import simultaneous_median_bounds

BLOCKS=14
PLAN=schedule()[:BLOCKS]
PAIRS=tuple((a,b) for b,a in itertools.combinations(LAYOUTS,2))
BUILD=["cargo","+stable","build","--release","--locked","--target-dir","target"]
DRIVERS=("scripts/bench_all_memo_rss.py","scripts/parser_bench/native_rss.rs",
         "scripts/bench_all_memo_blocks.py","scripts/bench_all_memo.py",
         "scripts/pareto_median_bounds.py","scripts/bench_memo_blocks.py",
         "scripts/replay_all_memo.py","scripts/audit_memo_layout_limits.py",
         "scripts/bench_parser.py")
SCOPE="seven-layout repeated native fresh-process RSS"
CALLS=8

def sha(b):
    return hashlib.sha256(b).hexdigest()

def validate_rss(v):
    if type(v) is not int or v<=0 or v%1024:
        raise ValueError("invalid RSS bytes")
    return v

def calibration(c):
    if set(c)!={"baseline","touched"}:
        raise ValueError("missing RSS calibration")
    for name,n in (("baseline",0),("touched",8*1024*1024)):
        if c[name]["touched_bytes"]!=n:
            raise ValueError("incorrect calibration payload")
        validate_rss(c[name]["peak_rss_bytes"])
    if c["touched"]["peak_rss_bytes"]-c["baseline"]["peak_rss_bytes"]<4*1024*1024:
        raise ValueError("RSS calibration did not observe resident allocation")

def summarize(report,timing,screen):
    if report.get("complete") is not True or report["schedule"]!=PLAN or report["calls_per_process"]!=CALLS:
        raise ValueError("incomplete or wrong plan")
    refs=rows(timing)
    if report["rows"]!=refs or len(report["blocks"])!=BLOCKS:
        raise ValueError("wrong corpus or block count")
    if set(report["calibration"])!=set(LAYOUTS):
        raise ValueError("missing calibration")
    for n,c in report["calibration"].items():
        if set(c)!={"before","after"}:
            raise ValueError("missing calibration phase")
        for v in c.values():
            calibration(v)
    maxima={n:[] for n in LAYOUTS}
    values={n:[[] for _ in refs] for n in LAYOUTS}
    for block,order in zip(report["blocks"],PLAN,strict=True):
        if block["order"]!=order or set(block["layouts"])!=set(LAYOUTS):
            raise ValueError("wrong block order or missing layout")
        for n,rs in block["layouts"].items():
            if len(rs)!=len(refs):
                raise ValueError("wrong row count")
            for i,(r,ref) in enumerate(zip(rs,refs,strict=True)):
                if any(r[k]!=ref[k] for k in ("case","rule","mode","input_hex")):
                    raise ValueError("wrong row identity")
                check_semantic(r["semantic"],ref["semantic"],len(bytes.fromhex(ref["input_hex"])))
                if r["memo_bytes"]!=CAPACITY[n] or r["parser_bytes"]!=screen["layouts"][n]["native_parser_bytes"]:
                    raise ValueError("object geometry mismatch")
                values[n][i].append(validate_rss(r["peak_rss_bytes"]))
            maxima[n].append(max(r["peak_rss_bytes"] for r in rs))
    family={(a,b):[x/y for x,y in zip(maxima[a],maxima[b],strict=True)] for a,b in PAIRS}
    bounds=simultaneous_median_bounds(family,PAIRS)
    if bounds is None:
        raise ValueError("insufficient preregistered blocks")
    out={}
    for n in LAYOUTS:
        d=[x-y for a,b in zip(values[n],values["default"],strict=True) for x,y in zip(a,b,strict=True)]
        out[n]={"observed_max_bytes":max(maxima[n]),"block_max_median_bytes":st.median(maxima[n]),
                "block_maxima_bytes":maxima[n],"matched_row_delta_median_bytes":st.median(d),
                "matched_row_delta_range_bytes":[min(d),max(d)],
                "row_median_ratios_vs_default":[st.median(x/y for x,y in zip(a,b,strict=True))
                                               for a,b in zip(values[n],values["default"],strict=True)],
                "within_row_range_median_bytes":st.median(max(v)-min(v) for v in values[n])}
    return {"blocks":BLOCKS,"processes":BLOCKS*len(refs)*len(LAYOUTS),"parser_calls":BLOCKS*len(refs)*len(LAYOUTS)*CALLS,
            "calibration_processes":len(LAYOUTS)*4,"family_size":len(PAIRS),"layouts":out,
            "conditional_paired_block_max_median_bounds":{a+"_vs_"+b:bounds[a,b] for a,b in PAIRS},
            "simultaneous_bounds_verified":False,"formal_admission":"hold",
            "limitations":["95% simultaneous median-of-paired-block-maximum ratios conditional on IID blocks; IID not established",
            "block maxima cover only fixed 56 rows and eight calls per fresh process; not universal peak or parser-exclusive RSS",
            "row medians descriptive; no per-row simultaneous inference",
            "GNU time whole-process RSS includes startup, stack, parser, input, and output serialization",
            "different harness from instruction screening; no direct comparison of absolute RSS across harnesses"]}

def replay(report,raw,screen_raw,verify_git=True):
    timing=json.loads(raw);screen_doc=json.loads(screen_raw)
    screen=verify_screen(screen_doc,raw,verify_git=verify_git)
    if report.get("schema")!=1 or report.get("scope")!=SCOPE or report["build"]!=BUILD or report["timing_raw_sha256"]!=sha(raw) or report["screen_raw_sha256"]!=sha(screen_raw):
        raise ValueError("wrong RSS report scope")
    p=report["provenance"];validate_provenance(p)
    if set(report["sources"])!=set(DRIVERS):
        raise ValueError("wrong source inventory")
    for path in p["files"].keys() & report["sources"].keys():
        if p["files"][path]!=report["sources"][path]:
            raise ValueError("conflicting source hash")
    rev=report["revision"]
    import re
    if not re.fullmatch(r"[0-9a-f]{40}",rev) or set(report["binaries"])!=set(LAYOUTS):
        raise ValueError("wrong revision or binary inventory")
    for n,v in report["binaries"].items():
        if v["features"]!=LAYOUTS[n] or not re.fullmatch(r"[0-9a-f]{64}",v["sha256"]):
            raise ValueError("wrong binary identity")
    if verify_git:
        for path,h in {**p["files"],**report["sources"]}.items():
            if sha(subprocess.check_output(["git","show",rev+":"+path],cwd=ROOT))!=h:
                raise ValueError("wrong source hash")
        subprocess.run(["git","diff","--quiet",screen_doc["revision"],rev,"--","src","grammar","Cargo.toml","Cargo.lock","build.rs"],cwd=ROOT,check=True)
    def dt(s):
        v=datetime.fromisoformat(s)
        if v.tzinfo is None:raise ValueError("missing timezone")
        return v
    last=dt(report["started_at"])
    for b in report["blocks"]:
        start,end=dt(b["started_at"]),dt(b["finished_at"])
        if not last<=start<=end:raise ValueError("nonmonotonic blocks")
        last=end
    if last>dt(report["finished_at"]):raise ValueError("wrong end time")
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
        timing=json.loads(raw);refs=rows(timing)
        sd=json.loads(screen_raw);screen=verify_screen(sd,raw)
        subprocess.run(["git","diff","--quiet",sd["revision"],rev,"--","src","grammar","Cargo.toml","Cargo.lock","build.rs"],cwd=ROOT,check=True)
        prov=capture(rev,a.cpu);sources={}
        for path in DRIVERS:
            b=subprocess.check_output(["git","show",rev+":"+path],cwd=ROOT)
            if b!=(ROOT/path).read_bytes():raise ValueError("dirty runner")
            sources[path]=sha(b)
        report={"schema":1,"scope":SCOPE,"revision":rev,"provenance":prov,"sources":sources,
                "build":BUILD,"timing_raw_sha256":sha(raw),"screen_raw_sha256":sha(screen_raw),
                "calls_per_process":CALLS,"rows":refs,"schedule":PLAN,"started_at":timestamp(),
                "binaries":{},"calibration":{},"blocks":[],"complete":False}
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp);exes={}
            for n,feature in LAYOUTS.items():
                folder=root/n;folder.mkdir()
                subprocess.run(["git","archive","-o",folder/"src.tar",rev],cwd=ROOT,check=True)
                subprocess.run(["tar","-xf",folder/"src.tar"],cwd=folder,check=True)
                shutil.copyfile(ROOT/DRIVERS[1],folder/"examples/memo_rss.rs")
                flags=["--features",feature] if feature else []
                subprocess.run(BUILD+flags+["--example","memo_rss"],cwd=folder,check=True)
                exe=folder/"target/release/examples/memo_rss";exes[n]=exe
                report["binaries"][n]={"features":feature,"sha256":sha(exe.read_bytes())}
            rss_path=root/"rss.txt"
            def run(n,args,payload=b""):
                output=subprocess.check_output(["/usr/bin/time","-f","%M","-o",rss_path,exes[n],*args],input=payload,timeout=60)
                r=json.loads(output)
                r["peak_rss_bytes"]=validate_rss(int(rss_path.read_text().strip())*1024)
                return r
            def cal(n):
                c={"baseline":run(n,["calibrate","0"]),"touched":run(n,["calibrate",str(8*1024*1024)])}
                calibration(c);return c
            affinity=os.sched_getaffinity(0)
            try:
                os.sched_setaffinity(0,{a.cpu})
                for n in LAYOUTS:report["calibration"][n]={"before":cal(n)}
                for i,order in enumerate(PLAN):
                    block={"order":order,"started_at":timestamp(),"layouts":{}}
                    for n in order["layouts"]:
                        data=[]
                        for ref in refs:
                            payload=bytes.fromhex(ref["input_hex"])
                            r=run(n,[ref["mode"],str(ref["rule"])],payload)
                            mem={k:r.pop(k) for k in ("memo_bytes","parser_bytes","peak_rss_bytes")}
                            sem=semantic_summary(r,len(payload));check_semantic(sem,ref["semantic"],len(payload))
                            data.append({**{k:ref[k] for k in ("case","rule","mode","input_hex")},"semantic":sem,**mem})
                        block["layouts"][n]=data
                    block["finished_at"]=timestamp();report["blocks"].append(block)
                    a.report.write_text(json.dumps(report,separators=(",",":"))+"\n")
                    print("RSS block",i+1,"/",BLOCKS,flush=True)
                for n in LAYOUTS:report["calibration"][n]["after"]=cal(n)
            finally:os.sched_setaffinity(0,affinity)
        require_same(prov,capture(rev,a.cpu,prov["nonce"]))
        report["finished_at"]=timestamp();report["complete"]=True
        report["summary"]=summarize(report,timing,screen)
        result=replay(report,raw,screen_raw)
        a.report.write_text(json.dumps(report,separators=(",",":"))+"\n")
    print(json.dumps(result,indent=2))

if __name__=="__main__":
    main()
