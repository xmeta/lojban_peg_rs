#!/usr/bin/env python3
"""Framed dynamic trace; independent in-parser counters and stdout row binding.

The v1 archive and replayer remain historical evidence. V2 detects missing
frames/events against redundant measurements; it is not a cryptographic
attestation against a producer that forges every field consistently.
"""
import argparse
from datetime import datetime
import gzip
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile
from collections import Counter

import trace_memo_collisions as v1
from bench_parser import ROOT, command, summarize
from bench_memo_blocks import rows
from memo_measurement_provenance import capture, require_same, timestamp, validate_provenance
from profile_current_memo_rules import inventory, production_sources
from summarize_memo_frontier import check_semantic

SCOPE="isolated packed-cache framed dynamic collision traces v2"
DRIVERS=("scripts/trace_memo_collisions_v2.py", *v1.DRIVERS)
CAPACITY=v1.CAPACITY
BUILD=v1.BUILD
sha=v1.sha
replace_once=v1.replace_once


def instrument(original,name):
    s=v1.instrument(original,name).decode()
    a="    pub(crate) vy_cache: vy_cache::VyRunCache,"
    b="            vy_cache: vy_cache::VyRunCache::new(),"
    s=replace_once(s,a,'''    trace_seq: core::cell::Cell<u64>,
    trace_queries: core::cell::Cell<u64>,
    trace_hits: core::cell::Cell<u64>,
    trace_stores: core::cell::Cell<u64>,
'''+a)
    s=replace_once(s,b,'''            trace_seq: core::cell::Cell::new(0),
            trace_queries: core::cell::Cell::new(0),
            trace_hits: core::cell::Cell::new(0),
            trace_stores: core::cell::Cell::new(0),
'''+b)
    # Count in the original method bodies, not in the logging wrapper.
    for method in ("memo_get","memo_get_pure"):
        a=f"    fn {method}_untraced(&self, idx: usize, key: u64) -> Option<i32> {{"
        s=replace_once(s,a,a+'''
        self.trace_queries.set(self.trace_queries.get()+1);''')
    a="Some(slot) if slot.key == key && (!self.ast_mode || slot.val < 0) => Some(slot.val),"
    s=replace_once(s,a,a.replace("=> Some(slot.val)","=> { self.trace_hits.set(self.trace_hits.get()+1); Some(slot.val) }"))
    a="Some(slot) if slot.key == key => Some(slot.val),"
    s=replace_once(s,a,a.replace("=> Some(slot.val)","=> { self.trace_hits.set(self.trace_hits.get()+1); Some(slot.val) }"))
    a="        *slot = Slot {"
    # Count only actual full-key stores, independently of the trace line.
    s=replace_once(s,a,"        self.trace_stores.set(self.trace_stores.get()+1);\n"+a)
    for pure in (0,1):
        a=f'        std::eprintln!("Q {{}} {{}} {{}} {{}} {{}} {{}}", idx, key, {pure}, u8::from(self.ast_mode), u8::from(result.is_some()), result.unwrap_or(0));'
        s=replace_once(s,a,f'''        let seq=self.trace_seq.get();
        self.trace_seq.set(seq+1);
        std::eprintln!("Q {{}} {{}} {{}} {{}} {{}} {{}} {{}}", seq, idx, key, {pure}, u8::from(self.ast_mode), u8::from(result.is_some()), result.unwrap_or(0));''')
    a='        std::eprintln!("S {} {} {}", idx, key, val);'
    s=replace_once(s,a,'''        let seq=self.trace_seq.get();
        self.trace_seq.set(seq+1);
        std::eprintln!("S {} {} {} {}", seq, idx, key, val);''')
    a="    pub const fn memo_bytes(&self) -> usize {"
    s=replace_once(s,a,'''    pub fn trace_counts(&self) -> [u64; 4] {
        [self.trace_seq.get(), self.trace_queries.get(), self.trace_hits.get(), self.trace_stores.get()]
    }
'''+a)
    return s.encode()


def harness():
    s=v1.harness()
    s=replace_once(s,"    for line in io::stdin().lock().lines() {",
                   "    for (row,line) in io::stdin().lock().lines().enumerate() {")
    s=replace_once(s,'        std::eprintln!("ROW");',
                   '        std::eprintln!("ROW {} {} {} {}",row,f[0],f[1],f[2]);')
    a='        println!(r#"{{"end":{end},'
    s=replace_once(s,a,'''        let counts=p.trace_counts();
        std::eprintln!("END {} {} {} {} {}",row,counts[0],counts[1],counts[2],counts[3]);
        println!(r#"{{"row":{row},"counts":{counts:?},"end":{end},''')
    return s


def decode(raw):
    """Return frames including independent terminal counters and row identity."""
    out=[]; active=None
    for line in raw.decode().splitlines():
        f=line.split(" ")
        if f[0]=="ROW":
            if active is not None or len(f)!=5:raise ValueError("bad start frame")
            active={"row":int(f[1]),"rule":int(f[2]),"mode":f[3],"input_hex":f[4],"events":[],"seq":[]}
        elif f[0]=="END":
            if active is None or len(f)!=6 or int(f[1])!=active["row"]:
                raise ValueError("bad end frame")
            active["counts"]=[int(x) for x in f[2:]]
            out.append(active);active=None
        elif f[0] in ("Q","S"):
            if active is None or len(f)!=(8 if f[0]=="Q" else 5):raise ValueError("bad event frame")
            active["seq"].append(int(f[1]))
            active["events"].append([f[0],*[int(x) for x in f[2:]]])
        else:raise ValueError("unknown trace frame")
    if active is not None:raise ValueError("unterminated row")
    return out


def validate_frame(frame,ref,index,stdout_counts,slots,known):
    if set(frame)!={"row","rule","mode","input_hex","events","seq","counts"}:
        raise ValueError("bad frame fields")
    if type(frame["row"]) is not int or frame["row"]!=index or any(frame[k]!=ref[k] for k in ("rule","mode","input_hex")):
        raise ValueError("row identity mismatch")
    c=frame["counts"]
    if not isinstance(c,list) or len(c)!=4 or any(type(x) is not int or x<0 for x in c) or c!=stdout_counts:
        raise ValueError("terminal counter mismatch")
    seq,q,h,s=c
    ev=frame["events"]
    if seq!=q+s or h>q or len(ev)!=seq or frame["seq"]!=list(range(seq)):
        raise ValueError("missing, reordered or duplicate event")
    if any(type(x) is not int for x in frame["seq"]):
        raise ValueError("bad sequence type")
    obs=v1.replay_trace(ev,slots,known)["counts"]
    if [obs.get("queries",0),obs.get("hit",0),obs.get("stores",0)]!=[q,h,s]:
        raise ValueError("trace/counter disagreement")
    return ev


def aggregate(report,refs,known):
    if report.get("complete") is not True or set(report["layouts"])!=set(CAPACITY):
        raise ValueError("incomplete trace")
    legacy={"complete":True,"layouts":{}}
    totals=Counter()
    for n,layout in report["layouts"].items():
        converted=[]
        for i,(row,ref) in enumerate(zip(layout["measurements"],refs,strict=True)):
            if any(row[k]!=ref[k] for k in ("case","rule","mode","input_hex")) or row["stdout_row"]!=i:
                raise ValueError("row/output identity mismatch")
            events=validate_frame(row["frame"],ref,i,row["stdout_counts"],CAPACITY[n],known)
            totals.update({"rows":1,"events":len(events),"queries":row["stdout_counts"][1],
                           "hits":row["stdout_counts"][2],"stores":row["stdout_counts"][3],
                           "zero_event_rows":int(not events)})
            converted.append({**{k:ref[k] for k in ("case","rule","mode","input_hex")},"semantic":row["semantic"],"events":events})
        legacy["layouts"][n]={"measurements":converted}
    # Legitimate zero-event rows are possible for early exits. A wholly empty
    # fixed reference corpus is not evidence of the specified experiment.
    if not totals["queries"] or not totals["stores"]:raise ValueError("empty corpus trace")
    return {"trace":v1.aggregate(legacy,refs,known),"framing":dict(totals),
            "scope":"redundant counters and sequence checks, not producer attestation",
            "formal_admission":"hold"}


def verify(report,raw):
    if report.get("schema")!=2 or report.get("scope")!=SCOPE or report["timing_sha256"]!=sha(raw) or report["build"]!=BUILD or report["capacities"]!=CAPACITY:
        raise ValueError("wrong trace scope")
    rev=report["revision"]
    if not re.fullmatch(r"[0-9a-f]{40}",rev):raise ValueError("invalid revision")
    def blob(path):return subprocess.check_output(["git","show",rev+":"+path],cwd=ROOT)
    p=report["provenance"];validate_provenance(p)
    if set(report["driver_hashes"])!=set(DRIVERS):raise ValueError("wrong driver inventory")
    for path,h in p["files"].items():
        if path in report["driver_hashes"] and report["driver_hashes"][path]!=h:raise ValueError("conflicting digest")
    for path,h in {**p["files"],**report["driver_hashes"]}.items():
        if sha(blob(path))!=h:raise ValueError("wrong source digest")
    original=blob("src/lib.rs")
    if report["original_sha256"]!=sha(original) or report["harness_sha256"]!=sha(harness().encode()):
        raise ValueError("wrong original/harness")
    mapped=inventory(production_sources(rev))
    if report["inventory"]!={str(k):v for k,v in mapped.items()}:raise ValueError("wrong inventory")
    for n,v in report["layouts"].items():
        if v["instrumented_sha256"]!=sha(instrument(original,n)) or not re.fullmatch(r"[0-9a-f]{64}",v["binary_sha256"]):
            raise ValueError("wrong instrumented identity")
    start,end=(datetime.fromisoformat(report[k]) for k in ("started_at","finished_at"))
    if start.tzinfo is None or end.tzinfo is None or end<start:raise ValueError("wrong timestamps")
    result=aggregate(report,rows(json.loads(raw)),set(mapped))
    if result!=report["summary"]:raise ValueError("wrong aggregate")
    return result


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--revision");p.add_argument("--timing",type=Path,required=True)
    p.add_argument("--report",type=Path,required=True);p.add_argument("--cpu",type=int,default=2)
    p.add_argument("--replay",action="store_true")
    a=p.parse_args();raw=gzip.decompress(a.timing.read_bytes())
    if a.replay:
        result=verify(json.loads(gzip.decompress(a.report.read_bytes())),raw)
    else:
        rev=command("git","rev-parse","--verify",a.revision+"^{commit}")
        if rev!=command("git","rev-parse","HEAD"):raise ValueError("checkout exact revision")
        refs=rows(json.loads(raw));original=subprocess.check_output(["git","show",rev+":src/lib.rs"],cwd=ROOT)
        mapped=inventory(production_sources(rev));prov=capture(rev,a.cpu);drivers={}
        for path in DRIVERS:
            b=subprocess.check_output(["git","show",rev+":"+path],cwd=ROOT)
            if b!=(ROOT/path).read_bytes():raise ValueError("dirty driver")
            drivers[path]=sha(b)
        report={"schema":2,"scope":SCOPE,"revision":rev,"provenance":prov,
                "driver_hashes":drivers,"timing_sha256":sha(raw),"build":BUILD,
                "capacities":CAPACITY,"original_sha256":sha(original),"harness_sha256":sha(harness().encode()),
                "inventory":{str(k):v for k,v in mapped.items()},"started_at":timestamp(),"layouts":{},"complete":False}
        payload="".join(f"{r['rule']}\t{r['mode']}\t{r['input_hex']}\n" for r in refs).encode()
        with tempfile.TemporaryDirectory() as tmp:
            for n in CAPACITY:
                folder=Path(tmp,n);folder.mkdir()
                subprocess.run(["git","archive","-o",folder/"source.tar",rev],cwd=ROOT,check=True)
                subprocess.run(["tar","-xf",folder/"source.tar"],cwd=folder,check=True)
                source=instrument(original,n);(folder/"src/lib.rs").write_bytes(source)
                (folder/"examples/memo_trace.rs").write_text(harness())
                subprocess.run(BUILD,cwd=folder,check=True)
                exe=folder/"target/release/examples/memo_trace"
                affinity=os.sched_getaffinity(0)
                try:
                    os.sched_setaffinity(0,{a.cpu})
                    result=subprocess.run([exe],input=payload,capture_output=True,timeout=180,check=True)
                finally:os.sched_setaffinity(0,affinity)
                traces=decode(result.stderr);outputs=[json.loads(x) for x in result.stdout.splitlines()]
                data=[]
                for i,(ref,sem,frame) in enumerate(zip(refs,outputs,traces,strict=True)):
                    stdout_row=sem.pop("row");counts=sem.pop("counts")
                    if stdout_row!=i:raise ValueError("wrong stdout row")
                    validate_frame(frame,ref,i,counts,CAPACITY[n],set(mapped))
                    sem=summarize(sem,len(bytes.fromhex(ref["input_hex"])))
                    check_semantic(sem,ref["semantic"],len(bytes.fromhex(ref["input_hex"])))
                    data.append({**{k:ref[k] for k in ("case","rule","mode","input_hex")},"semantic":sem,"frame":frame,"stdout_row":stdout_row,"stdout_counts":counts})
                report["layouts"][n]={"measurements":data,"instrumented_sha256":sha(source),"binary_sha256":sha(exe.read_bytes())}
                a.report.write_text(json.dumps(report,separators=(",",":"))+"\n")
                print("traced",n,flush=True)
        require_same(prov,capture(rev,a.cpu,prov["nonce"]))
        report["finished_at"]=timestamp();report["complete"]=True
        report["summary"]=aggregate(report,refs,set(mapped));result=verify(report,raw)
        a.report.write_text(json.dumps(report,separators=(",",":"))+"\n")
    print(json.dumps(result["framing"],indent=2))
if __name__=="__main__":main()
