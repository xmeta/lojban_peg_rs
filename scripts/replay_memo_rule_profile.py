#!/usr/bin/env python3
"""Replay an isolated packed-layout memo profile, not an admission test."""
import argparse
import gzip
import json
from pathlib import Path
import subprocess
from datetime import datetime
import re

from bench_parser import ROOT
from bench_memo_blocks import rows
from profile_memo_rules import HARNESS, aggregate, instrument, inventory, sha
from memo_measurement_provenance import validate_provenance
from summarize_memo_frontier import check_semantic


def verify(report, raw):
    if report.get("schema") != 1 or report.get("complete") is not True or report["timing_raw_sha256"] != sha(raw):
        raise ValueError("incomplete or wrong corpus")
    rev = report["revision"]
    if not re.fullmatch("[0-9a-f]{40}", rev):
        raise ValueError("invalid revision")
    p = report["provenance"]
    validate_provenance(p)
    def blob(path):
        return subprocess.check_output(["git", "show", rev+":"+path], cwd=ROOT)
    for path, digest in p["files"].items():
        if sha(blob(path)) != digest:
            raise ValueError("source mismatch: "+path)
    for path, key in (("src/lib.rs","original_sha256"),("src/grammar.rs","grammar_sha256"),
                      ("scripts/profile_memo_rules.py","profiler_sha256")):
        if sha(blob(path)) != report[key]:
            raise ValueError("profiler source mismatch")
    if sha(HARNESS.encode()) != report["harness_sha256"] or sha(instrument(blob("src/lib.rs").decode()).encode()) != report["instrumented_sha256"]:
        raise ValueError("instrumentation mismatch")
    if report["inventory"] != {str(k):v for k,v in inventory(blob("src/grammar.rs").decode()).items()}:
        raise ValueError("wrong rule inventory")
    if not re.fullmatch("[0-9a-f]{64}",report["binary_sha256"]):
        raise ValueError("wrong binary digest")
    start,end=(datetime.fromisoformat(report[k]) for k in ("started_at","finished_at"))
    if start.tzinfo is None or end.tzinfo is None or end<start:
        raise ValueError("wrong timestamps")
    refs=rows(json.loads(raw))
    if len(refs)!=len(report["measurements"]):
        raise ValueError("wrong row count")
    for row,ref in zip(report["measurements"],refs,strict=True):
        if any(row[k]!=ref[k] for k in ("case","rule","mode","input_hex")):
            raise ValueError("wrong row identity")
        check_semantic(row["semantic"],ref["semantic"],len(bytes.fromhex(ref["input_hex"])))
    summary=aggregate(report)
    if summary!=report["summary"]:
        raise ValueError("wrong aggregate")
    return summary


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("profile",type=Path);p.add_argument("timing",type=Path)
    a=p.parse_args()
    print(json.dumps(verify(json.loads(gzip.decompress(a.profile.read_bytes())),
                            gzip.decompress(a.timing.read_bytes())),indent=2))


if __name__=="__main__":
    main()
