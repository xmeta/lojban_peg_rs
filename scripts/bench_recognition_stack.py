#!/usr/bin/env python3
"""Isolated concrete v3 matched guarded stack observations, not peak SP."""
import argparse
from datetime import datetime
import gzip
import json
import os
from pathlib import Path
import re
import resource
import subprocess
import tempfile
from bench_recognition_core_v3 import ROOT, PATHS, transform, sha, once, BUILD
from bench_recognition_timing import CONFIGS, MODES
from bench_all_native_stack import run
from bench_parser import command
from bench_memo_blocks import rows
from memo_measurement_provenance import capture, require_same, timestamp, validate_provenance
from summarize_memo_frontier import check_semantic

SCOPE="isolated v3 matched Native guarded stack v1"
PAINTS=(165,90)
BROAD=4*1024*1024
DRIVERS=("scripts/bench_recognition_stack.py","scripts/parser_bench/native_stack.rs",
         "scripts/bench_recognition_core_v3.py","scripts/bench_recognition_core_v2.py",
         "scripts/bench_recognition_core.py","scripts/bench_recognition_timing.py",
         "scripts/bench_all_native_stack.py","scripts/bench_memo_blocks.py",
         "scripts/bench_parser.py","scripts/summarize_memo_frontier.py",
         "scripts/memo_measurement_provenance.py")

def runner_source(raw,n,m):
    if n not in MODES[m]:raise ValueError("unsupported configuration")
    s=raw.decode()
    s=once(s,"    ast: bool,\n","")
    s=once(s,'        ast: mode == "ast",\n',"")
    a="""    if ctx.ast {
        ctx.parser.parse_bytes_ast(black_box(ctx.input), ctx.rule)
    } else {
        ctx.parser.parse_bytes(black_box(ctx.input), ctx.rule)
    }"""
    method="parse_bytes_ast" if m=="ast" else "parse_bytes"
    s=once(s,a,f"    ctx.parser.{method}(black_box(ctx.input), ctx.rule)")
    s=once(s,'assert!(mode == "parse" || mode == "ast" || mode == "calibrate");',
           f'assert!(mode == "{m}" || mode == "calibrate");')
    if n=="recognition":
        s=once(s,"{LojbanParser, ParseLimit, StartRule}","{RecognitionParser as LojbanParser, ParseLimit, StartRule}")
    return s.encode()

def integer(x,lo,hi):
    if type(x) is not int or not lo<=x<=hi:raise ValueError("bad integer")
    return x

def geometry(d,refs,*,configs=CONFIGS,modes=MODES):
    page=integer(d["page_bytes"],4096,65536)
    if page&(page-1) or BROAD%page:raise ValueError("bad page size")
    if d.get("complete") is not True or d["rows"]!=refs or set(d["configs"])!=set(configs):
        raise ValueError("incomplete fixed plan")
    successes=failures=0;out={}
    def check_probe(p,ref,active,paint):
        if set(p)!={"exit","semantic","page_bytes","active_bytes","write_extent_lower_bound_bytes","paint"}:
            raise ValueError("bad probe fields")
        if p["exit"]!=0 or p["page_bytes"]!=page or p["active_bytes"]!=active or p["paint"]!=paint:raise ValueError("bad probe geometry")
        check_semantic(p["semantic"],ref["semantic"],len(bytes.fromhex(ref["input_hex"])))
        return integer(p["write_extent_lower_bound_bytes"],1,active)
    for n,item in d["configs"].items():
        ms=[m for m,ns in modes.items() if n in ns]
        if set(item)!=set(ms):raise ValueError("bad mode inventory")
        out[n]={}
        for m,v in item.items():
            if not re.fullmatch(r"[0-9a-f]{64}",v["binary_sha256"]):raise ValueError("bad binary digest")
            if len(v["calibration"])!=2:raise ValueError("missing calibration")
            pages=(8200+page-1)//page
            for paint,c in zip(PAINTS,v["calibration"],strict=True):
                ok=c["successful"]
                if c["paint"]!=paint or c["undersized_exit"]!=-11 or ok["end"]!=7 or ok["paint"]!=paint or ok["page_bytes"]!=page or ok["active_bytes"]!=pages*page or ok["write_extent_lower_bound_bytes"]!=8200:
                    raise ValueError("bad calibration")
            rs=[r for r in refs if r["mode"]==m]
            lower_max=cap_max=0;worst=None
            for i,(r,ref) in enumerate(zip(v["measurements"],rs,strict=True)):
                if r["index"]!=i or len(r["broad"])!=2:raise ValueError("wrong row")
                lower=max(check_probe(p,ref,BROAD,paint) for p,paint in zip(r["broad"],PAINTS,strict=True))
                successes+=2
                if r["lower"]!=lower:raise ValueError("wrong lower bound")
                pages=(lower+page-1)//page
                if not r["trials"]:raise ValueError("missing guard trial")
                for j,t in enumerate(r["trials"]):
                    if t["pages"]!=pages or pages>BROAD//page:raise ValueError("bad trial sequence")
                    p=t["probe"]
                    if j==len(r["trials"])-1:
                        check_probe(p,ref,pages*page,165);successes+=1
                    else:
                        if p!={"exit":-11}:raise ValueError("bad failed probe")
                        failures+=1;pages*=2
                if r["capacity"]!=pages*page:raise ValueError("wrong capacity")
                if lower>lower_max:
                    lower_max=lower;worst={k:ref[k] for k in ("case","rule","mode")}
                cap_max=max(cap_max,r["capacity"])
            out[n][m]={"rows":len(rs),"max_write_extent_lower_bound_bytes":lower_max,
                       "max_successful_guarded_capacity_bytes":cap_max,"worst_write_row":worst}
    return {"configs":out,"successful_parser_calls":successes,"failed_guard_trials":failures,
            "positive_calibrations":2*sum(len(ns) for ns in modes.values()),"negative_calibrations":2*sum(len(ns) for ns in modes.values()),"formal_admission":"hold",
            "limitations":["paint detects changed bytes only; not reads, exact peak SP or universal bound",
                           "parser object, constructor and input outside measured stack",
                           "finite fixed corpus, Linux x86_64 SysV; no engine stack or Wasm recognition",
                           "first successful capacity in tested sequence, not proven minimum"]}

def replay(d,raw):
    if d.get("schema")!=1 or d.get("scope")!=SCOPE or d["timing_sha256"]!=sha(raw) or d["build"]!=BUILD:raise ValueError("wrong scope")
    rev=d["revision"]
    if not re.fullmatch(r"[0-9a-f]{40}",rev):raise ValueError("bad revision")
    def blob(k):return subprocess.check_output(["git","show",rev+":"+k],cwd=ROOT)
    p=d["provenance"];validate_provenance(p)
    if set(d["drivers"])!=set(DRIVERS):raise ValueError("bad drivers")
    for k,h in d["drivers"].items():
        if k in p["files"] and h!=p["files"][k]:raise ValueError("conflicting hash")
    for k,h in {**p["files"],**d["drivers"]}.items():
        if sha(blob(k))!=h:raise ValueError("bad source hash")
    orig={k:blob(k) for k in PATHS};patched=transform(orig)
    if d["source_hashes"]!={n:{k:sha(v) for k,v in (orig if n=="baseline" else patched).items()} for n in CONFIGS}:raise ValueError("bad transform")
    for n,item in d["configs"].items():
        for m,v in item.items():
            if v["harness_sha256"]!=sha(runner_source(blob(DRIVERS[1]),n,m)):raise ValueError("wrong harness")
    start,end=(datetime.fromisoformat(d[k]) for k in ("started_at","finished_at"))
    if start.tzinfo is None or end.tzinfo is None or end<start:raise ValueError("bad timestamps")
    r=geometry(d,rows(json.loads(raw)))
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
    resource.setrlimit(resource.RLIMIT_CORE,(0,0))
    prov=capture(rev,a.cpu);refs=rows(json.loads(raw));page=os.sysconf("SC_PAGE_SIZE")
    d={"schema":1,"scope":SCOPE,"revision":rev,"provenance":prov,"drivers":drivers,"build":BUILD,
       "timing_sha256":sha(raw),"source_hashes":{n:{k:sha(v) for k,v in (orig if n=="baseline" else patched).items()} for n in CONFIGS},
       "rows":refs,"page_bytes":page,"configs":{},"started_at":timestamp(),"complete":False}
    with tempfile.TemporaryDirectory() as tmp:
        for n in CONFIGS:
            folder=Path(tmp,n);folder.mkdir()
            subprocess.run(["git","archive","-o",folder/"src.tar",rev],cwd=ROOT,check=True)
            subprocess.run(["tar","-xf",folder/"src.tar"],cwd=folder,check=True)
            for k,v in (orig if n=="baseline" else patched).items():
                (folder/k).parent.mkdir(parents=True,exist_ok=True);(folder/k).write_bytes(v)
            ms=[m for m,ns in MODES.items() if n in ns];cmd=list(BUILD);d["configs"][n]={}
            for m in ms:
                (folder/"examples"/("rec_stack_"+m+".rs")).write_bytes(runner_source(blob(DRIVERS[1]),n,m))
                cmd+=["--example","rec_stack_"+m]
            subprocess.run(cmd,cwd=folder,check=True)
            affinity=os.sched_getaffinity(0)
            try:
                os.sched_setaffinity(0,{a.cpu})
                for m in ms:
                    exe=folder/"target/release/examples"/("rec_stack_"+m)
                    v={"binary_sha256":sha(exe.read_bytes()),"harness_sha256":sha(runner_source(blob(DRIVERS[1]),n,m)),
                       "calibration":[],"measurements":[]}
                    pages=(8200+page-1)//page
                    for paint in PAINTS:
                        ok=json.loads(subprocess.check_output([exe,"calibrate","0",str(pages),str(paint)],input=b"",timeout=30))
                        bad=subprocess.run([exe,"calibrate","0",str(pages-1),str(paint)],input=b"",capture_output=True,timeout=30)
                        if ok["end"]!=7 or ok["write_extent_lower_bound_bytes"]!=8200 or bad.returncode!=-11:raise ValueError("calibration failed")
                        v["calibration"].append({"paint":paint,"successful":ok,"undersized_exit":bad.returncode})
                    for i,ref in enumerate(r for r in refs if r["mode"]==m):
                        data=bytes.fromhex(ref["input_hex"])
                        broad=[run(exe,ref["rule"],m,data,BROAD//page,paint) for paint in PAINTS]
                        for p in broad:
                            if p["exit"]:raise ValueError("broad probe failed")
                            check_semantic(p["semantic"],ref["semantic"],len(data))
                        lower=max(p["write_extent_lower_bound_bytes"] for p in broad)
                        pages=(lower+page-1)//page;trials=[]
                        while pages<=BROAD//page:
                            p=run(exe,ref["rule"],m,data,pages,165)
                            trials.append({"pages":pages,"probe":p})
                            if p["exit"]==0:
                                check_semantic(p["semantic"],ref["semantic"],len(data));break
                            if p["exit"]!=-11:raise ValueError("unexpected guard signal")
                            pages*=2
                        if not trials or trials[-1]["probe"]["exit"]:raise ValueError("no successful capacity")
                        v["measurements"].append({"index":i,"broad":broad,"trials":trials,"lower":lower,"capacity":pages*page})
                    d["configs"][n][m]=v
                    print("measured",n,m,flush=True)
            finally:os.sched_setaffinity(0,affinity)
            a.report.write_text(json.dumps(d,separators=(",",":"))+"\n")
    require_same(prov,capture(rev,a.cpu,prov["nonce"]))
    d["finished_at"]=timestamp();d["complete"]=True;d["summary"]=geometry(d,refs);replay(d,raw)
    a.report.write_text(json.dumps(d,separators=(",",":"))+"\n")
    print(json.dumps(d["summary"],indent=2))
if __name__=="__main__":main()
