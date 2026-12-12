#!/usr/bin/env python3
"""Replay the exploratory four-layout pilot; does not certify admission."""
import argparse
import gzip
import json
import re
import subprocess
from datetime import datetime
from pathlib import Path

from bench_parser import ROOT
from bench_tag_pilot import LAYOUTS, SOURCES, ORDERS, aggregate, sha
from memo_measurement_provenance import validate_provenance


def verify(report, raw, *, verify_git=True):
    timing=json.loads(raw)
    if report.get("schema")!=1 or report["timing_raw_sha256"]!=sha(raw):
        raise ValueError("wrong pilot schema or historical corpus link")
    p=report["provenance"]
    validate_provenance(p)
    if set(report["source_hashes"])!=set(SOURCES):
        raise ValueError("wrong pilot source inventory")
    for path in p["files"].keys() & report["source_hashes"].keys():
        if p["files"][path]!=report["source_hashes"][path]:
            raise ValueError("conflicting source hash: "+path)
    if verify_git:
        for path,h in {**p["files"],**report["source_hashes"]}.items():
            content=subprocess.check_output(["git","show",report["revision"]+":"+path],cwd=ROOT)
            if sha(content)!=h:
                raise ValueError("source hash mismatch: "+path)
    start,end=(datetime.fromisoformat(report[k]) for k in ("started_at","finished_at"))
    if start.tzinfo is None or end.tzinfo is None or end<start:
        raise ValueError("invalid timestamps")
    if set(report["layouts"])!=set(LAYOUTS):
        raise ValueError("wrong layout inventory")
    for name,layout in report["layouts"].items():
        if layout["features"]!=LAYOUTS[name]:
            raise ValueError("wrong feature identity")
        for key in ("native_sha256","wasm_sha256","witness_sha256","probe_sha256"):
            if not isinstance(layout[key],str) or not re.fullmatch(r"[0-9a-f]{64}",layout[key]):
                raise ValueError("wrong binary digest")
        if type(layout["wasm_bytes"]) is not int or layout["wasm_bytes"]<=0:
            raise ValueError("wrong binary size")
        stack=layout["wasm_resources"]["stack_top"]
        if type(stack) is not int or stack<=0:
            raise ValueError("wrong stack origin")
        for row in layout["wasm_resources"]["rows"]:
            for run in row["runs"]:
                for k in ("linear_stack_bytes","stack_region_access_bytes"):
                    if type(run[k]) is not int or not 0<=run[k]<=stack:
                        raise ValueError("invalid stack observation")
    zero={n:{"native":0,"wasm":0} for n in LAYOUTS}
    count=0
    for i,b in enumerate(report["blocks"]):
        expected_targets=("native","wasm") if i%2==0 else ("wasm","native")
        if b["order"]!=ORDERS[i] or tuple(b["targets"])!=expected_targets:
            raise ValueError("wrong execution order")
        for target,runs in b["targets"].items():
            if tuple(runs)!=tuple(ORDERS[i]):
                raise ValueError("wrong layout order")
            for n,r in runs.items():
                for row in r["rows"]:
                    v=row["individual_ns"]
                    if len(v)!=64 or any(type(x) is not int or x<0 for x in v):
                        raise ValueError("invalid individual timing observation")
                    zero[n][target]+=v.count(0)
                    count+=len(v)
    summary=aggregate(report,timing)
    if summary!=report["summary"]:
        raise ValueError("wrong stored aggregate")
    return {"summary":summary,"individual_observations_retained":count,
            "individual_zero_observations":zero,"formal_admission":"hold"}


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("pilot",type=Path);p.add_argument("timing",type=Path)
    a=p.parse_args()
    print(json.dumps(verify(json.loads(gzip.decompress(a.pilot.read_bytes())),
                            gzip.decompress(a.timing.read_bytes())),indent=2))


if __name__=="__main__":
    main()
