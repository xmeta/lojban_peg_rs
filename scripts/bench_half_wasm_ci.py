#!/usr/bin/env python3
"""Hosted Wasm-only deterministic screen, separate from Native measurements."""
import argparse
import gzip
import hashlib
import json
import math
import os
from pathlib import Path
import statistics
import subprocess
import tempfile

from bench_half_memo import BUILD, LAYOUTS
from bench_memo_blocks import rows
from bench_parser import ROOT, command
from memo_measurement_provenance import capture, require_same, timestamp
from summarize_memo_frontier import check_semantic
from wasm_stack_access_probe import instrument_access

CAPACITY = dict(default=32768, packed=24576, half=12288, half_selective=12288)
SOURCES = (
    "scripts/bench_half_wasm_ci.py", "scripts/bench_half_memo.py",
    "scripts/bench_memo_blocks.py", "scripts/parser_bench/wasm_stack_access.mjs",
    "scripts/wasm_stack_access_probe.py", "scripts/wasm_resource_probe.py",
)
TARGET = ["--target","wasm32-unknown-unknown","--lib"]


def sha(data):
    return hashlib.sha256(data).hexdigest()


def aggregate(report, timing):
    refs = rows(timing)
    if report["rows"] != refs or set(report["layouts"]) != set(LAYOUTS):
        raise ValueError("incomplete corpus or layouts")
    result={}
    for name, item in report["layouts"].items():
        if item["features"] != LAYOUTS[name]:
            raise ValueError("wrong feature identity")
        w=item["wasm"]
        if w["memo_bytes"] != CAPACITY[name] or len(w["rows"]) != len(refs):
            raise ValueError("wrong capacity or row count")
        for k in ("stack_top","memory_bytes"):
            if type(w[k]) is not int or w[k]<=0:
                raise ValueError("invalid memory geometry")
        for row,ref in zip(w["rows"],refs,strict=True):
            if any(row[k]!=ref[k] for k in ("case","rule","mode","input_hex")) or len(row["runs"])!=3:
                raise ValueError("wrong row/sample inventory")
            for s in row["runs"]:
                check_semantic(s["semantic"],ref["semantic"],len(bytes.fromhex(ref["input_hex"])))
                if type(s["instructions"]) is not int or s["instructions"]<=0:
                    raise ValueError("invalid instruction count")
                sp,access,combined=(s[k] for k in ("linear_stack_bytes","stack_region_access_bytes","combined_stack_region_bytes"))
                if any(type(v) is not int or not 0<=v<=w["stack_top"] for v in (sp,access,combined)) or combined!=max(sp,access):
                    raise ValueError("invalid stack observation")
    for name,item in report["layouts"].items():
        w=item["wasm"]
        comparisons={}
        for base in ("default","packed","half"):
            other=report["layouts"][base]["wasm"]
            ratios={"parse":[],"ast":[]}
            for a,b in zip(w["rows"],other["rows"],strict=True):
                ratios[a["mode"]].append(statistics.median(s["instructions"] for s in a["runs"])/
                                         statistics.median(s["instructions"] for s in b["runs"]))
            comparisons[base]={m:{"geomean":math.exp(statistics.mean(map(math.log,v))),"worst":max(v)}
                               for m,v in ratios.items()}
        result[name]={"memo_bytes":w["memo_bytes"],"wasm_file_bytes":item["wasm_bytes"],
                      "wasm_linear_bytes":w["memory_bytes"],
                      "observed_stack_region_bytes":max(s["combined_stack_region_bytes"] for r in w["rows"] for s in r["runs"]),
                      "opcode_ratios":comparisons}
    return {"layouts":result,"wasm_calls":len(refs)*len(LAYOUTS)*3,
            "native_counter_status":"NOT_MEASURED","formal_admission":"hold"}


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--timing",type=Path,required=True)
    p.add_argument("--report",type=Path,required=True)
    a=p.parse_args()
    rev=command("git","rev-parse","HEAD")
    raw=gzip.decompress(a.timing.read_bytes())
    timing=json.loads(raw)
    refs=rows(timing)
    affinity=os.sched_getaffinity(0)
    cpu=min(affinity)
    prov=capture(rev,cpu)
    hashes={}
    for path in SOURCES:
        data=subprocess.check_output(["git","show",rev+":"+path],cwd=ROOT)
        if data!=(ROOT/path).read_bytes():
            raise ValueError("dirty source "+path)
        hashes[path]=sha(data)
    report={"schema":1,"scope":"wasm-only hosted or local deterministic screen",
            "revision":rev,"provenance":prov,"source_hashes":hashes,
            "timing_raw_sha256":sha(raw),"started_at":timestamp(),"rows":refs,
            "layouts":{},"complete":False,
            "native_counter_status":"NOT_MEASURED",
            "limitations":["separate environment from historical local Native measurements",
                           "original Wasm opcodes unweighted; no elapsed time or engine stack",
                           "targeted four-layout screening, not full Pareto admission"]}
    requests=[{k:r[k] for k in ("case","rule","mode","input_hex")} for r in refs]
    with tempfile.TemporaryDirectory() as tmp:
        for name,feat in LAYOUTS.items():
            folder=Path(tmp,name)
            folder.mkdir()
            subprocess.run(["git","archive","-o",folder/"src.tar",rev],cwd=ROOT,check=True)
            subprocess.run(["tar","-xf",folder/"src.tar"],cwd=folder,check=True)
            flags=["--features",feat] if feat else []
            subprocess.run(BUILD+flags+TARGET,cwd=folder,check=True)
            witness=["cargo","+stable","rustc","--release","--locked","--target-dir","witness",
                     *TARGET,*flags,"--","-C","link-arg=--export=__stack_pointer"]
            subprocess.run(witness,cwd=folder,check=True)
            suffix=Path("wasm32-unknown-unknown/release/lojban_peg_rs.wasm")
            original=folder/"target"/suffix
            proof=folder/"witness"/suffix
            probe,top=instrument_access(original.read_bytes(),proof.read_bytes())
            target=folder/"probe.wasm"
            target.write_bytes(probe)
            try:
                os.sched_setaffinity(0,{cpu})
                w=json.loads(subprocess.check_output(["node","--no-liftoff",ROOT/SOURCES[3],original,target,str(top)],
                    input=json.dumps(requests).encode(),timeout=180))
            finally:
                os.sched_setaffinity(0,affinity)
            report["layouts"][name]={"features":feat,"wasm_sha256":sha(original.read_bytes()),
                "witness_sha256":sha(proof.read_bytes()),"probe_sha256":sha(probe),
                "wasm_bytes":original.stat().st_size,"wasm":w}
            a.report.write_text(json.dumps(report,separators=(",",":"))+"\n")
            print("screened",name,flush=True)
    require_same(prov,capture(rev,cpu,prov["nonce"]))
    report["summary"]=aggregate(report,timing)
    report["finished_at"]=timestamp()
    report["complete"]=True
    a.report.write_text(json.dumps(report,separators=(",",":"))+"\n")
    print(json.dumps(report["summary"],indent=2))
    print("SHA256",sha(a.report.read_bytes()))


if __name__=="__main__":
    main()
