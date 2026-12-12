#!/usr/bin/env python3
"""Isolated native recognition-only const-generic core feasibility experiment."""
import argparse
import gzip
import hashlib
import json
import math
import os
from pathlib import Path
import re
import statistics
import subprocess
import tempfile

from bench_parser import ROOT, command, summarize
from bench_memo_blocks import rows
from audit_memo_layout_limits import HARNESS, corpus, classify
from bench_smaller_memo import counter
from memo_measurement_provenance import capture, require_same, timestamp, validate_provenance
from summarize_memo_frontier import check_semantic

SCOPE="isolated native recognition core v1"
CONFIGS=("baseline","generic_full","recognition")
FEATURE="compact-memo-half,selective-memo-rafsi"
PATHS=("src/lib.rs","src/grammar.rs","src/phonology.rs")
DRIVERS=("scripts/bench_recognition_core.py","scripts/parser_bench/native_all_memo.rs",
         "scripts/audit_memo_layout_limits.py","scripts/bench_memo_blocks.py",
         "scripts/bench_parser.py","scripts/bench_smaller_memo.py",
         "scripts/summarize_memo_frontier.py","scripts/memo_measurement_provenance.py")
BUILD=["cargo","+stable","build","--release","--locked","--offline","--target-dir","target","--features",FEATURE]
def sha(b):return hashlib.sha256(b).hexdigest()
def once(s,a,b):
    if s.count(a)!=1:raise ValueError("unexpected source anchor: "+a[:80])
    return s.replace(a,b,1)

def transform(sources):
    out=dict(sources)
    s=sources["src/lib.rs"].decode()
    s=once(s,"pub struct LojbanParser {","pub struct ParserCore<const N: usize> {")
    s=once(s,"    pub(crate) ast_buf: [u32; AST_CAP],","    pub(crate) ast_buf: [u32; N],")
    s=once(s,"impl LojbanParser {",'''pub type LojbanParser = ParserCore<AST_CAP>;
pub type RecognitionParser = ParserCore<0>;

impl<const N: usize> ParserCore<N> {''')
    s=once(s,"            ast_buf: [0u32; AST_CAP],","            ast_buf: [0u32; N],")
    s=once(s,"impl Default for LojbanParser {","impl<const N: usize> Default for ParserCore<N> {")
    a="""    /// バイト列を指定の開始規則で解析し、AST イベント列を記録する。失敗時は -1。
    #[inline]
    pub fn parse_bytes_ast(&mut self, s: &[u8], rule: StartRule) -> i32 {
        self.parse_internal(s, rule, true)
    }
"""
    s=once(s,a,"")
    s=once(s,"// コンパイル時に証明する不変条件",'''impl ParserCore<AST_CAP> {
'''+a+'''}

// コンパイル時に証明する不変条件''')
    s=once(s,"        self.ast_mode = record_ast;","        self.ast_mode = N != 0 && record_ast;")
    # Keep the original full capacity bounds. A zero-capacity instance
    # has no AST entrypoint; additionally eliminate recording helpers.
    for signature in ("pub(crate) fn ast_push_enter(&mut self, rule_id: u32, pos: i32) {",
                      "pub(crate) fn ast_push_exit(&mut self, rule_id: u32, end_pos: i32) {",
                      "pub(crate) fn ast_push_leaf(&mut self, rule_id: u32, pos: i32, end_pos: i32) {"):
        s=once(s,signature,signature+"\n        if N == 0 { return; }")
    s=once(s,"        (self.ast_len, self.ast_truncated)","        if N == 0 { (0, false) } else { (self.ast_len, self.ast_truncated) }")
    a="    pub(crate) fn ast_restore(&mut self, mark: (usize, bool)) {"
    s=once(s,a,a+"\n        if N == 0 { return; }")
    out["src/lib.rs"]=s.encode()
    for path in PATHS[1:]:
        s=sources[path].decode()
        s=once(s,"use crate::LojbanParser;","use crate::ParserCore;")
        s=once(s,"impl LojbanParser {","impl<const N: usize> ParserCore<N> {")
        out[path]=s.encode()
    return out

def harnesses(base,n):
    perf=base.decode()
    if n=="recognition":
        perf=once(perf,"use lojban_peg_rs::{LojbanParser, ParseLimit, StartRule};",
                  "use lojban_peg_rs::{RecognitionParser as LojbanParser, ParseLimit, StartRule};")
        perf=once(perf,'assert!(mode == "parse" || mode == "ast");','assert!(mode == "parse");')
        perf=once(perf,'''        if mode == "ast" {
            parser.parse_bytes_ast(bytes, rule)
        } else {
            parser.parse_bytes(bytes, rule)
        }''','''        parser.parse_bytes(bytes, rule)''')
        limit=HARNESS.replace("LojbanParser, ParseLimit, StartRule","RecognitionParser as LojbanParser, ParseLimit, StartRule")
        limit=once(limit,"let end = if ast { p.parse_bytes_ast(data,rule) } else { p.parse_bytes(data,rule) };",
                   "assert!(!ast); let end = p.parse_bytes(data,rule);")
    else:
        limit=HARNESS
    return perf.encode(),limit.encode()

def spec_rows():
    return [{"case":n,"rule":r,"mode":m,"limit":l,"bytes":len(d),"input_sha256":sha(d)} for n,r,m,l,d in corpus()]

def summarize_report(d,refs):
    if d.get("complete") is not True or d["rows"]!=refs or d["limit_rows"]!=spec_rows() or set(d["configs"])!=set(CONFIGS):
        raise ValueError("incomplete recognition screen")
    out={};base=d["configs"]["baseline"];counts={}
    for n,rec in d["configs"].items():
        selected=[(i,r) for i,r in enumerate(refs) if n!="recognition" or r["mode"]=="parse"]
        limits=[(i,r) for i,r in enumerate(d["limit_rows"]) if n!="recognition" or r["mode"]=="parse"]
        if len(rec["measurements"])!=len(selected) or len(rec["limits"])!=len(limits):
            raise ValueError("wrong row count")
        cal=[counter(x) for x in rec["calibration"]["calibration"]]
        if len(cal)!=2 or not 5*cal[0]<cal[1]<20*cal[0]:raise ValueError("wrong calibration")
        counts[n]={};sizes=set();rss=[]
        for r,(i,ref) in zip(rec["measurements"],selected,strict=True):
            if r["index"]!=i or r["batch"]!=ref["batches"]["native"] or r["memo_bytes"]!=12288:
                raise ValueError("wrong screen identity")
            if len(r["counts"])!=3 or type(r["parser_bytes"]) is not int or r["parser_bytes"]<12288:
                raise ValueError("bad geometry/counts")
            if type(r["rss_bytes"]) is not int or r["rss_bytes"]<=0 or r["rss_bytes"]%1024:raise ValueError("bad RSS")
            check_semantic(r["semantic"],ref["semantic"],len(bytes.fromhex(ref["input_hex"])))
            sizes.add(r["parser_bytes"]);rss.append(r["rss_bytes"])
            counts[n][i]=statistics.median(counter(x) for x in r["counts"])
        if len(sizes)!=1:raise ValueError("inconsistent object geometry")
        for r,(i,ref) in zip(rec["limits"],limits,strict=True):
            if r["index"]!=i or len(r["results"])!=2:raise ValueError("bad limit row identity")
            for j,sem in enumerate(r["results"]):
                if classify(base["limits"][i]["results"][j],sem):raise ValueError("limit differential mismatch "+n+" "+str(i))
            if classify(*r["results"]):raise ValueError("fresh/reused mismatch")
        out[n]={"parser_bytes":sizes.pop(),"memo_bytes":12288,"peak_rss_bytes":max(rss),
                "screen_rows":len(selected),"native_counter_samples":len(selected)*3,
                "limit_rows":len(limits),"limit_calls":len(limits)*2}
        if n!="baseline":
            for mode in ("parse","ast"):
                ratios=[counts[n][i]/counts["baseline"][i] for i,r in selected if r["mode"]==mode]
                if ratios:out[n][mode+"_ratio"]={"geomean":math.exp(statistics.mean(map(math.log,ratios))),"worst":max(ratios)}
    if out["baseline"]["parser_bytes"]!=out["generic_full"]["parser_bytes"] or out["baseline"]["parser_bytes"]-out["recognition"]["parser_bytes"]!=131072:
        raise ValueError("unexpected AST storage geometry")
    return {"configs":out,"formal_admission":"hold","scope":"Native isolated experiment only; full AST alias retained, recognition has no AST entrypoint",
            "limitations":["no Wasm execution or ABI comparison","no elapsed time or stack guarantee",
                           "RSS is whole-process peak not paired repeated bounds","finite reference and limits corpus",
                           "const generic type exposure/API design not accepted"]}

def verify(d,raw):
    if d.get("schema")!=1 or d.get("scope")!=SCOPE or d["timing_sha256"]!=sha(raw) or d["build"]!=BUILD:raise ValueError("wrong scope")
    rev=d["revision"]
    if not re.fullmatch(r"[0-9a-f]{40}",rev):raise ValueError("wrong revision")
    def blob(path):return subprocess.check_output(["git","show",rev+":"+path],cwd=ROOT)
    p=d["provenance"];validate_provenance(p)
    if set(d["driver_hashes"])!=set(DRIVERS):raise ValueError("wrong driver inventory")
    for k,h in d["driver_hashes"].items():
        if k in p["files"] and h!=p["files"][k]:raise ValueError("conflicting driver hash")
    for k,h in {**p["files"],**d["driver_hashes"]}.items():
        if sha(blob(k))!=h:raise ValueError("wrong source hash")
    originals={k:blob(k) for k in PATHS};patched=transform(originals)
    for n,r in d["configs"].items():
        src=originals if n=="baseline" else patched
        perf,lim=harnesses(blob(DRIVERS[1]),n)
        if r["source_hashes"]!={k:sha(v) for k,v in src.items()} or r["harness_hashes"]!=[sha(perf),sha(lim)]:
            raise ValueError("wrong patched identity")
        if len(r["binaries"])!=2 or any(not re.fullmatch(r"[0-9a-f]{64}",h) for h in r["binaries"]):raise ValueError("wrong binary identity")
    result=summarize_report(d,rows(json.loads(raw)))
    if result!=d["summary"]:raise ValueError("wrong summary")
    return result

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--revision");p.add_argument("--timing",type=Path,required=True);p.add_argument("--report",type=Path,required=True)
    p.add_argument("--cpu",type=int,default=2);p.add_argument("--replay",action="store_true")
    a=p.parse_args();raw=gzip.decompress(a.timing.read_bytes())
    if a.replay:
        print(json.dumps(verify(json.loads(gzip.decompress(a.report.read_bytes())),raw),indent=2));return
    rev=command("git","rev-parse","--verify",a.revision+"^{commit}")
    if rev!=command("git","rev-parse","HEAD"):raise ValueError("checkout exact revision")
    def blob(k):return subprocess.check_output(["git","show",rev+":"+k],cwd=ROOT)
    originals={k:blob(k) for k in PATHS};patched=transform(originals)
    drivers={}
    for k in DRIVERS:
        b=blob(k)
        if b!=(ROOT/k).read_bytes():raise ValueError("dirty driver")
        drivers[k]=sha(b)
    prov=capture(rev,a.cpu);refs=rows(json.loads(raw));limits=corpus()
    d={"schema":1,"scope":SCOPE,"revision":rev,"build":BUILD,"driver_hashes":drivers,
       "timing_sha256":sha(raw),"provenance":prov,"started_at":timestamp(),"rows":refs,"limit_rows":spec_rows(),"configs":{},"complete":False}
    with tempfile.TemporaryDirectory() as tmp:
        for n in CONFIGS:
            folder=Path(tmp,n);folder.mkdir()
            subprocess.run(["git","archive","-o",folder/"source.tar",rev],cwd=ROOT,check=True)
            subprocess.run(["tar","-xf",folder/"source.tar"],cwd=folder,check=True)
            src=originals if n=="baseline" else patched
            for k,b in src.items():(folder/k).write_bytes(b)
            perf,lim=harnesses(blob(DRIVERS[1]),n)
            (folder/"examples/recognition_perf.rs").write_bytes(perf)
            (folder/"examples/recognition_limits.rs").write_bytes(lim)
            subprocess.run(BUILD+["--example","recognition_perf","--example","recognition_limits"],cwd=folder,check=True)
            exe=folder/"target/release/examples/recognition_perf";lexe=folder/"target/release/examples/recognition_limits"
            affinity=os.sched_getaffinity(0)
            try:
                os.sched_setaffinity(0,{a.cpu})
                cal=json.loads(subprocess.check_output([exe,"calibrate"],timeout=30))
                measurements=[]
                for i,r in enumerate(refs):
                    if n=="recognition" and r["mode"]!="parse":continue
                    data=bytes.fromhex(r["input_hex"]);batch=r["batches"]["native"]
                    rss=folder/"rss.txt"
                    v=json.loads(subprocess.check_output(["/usr/bin/time","-f","%M","-o",rss,exe,r["mode"],str(batch),"3",str(r["rule"])],input=data,timeout=60))
                    c=v.pop("counts");geo={k:v.pop(k) for k in ("memo_bytes","parser_bytes")}
                    sem=summarize(v,len(data));check_semantic(sem,r["semantic"],len(data))
                    measurements.append({"index":i,"batch":batch,"counts":c,"rss_bytes":int(rss.read_text().strip())*1024,"semantic":sem,**geo})
                selected=[(i,r) for i,r in enumerate(limits) if n!="recognition" or r[2]=="parse"]
                payload="".join(f"{r}\t{m}\t{l}\t{b.hex()}\n" for _,(_,r,m,l,b) in selected).encode()
                lines=subprocess.check_output([lexe],input=payload,timeout=240).splitlines()
                if len(lines)!=2*len(selected):raise ValueError("wrong limit output count")
                limrows=[]
                for j,(i,(_,_,_,_,b)) in enumerate(selected):
                    pair=[]
                    for line in lines[2*j:2*j+2]:
                        v=json.loads(line)
                        if v.pop("memo_bytes")!=12288:raise ValueError("wrong limit capacity")
                        pair.append(summarize(v,len(b)))
                    limrows.append({"index":i,"results":pair})
            finally:os.sched_setaffinity(0,affinity)
            d["configs"][n]={"source_hashes":{k:sha(b) for k,b in src.items()},"harness_hashes":[sha(perf),sha(lim)],
                             "binaries":[sha(exe.read_bytes()),sha(lexe.read_bytes())],"calibration":cal,
                             "measurements":measurements,"limits":limrows}
            a.report.write_text(json.dumps(d,separators=(",",":"))+"\n")
            print("measured",n,flush=True)
    require_same(prov,capture(rev,a.cpu,prov["nonce"]))
    d["complete"]=True;d["finished_at"]=timestamp();d["summary"]=summarize_report(d,refs)
    verify(d,raw)
    a.report.write_text(json.dumps(d,separators=(",",":"))+"\n")
    print(json.dumps(d["summary"],indent=2))
if __name__=="__main__":main()
