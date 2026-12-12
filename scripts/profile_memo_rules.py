#!/usr/bin/env python3
"""Development-only memo rule profile on an isolated packed-layout source copy."""
import argparse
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
from memo_measurement_provenance import capture, require_same, timestamp
from summarize_memo_frontier import check_semantic

HARNESS = r'''
use lojban_peg_rs::{LojbanParser, ParseLimit, StartRule};
use std::io::{self, BufRead};
fn main() {
    for line in io::stdin().lock().lines() {
        let line=line.unwrap();
        let f:Vec<_>=line.split('\t').collect();
        assert_eq!(f.len(),3);
        let rule=StartRule::from_id(f[0].parse().unwrap()).unwrap();
        let ast=f[1]=="ast";
        assert!(ast || f[1]=="parse");
        let data:Vec<u8>=f[2].as_bytes().chunks_exact(2).map(|b|
            u8::from_str_radix(std::str::from_utf8(b).unwrap(),16).unwrap()).collect();
        let mut p=Box::new(LojbanParser::new());
        let end=if ast {p.parse_bytes_ast(&data,rule)} else {p.parse_bytes(&data,rule)};
        let error=match p.limit_error() {None=>0, Some(ParseLimit::InputTooLong)=>1, Some(ParseLimit::RecursionLimit)=>2};
        println!(r#"{{"end":{end},"error":{error},"max_pos":{},"truncated":{},"ast":{:?},"counts":{:?}}}"#,
            p.max_pos(),p.ast_truncated(),p.ast_slice(),p.memo_profile());
    }
}
'''

def sha(b):
    return hashlib.sha256(b).hexdigest()


def instrument(source):
    # Only built with compact-memo-packed. The underlying methods are kept
    # verbatim; their wrappers observe actual returned Some (AST-aware).
    a="    pub(crate) vy_cache: vy_cache::VyRunCache,"
    b="            vy_cache: vy_cache::VyRunCache::new(),"
    assert source.count(a)==source.count(b)==1
    source=source.replace(a,'''    memo_profile: [[core::cell::Cell<u64>; 3]; 1024],
'''+a).replace(b,'''            memo_profile: [const { [const { core::cell::Cell::new(0) }; 3] }; 1024],
'''+b)
    for name in ("memo_get","memo_get_pure"):
        a=f"    pub(crate) fn {name}(&self, idx: usize, key: u64) -> Option<i32> {{"
        assert source.count(a)==1
        source=source.replace(a,f'''    pub(crate) fn {name}(&self, idx: usize, key: u64) -> Option<i32> {{
        let v=self.{name}_unprofiled(idx,key);
        let row=&self.memo_profile[(key as usize)&1023];
        row[0].set(row[0].get()+1);
        if v.is_some() {{ row[1].set(row[1].get()+1); }}
        v
    }}
    #[inline(always)]
    fn {name}_unprofiled(&self, idx: usize, key: u64) -> Option<i32> {{''')
    a="    pub(crate) fn memo_set(&mut self, idx: usize, key: u64, val: i32) {"
    assert source.count(a)==1
    source=source.replace(a,a+'''
        let row=&self.memo_profile[(key as usize)&1023];
        row[2].set(row[2].get()+1);''')
    a="    pub const fn memo_bytes(&self) -> usize {"
    assert source.count(a)==1
    source=source.replace(a,'''    pub fn memo_profile(&self) -> [[u64; 3]; 1024] {
        core::array::from_fn(|i| core::array::from_fn(|j| self.memo_profile[i][j].get()))
    }
'''+a)
    return source


def inventory(grammar):
    parts=re.split(r"(?=    (?:pub\(crate\) )?fn r_)",grammar)[1:]
    result={}
    for body in parts:
        m=re.search(r"fn (r_\w+)",body)
        rid=re.search(r"self\.memo_key\(pos, (\d+)\)",body)
        if m and rid:
            n=int(rid.group(1))
            if n in result:
                raise ValueError("duplicate rule id")
            result[n]={"name":m.group(1),"lines":len(body.splitlines()),
                       "pure": "memo_get_pure(" in body,
                       "calls":re.findall(r"self\.(r_\w+)\(",body),
                       "loop":bool(re.search(r"\b(?:loop|while|for)\b",body))}
    return result


def aggregate(report):
    result={}
    for i,row in enumerate(report["measurements"]):
        counts=row["counts"]
        if len(counts)!=1024:
            raise ValueError("wrong counter width")
        for rid,v in enumerate(counts):
            if len(v)!=3 or any(type(x) is not int or x<0 for x in v) or v[1]>v[0]:
                raise ValueError("wrong counts")
            if not any(v):
                continue
            a=result.setdefault(str(rid),{"parse":[0,0,0],"ast":[0,0,0],"rows":0})
            a["rows"]+=1
            for j,x in enumerate(v):
                a[row["mode"]][j]+=x
    # Candidate ranking is exploratory, based on this corpus. Only pure,
    # loop-free wrappers with <=2 explicit calls are eligible for this pilot.
    ranked=[]
    for rid,v in result.items():
        meta=report["inventory"].get(rid)
        if meta and meta["pure"] and not meta["loop"] and len(meta["calls"])<=2:
            queries=v["parse"][0]+v["ast"][0]
            hits=v["parse"][1]+v["ast"][1]
            ranked.append({"rule":int(rid),"name":meta["name"],"queries":queries,"hits":hits,
                           "stores":v["parse"][2]+v["ast"][2],"rows":v["rows"]})
    ranked.sort(key=lambda r:(r["hits"]!=0,-r["queries"],r["rule"]))
    return {"rule_counts":result,"eligible_ranked":ranked,
            "zero_hit_candidates":[r for r in ranked if r["queries"]>0 and r["hits"]==0],
            "queries":sum(v[m][0] for v in result.values() for m in ("parse","ast")),
            "hits":sum(v[m][1] for v in result.values() for m in ("parse","ast")),
            "stores":sum(v[m][2] for v in result.values() for m in ("parse","ast"))}


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--revision",required=True);p.add_argument("--timing",type=Path,required=True)
    p.add_argument("--report",type=Path,required=True);p.add_argument("--cpu",type=int,default=2)
    a=p.parse_args()
    rev=command("git","rev-parse","--verify",a.revision+"^{commit}")
    if rev!=command("git","rev-parse","HEAD"):
        raise ValueError("checkout exact revision")
    raw=gzip.decompress(a.timing.read_bytes());refs=rows(json.loads(raw))
    prov=capture(rev,a.cpu)
    original=subprocess.check_output(["git","show",rev+":src/lib.rs"],cwd=ROOT)
    grammar=subprocess.check_output(["git","show",rev+":src/grammar.rs"],cwd=ROOT)
    script=subprocess.check_output(["git","show",rev+":scripts/profile_memo_rules.py"],cwd=ROOT)
    if script!=Path(__file__).read_bytes():
        raise ValueError("dirty profiler")
    source=instrument(original.decode()).encode()
    report={"schema":1,"revision":rev,"provenance":prov,"started_at":timestamp(),
            "timing_raw_sha256":sha(raw),"original_sha256":sha(original),"grammar_sha256":sha(grammar),
            "instrumented_sha256":sha(source),"profiler_sha256":sha(script),"harness_sha256":sha(HARNESS.encode()),
            "inventory":{str(k):v for k,v in inventory(grammar.decode()).items()},"measurements":[]}
    with tempfile.TemporaryDirectory() as tmp:
        folder=Path(tmp)
        subprocess.run(["git","archive","-o",folder/"source.tar",rev],cwd=ROOT,check=True)
        subprocess.run(["tar","-xf",folder/"source.tar"],cwd=folder,check=True)
        (folder/"src/lib.rs").write_bytes(source)
        (folder/"examples/memo_profile.rs").write_text(HARNESS)
        subprocess.run(["cargo","+stable","build","--release","--locked","--target-dir","target",
                        "--features","compact-memo-packed","--example","memo_profile"],cwd=folder,check=True)
        exe=folder/"target/release/examples/memo_profile"
        report["binary_sha256"]=sha(exe.read_bytes())
        payload="".join(f"{r['rule']}\t{r['mode']}\t{r['input_hex']}\n" for r in refs).encode()
        affinity=os.sched_getaffinity(0);os.sched_setaffinity(0,{a.cpu})
        output=subprocess.check_output([exe],input=payload,timeout=180)
        os.sched_setaffinity(0,affinity)
        parsed=[json.loads(x) for x in output.splitlines()]
        if len(parsed)!=len(refs):
            raise ValueError("wrong row count")
        for r,ref in zip(parsed,refs):
            counts=r.pop("counts");sem=summarize(r,len(bytes.fromhex(ref["input_hex"])))
            check_semantic(sem,ref["semantic"],len(bytes.fromhex(ref["input_hex"])))
            report["measurements"].append({**{k:ref[k] for k in ("case","rule","mode","input_hex")},
                                           "semantic":sem,"counts":counts})
    require_same(prov,capture(rev,a.cpu,prov["nonce"]))
    report["finished_at"]=timestamp();report["complete"]=True;report["summary"]=aggregate(report)
    a.report.write_text(json.dumps(report,separators=(",",":"))+"\n")
    print(json.dumps({k:v for k,v in report["summary"].items() if k!="rule_counts"},indent=2))
    print("SHA256",sha(a.report.read_bytes()))


if __name__=="__main__":
    main()
