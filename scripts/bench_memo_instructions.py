#!/usr/bin/env python3
"""Linux x86_64 Native user-mode retired-instruction experiment."""
import argparse
import gzip
import hashlib
import itertools
import json
import os
from pathlib import Path
import shutil
import statistics
import subprocess
import tempfile

from bench_parser import ROOT, command, summarize
from bench_memo_frontier import LAYOUTS
from summarize_memo_frontier import summarize as validate_timing
from memo_measurement_provenance import capture, require_same, timestamp


def sha(data):
    return hashlib.sha256(data).hexdigest()


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--timing", type=Path, required=True)
    p.add_argument("--report", type=Path, required=True)
    p.add_argument("--cpu", type=int, default=2)
    args = p.parse_args()
    raw = args.timing.read_bytes()
    if args.timing.suffix == ".gz":
        raw = gzip.decompress(raw)
    timing = json.loads(raw)
    validate_timing(timing)
    rev = command("git", "rev-parse", "--verify", timing["revision"] + "^{commit}")
    harness = ROOT / "scripts/parser_bench/native_instructions.rs"
    driver = ROOT / "scripts/bench_memo_instructions.py"
    harness_rev = command("git", "rev-parse", "HEAD")
    if rev != harness_rev:
        raise ValueError("checkout exact timing revision including both drivers")
    provenance = capture(rev, args.cpu, timing["provenance"]["nonce"])
    require_same(timing["provenance"], provenance)
    for path in (harness, driver):
        subprocess.run(["git", "diff", "--quiet", harness_rev, "--", path], cwd=ROOT, check=True)
        subprocess.run(["git", "ls-files", "--error-unmatch", path], cwd=ROOT, check=True,
                       stdout=subprocess.DEVNULL)
    report = {"schema": 2, "provenance": provenance, "started_at": timestamp(),
              "production_revision": rev, "harness_revision": harness_rev,
              "harness_sha256": sha(harness.read_bytes()), "driver_sha256": sha(driver.read_bytes()),
              "timing_raw_sha256": sha(raw), "corpus_sha256": timing["corpus_sha256"],
              "cpu_affinity": [args.cpu], "rust": command("rustc", "+stable", "-vV"),
              "metric": "user-mode retired hardware instructions (parser + identical loop/check overhead)",
              "layouts": LAYOUTS, "binaries": {}, "calibrations": {}, "cases": [], "complete": False}
    if args.cpu not in os.sched_getaffinity(0):
        raise ValueError("CPU unavailable")
    if report["rust"] != timing["rust"] or report["cpu_affinity"] != timing["cpu_affinity"]:
        raise ValueError("toolchain or CPU differs from timing experiment")
    with tempfile.TemporaryDirectory() as tmp:
        bins = {}
        for n, feat in LAYOUTS.items():
            folder = Path(tmp, n)
            folder.mkdir()
            archive = folder / "source.tar"
            subprocess.run(["git", "archive", "-o", archive, rev], cwd=ROOT, check=True)
            subprocess.run(["tar", "-xf", archive], cwd=folder, check=True)
            shutil.copyfile(harness, folder / "examples/memo_instructions.rs")
            cargo = ["cargo", "+stable", "build", "--release", "--locked", "--target-dir", "target", "--example", "memo_instructions"]
            if feat:
                cargo += ["--features", feat]
            subprocess.run(cargo, cwd=folder, check=True)
            bins[n] = folder / "target/release/examples/memo_instructions"
            report["binaries"][n] = sha(bins[n].read_bytes())
        os.sched_setaffinity(0, {args.cpu})
        for n, binary in bins.items():
            report["calibrations"][n] = json.loads(subprocess.check_output([binary, "calibrate"], timeout=30))
        orders = list(itertools.permutations(LAYOUTS))
        input_map = {(x["case"], x["rule"]): bytes.fromhex(x["input_hex"]) for x in timing["corpus"]}
        for i, row in enumerate(timing["cases"]):
            name, rule, mode = row["case"], row["rule"], row["mode"]
            data = input_map[name, rule]
            batch = row["targets"]["native"]["batch"]
            item = {"case": name, "rule": rule, "mode": mode, "batch": batch, "rounds": []}
            for j in range(6):
                order = orders[(i + j) % 6]
                runs = {}
                for n in order:
                    r = json.loads(subprocess.check_output([bins[n], mode, str(batch), "10", str(rule)],
                                                           input=data, timeout=60))
                    counts = r.pop("counts")
                    if len(counts) != 10 or any(len(x) != 3 or x[0] <= 0 or x[1] <= 0 or x[1] != x[2] for x in counts):
                        raise ValueError("invalid or multiplexed counters")
                    semantic = summarize(r, len(data))
                    if semantic != row["semantic"]:
                        raise ValueError(f"semantic mismatch: {name} {rule} {mode} {n}")
                    runs[n] = {"counts_enabled_running": counts, "semantic": semantic,
                               "median_instructions": statistics.median(x[0] / batch for x in counts)}
                item["rounds"].append({"order": order, "runs": runs})
            item["paired_median_ratios"] = {n: statistics.median(
                rr["runs"][n]["median_instructions"] / rr["runs"]["default"]["median_instructions"]
                for rr in item["rounds"]) for n in LAYOUTS}
            report["cases"].append(item)
            args.report.write_text(json.dumps(report, indent=2) + "\n")
            print(name, rule, mode, item["paired_median_ratios"], flush=True)
    require_same(provenance, capture(rev, args.cpu, provenance["nonce"]))
    report["finished_at"] = timestamp()
    report["complete"] = True
    args.report.write_text(json.dumps(report, indent=2) + "\n")
    print("SHA256", sha(args.report.read_bytes()))


if __name__ == "__main__":
    main()
