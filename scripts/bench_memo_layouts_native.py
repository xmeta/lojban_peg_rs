#!/usr/bin/env python3
"""CPU-pinned, balanced comparison of prebuilt whole_parser Native binaries."""
import argparse
import hashlib
import itertools
import json
import math
import os
from pathlib import Path
import platform
import statistics
import subprocess

from bench_parser import corpus


def main():
    p = argparse.ArgumentParser(description=__doc__)
    for name in ("baseline", "candidate", "packed", "initial-report", "packed-source", "report"):
        p.add_argument("--" + name, type=Path, required=True)
    p.add_argument("--revision", required=True, help="Source commit of the supplied binaries")
    p.add_argument("--cpu", type=int, default=2)
    args = p.parse_args()
    os.sched_setaffinity(0, {args.cpu})
    base = json.loads(args.initial_report.read_text())
    paths = {k: getattr(args, k).resolve() for k in ("baseline", "candidate", "packed")}
    orders = list(itertools.permutations(paths))
    report = {
        "revision": args.revision,
        "initial_report_sha256": hashlib.sha256(args.initial_report.read_bytes()).hexdigest(),
        "platform": platform.platform(),
        "rust": subprocess.check_output(["rustc", "+stable", "-vV"], text=True).strip(),
        "cpu_affinity": sorted(os.sched_getaffinity(0)),
        "samples_per_round": 10, "warmup_batches": 3, "rounds": len(orders),
        "binary_sha256": {k: hashlib.sha256(v.read_bytes()).hexdigest() for k, v in paths.items()},
        "packed_lib_sha256": hashlib.sha256(args.packed_source.read_bytes()).hexdigest(),
        "cases": [],
    }
    for i, (name, data) in enumerate(corpus()):
        for mode in ("parse", "ast"):
            prev = next(r for r in base["cases"] if r["case"] == name and r["mode"] == mode)
            batch = max(8, min(4096, round(5_000_000 / prev["runs"]["baseline"]["native"]["median_ns"])))
            row = {"case": name, "mode": mode, "bytes": len(data), "batch": batch, "rounds": []}
            expected = None
            for j in range(len(orders)):
                order = orders[(j + i) % len(orders)]
                runs = {}
                for variant in order:
                    r = json.loads(subprocess.check_output([str(paths[variant]), mode, str(batch), "10"], input=data))
                    samples = [x / batch for x in r.pop("elapsed_ns")]
                    memo = r.pop("memo_bytes")
                    r.pop("parser_bytes", None)
                    if memo != (32768 if variant == "baseline" else 24576):
                        raise RuntimeError(f"Unexpected capacity: {variant}: {memo}")
                    if expected is None:
                        expected = r
                    if r != expected:
                        raise RuntimeError(f"Semantic mismatch: {name} {mode} {variant}")
                    runs[variant] = {"samples_ns": samples, "median_ns": statistics.median(samples), "memo_bytes": memo}
                row["rounds"].append({"order": order, "runs": runs})
            ratios = {
                v: statistics.median([r["runs"][v]["median_ns"] / r["runs"]["baseline"]["median_ns"] for r in row["rounds"]])
                for v in ("candidate", "packed")
            }
            row["paired_median_ratios"] = ratios
            row["semantic_sha256"] = hashlib.sha256(json.dumps(expected, sort_keys=True).encode()).hexdigest()
            report["cases"].append(row)
            print(name, mode, batch, ratios, flush=True)
    for mode in ("parse", "ast", "all"):
        for v in ("candidate", "packed"):
            xs = [r["paired_median_ratios"][v] for r in report["cases"] if mode == "all" or r["mode"] == mode]
            print(mode, v, "geomean", math.exp(statistics.mean(map(math.log, xs))),
                  "improved", sum(x < 1 for x in xs), "/", len(xs), "min/max", min(xs), max(xs))
    args.report.write_text(json.dumps(report, indent=2) + "\n")
    print("sha256", hashlib.sha256(args.report.read_bytes()).hexdigest())


if __name__ == "__main__":
    main()
