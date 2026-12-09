#!/usr/bin/env python3
"""Verify a completed external benchmark artifact against its measured Git revision."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess

from run import NAMES, PROFILE, ROOT, STATUSES, report, validate_payload

HEX = re.compile(r"[0-9a-f]{64}")
REV = re.compile(r"[0-9a-f]{40}")
FAILURES = {"timeout", "process-error", "protocol-error"}


def digest(data):
    return hashlib.sha256(data).hexdigest()


def check(ok, message):
    if not ok:
        raise ValueError(message)


def git_blob(revision, name):
    return subprocess.check_output(
        ["git", "show", f"{revision}:scripts/external_bench/{name}"], cwd=ROOT)


def verify(raw, revision, run_id, read_blob=git_blob):
    check(bool(REV.fullmatch(revision)), "invalid revision")
    check(raw["schema"] == 1, "schema")
    env = raw["environment"]
    check(env["github_run_id"] == str(run_id), "run id")
    for key, expected in {"samples": 40, "replicates": 3, "warmups": 3,
                          "memory_mib": 2048, "timeout_seconds_per_process": 15,
                          "seed": 51, "profile": PROFILE}.items():
        check(env[key] == expected, f"unexpected {key}")
    for key, name in {"corpus_sha256": "corpus.json", "pins_sha256": "pins.json",
                      "common_sha256": "common.rs", "runner_sha256": "run.py"}.items():
        check(raw[key] == digest(read_blob(revision, name)), f"{key} mismatch")
    pins = json.loads(read_blob(revision, "pins.json"))
    corpus = json.loads(read_blob(revision, "corpus.json"))["cases"]
    check(env["rustc"].splitlines()[0].startswith("rustc " + pins["toolchain"] + " "),
          "rustc version")
    check(set(raw["implementations"]) == set(NAMES), "engine set")
    for engine in NAMES:
        info = raw["implementations"][engine]
        check(info["revision"] == (revision if engine == "peg" else pins[engine]["revision"]),
              f"{engine} revision")
        check(info["adapter_sha256"] == digest(read_blob(revision, engine + ".rs")),
              f"{engine} adapter hash")
        for key in ("binary_sha256", "lock_sha256"):
            check(bool(HEX.fullmatch(info[key])), f"{engine} {key}")
        check(type(info["binary_bytes"]) is int and info["binary_bytes"] > 0, "binary size")
        if engine != "peg":
            check(bool(HEX.fullmatch(info["license_sha256"])), "license hash")
        libs = {"peg": {"lojban_peg_rs"}, "jbotci": {"jbotci_syntax", "jbotci_morphology"},
                "gencmu": {"gencmu"}}[engine]
        check(set(info["library_sha256"]) == libs, f"{engine} library set")
        check(all(HEX.fullmatch(x) for x in info["library_sha256"].values()), "library hash")
    check(len(raw["cases"]) == len(corpus), "corpus size")
    check(len({c["id"] for c in corpus}) == len(corpus), "duplicate corpus id")
    for case, original in zip(raw["cases"], corpus):
        check(all(case[k] == v for k, v in original.items()), "corpus case differs")
        data = original["text"].encode("utf-8")
        check(case["bytes"] == len(data) and case["sha256"] == digest(data), "input hash")
        check(set(case["runs"]) == set(NAMES), "missing engine")
        for engine in NAMES:
            rows = case["runs"][engine]
            check([r["replica"] for r in rows] == list(range(env["replicates"])),
                  "missing or duplicate replicate")
            for row in rows:
                status = row["status"]
                check(type(row["elapsed_ns"]) is int and row["elapsed_ns"] > 0, "wall time")
                check(type(row["exit_code"]) is int, "exit code")
                if status in STATUSES:
                    check(row["exit_code"] == 0, "successful protocol with failed process")
                    validate_payload({k: row[k] for k in ("status", "init_ns", "samples_ns")},
                                     env["samples"])
                    check(sum(row["samples_ns"]) + row["init_ns"] <= row["elapsed_ns"],
                          "sample time exceeds elapsed time")
                else:
                    check(status in FAILURES, "unknown status")
                    check("samples_ns" not in row and "init_ns" not in row, "failure with samples")
                    check((row["exit_code"] == 0) == (status == "protocol-error"),
                          "failure exit code mismatch")
                rss = row.get("peak_rss_kib")
                check(rss is None or (type(rss) is int and rss > 0), "RSS")
    check(all(all(r["status"] == "accept" for r in raw["cases"][0]["runs"][name])
              for name in NAMES), "positive smoke case did not pass all replicates")


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--raw", type=Path, required=True)
    p.add_argument("--report", type=Path, required=True)
    p.add_argument("--revision", required=True)
    p.add_argument("--run-id", required=True)
    args = p.parse_args()
    raw = json.loads(args.raw.read_bytes())
    verify(raw, args.revision, args.run_id)
    check(args.report.read_bytes() == report(raw).encode("utf-8"), "report differs from raw")
    print("PASS: complete manifest, exact revision, all replicates, and reproduced report")


if __name__ == "__main__":
    main()
