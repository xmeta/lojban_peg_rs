#!/usr/bin/env python3
"""Recompute exploratory three-way results; produce a deliberately incomplete admission manifest."""
import argparse
import gzip
import hashlib
import itertools
import json
import math
from pathlib import Path
import statistics
import re
from datetime import datetime
from memo_measurement_provenance import validate_provenance

LEGACY_RAW_SHA256 = "bd830ac7824b3f29052254d8ff9beca44ffcaede8ab186213d54f3e2e34a5022"

from bench_memo_frontier import cases, LAYOUTS
from pareto_admission import METRICS, GUARDS, POLICY, evaluate


def digest(obj):
    return hashlib.sha256(json.dumps(obj, sort_keys=True).encode()).hexdigest()


def positive(value):
    if type(value) not in (int, float) or not math.isfinite(value) or value <= 0:
        raise ValueError("invalid measurement")
    return value


def validate_semantic(semantic, size):
    if (not isinstance(semantic, dict)
            or set(semantic) != {"end", "error", "max_pos", "truncated", "accepted", "ast"}
            or type(semantic.get("end")) is not int
            or not -1 <= semantic["end"] <= size
            or type(semantic.get("error")) is not int
            or semantic["error"] not in (0, 1, 2)
            or type(semantic.get("max_pos")) is not int
            or not 0 <= semantic["max_pos"] <= size
            or type(semantic.get("truncated")) is not bool
            or type(semantic.get("accepted")) is not bool
            or semantic["accepted"] != (semantic["end"] == size and semantic["error"] == 0)
            or not isinstance(semantic["ast"], dict)
            or set(semantic["ast"]) != {"words", "sha256_le"}
            or type(semantic["ast"]["words"]) is not int
            or semantic["ast"]["words"] < 0
            or not isinstance(semantic["ast"]["sha256_le"], str)
            or not re.fullmatch(r"[0-9a-f]{64}", semantic["ast"]["sha256_le"])):
        raise ValueError("invalid semantic summary")


def check_semantic(observed, expected, size):
    validate_semantic(observed, size)
    if observed != expected:
        raise ValueError("per-run semantic mismatch")


def summarize(report, *, legacy=False):
    version = 1 if legacy else 2
    if legacy:
        if "schema" in report:
            raise ValueError("not the legacy schema")
    else:
        if report.get("schema") != 2:
            raise ValueError("v2 report required")
        validate_provenance(report.get("provenance"))
        p = report["provenance"]
        if (report["platform"], report["rust"], report["node"], report["cpu_affinity"]) != (
                p["platform"], p["rust"], p["node"], [p["cpu"]]):
            raise ValueError("inconsistent provenance")
        start, end = (datetime.fromisoformat(report[k]) for k in ("started_at", "finished_at"))
        if start.tzinfo is None or end.tzinfo is None or end < start:
            raise ValueError("invalid measurement timestamps")

    if report.get("complete") is not True or report["layouts"] != LAYOUTS:
        raise ValueError("incomplete or unexpected measurement")
    expected = [{"case": name, "rule": rule, "input_hex": data.hex()} for name, rule, data in cases(version)]
    if report["corpus"] != expected or report["corpus_sha256"] != digest(expected):
        raise ValueError("corpus mismatch")
    expected_rows = [(n, r, mode, len(data)) for n, r, data in cases(version) for mode in ("parse", "ast")]
    if [(r["case"], r["rule"], r["mode"], r["bytes"]) for r in report["cases"]] != expected_rows:
        raise ValueError("missing, duplicate, or reordered rows")
    if (report["samples"], report["rounds"], report["warmup_batches"]) != (10, 6, 3):
        raise ValueError("wrong measurement protocol")
    orders = set(itertools.permutations(LAYOUTS))
    ratios = {name: {} for name in LAYOUTS}
    memory = {name: {"parser": set(), "linear": set(), "rss": []} for name in LAYOUTS}
    worst = {name: {} for name in LAYOUTS}
    semantic_caveats = []
    for row in report["cases"]:
        semantic = row["semantic"]
        validate_semantic(semantic, row["bytes"])
        if ((row["case"] == "word-valid" and not semantic["accepted"])
                or (row["case"] == "word-invalid" and semantic["accepted"])):
            if not legacy:
                raise ValueError("registered word expectation violated")
            semantic_caveats.append({"case": row["case"], "rule": row["rule"],
                                     "mode": row["mode"], "accepted": semantic["accepted"]})
        for target in ("native", "wasm"):
            key = f"{target}_{row['mode']}"
            t = row["targets"][target]
            if not legacy:
                check_semantic(t.get("pilot_semantic"), semantic, row["bytes"])
            if type(t["batch"]) is not int or not 8 <= t["batch"] <= 4096:
                raise ValueError("batch outside protocol")
            rounds = t["rounds"]
            if len(rounds) != 6 or {tuple(r["order"]) for r in rounds} != orders:
                raise ValueError("unbalanced order")
            values = {n: [] for n in LAYOUTS}
            for rd in rounds:
                if set(rd["runs"]) != set(LAYOUTS):
                    raise ValueError("layout missing")
                medians = {}
                for n in LAYOUTS:
                    m = rd["runs"][n]
                    if not legacy:
                        check_semantic(m.get("semantic"), semantic, row["bytes"])
                    samples = m["samples_ns"]
                    if len(samples) != 10:
                        raise ValueError("wrong sample count")
                    median = statistics.median(positive(x) for x in samples)
                    if median != m["median_ns"]:
                        raise ValueError("stored median mismatch")
                    medians[n] = median
                    if m["memo_bytes"] != (32768 if n == "default" else 24576):
                        raise ValueError("memo capacity mismatch")
                    if target == "native":
                        memory[n]["parser"].add(positive(m["parser_bytes"]))
                        memory[n]["rss"].append(positive(m["peak_rss_bytes"]))
                    else:
                        memory[n]["linear"].add(positive(m["memory_bytes"]))
                for n in LAYOUTS:
                    values[n].append(medians[n] / medians["default"])
            for n in LAYOUTS:
                ratio = statistics.median(values[n])
                if ratio != t["paired_median_ratios"][n]:
                    raise ValueError("stored ratio mismatch")
                ratios[n].setdefault(key, []).append(ratio)
                worst[n][key] = max(worst[n].get(key, 0), ratio)

    point = {}
    manifest = {"policy": POLICY, "baseline": "default", "revision": report["revision"],
                "corpus_sha256": report["corpus_sha256"],
                "environment_sha256": digest({k: report[k] for k in ("platform", "rust", "node", "cpu_affinity")} if legacy else report["provenance"]),
                "candidates": {}}
    for n in LAYOUTS:
        m = memory[n]
        if len(m["parser"]) != 1 or not m["linear"] or not m["rss"]:
            raise ValueError("missing or inconsistent memory")
        object_bytes = next(iter(m["parser"]))
        linear = max(m["linear"])
        point[n] = {"native_parser_bytes": object_bytes,
                    "native_peak_rss_bytes": max(m["rss"]), "wasm_linear_bytes": linear,
                    **{k + "_time": math.exp(statistics.mean(map(math.log, v)))
                       for k, v in ratios[n].items()}}
        # Observed maxima and time ratios are not verified simultaneous bounds.
        # Keep only exact object-size/linear-memory observations in the manifest.
        metrics = dict.fromkeys(METRICS)
        metrics["native_parser_bytes"] = [object_bytes] * 3
        if len(m["linear"]) == 1:
            metrics["wasm_linear_bytes"] = [linear] * 3
        manifest["candidates"][n] = {"hard_constraints": None,
                                     "simultaneous_bounds_verified": False,
                                     "metrics": metrics, "guards": dict.fromkeys(GUARDS)}
    def dominates(a, b):
        return all(point[a][k] <= point[b][k] for k in point[a]) and any(
            point[a][k] < point[b][k] for k in point[a])
    frontier = [a for a in LAYOUTS if not any(dominates(b, a) for b in LAYOUTS if a != b)]
    return {"revision": report["revision"], "case_modes": len(expected_rows),
            "samples": len(expected_rows) * 2 * 6 * 3 * 10,
            "point_estimates_only": point, "worst_case_point_ratios": worst,
            "semantic_caveats": semantic_caveats,
            "exploratory_projection_frontier": frontier,
            "manifest": manifest, "formal_decision": evaluate(manifest)}


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("raw", type=Path)
    p.add_argument("--output", type=Path, required=True)
    args = p.parse_args()
    raw = args.raw.read_bytes()
    decoded = gzip.decompress(raw) if args.raw.suffix == ".gz" else raw
    report = json.loads(decoded)
    # The immutable legacy artifact can be replayed, but may never be
    # interpreted as independently verified per-run v2 evidence.
    legacy = "schema" not in report
    if legacy and hashlib.sha256(decoded).hexdigest() != LEGACY_RAW_SHA256:
        raise ValueError("unrecognized legacy artifact")
    result = summarize(report, legacy=legacy)
    if not legacy:
        result["per_run_semantic_summaries_verified"] = result["case_modes"] * 2 * 6 * 3
    result["raw_sha256"] = hashlib.sha256(decoded).hexdigest()
    args.output.write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps({k: v for k, v in result.items() if k not in ("manifest", "formal_decision")}, indent=2))
    print("formal decision:", result["formal_decision"]["status"])


if __name__ == "__main__":
    main()
