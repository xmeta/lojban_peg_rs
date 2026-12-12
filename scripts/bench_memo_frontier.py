#!/usr/bin/env python3
"""Three-way, same-revision, same-host Native/Wasm exploratory measurements.

Not an admission certificate: counters, stack and simultaneous bounds are
deliberately left unverified. Raw samples are retained.
"""
import argparse
import hashlib
import itertools
import json
import os
from pathlib import Path
import platform
import statistics
import subprocess
import tempfile

from bench_parser import ROOT, build, command, corpus, summarize
from memo_measurement_provenance import capture, require_same, timestamp

LAYOUTS = {"default": "", "soa": "compact-memo", "packed": "compact-memo-packed"}


def cases(version=2):
    if version not in (1, 2):
        raise ValueError("unknown corpus version")
    for name, data in corpus():
        yield name, 0, data
    for name, data in (
        ("quote", b"zoi gy. Alice .gy. cu cmene"),
        ("erase", b"mi klama si cadzu"),
        ("invalid", b"mi \xff klama\0"),
        ("vowels", b"mi " + b"y" * 256 + b" klama"),
        ("nested", b"lu " * 140 + b"mi klama" + b" li'u" * 140),
    ):
        yield name, 0, data
    for rule, word in enumerate((b"bavlamdei", b"cidjrspageti", b"klama",
                                  b"blanygerku", b"djan." if version == 1 else b"djan", b"mi"), 1):
        yield "word-valid", rule, word
        yield "word-invalid", rule, b"\xff" + word


def digest(data):
    return hashlib.sha256(data).hexdigest()


def measure(cmd, mode, batch, samples, rule, data, native):
    # Measure entire harness process RSS separately from parser object size.
    # GNU time reports KiB; this includes loader, input, stack and runner overhead.
    with tempfile.TemporaryDirectory() as tmp:
        rss = Path(tmp, "rss")
        args = [*cmd, mode, str(batch), str(samples), str(rule)]
        if native:
            args = ["/usr/bin/time", "-f", "%M", "-o", str(rss), *args]
        result = json.loads(subprocess.check_output(args, input=data, timeout=60))
        times = [x / batch for x in result.pop("elapsed_ns")]
        if len(times) != samples or any(x <= 0 for x in times):
            raise ValueError("invalid timing samples")
        mem = {k: result.pop(k) for k in ("memo_bytes", "memory_bytes", "parser_bytes") if k in result}
        if native:
            mem["peak_rss_bytes"] = int(rss.read_text().strip()) * 1024
    return result, {"samples_ns": times, "median_ns": statistics.median(times), **mem}


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--revision", required=True)
    p.add_argument("--report", type=Path, required=True)
    p.add_argument("--cpu", type=int, default=2)
    args = p.parse_args()
    rev = command("git", "rev-parse", "--verify", args.revision + "^{commit}")
    # The measurement driver and runners must match the pinned revision.
    if rev != command("git", "rev-parse", "HEAD"):
        raise SystemExit("checkout the exact measurement revision")
    for path in ("scripts/bench_memo_frontier.py", "scripts/bench_parser.py",
                 "scripts/parser_bench/native.rs", "scripts/parser_bench/wasm.mjs"):
        if subprocess.run(["git", "diff", "--quiet", rev, "--", path], cwd=ROOT).returncode:
            raise SystemExit("dirty measurement driver: " + path)
    if args.cpu not in os.sched_getaffinity(0):
        raise ValueError("CPU is not available")
    provenance = capture(rev, args.cpu)
    inputs = list(cases())
    report = {
        "schema": 2, "provenance": provenance, "started_at": timestamp(),
        "revision": rev, "layouts": LAYOUTS, "platform": platform.platform(),
        "rust": command("rustc", "+stable", "-vV"), "node": command("node", "--version"),
        "cpu_affinity": [args.cpu],
        "warmup_batches": 3, "samples": 10, "rounds": 6,
        "corpus": [{"case": n, "rule": r, "input_hex": b.hex()} for n, r, b in inputs],
        "binaries": {}, "cases": [], "complete": False,
        "limitations": ["no instruction counts", "no stack high-water measurements",
                        "no verified simultaneous uncertainty bounds"],
    }
    report["corpus_sha256"] = digest(json.dumps(report["corpus"], sort_keys=True).encode())
    with tempfile.TemporaryDirectory() as tmp:
        runners = {}
        for name, feature in LAYOUTS.items():
            directory = Path(tmp, name)
            directory.mkdir()
            runners[name], size = build(directory, rev, feature)
            report["binaries"][name] = {
                "native_sha256": digest(Path(runners[name]["native"][0]).read_bytes()),
                "wasm_sha256": digest(Path(runners[name]["wasm"][-1]).read_bytes()),
                "wasm_bytes": size,
            }
        os.sched_setaffinity(0, {args.cpu})
        orders = list(itertools.permutations(LAYOUTS))
        for i, (name, rule, data) in enumerate(inputs):
            for mode in ("parse", "ast"):
                row = {"case": name, "rule": rule, "mode": mode, "bytes": len(data), "targets": {}}
                expected = None
                for target in ("native", "wasm"):
                    native = target == "native"
                    pilot, timing = measure(runners["default"][target], mode, 8, 10, rule, data, native)
                    batch = max(8, min(4096, round(5_000_000 / timing["median_ns"])))
                    if expected is None:
                        expected = pilot
                    if pilot != expected:
                        raise ValueError(f"pilot mismatch: {name} {rule} {mode} {target}")
                    pilot_semantic = summarize(pilot, len(data))
                    if ((name == "word-valid" and not pilot_semantic["accepted"])
                            or (name == "word-invalid" and pilot_semantic["accepted"])):
                        raise ValueError(f"invalid registered word expectation: {name} {rule} {mode}")
                    rounds = []
                    for j in range(6):
                        order = orders[(j + i) % 6]
                        runs = {}
                        for layout in order:
                            actual, m = measure(runners[layout][target], mode, batch, 10, rule, data, native)
                            if actual != expected:
                                raise ValueError(f"semantic mismatch: {name} {rule} {mode} {target} {layout}")
                            if m["memo_bytes"] != (32768 if layout == "default" else 24576):
                                raise ValueError("unexpected memo capacity")
                            if (native and "parser_bytes" not in m) or (not native and "memory_bytes" not in m):
                                raise ValueError("missing memory measurement")
                            runs[layout] = {**m, "semantic": summarize(actual, len(data))}
                        rounds.append({"order": order, "runs": runs})
                    row["targets"][target] = {
                        "batch": batch, "rounds": rounds, "pilot_semantic": pilot_semantic,
                        "paired_median_ratios": {
                            k: statistics.median([r["runs"][k]["median_ns"] / r["runs"]["default"]["median_ns"]
                                                 for r in rounds])
                            for k in LAYOUTS
                        },
                    }
                row["semantic"] = summarize(expected, len(data))
                report["cases"].append(row)
                args.report.write_text(json.dumps(report, indent=2) + "\n")
                print(name, rule, mode, flush=True)
    require_same(provenance, capture(rev, args.cpu, provenance["nonce"]))
    report["finished_at"] = timestamp()
    report["complete"] = True
    args.report.write_text(json.dumps(report, indent=2) + "\n")
    print("SHA256", digest(args.report.read_bytes()))


if __name__ == "__main__":
    main()
