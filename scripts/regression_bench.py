#!/usr/bin/env python3
"""Internal regression benchmark for the production parser (#51 unit 1).

Measures `StartRule::LojbanText` of the working tree on a fixed corpus
(benchmarks/regression/corpus.json: representative and adversarial inputs,
each pinned by length and SHA-256), Native release and Wasm, plain parse and
AST. Every (case, mode, target) runs in a new process; the report records

  - the result (end, limit, max_pos, AST length and hash) and the
    deterministic work (`work_used`), which Native and Wasm must agree on and
    which must equal the verdict pinned in the corpus;
  - wall time of individually timed calls after a warmup: p50, p95, p99, and
    throughput (bytes per second of the median call). Quantiles are taken
    over single calls, never over batch means;
  - memory: memo table bytes, Wasm linear memory, Native peak RSS (the
    runner's VmHWM, Linux only; the empty input is the reference);
  - Wasm sizes (release and wasm-size profiles) and the environment.

--instructions adds Callgrind instruction counts (Ir of a run with two calls
minus a run with one: one warm call; needs valgrind). Timings never fail the
run: only corpus, verdict, Native/Wasm or work disagreements do (exit 1).
--quick runs a few samples per case for CI. --update-corpus rewrites the
pinned lengths, hashes and verdicts after a reviewed change; --self-test
checks the statistics and the failure detection.
"""

import argparse
import hashlib
import json
import math
import os
import pathlib
import platform
import shutil
import struct
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[1]
RUNNERS = ROOT / "scripts/regression_bench"
CORPUS = ROOT / "benchmarks/regression/corpus.json"
EXTERNAL = ROOT / "scripts/external_bench/corpus.json"
MODES = ("parse", "ast")
FULL = {"calls": 200, "warmup": 20}
QUICK = {"calls": 5, "warmup": 1}


# ---------------------------------------------------------------- corpus

def build_case(spec):
    """Bytes of one corpus entry from its recipe (see corpus.json)."""
    kind = spec["recipe"]
    if kind == "text":
        return spec["text"].encode("utf-8")
    if kind == "external":
        cases = {c["id"]: c for c in json.loads(EXTERNAL.read_text(encoding="utf-8"))["cases"]}
        return cases[spec["id"]]["text"].encode("utf-8")
    if kind == "repeat":
        unit = spec["unit"].encode("utf-8")
        body = (spec.get("separator", "").encode("utf-8")).join([unit] * spec["count"])
        return spec.get("prefix", "").encode("utf-8") + body + spec.get("suffix", "").encode("utf-8")
    raise ValueError(f"unknown recipe {kind!r}")


def corpus_entries():
    data = json.loads(CORPUS.read_text(encoding="utf-8"))
    names = [c["name"] for c in data["cases"]]
    if len(set(names)) != len(names):
        raise ValueError("duplicate case names in the corpus")
    return data


def check_corpus(data):
    """Problems with the pinned lengths and hashes."""
    problems = []
    for case in data["cases"]:
        value = build_case(case)
        if case["layer"] not in ("representative", "adversarial"):
            problems.append(f"{case['name']}: unknown layer {case['layer']!r}")
        if len(value) != case.get("bytes") or hashlib.sha256(value).hexdigest() != case.get("sha256"):
            problems.append(f"{case['name']}: input differs from its pinned length/SHA-256")
    return problems


# ------------------------------------------------------------- statistics

def quantile(values, q):
    """Nearest-rank quantile of individual observations (no interpolation)."""
    if not values:
        raise ValueError("no observations")
    ordered = sorted(values)
    rank = max(1, math.ceil(q * len(ordered)))
    return ordered[rank - 1]


def timing_summary(samples_ns, size, accepted):
    """Quantiles of single calls; throughput only for an accepted input, since a
    reject or a limit stop may not read the whole input."""
    p50 = quantile(samples_ns, 0.50)
    return {"calls": len(samples_ns), "p50_ns": p50, "p95_ns": quantile(samples_ns, 0.95),
            "p99_ns": quantile(samples_ns, 0.99), "min_ns": min(samples_ns),
            "max_ns": max(samples_ns),
            "bytes_per_s_at_p50": (size * 1e9 / p50) if accepted and size and p50 else None}


def semantics(result):
    words = result["ast"]
    return {"end": result["end"], "error": result["error"], "work": result["work"],
            "max_pos": result["max_pos"], "truncated": result["truncated"],
            "ast_words": len(words),
            "ast_sha256_le": hashlib.sha256(struct.pack(f"<{len(words)}I", *words)).hexdigest()}


def verdict(sem, size):
    if sem["error"] != "none":
        return f"limit:{sem['error']}"
    return "accept" if sem["end"] == size else "reject"


def compare(case, size, mode, native, wasm):
    """Correctness problems for one (case, mode): Native/Wasm and the pinned verdict."""
    problems = []
    if native != wasm:
        diff = sorted(k for k in native if native[k] != wasm.get(k))
        problems.append(f"{case['name']} {mode}: Native and Wasm differ in {diff}")
    expected = case.get("expected", {}).get(mode)
    got = verdict(native, size)
    if expected != got:
        problems.append(f"{case['name']} {mode}: verdict {got}, corpus pins {expected}")
    return problems


# ------------------------------------------------------------------ build

def build(tmp, root=ROOT):
    """Native and Wasm runners for the sources under `root`; the runner programs
    are always those of the working tree."""
    project = tmp / "bench"
    (project / "src").mkdir(parents=True)
    dep = str(root).replace("\\", "/")
    (project / "Cargo.toml").write_text(
        '[package]\nname = "regression_bench"\nversion = "0.0.0"\nedition = "2021"\n'
        f'[dependencies]\nlojban_peg_rs = {{ path = "{dep}" }}\n'
        # The repository's release profile (a path dependency's profile is not used).
        '[profile.release]\nopt-level = 3\nlto = "fat"\ncodegen-units = 1\nstrip = true\n'
        '[workspace]\n', encoding="utf-8")
    shutil.copyfile(RUNNERS / "native.rs", project / "src/main.rs")
    target = tmp / "target"
    subprocess.run(["cargo", "build", "--release", "-q", "--target-dir", str(target)],
                   cwd=project, check=True, timeout=1800)
    native = target / "release" / ("regression_bench.exe" if os.name == "nt" else "regression_bench")
    sizes = {}
    for profile in ("release", "wasm-size"):
        subprocess.run(["cargo", "build", "--profile", profile, "--lib", "-q", "--locked",
                        "--target", "wasm32-unknown-unknown", "--target-dir", str(target)],
                       cwd=root, check=True, timeout=1800)
        sizes[profile] = (target / "wasm32-unknown-unknown" / profile / "lojban_peg_rs.wasm").stat().st_size
    wasm = target / "wasm32-unknown-unknown/release/lojban_peg_rs.wasm"
    return ([str(native)], ["node", "--no-liftoff", str(RUNNERS / "wasm.mjs"), str(wasm)], sizes)


def run(cmd, mode, data, calls, warmup):
    proc = subprocess.run(cmd + [mode, str(calls), str(warmup)], input=data,
                          capture_output=True, timeout=1800)
    if proc.returncode != 0:
        raise RuntimeError(f"runner failed: {proc.stderr.decode(errors='replace')[-2000:]}")
    return json.loads(proc.stdout)


def instructions(cmd, mode, data, tmp):
    counts = []
    for calls in (1, 2):
        out = tmp / f"callgrind.{calls}.out"
        subprocess.run(["valgrind", "--tool=callgrind", "--cache-sim=no", "--branch-sim=no",
                        f"--callgrind-out-file={out}"] + cmd + [mode, "0", str(calls - 1)],
                       input=data, check=True, capture_output=True, timeout=3600)
        text = out.read_text(encoding="utf-8")
        summary = [line.split()[1] for line in text.splitlines() if line.startswith("summary:")]
        counts.append(int(summary[0]))
    return counts[1] - counts[0]


def environment():
    def output(*args):
        try:
            return subprocess.run(args, capture_output=True, text=True, check=True).stdout.strip()
        except (OSError, subprocess.CalledProcessError):
            return None
    cpu = None
    if pathlib.Path("/proc/cpuinfo").exists():
        cpu = next((line.split(":", 1)[1].strip() for line in
                    pathlib.Path("/proc/cpuinfo").read_text().splitlines()
                    if line.startswith("model name")), None)
    return {"commit": output("git", "-C", str(ROOT), "rev-parse", "HEAD"),
            "dirty": bool(output("git", "-C", str(ROOT), "status", "--porcelain")),
            "platform": platform.platform(), "machine": platform.machine(), "cpu": cpu,
            "cpus": os.cpu_count(), "rustc": output("rustc", "-vV"), "node": output("node", "--version"),
            "valgrind": output("valgrind", "--version"),
            "python": platform.python_version()}


def measure(data, settings, with_instructions, update):
    problems = check_corpus(data) if not update else []
    report = {"schema": 1, "environment": environment(), "settings": settings,
              "corpus_sha256": hashlib.sha256(CORPUS.read_bytes()).hexdigest(), "cases": []}
    with tempfile.TemporaryDirectory() as tmp:
        tmp = pathlib.Path(tmp)
        native_cmd, wasm_cmd, sizes = build(tmp)
        report["wasm_bytes"] = sizes
        for i, case in enumerate(data["cases"]):
            value = build_case(case)
            row = {"name": case["name"], "layer": case["layer"], "bytes": len(value), "modes": {}}
            for mode in MODES:
                runs = {}
                # Alternate the target order between cases to spread order effects.
                for target in (("native", "wasm") if i % 2 == 0 else ("wasm", "native")):
                    cmd = native_cmd if target == "native" else wasm_cmd
                    result = run(cmd, mode, value, settings["calls"], settings["warmup"])
                    sem = semantics(result)
                    accepted = verdict(sem, len(value)) == "accept"
                    entry = {**timing_summary(result["elapsed_ns"], len(value), accepted),
                             "samples_ns": result["elapsed_ns"], "memo_bytes": result["memo_bytes"],
                             "semantics": sem}
                    if target == "native":
                        entry["peak_rss_kib"] = result["peak_rss_kib"]
                    else:
                        entry["linear_memory_bytes"] = result["memory_bytes"]
                    runs[target] = entry
                if with_instructions:
                    runs["native"]["instructions"] = instructions(native_cmd, mode, value, tmp)
                native, wasm = runs["native"]["semantics"], runs["wasm"]["semantics"]
                if update:
                    case.setdefault("expected", {})[mode] = verdict(native, len(value))
                problems += compare(case, len(value), mode, native, wasm)
                row["modes"][mode] = {"verdict": verdict(native, len(value)), "work": native["work"],
                                      **runs}
            report["cases"].append(row)
    report["problems"] = problems
    return report


def summary_table(report):
    lines = ["| case | layer | bytes | mode | verdict | work | Native p50 / p95 / p99 (µs) | "
             "Wasm p50 / p95 / p99 (µs) | Native MB/s | Native RSS (KiB) | Ir |",
             "|---|---|---:|---|---|---:|---|---|---:|---:|---:|"]

    def q(t):
        return " / ".join(f"{t[k] / 1000:.2f}" for k in ("p50_ns", "p95_ns", "p99_ns"))

    for row in report["cases"]:
        for mode, m in row["modes"].items():
            n, w = m["native"], m["wasm"]
            rate = n["bytes_per_s_at_p50"]
            cells = [row["name"], row["layer"], row["bytes"], mode, m["verdict"], m["work"], q(n), q(w),
                     f"{rate / 1e6:.1f}" if rate else "N/A",
                     n["peak_rss_kib"] if n["peak_rss_kib"] is not None else "N/A",
                     n.get("instructions", "N/A")]
            lines.append("| " + " | ".join(str(c) for c in cells) + " |")
    return "\n".join(lines)


# -------------------------------------------------------------- self-test

def self_test():
    checks = 0
    # Nearest rank: p50 of 1..100 is 50, p95 is 95, p99 is 99; one observation is every quantile.
    data = list(range(1, 101))
    assert (quantile(data, 0.5), quantile(data, 0.95), quantile(data, 0.99)) == (50, 95, 99)
    assert quantile([7], 0.99) == 7 and quantile([3, 1, 2], 0.5) == 2
    try:
        quantile([], 0.5)
        raise AssertionError("empty quantile accepted")
    except ValueError:
        pass
    # A single slow call shows in p99 but not in p50 (quantiles over single calls).
    t = timing_summary([100] * 99 + [10_000], 1000, True)
    assert (t["p50_ns"], t["p99_ns"], t["max_ns"]) == (100, 100, 10_000)
    t = timing_summary([100] * 98 + [10_000] * 2, 1000, True)
    assert t["p99_ns"] == 10_000 and t["bytes_per_s_at_p50"] == 1e10
    assert timing_summary([100], 1000, False)["bytes_per_s_at_p50"] is None
    checks += 4
    # Verdicts: a limit is never counted as a fast accept or reject.
    base = {"end": 5, "error": "none", "work": 9, "max_pos": 5, "truncated": False,
            "ast_words": 0, "ast_sha256_le": "x"}
    assert verdict(base, 5) == "accept" and verdict({**base, "end": -1}, 5) == "reject"
    assert verdict({**base, "end": -1, "error": "work_budget"}, 5) == "limit:work_budget"
    case = {"name": "c", "expected": {"parse": "accept"}}
    assert compare(case, 5, "parse", base, dict(base)) == []
    assert len(compare(case, 5, "parse", base, {**base, "work": 10})) == 1  # work differs
    assert len(compare(case, 5, "parse", base, {**base, "ast_sha256_le": "y"})) == 1
    assert len(compare(case, 5, "parse", {**base, "end": 4}, {**base, "end": 4})) == 1  # verdict
    assert len(compare({"name": "c"}, 5, "parse", base, dict(base))) == 1  # nothing pinned
    checks += 5
    # Corpus: a changed recipe no longer matches its pin; recipes build what they say.
    value = build_case({"recipe": "repeat", "unit": "ab", "count": 3, "separator": " ",
                        "prefix": "<", "suffix": ">"})
    assert value == b"<ab ab ab>"
    entries = corpus_entries()
    assert check_corpus(entries) == [], check_corpus(entries)
    tampered = json.loads(json.dumps(entries))
    tampered["cases"][0]["sha256"] = "0" * 64
    assert len(check_corpus(tampered)) == 1
    layers = {c["layer"] for c in entries["cases"]}
    assert layers == {"representative", "adversarial"}, layers
    checks += 4
    print(f"regression bench self-test: {checks} checks OK, "
          f"corpus {len(entries['cases'])} cases pinned")


def main():
    parser = argparse.ArgumentParser(description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--report", type=pathlib.Path, help="write the JSON report here")
    parser.add_argument("--quick", action="store_true", help=f"{QUICK['calls']} calls per case")
    parser.add_argument("--instructions", action="store_true", help="Callgrind Ir (valgrind)")
    parser.add_argument("--update-corpus", action="store_true")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return 0
    data = corpus_entries()
    if args.update_corpus:
        for case in data["cases"]:
            value = build_case(case)
            case["bytes"], case["sha256"] = len(value), hashlib.sha256(value).hexdigest()
    report = measure(data, QUICK if args.quick else FULL, args.instructions, args.update_corpus)
    if args.update_corpus and not report["problems"]:
        CORPUS.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8",
                          newline="\n")
        print(f"wrote {CORPUS.relative_to(ROOT)}")
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(summary_table(report))
    print(f"wasm bytes: {report['wasm_bytes']}")
    for problem in report["problems"]:
        print(problem, file=sys.stderr)
    return 1 if report["problems"] else 0


if __name__ == "__main__":
    sys.exit(main())
