#!/usr/bin/env python3
"""Replay deterministic-work screening; no formal admission."""
import argparse
from datetime import datetime
import gzip
import json
from pathlib import Path
import re
import subprocess

from bench_parser import ROOT
from bench_all_memo import LAYOUTS, SOURCES, aggregate, sha
from memo_measurement_provenance import validate_provenance


def verify(report, raw, *, verify_git=True):
    timing = json.loads(raw)
    if report.get("schema") != 1 or report.get("scope") != "seven-layout post-integration screen" or report["timing_raw_sha256"] != sha(raw):
        raise ValueError("wrong schema or corpus link")
    if not re.fullmatch(r"[0-9a-f]{40}", report["revision"]):
        raise ValueError("bad revision")
    p = report["provenance"]
    validate_provenance(p)
    files = report["source_hashes"]
    if set(files) != set(SOURCES):
        raise ValueError("wrong source inventory")
    for path in files.keys() & p["files"].keys():
        if files[path] != p["files"][path]:
            raise ValueError("conflicting source hash: " + path)
    if verify_git:
        for path, h in {**p["files"], **files}.items():
            content = subprocess.check_output(
                ["git", "show", report["revision"] + ":" + path], cwd=ROOT)
            if sha(content) != h:
                raise ValueError("wrong source hash: " + path)
    a, b = (datetime.fromisoformat(report[k]) for k in ("started_at", "finished_at"))
    if a.tzinfo is None or b.tzinfo is None or b < a:
        raise ValueError("wrong timestamps")
    if set(report["layouts"]) != set(LAYOUTS):
        raise ValueError("wrong layout inventory")
    for name, item in report["layouts"].items():
        if item["features"] != LAYOUTS[name]:
            raise ValueError("wrong feature identity")
        for key in ("native_sha256", "wasm_sha256", "witness_sha256", "probe_sha256"):
            if not isinstance(item[key], str) or not re.fullmatch("[0-9a-f]{64}", item[key]):
                raise ValueError("wrong binary digest")
        if type(item["wasm_bytes"]) is not int or item["wasm_bytes"] <= 0:
            raise ValueError("wrong Wasm size")
        for key in ("memory_bytes", "stack_top"):
            if type(item["wasm"][key]) is not int or item["wasm"][key] <= 0:
                raise ValueError("invalid Wasm memory geometry")
    result = aggregate(report, timing)
    if result != report["summary"]:
        raise ValueError("wrong stored aggregate")
    return result


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("screen", type=Path)
    p.add_argument("timing", type=Path)
    a = p.parse_args()
    print(json.dumps(verify(json.loads(gzip.decompress(a.screen.read_bytes())),
                            gzip.decompress(a.timing.read_bytes())), indent=2))


if __name__ == "__main__":
    main()
