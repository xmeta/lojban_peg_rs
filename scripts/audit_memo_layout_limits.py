#!/usr/bin/env python3
"""Compare limit behavior and reused-parser semantics across all seven layouts.

A differing resource-limit outcome is recorded separately from a non-limit
semantic difference; neither is waived. This is finite corpus evidence.
"""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile

from bench_parser import ROOT, command, summarize

LAYOUTS = {
    "default": ("",32768), "soa": ("compact-memo",24576),
    "packed": ("compact-memo-packed",24576), "tag": ("compact-memo-tag",16384),
    "tag2": ("compact-memo-tag-precomputed",16384),
    "half": ("compact-memo-half",12288),
    "half_selective": ("compact-memo-half,selective-memo-rafsi",12288),
}
LIMITS = (1,2,4,8,15,16,32,64,128)

HARNESS = r'''
use lojban_peg_rs::{LojbanParser, ParseLimit, StartRule};
use std::io::{self, BufRead};

fn run(p: &mut LojbanParser, data: &[u8], rule: StartRule, ast: bool, limit: usize) {
    p.set_recursion_limit(limit);
    let end = if ast { p.parse_bytes_ast(data,rule) } else { p.parse_bytes(data,rule) };
    let error = match p.limit_error() {
        None => 0,
        Some(ParseLimit::InputTooLong) => 1,
        Some(ParseLimit::RecursionLimit) => 2,
    };
    println!(r#"{{"end":{end},"error":{error},"max_pos":{},"truncated":{},"ast":{:?},"memo_bytes":{}}}"#,
             p.max_pos(), p.ast_truncated(), p.ast_slice(), p.memo_bytes());
}

fn main() {
    // Avoid using the default small libtest thread stack or raising the
    // production recursion bound. Both parsers share the same test stack.
    std::thread::Builder::new().stack_size(32*1024*1024).spawn(|| {
        let mut reused = Box::new(LojbanParser::new());
        for line in io::stdin().lock().lines() {
            let line = line.unwrap();
            let f: Vec<_> = line.split('\t').collect();
            assert_eq!(f.len(),4);
            let rule = StartRule::from_id(f[0].parse().unwrap()).unwrap();
            let ast = f[1] == "ast";
            assert!(ast || f[1] == "parse");
            let limit: usize = f[2].parse().unwrap();
            assert_eq!(f[3].len()%2,0);
            let data: Vec<u8> = f[3].as_bytes().chunks_exact(2).map(|b|
                u8::from_str_radix(std::str::from_utf8(b).unwrap(),16).unwrap()).collect();
            run(&mut reused,&data,rule,ast,limit);
            let mut fresh = Box::new(LojbanParser::new());
            run(&mut fresh,&data,rule,ast,limit);
        }
    }).unwrap().join().unwrap();
}
'''


def corpus():
    short = [
        ("sentence",b"mi klama le zarci"),
        ("lujvo",b"blari'o"), ("gismu",b"klama"), ("fuhivla",b"spageti"),
        ("cmevla",b"djan"), ("cmavo",b"coi"), ("empty",b""),
        ("malformed",b"mi \xff klama\0"),
        ("quote",b"zoi gy. Alice .gy. cu cmene"),
        ("erase",b"mi klama si cadzu"), ("saiy",b"mi saiy klama"),
        ("nested",b"lu "*140+b"mi klama"+b" li'u"*140),
        ("near-miss",b"sai siu bui "*32+b"mi klama"),
    ]
    # Real words/phrases, not just spaces, across tag position-class boundaries.
    for n in (2047,2048,4095,4096,8191,8192):
        unit=b"mi klama .i "
        text=(unit*((n+len(unit)-1)//len(unit)))[:n]
        short += [(f"class-{n}",text)]
    # Alternate length classes and success/failure using one parser per layout.
    ordered=[]
    for limit in LIMITS:
        for rule in range(7):
            for i,(name,data) in enumerate(short):
                for mode in (("parse","ast") if i%2==0 else ("ast","parse")):
                    ordered.append((name,rule,mode,limit,data))
    long_text=b" .i ".join([b"mi klama le zarci"]*1024)
    for limit in (1,8,128):
        for mode in ("parse","ast"):
            ordered.append(("long-text",0,mode,limit,long_text))
            ordered.append(("after-long",0,mode,limit,b"mi klama"))
    return ordered


def digest(data):
    return hashlib.sha256(data).hexdigest()


def classify(a,b):
    fields=sorted(k for k in a if a[k]!=b[k])
    if not fields:
        return None
    if a["error"]!=b["error"]:
        kind="resource-limit-transition"
    elif a["error"] or b["error"]:
        kind="resource-limit-diagnostic"
    elif any(k in fields for k in ("end","accepted")):
        kind="recognition"
    elif any(k in fields for k in ("ast","truncated")):
        kind="ast"
    else:
        kind="diagnostic"
    return {"kind":kind,"fields":fields,"reference":a,"actual":b}


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--report",type=Path,required=True)
    a=p.parse_args()
    rev=command("git","rev-parse","HEAD")
    script="scripts/audit_memo_layout_limits.py"
    src=subprocess.check_output(["git","show",rev+":"+script],cwd=ROOT)
    if src!=Path(__file__).read_bytes():
        raise ValueError("dirty audit script")
    rows=corpus()
    payload="".join(f"{r}\t{m}\t{l}\t{d.hex()}\n" for _,r,m,l,d in rows).encode()
    report={"schema":1,"revision":rev,"rust":command("rustc","+stable","-vV"),
            "cargo":command("cargo","+stable","--version"),
            "source_sha256":digest(src),"harness_sha256":digest(HARNESS.encode()),
            "payload_sha256":digest(payload),"limits":LIMITS,
            "rows":[{"case":n,"rule":r,"mode":m,"limit":l,"bytes":len(d),
                     "input_sha256":digest(d)} for n,r,m,l,d in rows],
            "layouts":{},"differences":[],"complete":False}
    with tempfile.TemporaryDirectory() as tmp:
        base=None
        for layout,(feat,memo_bytes) in LAYOUTS.items():
            folder=Path(tmp,layout)
            folder.mkdir()
            subprocess.run(["git","archive","-o",folder/"src.tar",rev],cwd=ROOT,check=True)
            subprocess.run(["tar","-xf",folder/"src.tar"],cwd=folder,check=True)
            (folder/"examples/memo_limits.rs").write_text(HARNESS)
            cmd=["cargo","+stable","build","--release","--locked","--offline",
                 "--target-dir","target","--example","memo_limits"]
            if feat:
                cmd+=["--features",feat]
            subprocess.run(cmd,cwd=folder,check=True)
            exe=folder/"target/release/examples/memo_limits"
            # Preserve all normalized rows, including differences; a resource
            # limit is not a semantic success and is not silently excluded.
            out=subprocess.check_output([exe],input=payload,timeout=240)
            lines=out.splitlines()
            if len(lines)!=2*len(rows):
                raise ValueError("wrong runner row count")
            results=[]
            for i,(_,_,_,_,data) in enumerate(rows):
                pair=[]
                for line in lines[2*i:2*i+2]:
                    raw=json.loads(line)
                    if raw.pop("memo_bytes")!=memo_bytes:
                        raise ValueError("memo capacity mismatch")
                    pair.append(summarize(raw,len(data)))
                fresh=pair[1];reused=pair[0]
                difference=classify(fresh,reused)
                if difference:
                    report["differences"].append({"layout":layout,"row":i,"comparison":"fresh/reused",**difference})
                if base is not None:
                    difference=classify(base[i][1],fresh)
                    if difference:
                        report["differences"].append({"layout":layout,"row":i,"comparison":"default/fresh",**difference})
                results.append(pair)
            if base is None:
                base=results
            report["layouts"][layout]={"features":feat,"memo_bytes":memo_bytes,
                                      "binary_sha256":digest(exe.read_bytes()),"results":results}
            a.report.write_text(json.dumps(report,separators=(",",":"))+"\n")
            print(layout,"rows",len(rows),"differences so far",len(report["differences"]),flush=True)
    report["complete"]=True
    report["formal_admission"]="hold"
    a.report.write_text(json.dumps(report,separators=(",",":"))+"\n")
    counts={}
    for d in report["differences"]:
        key=d["layout"]+"/"+d["comparison"]+"/"+d["kind"]
        counts[key]=counts.get(key,0)+1
    print(json.dumps({"revision":rev,"rows_per_layout":len(rows),
                      "parser_calls":2*len(rows)*len(LAYOUTS),
                      "differences":counts,"formal_admission":"hold"},indent=2))
    if counts:
        raise SystemExit("layout/reuse differences require investigation; see raw report")


if __name__=="__main__":
    main()
