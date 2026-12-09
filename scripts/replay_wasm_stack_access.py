#!/usr/bin/env python3
"""Replay extended Wasm stack-region trace against the earlier SP-only trace."""
import argparse
import gzip
import hashlib
import json
from pathlib import Path
import subprocess

from bench_parser import ROOT
from bench_wasm_stack_access import SOURCES, BUILD, WITNESS, LINK, LAYOUTS, aggregate


def replay(report, previous):
    if report.get("schema") != 2 or (report["build"], report["witness"], report["link"]) != (BUILD,WITNESS,LINK):
        raise ValueError("wrong stack-access schema/build recipe")
    if set(report["files"]) != set(SOURCES):
        raise ValueError("wrong source inventory")
    for path, expected in report["files"].items():
        raw = subprocess.check_output(["git","show",report["revision"]+":"+path],cwd=ROOT)
        if hashlib.sha256(raw).hexdigest() != expected:
            raise ValueError("source hash mismatch")
    if set(report["layouts"]) != set(LAYOUTS) or set(previous["layouts"]) != set(LAYOUTS):
        raise ValueError("layout inventory mismatch")
    summary = aggregate(report)
    for layout, feature in LAYOUTS.items():
        item, old = report["layouts"][layout], previous["layouts"][layout]
        if item["features"] != feature or any(item[k] != old[k] for k in
                ("original_sha256","witness_sha256","original_bytes")):
            raise ValueError("binary mismatch")
        a,b=item["result"],old["result"]
        if any(a[k]!=b[k] for k in ("stack_top","memory_bytes","memo_bytes")):
            raise ValueError("stack/memory metadata mismatch")
        maxima = {k:{"parse":0,"ast":0} for k in ("stack_region_access_bytes","combined_stack_region_bytes")}
        for row,ref in zip(a["rows"],b["rows"],strict=True):
            if any(row[k]!=ref[k] for k in ("case","rule","mode","input_hex")):
                raise ValueError("row mismatch")
            for x,y in zip(row["runs"],ref["runs"],strict=True):
                if any(x[k]!=y[k] for k in ("semantic","instructions","linear_stack_bytes")):
                    raise ValueError("prior observation mismatch")
                access=x["stack_region_access_bytes"]
                combined=x["combined_stack_region_bytes"]
                if type(access) is not int or type(combined) is not int or not 0<=access<=a["stack_top"] or combined!=max(access,x["linear_stack_bytes"]):
                    raise ValueError("invalid stack access measurement")
                for k in maxima:
                    maxima[k][row["mode"]]=max(maxima[k][row["mode"]],x[k])
        for k,v in maxima.items():
            summary["layouts"][layout][k+"_max"]=v
    if summary!=report["summary"]:
        raise ValueError("stored aggregate mismatch")
    return summary


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("access",type=Path)
    p.add_argument("previous",type=Path)
    a=p.parse_args()
    print(json.dumps(replay(json.loads(gzip.decompress(a.access.read_bytes())),
                            json.loads(gzip.decompress(a.previous.read_bytes()))),indent=2))


if __name__=="__main__":
    main()
