#!/usr/bin/env python3
"""Native-only concrete recognition type; original full parser untouched."""
import argparse
from datetime import datetime
from wasm_stack_access_probe import instrument_access
from wasm_resource_probe import sections, exports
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

SCOPE="isolated separate native recognition core v3"
CONFIGS=("baseline","separate_full","recognition")
FEATURE="compact-memo-half,selective-memo-rafsi"
PATHS=("src/lib.rs","src/grammar.rs","src/phonology.rs")
DRIVERS=("scripts/bench_recognition_core_v3.py","scripts/parser_bench/native_all_memo.rs",
         "scripts/audit_memo_layout_limits.py","scripts/bench_memo_blocks.py",
         "scripts/bench_parser.py","scripts/bench_smaller_memo.py",
         "scripts/summarize_memo_frontier.py","scripts/memo_measurement_provenance.py",
         "scripts/parser_bench/wasm_stack_access.mjs","scripts/wasm_stack_access_probe.py",
         "scripts/wasm_resource_probe.py","scripts/test_wasm.mjs","scripts/bench_recognition_core.py","scripts/bench_recognition_core_v2.py")
BUILD=["cargo","+stable","build","--release","--locked","--offline","--target-dir","target","--features",FEATURE]
def sha(b):return hashlib.sha256(b).hexdigest()
def once(s,a,b):
    if s.count(a)!=1:raise ValueError("unexpected source anchor: "+a[:80])
    return s.replace(a,b,1)

from bench_recognition_core_v2 import transform as generic_transform, harnesses as matched_harnesses

DECLARATION=b"""
// Isolated experiment only: no new Wasm export or implementation.
#[cfg(not(target_arch = "wasm32"))]
mod recognition;
#[cfg(not(target_arch = "wasm32"))]
pub use recognition::RecognitionParser;
"""

def transform(sources):
    # Generate from the exact source snapshot; never maintain a second
    # hand-edited grammar. Existing implementation bytes are untouched.
    generic=generic_transform(sources)
    text=generic["src/lib.rs"].decode()
    marker="const MEMO_SLOTS: usize"
    if text.count(marker)!=1:raise ValueError("bad core boundary")
    text=text[text.index(marker):]
    text=once(text,"pub type LojbanParser = ParserCore<AST_CAP>;\npub type RecognitionParser = ParserCore<0>;\n","")
    a=text.index("impl ParserCore<AST_CAP> {")
    b=text.index("// コンパイル時に証明する不変条件",a)
    if text[a:b].count("pub fn parse_bytes_ast")!=1:raise ValueError("wrong AST specialization")
    text=text[:a]+text[b:]
    text=once(text,"pub struct ParserCore<const N: usize>","pub struct RecognitionParser")
    text=once(text,"impl<const N: usize> ParserCore<N>","impl RecognitionParser")
    text=once(text,"impl<const N: usize> Default for ParserCore<N>","impl Default for RecognitionParser")
    text=text.replace("LojbanParser::","RecognitionParser::")
    # N is private and fixed; no arbitrary capacities are exposed.
    if "ParserCore" in text or "parse_bytes_ast" in text:raise ValueError("unexpected generic or AST entry")
    prefix="""//! Generated isolated recognition-only core. Do not edit.
use super::{AstEvent, ParseLimit, StartRule, AST_CAP, AST_RULE_COUNT,
    DEFAULT_RECURSION_LIMIT, MAX_INPUT_LEN, TOK_EMPTY, TOK_SLOTS, TokSlot, vy_cache};
#[cfg(not(any(feature = "compact-memo", feature = "compact-memo-tag")))]
use super::Slot;
#[cfg(feature = "compact-memo-tag")]
use super::TagSlot;
use crate::tables::{at, cf, F_H, F_SPACE, F_VOWEL};
mod grammar;
mod phonology;
const N: usize = 0;

"""
    out=dict(sources)
    out["src/lib.rs"]+=DECLARATION
    out["src/recognition/mod.rs"]=(prefix+text).encode()
    for p in PATHS[1:]:
        child=sources[p].decode()
        child=once(child,"use crate::LojbanParser;","use super::RecognitionParser;")
        child=once(child,"impl LojbanParser {","impl RecognitionParser {")
        out["src/recognition/"+Path(p).name]=child.encode()
    return out

def harnesses(base,n):
    return matched_harnesses(base,n)

def check_wasm(folder,refs):
    target=folder/"target/wasm32-unknown-unknown/release/lojban_peg_rs.wasm"
    witness=folder/"witness/wasm32-unknown-unknown/release/lojban_peg_rs.wasm"
    subprocess.run(BUILD+["--target","wasm32-unknown-unknown","--lib"],cwd=folder,check=True)
    cmd=[x if x!="build" else "rustc" for x in BUILD]
    cmd[cmd.index("target",cmd.index("--target-dir"))]="witness"
    subprocess.run(cmd+["--target","wasm32-unknown-unknown","--lib","--","-C","link-arg=--export=__stack_pointer"],cwd=folder,check=True)
    orig=target.read_bytes();proof=witness.read_bytes()
    probe,top=instrument_access(orig,proof)
    p=folder/"probe.wasm";p.write_bytes(probe)
    abi=subprocess.check_output(["node",ROOT/"scripts/test_wasm.mjs",target,"12288"],text=True,timeout=120)
    reqs=[{k:r[k] for k in ("case","rule","mode","input_hex")} for r in refs]
    observed=json.loads(subprocess.check_output(["node","--no-liftoff",ROOT/"scripts/parser_bench/wasm_stack_access.mjs",target,p,str(top)],input=json.dumps(reqs).encode(),timeout=180))
    ex=exports(dict(sections(orig))[7])
    return {"wasm_sha256":sha(orig),"witness_sha256":sha(proof),"probe_sha256":sha(probe),
            "bytes":len(orig),"exports":{k:v[0] for k,v in ex.items()},"abi_test":abi.strip(),"measurements":observed}

def wasm_summary(d,refs):
    w=d["wasm"]
    if set(w)!={"baseline","separate_full"}:raise ValueError("missing Wasm control")
    if w["baseline"]["exports"]!=w["separate_full"]["exports"]:raise ValueError("changed export names/kinds")
    expected={"memory","parse","parse_ast","ast_ptr","ast_len","ast_truncated","ast_rule_count",
              "ast_rule_name_ptr","ast_rule_name_len","input_ptr","input_cap","max_pos","parse_error","memo_bytes"}
    if not expected.issubset(w["baseline"]["exports"]):raise ValueError("missing required export")
    results={};counts={}
    for n,v in w.items():
        if v["abi_test"]!="Wasm ABI and atomic AST regression tests passed":raise ValueError("missing ABI test")
        if any(not re.fullmatch(r"[0-9a-f]{64}",v[k]) for k in ("wasm_sha256","witness_sha256","probe_sha256")):raise ValueError("wrong Wasm hashes")
        m=v["measurements"]
        if len(m["rows"])!=len(refs) or m["memo_bytes"]!=12288 or type(v["bytes"]) is not int or v["bytes"]<=0:raise ValueError("wrong Wasm rows/geometry")
        for k in ("memory_bytes","stack_top"):
            if type(m[k]) is not int or m[k]<=0:raise ValueError("bad Wasm geometry")
        counts[n]=[]
        for r,ref in zip(m["rows"],refs,strict=True):
            if any(r[k]!=ref[k] for k in ("case","rule","mode","input_hex")) or len(r["runs"])!=3:raise ValueError("wrong Wasm row")
            for x in r["runs"]:
                check_semantic(x["semantic"],ref["semantic"],len(bytes.fromhex(ref["input_hex"])))
                if type(x["instructions"]) is not int or x["instructions"]<=0:raise ValueError("bad Wasm count")
                sp,access,combined=(x[k] for k in ("linear_stack_bytes","stack_region_access_bytes","combined_stack_region_bytes"))
                if any(type(z) is not int or not 0<=z<=m["stack_top"] for z in (sp,access,combined)) or combined!=max(sp,access):raise ValueError("bad stack observation")
            counts[n].append(statistics.median(x["instructions"] for x in r["runs"]))
        results[n]={"wasm_bytes":v["bytes"],"linear_bytes":m["memory_bytes"],
                    "observed_stack_region_bytes":max(x["combined_stack_region_bytes"] for r in m["rows"] for x in r["runs"]),
                    "calls":3*len(refs),"abi_regression_passed":True}
    for mode in ("parse","ast"):
        rs=[counts["separate_full"][i]/counts["baseline"][i] for i,r in enumerate(refs) if r["mode"]==mode]
        results["separate_full"][mode+"_ratio"]={"geomean":math.exp(statistics.mean(map(math.log,rs))),"worst":max(rs)}
    results["separate_full"]["wasm_binary_identical"]=w["baseline"]["wasm_sha256"]==w["separate_full"]["wasm_sha256"]
    return results

def spec_rows():
    return [{"case":n,"rule":r,"mode":m,"limit":l,"bytes":len(d),"input_sha256":sha(d)} for n,r,m,l,d in corpus()]

def summarize_report(d,refs):
    if d.get("complete") is not True or d["rows"]!=refs or d["limit_rows"]!=spec_rows() or set(d["configs"])!=set(CONFIGS):
        raise ValueError("incomplete recognition screen")
    out={};base=d["configs"]["baseline"];counts={}
    for n,rec in d["configs"].items():
        selected=[(i,r) for i,r in enumerate(refs) if r["mode"]=="parse"]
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
    if out["baseline"]["parser_bytes"]!=out["separate_full"]["parser_bytes"] or out["baseline"]["parser_bytes"]-out["recognition"]["parser_bytes"]!=131072:
        raise ValueError("unexpected AST storage geometry")
    return {"configs":out,"wasm":wasm_summary(d,refs),"formal_admission":"hold","scope":"matched Native parse-only harness and full-type Wasm ABI screen",
            "limitations":["no recognition-only Wasm ABI","no elapsed time or Native stack guarantee",
                           "RSS is whole-process peak not paired repeated bounds","finite reference and limits corpus",
                           "generated isolated concrete type; production integration/API not accepted"]}

def verify(d,raw):
    if d.get("schema")!=3 or d.get("scope")!=SCOPE or d["timing_sha256"]!=sha(raw) or d["build"]!=BUILD:raise ValueError("wrong scope")
    rev=d["revision"]
    if not re.fullmatch(r"[0-9a-f]{40}",rev):raise ValueError("wrong revision")
    def blob(path):return subprocess.check_output(["git","show",rev+":"+path],cwd=ROOT)
    p=d["provenance"];validate_provenance(p)
    if set(d["driver_hashes"])!=set(DRIVERS):raise ValueError("wrong driver inventory")
    for k,h in d["driver_hashes"].items():
        if k in p["files"] and h!=p["files"][k]:raise ValueError("conflicting driver hash")
    for k,h in {**p["files"],**d["driver_hashes"]}.items():
        if sha(blob(k))!=h:raise ValueError("wrong source hash")
    start,end=(datetime.fromisoformat(d[k]) for k in ("started_at","finished_at"))
    if start.tzinfo is None or end.tzinfo is None or end<start:raise ValueError("bad timestamps")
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
    d={"schema":3,"scope":SCOPE,"revision":rev,"build":BUILD,"driver_hashes":drivers,
       "timing_sha256":sha(raw),"provenance":prov,"started_at":timestamp(),"rows":refs,"limit_rows":spec_rows(),"configs":{},"wasm":{},"complete":False}
    with tempfile.TemporaryDirectory() as tmp:
        for n in CONFIGS:
            folder=Path(tmp,n);folder.mkdir()
            subprocess.run(["git","archive","-o",folder/"source.tar",rev],cwd=ROOT,check=True)
            subprocess.run(["tar","-xf",folder/"source.tar"],cwd=folder,check=True)
            src=originals if n=="baseline" else patched
            for k,b in src.items():
                (folder/k).parent.mkdir(parents=True,exist_ok=True)
                (folder/k).write_bytes(b)
            perf,lim=harnesses(blob(DRIVERS[1]),n)
            (folder/"examples/recognition_perf.rs").write_bytes(perf)
            (folder/"examples/recognition_limits.rs").write_bytes(lim)
            build=subprocess.run(BUILD+["--example","recognition_perf","--example","recognition_limits"],cwd=folder,check=True,capture_output=True,text=True)
            print(build.stderr,flush=True)
            if "const_evaluatable_unchecked" in build.stderr or "future-incompatible" in build.stderr:raise ValueError("future compatibility warning")
            exe=folder/"target/release/examples/recognition_perf";lexe=folder/"target/release/examples/recognition_limits"
            affinity=os.sched_getaffinity(0)
            try:
                os.sched_setaffinity(0,{a.cpu})
                if n!="recognition":d["wasm"][n]=check_wasm(folder,refs)
                cal=json.loads(subprocess.check_output([exe,"calibrate"],timeout=30))
                measurements=[]
                for i,r in enumerate(refs):
                    if r["mode"]!="parse":continue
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
