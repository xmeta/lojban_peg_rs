#!/usr/bin/env python3
"""Bounded no-PEG-memo experiment; timeouts are censored, never accepted."""
import argparse
import gzip
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile

from bench_direct_recognition import (
    ROOT, TARGET, PKG, REF_SHA, blob, inventory, references, sha,
)
from bench_parser import command, summarize
from bench_recognition_core_v3 import harnesses
from bench_smaller_memo import counter
from build_experimental_variants import smoke
from memo_measurement_provenance import capture, require_same, timestamp, validate_provenance

DRIVER = "scripts/bench_zero_recognition.py"
TIMEOUT = 3
BATCH = 1
SAMPLES = 3
BUILD = ["cargo", "+stable", "build", "--release", "--locked", "--offline",
         "--target", TARGET, "--target-dir", "target", "--features", "memo-zero",
         "--bin", "lojban-parse-recognition", "--example", "native_probe"]


def source_inventory(revision):
    return {**inventory(revision), DRIVER: sha(blob(revision, DRIVER))}


def derive(report):
    _, rows, _ = references()
    if len(report["rows"]) != len(rows):
        raise ValueError("wrong coverage")
    if report["build"] != BUILD or report["timeout_s"] != TIMEOUT or report["batch"] != BATCH or report["samples"] != SAMPLES:
        raise ValueError("wrong bounded recipe")
    results = {"MATCH": 0, "MISMATCH": 0, "TIMEOUT": 0, "PROCESS_ERROR": 0}
    sizes = set()
    for got, (i, expected) in zip(report["rows"], rows, strict=True):
        if got["index"] != i:
            raise ValueError("wrong row identity")
        status = got["status"]
        if status in ("MATCH", "MISMATCH"):
            if set(got) != {"index", "status", "result"}:
                raise ValueError("wrong result shape")
            v = got["result"]
            counts = v["counts"]
            if len(counts) != SAMPLES:
                raise ValueError("wrong samples")
            for c in counts:
                counter(c)
            if v["memo_bytes"] != 0 or type(v["parser_bytes"]) is not int or v["parser_bytes"] <= 0:
                raise ValueError("wrong zero memo geometry")
            sizes.add(v["parser_bytes"])
            sem = summarize({k: x for k, x in v.items() if k not in ("memo_bytes", "parser_bytes", "counts")},
                            len(bytes.fromhex(expected["input_hex"])))
            if (sem == expected["semantic"]) != (status == "MATCH"):
                raise ValueError("incorrect semantic classification")
        elif status == "TIMEOUT":
            if set(got) != {"index", "status"}:
                raise ValueError("timeout must not contain fabricated measurements")
        elif status == "PROCESS_ERROR":
            if set(got) != {"index", "status", "returncode"} or type(got["returncode"]) is not int or got["returncode"] == 0:
                raise ValueError("incorrect process error")
        else:
            raise ValueError("unknown status")
        results[status] += 1
    if len(sizes) > 1:
        raise ValueError("inconsistent geometry")
    cal = [counter(v) for v in report["calibration"]]
    if len(cal) != 2 or not 5*cal[0] < cal[1] < 20*cal[0]:
        raise ValueError("invalid calibration")
    return {
        "cases": results, "parser_bytes": next(iter(sizes), None),
        "binary_bytes": report["binary_bytes"], "memo_bytes": 0,
        "formal_admission": "HOLD",
        "limitations": ["3 second per-process cutoff (startup and repeated calls included)",
                        "batch 1, not comparable to full instruction screen",
                        "no fresh/reused limits suite or timing confidence",
                        "token and vowel-run caches retained",
                        "timeout is an observation, not a complexity proof"],
    }


def verify(report):
    revision = report["revision"]
    if report["schema"] != 1 or not re.fullmatch(r"[0-9a-f]{40}", revision) or report["target"] != TARGET or report["reference_sha256"] != REF_SHA:
        raise ValueError("wrong experiment identity")
    if report["source_sha256"] != source_inventory(revision):
        raise ValueError("wrong source identity")
    validate_provenance(report["provenance"])
    for p, digest in report["provenance"]["files"].items():
        if sha(blob(revision, p)) != digest:
            raise ValueError("wrong provenance file identity")
    if report["provenance"]["architecture"] != "x86_64":
        raise ValueError("wrong architecture")
    perf, _ = harnesses(blob(revision, "scripts/parser_bench/native_all_memo.rs"), "recognition")
    if report["harness_sha256"] != sha(perf):
        raise ValueError("wrong harness identity")
    if type(report["binary_bytes"]) is not int or report["binary_bytes"] <= 0 or any(
        not re.fullmatch(r"[0-9a-f]{64}", report[k]) for k in ("binary_sha256", "probe_sha256")
    ):
        raise ValueError("wrong artifact identity")
    if report["smoke"] != {
        "valid": {"exit": 0, "stdout": "VALID (5/5)\n", "stderr": ""},
        "invalid": {"exit": 1, "stdout": "INVALID (max_pos=0/3)\n", "stderr": ""},
        "stdin": {"exit": 0, "stdout": "OK\nFAIL\n", "stderr": ""},
        "ast": {"exit": 2, "stdout": "", "stderr": "AST unsupported by recognition-only build\n"},
    }:
        raise ValueError("wrong smoke results")
    result = derive(report)
    if report["summary"] != result:
        raise ValueError("summary mismatch")
    return result


def run(args):
    rev = command("git", "rev-parse", "HEAD")
    if command("git", "status", "--porcelain") or args.report.exists():
        raise ValueError("clean checkout and new report required")
    hashes = source_inventory(rev)
    if any(sha((ROOT / p).read_bytes()) != h for p, h in hashes.items()):
        raise ValueError("dirty source bytes")
    prov = capture(rev, args.cpu)
    perf, _ = harnesses(blob(rev, "scripts/parser_bench/native_all_memo.rs"), "recognition")
    _, rows, _ = references()
    d = {"schema": 1, "revision": rev, "source_sha256": hashes, "target": TARGET,
         "reference_sha256": REF_SHA, "provenance": prov, "started_at": timestamp(),
         "harness_sha256": sha(perf), "build": BUILD, "timeout_s": TIMEOUT,
         "batch": BATCH, "samples": SAMPLES, "rows": []}
    with tempfile.TemporaryDirectory() as tmp:
        stage = Path(tmp)
        archive = stage / "source.tar"
        subprocess.run(["git", "archive", "-o", archive, rev], cwd=ROOT, check=True)
        subprocess.run(["tar", "-xf", archive], cwd=stage, check=True)
        folder = stage / PKG
        (folder / "examples").mkdir()
        (folder / "examples/native_probe.rs").write_bytes(perf)
        subprocess.run(BUILD, cwd=folder, check=True)
        base = folder / "target" / TARGET / "release"
        exe = base / "examples/native_probe"
        cli = base / "lojban-parse-recognition"
        d.update(binary_bytes=cli.stat().st_size, binary_sha256=sha(cli.read_bytes()),
                 probe_sha256=sha(exe.read_bytes()), smoke=smoke(cli, True))
        affinity = os.sched_getaffinity(0)
        try:
            os.sched_setaffinity(0, {args.cpu})
            d["calibration"] = json.loads(subprocess.check_output([exe, "calibrate"], timeout=30))["calibration"]
            for i, row in rows:
                raw = bytes.fromhex(row["input_hex"])
                try:
                    p = subprocess.run([exe, "parse", str(BATCH), str(SAMPLES), str(row["rule"])],
                                       input=raw, capture_output=True, timeout=TIMEOUT)
                except subprocess.TimeoutExpired:
                    record = {"index": i, "status": "TIMEOUT"}
                else:
                    if p.returncode != 0:
                        record = {"index": i, "status": "PROCESS_ERROR", "returncode": p.returncode}
                    else:
                        v = json.loads(p.stdout)
                        sem = summarize({k: x for k, x in v.items() if k not in ("memo_bytes", "parser_bytes", "counts")}, len(raw))
                        record = {"index": i, "status": "MATCH" if sem == row["semantic"] else "MISMATCH", "result": v}
                d["rows"].append(record)
                print("Zero memo", i, row["case"], record["status"], flush=True)
        finally:
            os.sched_setaffinity(0, affinity)
    require_same(prov, capture(rev, args.cpu, nonce=prov["nonce"]))
    d["finished_at"] = timestamp()
    d["summary"] = derive(d)
    verify(d)
    with args.report.open("xb") as f:
        f.write(gzip.compress((json.dumps(d, sort_keys=True, separators=(",", ":")) + "\n").encode(), mtime=0))
    print(json.dumps(d["summary"], indent=2), flush=True)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--report", required=True, type=Path)
    p.add_argument("--cpu", type=int, default=2)
    p.add_argument("--replay", action="store_true")
    a = p.parse_args()
    if a.replay:
        print(json.dumps(verify(json.loads(gzip.decompress(a.report.read_bytes()))), indent=2))
    else:
        run(a)


if __name__ == "__main__":
    main()
