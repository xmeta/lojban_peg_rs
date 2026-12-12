#!/usr/bin/env python3
"""Exact dynamic lookup/store trace on isolated full-key packed cache copies."""
import argparse
from collections import Counter
from datetime import datetime
import gzip
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile

from bench_parser import ROOT, command, summarize
from bench_memo_blocks import rows
from bench_smaller_memo import variant
from profile_memo_rules import HARNESS as PROFILE_HARNESS
from profile_current_memo_rules import inventory, production_sources
from memo_measurement_provenance import capture, require_same, timestamp, validate_provenance
from summarize_memo_frontier import check_semantic

CAPACITY={"half_selective":1024,"quarter_selective":512,"eighth_selective":256}
FEATURE="compact-memo-half,selective-memo-rafsi"
BUILD=["cargo","+stable","build","--release","--locked","--offline","--target-dir","target","--features",FEATURE,"--example","memo_trace"]
DRIVERS=("scripts/trace_memo_collisions.py","scripts/bench_smaller_memo.py",
         "scripts/profile_memo_rules.py","scripts/profile_current_memo_rules.py",
         "scripts/audit_memo_rule_inventory.py","scripts/bench_memo_blocks.py",
         "scripts/bench_parser.py","scripts/summarize_memo_frontier.py")
SCOPE="isolated packed-cache dynamic collision traces v1"
# Scope: baseline original hash and fixed-trace sensitivity only. Actual
# alternate-hash parser execution must be a separate experiment.
HASHES=("original","fold_position","mix_high","add")
def sha(b):return hashlib.sha256(b).hexdigest()

def replace_once(s,a,b):
    if s.count(a)!=1:raise ValueError("unexpected instrumentation anchor")
    return s.replace(a,b,1)

def instrument(original,name):
    s=variant(original,name).decode()
    for method,pure in (("memo_get",False),("memo_get_pure",True)):
        a=f"    pub(crate) fn {method}(&self, idx: usize, key: u64) -> Option<i32> {{"
        s=replace_once(s,a,f'''    pub(crate) fn {method}(&self, idx: usize, key: u64) -> Option<i32> {{
        let result=self.{method}_untraced(idx,key);
        std::eprintln!("Q {{}} {{}} {{}} {{}} {{}} {{}}", idx, key, {int(pure)}, u8::from(self.ast_mode), u8::from(result.is_some()), result.unwrap_or(0));
        result
    }}
    #[inline(always)]
    fn {method}_untraced(&self, idx: usize, key: u64) -> Option<i32> {{''')
    a="    pub(crate) fn memo_set(&mut self, idx: usize, key: u64, val: i32) {"
    s=replace_once(s,a,a+'''
        std::eprintln!("S {} {} {}", idx, key, val);''')
    return s.encode()

def harness():
    s=replace_once(PROFILE_HARNESS,"        let mut p=Box::new(LojbanParser::new());",
                   '        std::eprintln!("ROW");\n        let mut p=Box::new(LojbanParser::new());')
    s=replace_once(s,',"counts":{:?}',"")
    s=replace_once(s,",p.memo_profile()","")
    return s

def bucket(key,slots,name):
    pos=key>>32;rid=key&1023
    p=pos*2654435761 & 0xffffffff
    r=rid*40503 & 0xffffffff
    h=p^r
    if name=="fold_position": h=(p^(p>>16))^r
    elif name=="mix_high": h=h^(h>>16)
    elif name=="add": h=p+r
    elif name!="original":raise ValueError("unknown hash")
    return h&(slots-1)

def replay_trace(events,slots,known,hash_name="original",check=True):
    cache={};history={};counts=Counter();rules={};evictions=Counter()
    if hash_name not in HASHES or slots not in (256,512,1024):raise ValueError("unknown configuration")
    for e in events:
        if not isinstance(e,list) or not e or e[0] not in ("Q","S"):
            raise ValueError("bad event")
        if len(e)!=(7 if e[0]=="Q" else 4) or any(type(x) is not int for x in e[1:]):
            raise ValueError("bad event fields")
        _,idx,key,*rest=e
        if not 0<key<2**64 or key&1023 not in known or idx!=bucket(key,slots,"original"):
            raise ValueError("invalid original index/key")
        # Only exact full keys, never tag equality or partial hashes.
        rid=key&1023;target=bucket(key,slots,hash_name)
        c=rules.setdefault(str(rid),Counter())
        old=cache.get(target)
        if e[0]=="S":
            val=rest[0]
            if not -(2**31)<=val<2**31:raise ValueError("invalid store value")
            counts["stores"]+=1;c["stores"]+=1
            if old is not None and old[0]!=key:
                counts["different_key_overwrites"]+=1;c["different_key_overwrites"]+=1
                evictions[(old[0]&1023,rid)]+=1
            cache[target]=(key,val);history[key]=val
            continue
        pure,ast,hit,val=rest
        if pure not in (0,1) or ast not in (0,1) or hit not in (0,1) or not -(2**31)<=val<2**31 or (not hit and val!=0):
            raise ValueError("invalid lookup flags/value")
        accepted=lambda v: bool(pure or not ast or v<0)
        if old is not None and old[0]==key:
            if accepted(old[1]):kind="hit";expected=old[1]
            else:kind="ast_reject";expected=None
        elif key in history:
            kind="evicted_reusable" if accepted(history[key]) else "evicted_ast_ineligible"
            expected=None
        else:kind="no_prior_store";expected=None
        if check and (bool(hit)!=(expected is not None) or (hit and val!=expected)):
            raise ValueError("trace disagrees with actual parser lookup")
        counts["queries"]+=1;c["queries"]+=1
        counts[kind]+=1;c[kind]+=1
    return {"counts":dict(counts),"rules":{k:dict(v) for k,v in rules.items()},
            "overwrite_pairs":[[a,b,n] for (a,b),n in sorted(evictions.items())]}

def decode_trace(raw):
    blocks=[]
    for line in raw.decode().splitlines():
        if line=="ROW":blocks.append([])
        else:
            if not blocks:raise ValueError("event before row")
            f=line.split()
            blocks[-1].append([f[0],*[int(x) for x in f[1:]]])
    return blocks

def aggregate(report,refs,known):
    if report.get("complete") is not True or set(report["layouts"])!=set(CAPACITY):
        raise ValueError("incomplete trace")
    out={}
    for n,rs in report["layouts"].items():
        if len(rs["measurements"])!=len(refs):raise ValueError("wrong row count")
        slots=CAPACITY[n];groups={}
        for h in HASHES:
            totals=Counter();rule_totals={};pairs=Counter();row_counts=[]
            for r,ref in zip(rs["measurements"],refs,strict=True):
                if any(r[k]!=ref[k] for k in ("case","rule","mode","input_hex")):
                    raise ValueError("wrong row identity")
                check_semantic(r["semantic"],ref["semantic"],len(bytes.fromhex(ref["input_hex"])))
                v=replay_trace(r["events"],slots,known,h,check=(h=="original"))
                totals.update(v["counts"]);row_counts.append(v["counts"])
                for rid,c in v["rules"].items():rule_totals.setdefault(rid,Counter()).update(c)
                for a,b,c in v["overwrite_pairs"]:pairs[a,b]+=c
            groups[h]={"counts":dict(totals),"rows":row_counts,
                       "rules":{k:dict(v) for k,v in rule_totals.items()},
                       "overwrite_pairs":[[a,b,c] for (a,b),c in sorted(pairs.items())]}
        out[n]=groups
    return {"layouts":out,"formal_admission":"hold","counterfactual_hash_scope":"fixed trace only; changed cache hits change subsequent execution",
            "limitations":["instrumented native packed paths; no timing or RSS",
                           "fresh parser per row; finite corpus only",
                           "evicted_reusable means prior stored value would meet lookup policy, not proven avoided work",
                           "alternate hash replay is not an alternate parser execution"]}

def verify(report,raw):
    if report.get("schema")!=1 or report.get("scope")!=SCOPE or report["timing_sha256"]!=sha(raw) or report["build"]!=BUILD or report["capacities"]!=CAPACITY:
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
        report={"schema":1,"scope":SCOPE,"revision":rev,"provenance":prov,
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
                traces=decode_trace(result.stderr);outputs=[json.loads(x) for x in result.stdout.splitlines()]
                data=[]
                for ref,sem,events in zip(refs,outputs,traces,strict=True):
                    sem=summarize(sem,len(bytes.fromhex(ref["input_hex"])))
                    check_semantic(sem,ref["semantic"],len(bytes.fromhex(ref["input_hex"])))
                    replay_trace(events,CAPACITY[n],set(mapped))
                    data.append({**{k:ref[k] for k in ("case","rule","mode","input_hex")},"semantic":sem,"events":events})
                report["layouts"][n]={"measurements":data,"instrumented_sha256":sha(source),"binary_sha256":sha(exe.read_bytes())}
                a.report.write_text(json.dumps(report,separators=(",",":"))+"\n")
                print("traced",n,flush=True)
        require_same(prov,capture(rev,a.cpu,prov["nonce"]))
        report["finished_at"]=timestamp();report["complete"]=True
        report["summary"]=aggregate(report,refs,set(mapped));result=verify(report,raw)
        a.report.write_text(json.dumps(report,separators=(",",":"))+"\n")
    print(json.dumps({n:{h:v["counts"] for h,v in hs.items()} for n,hs in result["layouts"].items()},indent=2))
if __name__=="__main__":main()
