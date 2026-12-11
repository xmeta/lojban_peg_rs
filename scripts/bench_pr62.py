"""Same-run instruction and Wasm size evidence for Issue #61 / PR #62.

Uses the existing whole-parser corpus and native harness. Ir is the entire
native process's Callgrind instruction count, including initialization and
diagnostic output, not a hardware cycle count or isolated parser-only metric.
No timing thresholds. Gate the sum over the fixed corpus and report each row.
"""
import argparse
import hashlib
import json
import pathlib
import platform
import re
import subprocess
import tempfile

import bench_parser as bench


def instruction_count(text):
    events = re.findall(r"^events:\s*(.+)$", text, re.M)
    summaries = re.findall(r"^summary:\s*(\d+)\s*$", text, re.M)
    if events != ["Ir"] or len(summaries) != 1 or int(summaries[0]) <= 0:
        raise ValueError(f"invalid Callgrind event/summary: {events}, {summaries}")
    return int(summaries[0])


def native_run(cmd, mode, data, output):
    proc = subprocess.run(
        ["valgrind", "--tool=callgrind", "--cache-sim=no", "--branch-sim=no",
         "--error-exitcode=97", f"--callgrind-out-file={output}",
         *cmd, mode, str(bench.BATCH), str(bench.SAMPLES)],
        input=data, capture_output=True, check=True, timeout=180,
    )
    result = json.loads(proc.stdout)
    result.pop("elapsed_ns")
    result.pop("memo_bytes")
    return instruction_count(output.read_text(encoding="utf-8")), result


def grammar_stats(sha):
    source = subprocess.check_output(
        ["git", "show", f"{sha}:src/grammar.rs"], cwd=bench.ROOT
    )
    return {"bytes": len(source), "lines": len(source.splitlines()),
            "sha256": hashlib.sha256(source).hexdigest()}


def source_stats(sha):
    """Non-test Rust source: tracked src/**/*.rs whose path names neither tests nor kani_proofs
    (the Issue #61 metric; the same filter as `git ls-files 'src/*.rs' | grep -vE "tests|kani_proofs"`)."""
    names = subprocess.check_output(
        ["git", "ls-tree", "-r", "--name-only", sha, "src"], cwd=bench.ROOT, text=True
    ).split()
    files = [n for n in names if n.endswith(".rs") and "tests" not in n and "kani_proofs" not in n]
    lines = sum(len(subprocess.check_output(["git", "show", f"{sha}:{n}"], cwd=bench.ROOT).splitlines())
                for n in files)
    return {"files": len(files), "lines": lines}


def failures(report):
    issues = []
    for case in report["cases"]:
        if case["differences"]:
            issues.append(f"semantic difference: {case['name']} {case['mode']}")
    if report["total_ir"]["candidate"] > report["total_ir"]["baseline"]:
        issues.append("aggregate native Ir increased")
    if report["wasm_bytes"]["candidate"] > report["wasm_bytes"]["baseline"]:
        issues.append("release Wasm size increased")
    if report["grammar"]["candidate"]["lines"] >= report["grammar"]["baseline"]["lines"]:
        issues.append("generated grammar line count did not decrease")
    if report["grammar"]["candidate"]["bytes"] >= report["grammar"]["baseline"]["bytes"]:
        issues.append("generated grammar byte count did not decrease")
    if 2 * report["source"]["candidate"]["lines"] > report["source"]["baseline"]["lines"]:
        issues.append("non-test Rust source is more than half of the baseline")
    return issues


def self_test():
    assert instruction_count("events: Ir\nsummary: 1234\n") == 1234
    for invalid in ("events: Dr\nsummary: 1\n", "events: Ir\nsummary: 0\n",
                    "events: Ir\n", "events: Ir\nsummary: 1\nsummary: 2\n"):
        try:
            instruction_count(invalid)
        except ValueError:
            pass
        else:
            raise AssertionError("accepted invalid counter output")
    report = {"cases": [{"name": "sample", "mode": "parse", "differences": []}],
              "total_ir": {"baseline": 100, "candidate": 99},
              "wasm_bytes": {"baseline": 100, "candidate": 100},
              "grammar": {"baseline": {"lines": 10, "bytes": 100},
                          "candidate": {"lines": 9, "bytes": 90}},
              "source": {"baseline": {"lines": 21775}, "candidate": {"lines": 10887}}}
    assert failures(report) == []
    report["total_ir"]["candidate"] = 101
    report["wasm_bytes"]["candidate"] = 101
    report["grammar"]["candidate"] = {"lines": 10, "bytes": 100}
    report["cases"][0]["differences"] = ["end"]
    report["source"]["candidate"]["lines"] = 10888  # one line over half of 21775
    assert len(failures(report)) == 6
    print("Callgrind parser and performance gate negative controls passed")


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--baseline")
    ap.add_argument("--candidate", default="HEAD")
    ap.add_argument("--report", type=pathlib.Path)
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        self_test()
        return
    if not args.baseline or not args.report:
        ap.error("--baseline and --report are required")
    refs = {"baseline": args.baseline, "candidate": args.candidate}
    shas = {k: bench.command("git", "rev-parse", "--verify", f"{v}^{{commit}}")
            for k, v in refs.items()}
    subprocess.run(["git", "merge-base", "--is-ancestor", shas["baseline"],
                    shas["candidate"]], cwd=bench.ROOT, check=True)
    if shas["baseline"] == shas["candidate"]:
        raise ValueError("baseline and candidate are identical")
    report = {
        "revisions": shas, "platform": platform.platform(),
        "rust": bench.command("rustc", "+stable", "-vV"),
        "valgrind": bench.command("valgrind", "--version"),
        "runner_sha256": hashlib.sha256(
            (bench.RUNNERS / "native.rs").read_bytes()).hexdigest(),
        "batch": bench.BATCH, "samples": bench.SAMPLES, "warmup_batches": 3,
        "scope": "whole native process, fixed corpus, sum of Ir",
        "wasm_profile": "release", "wasm_bytes": {},
        "grammar": {k: grammar_stats(sha) for k, sha in shas.items()},
        "source": {k: source_stats(sha) for k, sha in shas.items()},
        "total_ir": {k: 0 for k in shas}, "cases": [],
    }
    with tempfile.TemporaryDirectory() as tmp:
        tmp = pathlib.Path(tmp)
        runners = {}
        for version, sha in shas.items():
            directory = tmp / version
            directory.mkdir()
            runners[version], report["wasm_bytes"][version] = bench.build(directory, sha)
        for i, (name, data) in enumerate(bench.corpus()):
            for mode in ("parse", "ast"):
                row = {"name": name, "mode": mode, "input_bytes": len(data),
                       "input_sha256": hashlib.sha256(data).hexdigest(), "ir": {}}
                results = {}
                for version in (list(shas) if i % 2 == 0 else list(reversed(shas))):
                    count, result = native_run(
                        runners[version]["native"], mode, data,
                        tmp / f"{version}-{name}-{mode}.callgrind",
                    )
                    row["ir"][version] = count
                    report["total_ir"][version] += count
                    results[version] = result
                    row[version] = bench.summarize(result, len(data))
                row["differences"] = sorted(
                    k for k in results["baseline"].keys() | results["candidate"].keys()
                    if results["baseline"].get(k) != results["candidate"].get(k)
                )
                report["cases"].append(row)
                print(f"{name}/{mode}: {row['ir']} differences={row['differences']}",
                      flush=True)
    report["failures"] = failures(report)
    args.report.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    lines = {k: v["lines"] for k, v in report["source"].items()}
    print(f"total Ir: {report['total_ir']}; release Wasm bytes: {report['wasm_bytes']}; "
          f"non-test Rust lines: {lines}", flush=True)
    if report["failures"]:
        raise SystemExit("; ".join(report["failures"]))


if __name__ == "__main__":
    main()
