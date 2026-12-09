#!/usr/bin/env python3
"""Validate Native counter evidence paired with a v2 timing report."""
import argparse
from datetime import datetime
import gzip
import hashlib
import itertools
import json
import math
from pathlib import Path
import re
import statistics
import subprocess

from bench_memo_frontier import LAYOUTS
from memo_measurement_provenance import require_same
from summarize_memo_frontier import check_semantic, summarize as validate_timing


def raw_bytes(path):
    raw = path.read_bytes()
    return gzip.decompress(raw) if path.suffix == ".gz" else raw


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def counter_sample(value):
    if (not isinstance(value, list) or len(value) != 3
            or any(type(x) is not int or x <= 0 for x in value)
            or value[1] != value[2]):
        raise ValueError("invalid/inactive/multiplexed counter")
    return value[0]


def summarize(timing_raw, counters):
    timing = json.loads(timing_raw)
    validate_timing(timing)
    if (counters.get("schema") != 2 or counters.get("complete") is not True
            or counters["production_revision"] != timing["revision"]
            or counters["harness_revision"] != timing["revision"]
            or counters["timing_raw_sha256"] != sha(timing_raw)
            or counters["corpus_sha256"] != timing["corpus_sha256"]
            or counters["layouts"] != LAYOUTS
            or counters["cpu_affinity"] != timing["cpu_affinity"]
            or counters["rust"] != timing["rust"]):
        raise ValueError("incomplete or mismatched counter report")
    require_same(timing["provenance"], counters["provenance"])
    for k, path in (("harness_sha256", "scripts/parser_bench/native_instructions.rs"),
                    ("driver_sha256", "scripts/bench_memo_instructions.py")):
        if counters[k] != timing["provenance"]["files"][path]:
            raise ValueError("counter source hash mismatch")
    start, end = (datetime.fromisoformat(counters[k]) for k in ("started_at", "finished_at"))
    if start.tzinfo is None or end.tzinfo is None or end < start or start < datetime.fromisoformat(timing["finished_at"]):
        raise ValueError("invalid counter measurement time range")
    if set(counters["binaries"]) != set(LAYOUTS) or any(
            not isinstance(x, str) or not re.fullmatch(r"[0-9a-f]{64}", x)
            for x in counters["binaries"].values()):
        raise ValueError("invalid counter binary inventory")
    if set(counters["calibrations"]) != set(LAYOUTS):
        raise ValueError("missing calibration")
    for n in LAYOUTS:
        values = counters["calibrations"][n]["calibration"]
        if len(values) != 2:
            raise ValueError("wrong calibration length")
        low, high = map(counter_sample, values)
        if not low * 5 < high < low * 20:
            raise ValueError("counter calibration did not scale")

    if len(counters["cases"]) != len(timing["cases"]):
        raise ValueError("missing counter case")
    orders = set(itertools.permutations(LAYOUTS))
    ratios = {n: {"parse": [], "ast": []} for n in LAYOUTS}
    samples = 0
    for row, ref in zip(counters["cases"], timing["cases"]):
        if (row["case"], row["rule"], row["mode"], row["batch"]) != (
                ref["case"], ref["rule"], ref["mode"], ref["targets"]["native"]["batch"]):
            raise ValueError("counter corpus/order/batch mismatch")
        rounds = row["rounds"]
        if len(rounds) != 6 or {tuple(r["order"]) for r in rounds} != orders:
            raise ValueError("unbalanced counter rounds")
        per_layout = {n: [] for n in LAYOUTS}
        for rd in rounds:
            if set(rd["runs"]) != set(LAYOUTS):
                raise ValueError("missing counter layout")
            medians = {}
            for n in LAYOUTS:
                run = rd["runs"][n]
                check_semantic(run.get("semantic"), ref["semantic"], ref["bytes"])
                raw = run["counts_enabled_running"]
                if len(raw) != 10:
                    raise ValueError("wrong counter sample count")
                medians[n] = statistics.median(counter_sample(x) / row["batch"] for x in raw)
                if medians[n] != run["median_instructions"]:
                    raise ValueError("counter median mismatch")
                samples += len(raw)
            for n in LAYOUTS:
                per_layout[n].append(medians[n] / medians["default"])
        for n in LAYOUTS:
            ratio = statistics.median(per_layout[n])
            if ratio != row["paired_median_ratios"][n]:
                raise ValueError("counter paired ratio mismatch")
            ratios[n][row["mode"]].append(ratio)
    return {
        "revision": timing["revision"], "timing_raw_sha256": sha(timing_raw),
        "case_modes": len(timing["cases"]), "counter_batch_samples": samples,
        "per_run_semantic_summaries_verified": samples // 10,
        "native_instruction_point_ratios": {
            n: {mode: math.exp(statistics.mean(map(math.log, v))) for mode, v in modes.items()}
            for n, modes in ratios.items()},
        "worst_case_point_ratios": {
            n: {mode: max(v) for mode, v in modes.items()} for n, modes in ratios.items()},
        "limitations": ["user-mode retired instructions in separate harness, includes loop/check overhead",
                        "no verified simultaneous uncertainty bounds", "no Wasm instruction or stack evidence"],
        "formal_decision": "hold",
    }


def verify_git_inventory(timing):
    for path, expected in timing["provenance"]["files"].items():
        content = subprocess.check_output(["git", "show", timing["revision"] + ":" + path])
        if sha(content) != expected:
            raise ValueError("recorded source hash differs from git: " + path)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("timing", type=Path)
    p.add_argument("counters", type=Path)
    p.add_argument("--output", type=Path, required=True)
    args = p.parse_args()
    timing, counters = raw_bytes(args.timing), raw_bytes(args.counters)
    verify_git_inventory(json.loads(timing))
    result = summarize(timing, json.loads(counters))
    result["counter_raw_sha256"] = sha(counters)
    args.output.write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()
