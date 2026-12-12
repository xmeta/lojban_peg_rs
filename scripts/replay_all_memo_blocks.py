#!/usr/bin/env python3
"""Replay the fixed block experiment without certifying independence."""
import argparse
from datetime import datetime
import gzip
import hashlib
import json
from pathlib import Path
import re
import subprocess

from bench_parser import ROOT
from bench_all_memo_blocks import SOURCES, BUILD, LAYOUTS, summarize
from replay_all_memo import verify as verify_screen
from memo_measurement_provenance import validate_provenance


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def replay(report, raw, screen_raw, *, verify_git=True):
    t=json.loads(raw)
    screen=json.loads(screen_raw)
    verify_screen(screen,raw,verify_git=verify_git)
    if (report.get("schema")!=1 or report["build"]!=BUILD
            or report.get("scope")!="seven-layout paired-block timing"
            or report["timing_raw_sha256"]!=sha(raw) or report["screen_raw_sha256"]!=sha(screen_raw)):
        raise ValueError("schema/build/timing mismatch")
    p=report["provenance"]
    validate_provenance(p)
    if not re.fullmatch(r"[0-9a-f]{40}",report["revision"]):
        raise ValueError("bad revision")
    if set(report["sources"])!=set(SOURCES):
        raise ValueError("source inventory mismatch")
    # Contradictory records must fail even when comparing separate environments.
    for path in p["files"].keys() & report["sources"].keys():
        if p["files"][path] != report["sources"][path]:
            raise ValueError("conflicting source hash: " + path)
    if verify_git:
        for path,h in {**p["files"],**report["sources"]}.items():
            data=subprocess.check_output(["git","show",report["revision"]+":"+path],cwd=ROOT)
            if sha(data)!=h:
                raise ValueError("source hash mismatch: "+path)
        subprocess.run(["git","diff","--quiet",screen["revision"],report["revision"],"--",
                        "src","grammar","Cargo.toml","Cargo.lock","build.rs"],cwd=ROOT,check=True)
    if set(report["binaries"])!=set(LAYOUTS):
        raise ValueError("binary inventory mismatch")
    for n,v in report["binaries"].items():
        if v["wasm_sha256"]!=screen["layouts"][n]["wasm_sha256"] or not re.fullmatch(r"[0-9a-f]{64}",v["native_sha256"]):
            raise ValueError("binary identity mismatch")
    def dt(s):
        v=datetime.fromisoformat(s)
        if v.tzinfo is None:
            raise ValueError("missing timezone")
        return v
    last=dt(report["started_at"])
    for b in report["blocks"]:
        start,end=dt(b["started_at"]),dt(b["finished_at"])
        if not last<=start<=end:
            raise ValueError("nonmonotonic block times")
        last=end
    if last>dt(report["finished_at"]):
        raise ValueError("wrong experiment end")
    result=summarize(report,t,screen)
    if result!=report["summary"]:
        raise ValueError("stored summary mismatch")
    return result


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("blocks",type=Path);p.add_argument("timing",type=Path);p.add_argument("screen",type=Path)
    a=p.parse_args()
    print(json.dumps(replay(json.loads(gzip.decompress(a.blocks.read_bytes())),
                            gzip.decompress(a.timing.read_bytes()),gzip.decompress(a.screen.read_bytes())),indent=2))


if __name__=="__main__":
    main()
