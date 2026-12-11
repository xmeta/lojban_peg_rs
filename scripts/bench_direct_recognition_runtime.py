#!/usr/bin/env python3
"""Prospectively fixed direct recognition timing and retained-pool screen.

One Linux x86_64 host; conditional median intervals, no IID or admission claim.
"""
import argparse
from datetime import datetime
import gzip
import itertools
import json
import os
from pathlib import Path
import random
import re
import statistics as st
import subprocess
import tempfile

from bench_direct_recognition import (
    ROOT, TARGET, PKG, REF_SHA, SMALL_CONFIGS, blob, inventory, references, sha,
)
from bench_parser import command, summarize
from bench_recognition_timing import runner_source
from bench_recognition_resources import pool_source
from memo_measurement_provenance import capture, require_same, timestamp, validate_provenance
from pareto_median_bounds import simultaneous_median_bounds, aggregate
from summarize_memo_frontier import check_semantic

CONFIGS = tuple(SMALL_CONFIGS)
OBJECT = {n: capacity + 1432 for n, (_, capacity) in SMALL_CONFIGS.items()}
BLOCKS = 25
SEED = 20261212
COUNTS = [0, 64, 256, 1024]
DRIVERS = ("scripts/bench_direct_recognition_runtime.py",
           "scripts/bench_recognition_timing.py", "scripts/bench_recognition_resources.py",
           "scripts/parser_bench/native_blocks.rs", "scripts/parser_bench/native_pool_rss.rs")
BUILD = ["cargo", "+stable", "build", "--release", "--locked", "--offline",
         "--target", TARGET, "--target-dir", "target", "--example", "timing_probe",
         "--example", "pool_probe"]


def schedule():
    # Five randomized groups of cyclic rotations. Each candidate occupies
    # each position five times. The entire schedule is fixed before sampling.
    rng = random.Random(SEED)
    out = []
    for _ in range(5):
        names = list(CONFIGS)
        rng.shuffle(names)
        group = [names[i:] + names[:i] for i in range(len(names))]
        rng.shuffle(group)
        out.extend(group)
    return out


def recipe(name):
    feature, _ = SMALL_CONFIGS[name]
    return BUILD + (["--features", feature] if feature else [])


def source_inventory(rev):
    return {**inventory(rev), **{p: sha(blob(rev, p)) for p in DRIVERS}}


def sources(rev):
    return {
        "timing": runner_source(blob(rev, DRIVERS[3]), "recognition", "parse"),
        "pool": pool_source(blob(rev, DRIVERS[4]), "recognition"),
    }


def positive_int(x):
    return type(x) is int and x > 0


def summary(d):
    _, pairs, _ = references()
    refs = [r for _, r in pairs]
    if d["complete"] is not True or d["schedule"] != schedule() or d["rows"] != refs or len(d["blocks"]) != BLOCKS:
        raise ValueError("wrong fixed workload or schedule")
    keys = [(a, b, i) for b, a in itertools.combinations(CONFIGS, 2) for i in range(len(refs))]
    family = {k: [] for k in keys}
    pools = {n: [] for n in CONFIGS}
    zeros = 0
    for block, order in zip(d["blocks"], schedule(), strict=True):
        if block["order"] != order or set(block["configs"]) != set(CONFIGS):
            raise ValueError("wrong block identity")
        med = {}
        for n in CONFIGS:
            item = block["configs"][n]
            cap = SMALL_CONFIGS[n][1]
            if len(item["timing"]) != len(refs):
                raise ValueError("wrong timing coverage")
            med[n] = []
            for i, (v, ref) in enumerate(zip(item["timing"], refs, strict=True)):
                if set(v) != {"row", "batch", "elapsed_ns", "individual_ns", "memo_bytes", "semantic"}:
                    raise ValueError("wrong timing fields")
                if v["row"] != i or v["batch"] != ref["batches"]["native"] or v["memo_bytes"] != cap:
                    raise ValueError("wrong row/batch/capacity")
                if len(v["elapsed_ns"]) != 7 or not all(positive_int(x) for x in v["elapsed_ns"]):
                    raise ValueError("wrong timing samples")
                if len(v["individual_ns"]) != 64 or any(type(x) is not int or x < 0 for x in v["individual_ns"]):
                    raise ValueError("wrong individual observations")
                zeros += v["individual_ns"].count(0)
                check_semantic(v["semantic"], ref["semantic"], len(bytes.fromhex(ref["input_hex"])))
                med[n].append(st.median(v["elapsed_ns"]) / v["batch"])
            snapshots = item["pool"]["snapshots"]
            if [x["count"] for x in snapshots] != COUNTS:
                raise ValueError("wrong pool snapshots")
            for i, x in enumerate(snapshots):
                if set(x) != {"count", "rss"} | ({"parser_bytes", "memo_bytes"} if i else set()):
                    raise ValueError("wrong snapshot fields")
                v = x["rss"]
                if len(v) != 3 or any(not positive_int(z) or z % 1024 for z in v) or max(v[1:]) > v[0]:
                    raise ValueError("wrong smaps values")
                if i and (x["parser_bytes"] != OBJECT[n] or x["memo_bytes"] != cap):
                    raise ValueError("wrong pool geometry")
            delta = snapshots[-1]["rss"][1] - snapshots[0]["rss"][1]
            if delta < 0.8 * 1024 * OBJECT[n]:
                raise ValueError("pool not observed")
            sem = item["pool"]["semantics"]
            if len(sem) != 1024:
                raise ValueError("wrong reuse count")
            for i, v in enumerate(sem):
                ref = refs[i % len(refs)]
                check_semantic(v, ref["semantic"], len(bytes.fromhex(ref["input_hex"])))
            pools[n].append([[x["rss"][j] - snapshots[0]["rss"][j] for j in range(3)]
                             for x in snapshots[1:]])
        for a, b, i in keys:
            family[a, b, i].append(med[a][i] / med[b][i])
    bounds = simultaneous_median_bounds(family, keys)
    if bounds is None:
        raise ValueError("insufficient fixed blocks")
    comparisons = {}
    for b, a in itertools.combinations(CONFIGS, 2):
        v = [bounds[a, b, i] for i in range(len(refs))]
        wi = max(range(len(v)), key=lambda i: v[i][1])
        comparisons[a + "_vs_" + b] = {
            **aggregate(v), "row_bounds": v,
            "worst_point_row": {k: refs[wi][k] for k in ("case", "rule", "mode")},
        }
    pool_summary = {}
    for n, data in pools.items():
        ratios = [a[-1][1] / b[-1][1] for a, b in zip(data, pools[CONFIGS[0]], strict=True)]
        pool_summary[n] = {
            "parser_bytes": OBJECT[n],
            "median_increment_bytes": {str(count): [st.median(x[i][j] for x in data) for j in range(3)]
                                       for i, count in enumerate(COUNTS[1:])},
            "anonymous_increment_1024_range": [min(x[-1][1] for x in data), max(x[-1][1] for x in data)],
            "paired_anonymous_ratio_median": st.median(ratios),
        }
    return {
        "comparisons": comparisons, "pools": pool_summary, "blocks": BLOCKS,
        "timing_processes": BLOCKS * len(CONFIGS), "pool_processes": BLOCKS * len(CONFIGS),
        "family_size": len(keys), "batch_samples": BLOCKS * len(CONFIGS) * len(refs) * 7,
        "individual_samples": BLOCKS * len(CONFIGS) * len(refs) * 64,
        "individual_zero_observations": zeros, "reuse_checks": BLOCKS * len(CONFIGS) * 1024,
        "formal_admission": "HOLD", "simultaneous_bounds_verified": False,
        "limitations": ["conditional simultaneous 95% median intervals require IID blocks; not established",
                        "fixed corpus, one host, reused parser; not constructor or CLI end-to-end timing",
                        "whole-process incremental smaps RSS/Anonymous/PSS, not peak or parser-exclusive",
                        "pool observations descriptive; no independent review or owner-approved guard"],
    }


def verify(d):
    rev = d["revision"]
    if d["schema"] != 1 or d["reference_sha256"] != REF_SHA or d["target"] != TARGET or not re.fullmatch(r"[0-9a-f]{40}", rev):
        raise ValueError("wrong experiment identity")
    if d["source_sha256"] != source_inventory(rev):
        raise ValueError("wrong source hashes")
    p = d["provenance"]
    validate_provenance(p)
    if p["architecture"] != "x86_64" or any(sha(blob(rev, k)) != h for k, h in p["files"].items()):
        raise ValueError("wrong provenance")
    expected = sources(rev)
    if set(d["binaries"]) != set(CONFIGS):
        raise ValueError("wrong binary inventory")
    for n, x in d["binaries"].items():
        if x["build"] != recipe(n) or set(x["artifacts"]) != set(expected):
            raise ValueError("wrong build recipe")
        for kind, v in x["artifacts"].items():
            if v["harness_sha256"] != sha(expected[kind]) or not re.fullmatch(r"[0-9a-f]{64}", v["sha256"]) or not positive_int(v["bytes"]):
                raise ValueError("wrong binary identity")
    def dt(s):
        v = datetime.fromisoformat(s)
        if v.tzinfo is None:
            raise ValueError("missing timezone")
        return v
    last = dt(d["started_at"])
    for b in d["blocks"]:
        start, end = dt(b["started_at"]), dt(b["finished_at"])
        if not last <= start <= end:
            raise ValueError("wrong chronology")
        last = end
    if last > dt(d["finished_at"]):
        raise ValueError("wrong finish")
    result = summary(d)
    if result != d["summary"]:
        raise ValueError("summary mismatch")
    return result


def run(args):
    rev = command("git", "rev-parse", "HEAD")
    if command("git", "status", "--porcelain") or args.report.exists():
        raise ValueError("clean checkout and new output required")
    hashes = source_inventory(rev)
    if any(sha((ROOT / p).read_bytes()) != h for p, h in hashes.items()):
        raise ValueError("dirty source bytes")
    prov = capture(rev, args.cpu)
    _, pairs, _ = references()
    refs = [r for _, r in pairs]
    timing_payload = "".join(f"{r['rule']}\tparse\t{r['batches']['native']}\t{r['input_hex']}\n" for r in refs).encode()
    pool_payload = "".join(f"{r['rule']}\tparse\t{r['input_hex']}\n" for r in refs).encode()
    d = {"schema": 1, "revision": rev, "target": TARGET, "reference_sha256": REF_SHA,
         "source_sha256": hashes, "provenance": prov, "started_at": timestamp(),
         "schedule": schedule(), "rows": refs, "binaries": {}, "blocks": [], "complete": False}
    with tempfile.TemporaryDirectory() as tmp:
        exes = {}
        for n in CONFIGS:
            stage = Path(tmp, n)
            stage.mkdir()
            archive = stage / "source.tar"
            subprocess.run(["git", "archive", "-o", archive, rev], cwd=ROOT, check=True)
            subprocess.run(["tar", "-xf", archive], cwd=stage, check=True)
            folder = stage / PKG
            (folder / "examples").mkdir()
            ss = sources(rev)
            for kind, raw in ss.items():
                (folder / "examples" / (kind + "_probe.rs")).write_bytes(raw)
            subprocess.run(recipe(n), cwd=folder, check=True)
            d["binaries"][n] = {"build": recipe(n), "artifacts": {}}
            for kind, raw in ss.items():
                exe = folder / "target" / TARGET / "release" / "examples" / (kind + "_probe")
                exes[n, kind] = exe
                d["binaries"][n]["artifacts"][kind] = {
                    "sha256": sha(exe.read_bytes()), "bytes": exe.stat().st_size, "harness_sha256": sha(raw)}
            print("Built", n, flush=True)
        affinity = os.sched_getaffinity(0)
        try:
            os.sched_setaffinity(0, {args.cpu})
            for i, order in enumerate(d["schedule"]):
                block = {"order": order, "started_at": timestamp(), "configs": {}}
                # No compilation or unrelated probes while timing these blocks.
                for n in order:
                    timing = []
                    lines = subprocess.check_output([exes[n, "timing"]], input=timing_payload, timeout=180).splitlines()
                    for line, ref in zip(lines, refs, strict=True):
                        x = json.loads(line)
                        v = {k: x.pop(k) for k in ("row", "batch", "elapsed_ns", "individual_ns", "memo_bytes")}
                        v["semantic"] = summarize(x, len(bytes.fromhex(ref["input_hex"])))
                        check_semantic(v["semantic"], ref["semantic"], len(bytes.fromhex(ref["input_hex"])))
                        timing.append(v)
                    block["configs"][n] = {"timing": timing}
                for n in order:
                    lines = [json.loads(x) for x in subprocess.check_output([exes[n, "pool"]], input=pool_payload, timeout=180).splitlines()]
                    if len(lines) != 4 + 1024:
                        raise ValueError("wrong pool output count")
                    sem = []
                    for j, x in enumerate(lines[4:]):
                        if x.pop("index") != j:
                            raise ValueError("wrong retained index")
                        ref = refs[j % len(refs)]
                        v = summarize(x, len(bytes.fromhex(ref["input_hex"])))
                        check_semantic(v, ref["semantic"], len(bytes.fromhex(ref["input_hex"])))
                        sem.append(v)
                    block["configs"][n]["pool"] = {"snapshots": lines[:4], "semantics": sem}
                block["finished_at"] = timestamp()
                d["blocks"].append(block)
                print("Block", i + 1, "/", BLOCKS, flush=True)
        finally:
            os.sched_setaffinity(0, affinity)
    require_same(prov, capture(rev, args.cpu, nonce=prov["nonce"]))
    d["finished_at"] = timestamp()
    d["complete"] = True
    d["summary"] = summary(d)
    verify(d)
    with args.report.open("xb") as f:
        f.write(gzip.compress((json.dumps(d, sort_keys=True, separators=(",", ":")) + "\n").encode(), mtime=0))
    print(json.dumps(compact(d["summary"]), indent=2), flush=True)


def compact(s):
    return {**s, "comparisons": {k: {a: b for a, b in v.items() if a != "row_bounds"}
                                 for k, v in s["comparisons"].items()}}


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--report", type=Path, required=True)
    p.add_argument("--cpu", type=int, default=2)
    p.add_argument("--replay", action="store_true")
    a = p.parse_args()
    if a.replay:
        print(json.dumps(compact(verify(json.loads(gzip.decompress(a.report.read_bytes())))), indent=2))
    else:
        run(a)


if __name__ == "__main__":
    main()
