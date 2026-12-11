#!/usr/bin/env python3
"""Isolated AST-success store policy screen; no production change or admission."""
import argparse
import gzip
import hashlib
import json
import math
import os
from pathlib import Path
import shutil
import statistics
import subprocess
import tempfile

from bench_parser import ROOT, command, summarize
from bench_memo_blocks import rows
from memo_measurement_provenance import capture, require_same, timestamp
from summarize_memo_frontier import check_semantic
from wasm_stack_access_probe import instrument_access

from datetime import datetime
import re
from memo_measurement_provenance import validate_provenance

from profile_current_memo_rules import inventory as resolve_inventory, production_sources
from bench_smaller_memo import variant as capacity_variant

LAYOUTS={n:"compact-memo-half,selective-memo-rafsi" for n in
         ("half_selective","half_ast_skip","quarter_selective","quarter_ast_skip")}
CAPACITY={"half_selective":12288,"half_ast_skip":12288,"quarter_selective":6144,"quarter_ast_skip":6144}
SLOTS={"half_selective":1024,"half_ast_skip":1024,"quarter_selective":512,"quarter_ast_skip":512}
SOURCES=("scripts/bench_ast_memo_store.py","scripts/parser_bench/native_all_memo.rs",
         "scripts/parser_bench/wasm_stack_access.mjs","scripts/wasm_stack_access_probe.py",
         "scripts/wasm_resource_probe.py","scripts/bench_memo_blocks.py",
         "scripts/bench_parser.py","scripts/summarize_memo_frontier.py",
         "scripts/bench_smaller_memo.py","scripts/profile_current_memo_rules.py",
         "scripts/audit_memo_rule_inventory.py")
SCOPE="isolated nonpure grammar AST-success store screen v1"
# Exclude all dynamic and direct-phonology sites. Only the macro's established
# non-pure lookup contract, not an inference that the rule is side-effect free.
NONPURE=(2, 10, 11, 14, 21, 23, 29, 30, 43, 75, 124, 130, 131, 133, 135, 136, 140, 141, 142, 143, 146, 155, 156, 157, 159, 162, 163, 164, 165, 166, 167, 168, 169, 170, 172, 175, 176, 179, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 196, 197, 198, 199, 200, 202, 204, 205, 206, 207, 208, 209, 210, 211, 212, 214, 216, 217, 218, 220, 221, 222, 223, 224, 225, 226, 227, 234, 235, 236, 237, 238, 239, 240, 241, 242, 243, 244, 245, 260, 261, 262, 268, 269, 272, 276, 277, 278, 280, 283, 284, 285, 286, 287, 288, 292, 298, 299, 300)
ANCHOR=b"    pub(crate) fn memo_set(&mut self, idx: usize, key: u64, val: i32) {"

def check_inventory(rev):
    found=tuple(sorted(k for k,v in resolve_inventory(production_sources(rev)).items()
                       if v["kind"]=="grammar-macro" and v["pure"] is False))
    if found!=NONPURE:
        raise ValueError("nonpure rule inventory changed")

def variant(source,name):
    if name not in LAYOUTS:raise ValueError("unknown variant")
    base="half_selective" if SLOTS[name]==1024 else "quarter_selective"
    source=capacity_variant(source,base)
    if source.count(ANCHOR)!=1:raise ValueError("unexpected store anchor")
    if name.endswith("_ast_skip"):
        rules=" | ".join(map(str,NONPURE))
        patch=("\n        if self.ast_mode && val >= 0 && matches!(key as u32 & 1023, "+rules+") {\n"
               "            return;\n        }").encode()
        source=source.replace(ANCHOR,ANCHOR+patch,1)
    return source

BUILD=["cargo","+stable","build","--release","--locked","--target-dir","target"]


def sha(data):
    return hashlib.sha256(data).hexdigest()


def counter(sample):
    if (len(sample)!=3 or any(type(x) is not int or x<=0 for x in sample)
            or sample[1]!=sample[2]):
        raise ValueError("invalid or multiplexed hardware counter")
    return sample[0]


def aggregate(report, timing):
    refs=rows(timing)
    if report.get("complete") is not True or report["rows"]!=refs or set(report["layouts"])!=set(LAYOUTS):
        raise ValueError("incomplete AST store screening")
    counts={}
    out={}
    for name,item in report["layouts"].items():
        if item["features"]!=LAYOUTS[name]:
            raise ValueError("wrong feature identity")
        cal=[counter(x) for x in item["calibration"]["calibration"]]
        if len(cal)!=2 or not 5*cal[0]<cal[1]<20*cal[0]:
            raise ValueError("wrong calibration")
        w=item["wasm"]
        if len(item["native"])!=len(refs) or len(w["rows"])!=len(refs) or w["memo_bytes"]!=CAPACITY[name]:
            raise ValueError("wrong corpus or memo capacity")
        for k in ("memory_bytes","stack_top"):
            if type(w[k]) is not int or w[k]<=0:
                raise ValueError("bad Wasm geometry")
        object_sizes=set()
        rss=[]
        counts[name]={}
        for i,ref in enumerate(refs):
            n=item["native"][i]; row=w["rows"][i]
            if any(n[k]!=ref[k] or row[k]!=ref[k] for k in ("case","rule","mode","input_hex")):
                raise ValueError("wrong row identity")
            if len(n["counts"])!=3 or n["batch"]!=ref["batches"]["native"] or n["memo_bytes"]!=CAPACITY[name]:
                raise ValueError("wrong native batch, sample count or capacity")
            if type(n["parser_bytes"]) is not int or n["parser_bytes"]<CAPACITY[name]:
                raise ValueError("bad native object size")
            if type(n["peak_rss_bytes"]) is not int or n["peak_rss_bytes"]<=0 or n["peak_rss_bytes"]%1024:
                raise ValueError("bad RSS")
            object_sizes.add(n["parser_bytes"]);rss.append(n["peak_rss_bytes"])
            size=len(bytes.fromhex(ref["input_hex"]))
            check_semantic(n["semantic"],ref["semantic"],size)
            if len(row["runs"])!=3:
                raise ValueError("wrong Wasm sample count")
            for x in row["runs"]:
                check_semantic(x["semantic"],ref["semantic"],size)
                if type(x["instructions"]) is not int or x["instructions"]<=0:
                    raise ValueError("bad Wasm count")
                sp,access,combined=(x[k] for k in ("linear_stack_bytes","stack_region_access_bytes","combined_stack_region_bytes"))
                if any(type(v) is not int or not 0<=v<=w["stack_top"] for v in (sp,access,combined)) or combined!=max(sp,access):
                    raise ValueError("bad stack observation")
            counts[name]["native",i]=statistics.median(counter(x) for x in n["counts"])
            counts[name]["wasm",i]=statistics.median(x["instructions"] for x in row["runs"])
        if len(object_sizes)!=1:
            raise ValueError("inconsistent object sizes")
        out[name]={"memo_bytes":CAPACITY[name],"native_parser_bytes":object_sizes.pop(),
                   "observed_native_process_peak_rss_bytes":max(rss),
                   "wasm_bytes":item["wasm_bytes"],"wasm_linear_bytes":w["memory_bytes"],
                   "observed_wasm_stack_region_bytes":max(x["combined_stack_region_bytes"] for r in w["rows"] for x in r["runs"])}
    for name in LAYOUTS:
        out[name]["ratios"]={}
        for base in LAYOUTS:
            groups={}
            for t in ("native","wasm"):
                for mode in ("parse","ast"):
                    ratios=[counts[name][t,i]/counts[base][t,i] for i,r in enumerate(refs) if r["mode"]==mode]
                    groups[t+"_"+mode]={"geomean":math.exp(statistics.mean(map(math.log,ratios))),"worst":max(ratios)}
            out[name]["ratios"][base]=groups
    return {"layouts":out,"native_counter_samples":len(LAYOUTS)*len(refs)*3,
            "wasm_resource_calls":len(LAYOUTS)*len(refs)*3,"rss_processes":len(LAYOUTS)*len(refs),
            "formal_admission":"hold","limitations":["RSS is GNU time maximum of whole counter harness processes; single fresh process per row, not a confidence bound",
            "Native counter includes loop/check overhead; Wasm opcodes unweighted",
            "no elapsed time, Native stack, Wasm engine stack or simultaneous bounds"]}


def verify(report,raw):
    if report.get("nonpure_ids")!=list(NONPURE) or report.get("schema")!=1 or report.get("scope")!=SCOPE or report["timing_raw_sha256"]!=sha(raw) or report["slots"]!=SLOTS:
        raise ValueError("wrong experiment scope")
    rev=report["revision"]
    if not re.fullmatch(r"[0-9a-f]{40}",rev):
        raise ValueError("wrong revision")
    check_inventory(rev)
    def blob(path):
        return subprocess.check_output(["git","show",rev+":"+path],cwd=ROOT)
    p=report["provenance"];validate_provenance(p)
    files=report["source_hashes"]
    if set(files)!=set(SOURCES):
        raise ValueError("wrong source inventory")
    for path in files.keys() & p["files"].keys():
        if files[path]!=p["files"][path]:
            raise ValueError("conflicting source hash")
    for path,h in {**p["files"],**files}.items():
        if sha(blob(path))!=h:
            raise ValueError("wrong source hash")
    original=blob("src/lib.rs")
    if sha(original)!=report["original_lib_sha256"]:
        raise ValueError("wrong original library")
    if set(report["layouts"])!=set(LAYOUTS):
        raise ValueError("wrong layout inventory")
    for n,v in report["layouts"].items():
        if v["patched_lib_sha256"]!=sha(variant(original,n)):
            raise ValueError("wrong patched library")
        for key in ("native_sha256","wasm_sha256","witness_sha256","probe_sha256"):
            if not re.fullmatch(r"[0-9a-f]{64}",v[key]):
                raise ValueError("invalid binary identity")
        if type(v["wasm_bytes"]) is not int or v["wasm_bytes"]<=0:
            raise ValueError("wrong Wasm size")
    start,end=(datetime.fromisoformat(report[k]) for k in ("started_at","finished_at"))
    if start.tzinfo is None or end.tzinfo is None or end<start:
        raise ValueError("invalid timestamps")
    result=aggregate(report,json.loads(raw))
    if result!=report["summary"]:
        raise ValueError("aggregate mismatch")
    return result

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--revision");p.add_argument("--timing",type=Path,required=True)
    p.add_argument("--report",type=Path,required=True);p.add_argument("--cpu",type=int,default=2)
    p.add_argument("--replay",action="store_true")
    a=p.parse_args()
    if a.replay:
        report=json.loads(gzip.decompress(a.report.read_bytes()))
        print(json.dumps(verify(report,gzip.decompress(a.timing.read_bytes())),indent=2))
        return
    rev=command("git","rev-parse","--verify",a.revision+"^{commit}")
    if rev!=command("git","rev-parse","HEAD"):
        raise ValueError("checkout exact revision")
    check_inventory(rev)
    raw=gzip.decompress(a.timing.read_bytes());timing=json.loads(raw);refs=rows(timing)
    prov=capture(rev,a.cpu)
    inventory={}
    for path in SOURCES:
        data=subprocess.check_output(["git","show",rev+":"+path],cwd=ROOT)
        if data!=(ROOT/path).read_bytes():
            raise ValueError("dirty source "+path)
        inventory[path]=sha(data)
    original=subprocess.check_output(["git","show",rev+":src/lib.rs"],cwd=ROOT)
    report={"schema":1,"scope":SCOPE,"revision":rev,"source_hashes":inventory,"provenance":prov,
            "timing_raw_sha256":sha(raw),"started_at":timestamp(),"rows":refs,
            "layouts":{},"complete":False,"original_lib_sha256":sha(original),"slots":SLOTS,"nonpure_ids":list(NONPURE)}
    requests=[{k:r[k] for k in ("case","rule","mode","input_hex")} for r in refs]
    original_affinity=os.sched_getaffinity(0)
    with tempfile.TemporaryDirectory() as tmp:
        for n,feature in LAYOUTS.items():
            folder=Path(tmp,n);folder.mkdir()
            subprocess.run(["git","archive","-o",folder/"source.tar",rev],cwd=ROOT,check=True)
            subprocess.run(["tar","-xf",folder/"source.tar"],cwd=folder,check=True)
            lib=folder/"src/lib.rs"
            if lib.read_bytes()!=original:
                raise ValueError("wrong archived library")
            patched=variant(original,n)
            lib.write_bytes(patched)
            shutil.copyfile(ROOT/SOURCES[1],folder/"examples/memo_instructions.rs")
            flags=["--features",feature] if feature else []
            subprocess.run(BUILD+flags+["--example","memo_instructions"],cwd=folder,check=True)
            subprocess.run(BUILD+flags+["--target","wasm32-unknown-unknown","--lib"],cwd=folder,check=True)
            witness=["cargo","+stable","rustc","--release","--locked","--target-dir","witness","--target",
                     "wasm32-unknown-unknown","--lib",*flags,"--","-C","link-arg=--export=__stack_pointer"]
            subprocess.run(witness,cwd=folder,check=True)
            suffix=Path("wasm32-unknown-unknown/release/lojban_peg_rs.wasm")
            exe=folder/"target/release/examples/memo_instructions"
            wasm=folder/"target"/suffix;proof=folder/"witness"/suffix
            probe,top=instrument_access(wasm.read_bytes(),proof.read_bytes())
            target=folder/"probe.wasm";target.write_bytes(probe)
            os.sched_setaffinity(0,{a.cpu})
            w=json.loads(subprocess.check_output(["node","--no-liftoff",ROOT/SOURCES[2],wasm,target,str(top)],
                         input=json.dumps(requests).encode(),timeout=180))
            cal=json.loads(subprocess.check_output([exe,"calibrate"],timeout=30))
            native=[]
            for ref in refs:
                data=bytes.fromhex(ref["input_hex"])
                batch=ref["batches"]["native"]
                rss_path=folder/"rss.txt"
                r=json.loads(subprocess.check_output(["/usr/bin/time","-f","%M","-o",rss_path,
                             exe,ref["mode"],str(batch),"3",str(ref["rule"])],input=data,timeout=60))
                counts=r.pop("counts")
                mem={k:r.pop(k) for k in ("memo_bytes","parser_bytes")}
                mem["peak_rss_bytes"]=int(rss_path.read_text().strip())*1024
                semantic=summarize(r,len(data))
                check_semantic(semantic,ref["semantic"],len(data))
                native.append({**{k:ref[k] for k in ("case","rule","mode","input_hex")},
                               "counts":counts,"semantic":semantic,"batch":batch,**mem})
            os.sched_setaffinity(0,original_affinity)
            report["layouts"][n]={"features":feature,"patched_lib_sha256":sha(patched),"native_sha256":sha(exe.read_bytes()),
                "wasm_sha256":sha(wasm.read_bytes()),"wasm_bytes":wasm.stat().st_size,
                "witness_sha256":sha(proof.read_bytes()),"probe_sha256":sha(probe),
                "calibration":cal,"native":native,"wasm":w}
            a.report.write_text(json.dumps(report,separators=(",",":"))+"\n")
            print("screened",n,flush=True)
    require_same(prov,capture(rev,a.cpu,prov["nonce"]))
    report["complete"]=True;report["finished_at"]=timestamp()
    report["summary"]=aggregate(report,timing)
    verify(report,raw)
    a.report.write_text(json.dumps(report,separators=(",",":"))+"\n")
    print(json.dumps(report["summary"],indent=2));print("SHA256",sha(a.report.read_bytes()))


if __name__=="__main__":
    main()
