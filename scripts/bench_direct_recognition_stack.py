#!/usr/bin/env python3
"""Direct Cargo recognition guarded-stack comparison, finite fixed corpus."""
import argparse
from datetime import datetime
import gzip
import json
import os
from pathlib import Path
import re
import resource
import subprocess
import tempfile

from bench_direct_recognition import (
    ROOT, PKG, TARGET, REF_SHA, SMALL_CONFIGS, blob, inventory, references, sha,
)
from bench_parser import command
from bench_recognition_stack import runner_source, geometry, PAINTS, BROAD
from bench_all_native_stack import run as probe
from memo_measurement_provenance import capture, require_same, timestamp, validate_provenance
from summarize_memo_frontier import check_semantic

CONFIGS = tuple(SMALL_CONFIGS)
MODES = {"parse": CONFIGS}
DRIVERS = ("scripts/bench_direct_recognition_stack.py",
           "scripts/bench_recognition_stack.py", "scripts/bench_recognition_timing.py",
           "scripts/bench_all_native_stack.py", "scripts/parser_bench/native_stack.rs")
BUILD = ["cargo", "+stable", "build", "--release", "--locked", "--offline",
         "--target", TARGET, "--target-dir", "target", "--example", "stack_probe"]


def source_inventory(rev):
    return {**inventory(rev), **{p: sha(blob(rev, p)) for p in DRIVERS}}


def source(rev):
    return runner_source(blob(rev, DRIVERS[-1]), "recognition", "parse")


def recipe(n):
    feature, _ = SMALL_CONFIGS[n]
    return BUILD + (["--features", feature] if feature else [])


def verify(d):
    rev = d["revision"]
    if d["schema"] != 1 or d["reference_sha256"] != REF_SHA or d["target"] != TARGET or not re.fullmatch(r"[0-9a-f]{40}", rev):
        raise ValueError("wrong stack experiment identity")
    if d["source_sha256"] != source_inventory(rev):
        raise ValueError("wrong source inventory")
    p = d["provenance"]
    validate_provenance(p)
    if p["architecture"] != "x86_64" or any(sha(blob(rev, k)) != v for k, v in p["files"].items()):
        raise ValueError("wrong provenance")
    _, rows, _ = references()
    refs = [r for _, r in rows]
    if set(d["builds"]) != set(CONFIGS) or any(d["builds"][n] != recipe(n) for n in CONFIGS):
        raise ValueError("wrong build recipes")
    digest = sha(source(rev))
    for n, v in d["configs"].items():
        if v["parse"]["harness_sha256"] != digest:
            raise ValueError("wrong harness hash")
    start, end = (datetime.fromisoformat(d[k]) for k in ("started_at", "finished_at"))
    if start.tzinfo is None or end.tzinfo is None or end < start:
        raise ValueError("invalid timestamps")
    result = geometry(d, refs, configs=CONFIGS, modes=MODES)
    if d["summary"] != result:
        raise ValueError("summary mismatch")
    return result


def run(args):
    rev = command("git", "rev-parse", "HEAD")
    if command("git", "status", "--porcelain") or args.report.exists():
        raise ValueError("clean checkout and new output required")
    hashes = source_inventory(rev)
    if any(sha((ROOT / p).read_bytes()) != h for p, h in hashes.items()):
        raise ValueError("dirty source")
    resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
    prov = capture(rev, args.cpu)
    page = os.sysconf("SC_PAGE_SIZE")
    _, rows, _ = references()
    refs = [r for _, r in rows]
    d = {"schema": 1, "revision": rev, "target": TARGET, "reference_sha256": REF_SHA,
         "source_sha256": hashes, "provenance": prov, "started_at": timestamp(),
         "page_bytes": page, "rows": refs, "configs": {}, "complete": False,
         "builds": {n: recipe(n) for n in CONFIGS}}
    with tempfile.TemporaryDirectory() as tmp:
        for n in CONFIGS:
            stage = Path(tmp, n)
            stage.mkdir()
            archive = stage / "source.tar"
            subprocess.run(["git", "archive", "-o", archive, rev], cwd=ROOT, check=True)
            subprocess.run(["tar", "-xf", archive], cwd=stage, check=True)
            folder = stage / PKG
            (folder / "examples").mkdir()
            raw = source(rev)
            (folder / "examples/stack_probe.rs").write_bytes(raw)
            subprocess.run(recipe(n), cwd=folder, check=True)
            exe = folder / "target" / TARGET / "release/examples/stack_probe"
            v = {"binary_sha256": sha(exe.read_bytes()), "harness_sha256": sha(raw),
                 "calibration": [], "measurements": []}
            affinity = os.sched_getaffinity(0)
            try:
                os.sched_setaffinity(0, {args.cpu})
                pages = (8200 + page - 1) // page
                for paint in PAINTS:
                    ok = json.loads(subprocess.check_output([exe, "calibrate", "0", str(pages), str(paint)], input=b"", timeout=30))
                    bad = subprocess.run([exe, "calibrate", "0", str(pages - 1), str(paint)], input=b"", capture_output=True, timeout=30)
                    if ok["end"] != 7 or ok["write_extent_lower_bound_bytes"] != 8200 or bad.returncode != -11:
                        raise ValueError("calibration failed")
                    v["calibration"].append({"paint": paint, "successful": ok, "undersized_exit": bad.returncode})
                for i, ref in enumerate(refs):
                    data = bytes.fromhex(ref["input_hex"])
                    broad = [probe(exe, ref["rule"], "parse", data, BROAD // page, paint) for paint in PAINTS]
                    for p in broad:
                        if p["exit"]:
                            raise ValueError("broad probe failed")
                        check_semantic(p["semantic"], ref["semantic"], len(data))
                    lower = max(p["write_extent_lower_bound_bytes"] for p in broad)
                    pages = (lower + page - 1) // page
                    trials = []
                    while pages <= BROAD // page:
                        p = probe(exe, ref["rule"], "parse", data, pages, 165)
                        trials.append({"pages": pages, "probe": p})
                        if p["exit"] == 0:
                            check_semantic(p["semantic"], ref["semantic"], len(data))
                            break
                        if p["exit"] != -11:
                            raise ValueError("unexpected guard signal")
                        pages *= 2
                    if not trials or trials[-1]["probe"]["exit"]:
                        raise ValueError("no successful capacity")
                    v["measurements"].append({"index": i, "broad": broad, "trials": trials,
                                              "lower": lower, "capacity": pages * page})
            finally:
                os.sched_setaffinity(0, affinity)
            d["configs"][n] = {"parse": v}
            print("Measured stack", n, flush=True)
    require_same(prov, capture(rev, args.cpu, nonce=prov["nonce"]))
    d["finished_at"] = timestamp()
    d["complete"] = True
    d["summary"] = geometry(d, refs, configs=CONFIGS, modes=MODES)
    verify(d)
    with args.report.open("xb") as f:
        f.write(gzip.compress((json.dumps(d, sort_keys=True, separators=(",", ":")) + "\n").encode(), mtime=0))
    print(json.dumps(d["summary"], indent=2), flush=True)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--report", required=True, type=Path)
    p.add_argument("--cpu", default=2, type=int)
    p.add_argument("--replay", action="store_true")
    a = p.parse_args()
    if a.replay:
        print(json.dumps(verify(json.loads(gzip.decompress(a.report.read_bytes()))), indent=2))
    else:
        run(a)


if __name__ == "__main__":
    main()
