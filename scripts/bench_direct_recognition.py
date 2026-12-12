#!/usr/bin/env python3
"""Native instruction/geometry screen for the direct Cargo recognition package.

Finite corpus; no automatic admission, timing/RSS confidence, or independent review.
"""
import argparse
import gzip
import hashlib
import json
import math
import os
import re
from pathlib import Path
import statistics
import subprocess
import tempfile

from audit_memo_layout_limits import corpus, classify
from bench_parser import ROOT, command, summarize
from bench_recognition_core_v3 import harnesses, spec_rows
from bench_smaller_memo import counter
from build_experimental_variants import smoke
from memo_measurement_provenance import capture, require_same, timestamp, validate_provenance
from summarize_memo_frontier import check_semantic, validate_semantic

REF = "benchmarks/memo-layouts-20261209/post-pr62/recognition-v3-d753399.json.gz"
REF_SHA = "31ad55f8659e8535edb9b3add3287dde839554d403d1a7528c706f808b3278ed"
PKG = "experiments/recognition-cli"
DRIVERS = (
    "scripts/bench_direct_recognition.py", "scripts/recognition_codegen.rs",
    "scripts/parser_bench/native_all_memo.rs", "scripts/bench_recognition_core.py",
    "scripts/bench_recognition_core_v2.py", "scripts/bench_recognition_core_v3.py",
    "scripts/audit_memo_layout_limits.py", "scripts/bench_parser.py",
    "scripts/bench_smaller_memo.py", "scripts/bench_memo_blocks.py",
    "scripts/memo_measurement_provenance.py", "scripts/summarize_memo_frontier.py",
    "scripts/build_experimental_variants.py", "scripts/bench_memo_frontier.py",
    "scripts/pareto_median_bounds.py", "scripts/pareto_admission.py",
    "scripts/wasm_resource_probe.py", "scripts/wasm_stack_access_probe.py",
)
TARGET = "x86_64-unknown-linux-gnu"
CONFIGS = {"recognition-12k": ("", 12288), "recognition-6k": ("memo-6k", 6144),
           "recognition-3k": ("memo-3k", 3072)}
SMALL_CONFIGS = {**CONFIGS, "recognition-1536": ("memo-1536", 1536),
                 "recognition-768": ("memo-768", 768)}


ZERO_CONFIGS = {"recognition-12k": CONFIGS["recognition-12k"],
                "recognition-zero": ("memo-zero", 0)}


HASH_CONFIGS = {
    "recognition-12k": CONFIGS["recognition-12k"],
    "recognition-1536": SMALL_CONFIGS["recognition-1536"],
    "recognition-1536-high": ("memo-1536,memo-hash-high", 1536),
    "recognition-1536-fold": ("memo-1536,memo-hash-fold", 1536),
}


POLICY_CONFIGS = {
    "recognition-12k": CONFIGS["recognition-12k"],
    "recognition-1536": SMALL_CONFIGS["recognition-1536"],
    "recognition-1536-two": ("memo-1536,memo-two-choice", 1536),
    "recognition-1536-skip": ("memo-1536,memo-skip-stream", 1536),
}


KEY_CONFIGS = {
    "recognition-12k": CONFIGS["recognition-12k"],
    "recognition-key-clear": ("memo-key-clear", 8192),
    "recognition-key-bitmap": ("memo-key-bitmap", 8320),
}


EPOCH_CONFIGS = {"recognition-12k": KEY_CONFIGS["recognition-12k"], "recognition-key-epoch": ("memo-key-epoch", 8196)}


def configurations(schema):
    if type(schema) is not int or schema not in (1, 2, 3, 4, 5, 6, 7):
        raise ValueError("unknown capacity screen schema")
    return {1: CONFIGS, 2: SMALL_CONFIGS, 3: ZERO_CONFIGS, 4: HASH_CONFIGS, 5: POLICY_CONFIGS, 6: KEY_CONFIGS, 7: EPOCH_CONFIGS}[schema]


BUILD = ["cargo", "+stable", "build", "--release", "--locked", "--offline",
         "--target", TARGET, "--target-dir", "target",
         "--bin", "lojban-parse-recognition", "--example", "native_probe", "--example", "limits_probe"]


def sha(data):
    return hashlib.sha256(data).hexdigest()


def blob(revision, path):
    return subprocess.check_output(["git", "show", revision + ":" + path], cwd=ROOT)


def inventory(revision):
    paths = command("git", "ls-tree", "-r", "--name-only", revision, "--", "src",
                    "Cargo.toml", "Cargo.lock", ".gitattributes", PKG).splitlines()
    return {p: sha(blob(revision, p)) for p in sorted(set(paths) | set(DRIVERS))}


def references():
    raw = (ROOT / REF).read_bytes()
    if sha(raw) != REF_SHA:
        raise ValueError("historical reference hash mismatch")
    ref = json.loads(gzip.decompress(raw))
    if ref["complete"] is not True or ref["limit_rows"] != spec_rows():
        raise ValueError("historical limits reference mismatch")
    rows = [(i, r) for i, r in enumerate(ref["rows"]) if r["mode"] == "parse"]
    limits = [(i, r) for i, r in enumerate(corpus()) if r[2] == "parse"]
    if len(rows) != 28 or len(limits) != 1203:
        raise ValueError("reference coverage mismatch")
    return ref, rows, limits


def recipe(name, schema=1):
    feature, _ = configurations(schema)[name]
    return BUILD + (["--features", feature] if feature else [])


def aggregate(report, ref, rows, limits):
    configs = configurations(report["schema"])
    if report["complete"] is not True or set(report["configs"]) != set(configs):
        raise ValueError("incomplete direct recognition screen")
    out = {}
    counts = {}
    expected_limits = ref["configs"]["recognition"]["limits"]
    for name, (feature, capacity) in configs.items():
        item = report["configs"][name]
        if item["build"] != recipe(name, report["schema"]) or item["memo_bytes"] != capacity:
            raise ValueError("wrong build configuration")
        if len(item["rows"]) != len(rows) or len(item["limits"]) != len(limits):
            raise ValueError("coverage mismatch")
        cal = [counter(v) for v in item["calibration"]]
        if len(cal) != 2 or not 5 * cal[0] < cal[1] < 20 * cal[0]:
            raise ValueError("invalid calibration")
        sizes = set()
        counts[name] = []
        for got, (i, expected) in zip(item["rows"], rows, strict=True):
            if got["index"] != i or got["batch"] != expected["batches"]["native"]:
                raise ValueError("wrong row or batch")
            if got["memo_bytes"] != capacity or len(got["counts"]) != 3:
                raise ValueError("wrong capacity or samples")
            check_semantic(got["semantic"], expected["semantic"], len(bytes.fromhex(expected["input_hex"])))
            sizes.add(got["parser_bytes"])
            counts[name].append(statistics.median(counter(v) for v in got["counts"]))
        if len(sizes) != 1:
            raise ValueError("inconsistent geometry")
        # Preserve historical schema 1/2 and both control gates. New
        # diagnostic candidates may record rejected limit observations,
        # never silently accept a semantic or resource-limit difference.
        differences = []
        if (report["schema"] == 3 and name == "recognition-zero") or (report["schema"] == 4 and name in ("recognition-1536-high", "recognition-1536-fold")) or (report["schema"] == 5 and name in ("recognition-1536-two", "recognition-1536-skip")) or (report["schema"] in (6, 7) and name in ("recognition-key-clear", "recognition-key-bitmap", "recognition-key-epoch")):
            for got, expected, (i, (case, rule, mode, limit, raw)) in zip(
                    item["limits"], expected_limits, limits, strict=True):
                if got["index"] != i or expected["index"] != i or len(got["results"]) != 2:
                    raise ValueError("incorrect limit identity or result count")
                for invocation, (actual, reference) in enumerate(zip(
                        got["results"], expected["results"], strict=True)):
                    validate_semantic(actual, len(raw))
                    diff = classify(reference, actual)
                    if diff is not None:
                        differences.append({"index": i, "case": case, "rule": rule,
                                            "limit": limit, "invocation": invocation,
                                            "input_sha256": sha(raw), **diff})
        elif item["limits"] != expected_limits:
            raise ValueError("fresh/reused limits mismatch")
        size = sizes.pop()
        if type(size) is not int or size < capacity:
            raise ValueError("invalid parser geometry")
        if type(item["binary_bytes"]) is not int or item["binary_bytes"] <= 0:
            raise ValueError("invalid binary size")
        expected_smoke = {
            "valid": {"exit": 0, "stdout": "VALID (5/5)\n", "stderr": ""},
            "invalid": {"exit": 1, "stdout": "INVALID (max_pos=0/3)\n", "stderr": ""},
            "stdin": {"exit": 0, "stdout": "OK\nFAIL\n", "stderr": ""},
            "ast": {"exit": 2, "stdout": "", "stderr": "AST unsupported by recognition-only build\n"},
        }
        if item["smoke"] != expected_smoke:
            raise ValueError("CLI smoke mismatch")
        if len(item["probe_sha256"]) != 2 or any(
                not isinstance(h, str) or not re.fullmatch(r"[0-9a-f]{64}", h)
                for h in [item["binary_sha256"], *item["probe_sha256"]]):
            raise ValueError("wrong binary/probe hash")
        out[name] = {"memo_bytes": capacity, "parser_bytes": size,
                     "binary_bytes": item["binary_bytes"], "rows": len(rows),
                     "limit_calls": 2 * len(limits)}
        if report["schema"] in (3, 4, 5, 6, 7):
            out[name]["limit_mismatch_count"] = len(differences)
            out[name]["limit_mismatch_kinds"] = dict(sorted(
                (kind, sum(x["kind"] == kind for x in differences))
                for kind in {x["kind"] for x in differences}))
            out[name]["first_limit_mismatches"] = differences[:5]
            out[name]["semantic_gate"] = "FAIL" if differences else "PASS"

    if report["schema"] == 7:
        # Cache is 8196 B; the enclosing 8-aligned x86_64 parser adds
        # four bytes of tail padding relative to the full-key control.
        expected = {"recognition-12k": 13720, "recognition-key-epoch": 9632}
        if {n: v["parser_bytes"] for n, v in out.items()} != expected:
            raise ValueError("wrong epoch object geometry")
    elif len({v["parser_bytes"] - v["memo_bytes"] for v in out.values()}) != 1:
        raise ValueError("inconsistent non-memo object geometry")
    for name in configs:
        ratios = [a / b for a, b in zip(counts[name], counts["recognition-12k"], strict=True)]
        out[name]["instructions_geomean_ratio"] = math.exp(statistics.mean(map(math.log, ratios)))
        out[name]["instructions_worst_ratio"] = max(ratios)
        out[name]["instructions_best_ratio"] = min(ratios)
    if report["schema"] in (4, 5):
        for name in configs:
            ratios = [a / b for a, b in zip(counts[name], counts["recognition-1536"], strict=True)]
            out[name]["instructions_geomean_vs_1536"] = math.exp(statistics.mean(map(math.log, ratios)))
            out[name]["instructions_worst_vs_1536"] = max(ratios)
    return {"configs": out, "formal_admission": "HOLD",
            "limitations": ["finite fixed corpus", "native Linux/x86_64 only",
                            "retired instructions, not latency",
                            "object bytes, not process/stack/retained pool peak",
                            "no independent review or product release"]}


def verify(report):
    configurations(report["schema"])
    if report["reference_sha256"] != REF_SHA or report["target"] != TARGET:
        raise ValueError("wrong report identity")
    if not re.fullmatch(r"[0-9a-f]{40}", report["revision"]):
        raise ValueError("invalid revision identity")
    if report["source_sha256"] != inventory(report["revision"]):
        raise ValueError("wrong source inventory")
    validate_provenance(report["provenance"])
    if report["provenance"]["architecture"] != "x86_64":
        raise ValueError("wrong provenance architecture")
    for p, digest in report["provenance"]["files"].items():
        if sha(blob(report["revision"], p)) != digest:
            raise ValueError("wrong provenance source hash: " + p)
    perf, lim = harnesses(blob(report["revision"], "scripts/parser_bench/native_all_memo.rs"), "recognition")
    if report["harness_sha256"] != [sha(perf), sha(lim)]:
        raise ValueError("wrong harness identity")
    ref, rows, limits = references()
    expected = aggregate(report, ref, rows, limits)
    if expected != report["summary"]:
        raise ValueError("summary mismatch")
    return expected


def run(args):
    rev = command("git", "rev-parse", "HEAD")
    if command("git", "status", "--porcelain"):
        raise ValueError("measurement requires clean checkout")
    if args.report.exists():
        raise ValueError("report already exists")
    prov = capture(rev, args.cpu)
    ref, rows, limits = references()
    data = {"schema": args.schema, "revision": rev, "target": TARGET, "reference_sha256": REF_SHA,
            "source_sha256": inventory(rev), "provenance": prov, "started_at": timestamp(),
            "configs": {}, "complete": False}
    if any(sha((ROOT / p).read_bytes()) != h for p, h in data["source_sha256"].items()):
        raise ValueError("dirty source bytes")
    perf, lim = harnesses(blob(rev, "scripts/parser_bench/native_all_memo.rs"), "recognition")
    data["harness_sha256"] = [sha(perf), sha(lim)]
    with tempfile.TemporaryDirectory() as tmp:
        for name, (_, capacity) in configurations(args.schema).items():
            stage = Path(tmp, name)
            stage.mkdir()
            archive = stage / "source.tar"
            subprocess.run(["git", "archive", "-o", archive, rev], cwd=ROOT, check=True)
            subprocess.run(["tar", "-xf", archive], cwd=stage, check=True)
            folder = stage / PKG
            (folder / "examples").mkdir()
            (folder / "examples/native_probe.rs").write_bytes(perf)
            (folder / "examples/limits_probe.rs").write_bytes(lim)
            subprocess.run(recipe(name, args.schema), cwd=folder, check=True)
            base = folder / "target" / TARGET / "release"
            cli = base / "lojban-parse-recognition"
            exe = base / "examples/native_probe"
            limits_exe = base / "examples/limits_probe"
            item = {"build": recipe(name, args.schema), "memo_bytes": capacity,
                    "binary_bytes": cli.stat().st_size, "binary_sha256": sha(cli.read_bytes()),
                    "probe_sha256": [sha(exe.read_bytes()), sha(limits_exe.read_bytes())],
                    "smoke": smoke(cli, True), "rows": [], "limits": []}
            affinity = os.sched_getaffinity(0)
            try:
                os.sched_setaffinity(0, {args.cpu})
                item["calibration"] = json.loads(subprocess.check_output([exe, "calibrate"], timeout=30))["calibration"]
                for i, row in rows:
                    raw = bytes.fromhex(row["input_hex"])
                    batch = row["batches"]["native"]
                    v = json.loads(subprocess.check_output(
                        [exe, "parse", str(batch), "3", str(row["rule"])], input=raw, timeout=60))
                    counters = v.pop("counts")
                    geo = {k: v.pop(k) for k in ("memo_bytes", "parser_bytes")}
                    item["rows"].append({"index": i, "batch": batch, "counts": counters,
                                         "semantic": summarize(v, len(raw)), **geo})
                payload = "".join(f"{rule}\t{mode}\t{limit}\t{raw.hex()}\n"
                                  for _, (_, rule, mode, limit, raw) in limits).encode()
                result = subprocess.check_output([limits_exe], input=payload, timeout=240).splitlines()
                if len(result) != 2 * len(limits):
                    raise ValueError("wrong limit output count")
                for j, (i, (_, _, _, _, raw)) in enumerate(limits):
                    pair = []
                    for line in result[2*j:2*j+2]:
                        v = json.loads(line)
                        if v.pop("memo_bytes") != capacity:
                            raise ValueError("limit capacity mismatch")
                        pair.append(summarize(v, len(raw)))
                    item["limits"].append({"index": i, "results": pair})
            finally:
                os.sched_setaffinity(0, affinity)
            data["configs"][name] = item
            print("Measured", name, "CLI bytes", item["binary_bytes"], "rows", len(item["rows"]),
                  "limit calls", 2 * len(item["limits"]), flush=True)
    require_same(prov, capture(rev, args.cpu, nonce=prov["nonce"]))
    data["complete"] = True
    data["finished_at"] = timestamp()
    data["summary"] = aggregate(data, ref, rows, limits)
    verify(data)
    with args.report.open("xb") as f:
        f.write(gzip.compress((json.dumps(data, sort_keys=True, separators=(",", ":")) + "\n").encode(), mtime=0))
    print(json.dumps(data["summary"], indent=2), flush=True)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--report", type=Path, required=True)
    p.add_argument("--cpu", type=int, default=2)
    p.add_argument("--replay", action="store_true")
    p.add_argument("--schema", type=int, choices=(1, 2, 3, 4, 5, 6, 7), default=1)
    a = p.parse_args()
    if a.replay:
        print(json.dumps(verify(json.loads(gzip.decompress(a.report.read_bytes()))), indent=2))
    else:
        run(a)


if __name__ == "__main__":
    main()
