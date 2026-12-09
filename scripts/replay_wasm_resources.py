#!/usr/bin/env python3
"""Replay fixed Wasm resource evidence and cross-check the original timing binary."""
import argparse
import gzip
import hashlib
import json
from pathlib import Path
import subprocess

from bench_parser import ROOT
from bench_wasm_resources import aggregate, SOURCES, LAYOUTS, BUILD, WITNESS, LINK
from summarize_memo_frontier import check_semantic, summarize as validate_timing


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def replay(report, timing):
    if report.get("schema") != 1 or report["build"] != BUILD or report["witness"] != WITNESS or report["link"] != LINK:
        raise ValueError("wrong resource schema or build recipe")
    if set(report["files"]) != set(SOURCES):
        raise ValueError("wrong source inventory")
    for path, expected in report["files"].items():
        raw = subprocess.check_output(["git", "show", report["revision"] + ":" + path], cwd=ROOT)
        if sha(raw) != expected:
            raise ValueError("source hash mismatch: " + path)
    validate_timing(timing)
    for layout, features in LAYOUTS.items():
        item = report["layouts"][layout]
        if item["features"] != features or item["original_sha256"] != timing["binaries"][layout]["wasm_sha256"]:
            raise ValueError("original binary mismatch")
        if item["original_bytes"] != timing["binaries"][layout]["wasm_bytes"]:
            raise ValueError("original binary size mismatch")
        for row, ref in zip(item["result"]["rows"], timing["cases"], strict=True):
            if any(row[k] != ref[k] for k in ("case", "rule", "mode")):
                raise ValueError("case mismatch")
            for run in row["runs"]:
                check_semantic(run["semantic"], ref["semantic"], ref["bytes"])
    result = aggregate(report)
    if result != report["summary"]:
        raise ValueError("stored aggregate mismatch")
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("resources", type=Path)
    parser.add_argument("timing", type=Path)
    args = parser.parse_args()
    report = json.loads(gzip.decompress(args.resources.read_bytes()))
    timing = json.loads(gzip.decompress(args.timing.read_bytes()))
    print(json.dumps(replay(report, timing), indent=2))


if __name__ == "__main__":
    main()
