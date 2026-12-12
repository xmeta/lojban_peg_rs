"""Compare production LojbanText parsing at two Git revisions (native and Wasm).

Requires Git history, stable Rust with wasm32-unknown-unknown, Node.js and tar.
"""
import argparse
import hashlib
import json
import pathlib
import platform
import shutil
import statistics
import struct
import subprocess
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[1]
RUNNERS = ROOT / "scripts/parser_bench"
BASE = "fc063c88c2fda00fd54b7dba38da093c31ff3961"
BATCH = 8
SAMPLES = 10


def corpus():
    yield "sentence", b"mi klama le zarci"
    yield "saiy", b"mi saiy klama"
    yield "long-text", b" .i ".join([b"mi klama le zarci"] * 1024)
    for n in (8, 16, 32, 64):
        yield f"text-{n}", b" .i ".join([b"mi klama le zarci"] * n)
        yield f"near-misses-{n}", b"sai siu bui " * n + b"mi klama"


def build(directory, sha, features):
    archive = directory / "source.tar"
    subprocess.run(["git", "archive", "-o", archive, sha], check=True, cwd=ROOT)
    subprocess.run(["tar", "-xf", archive], check=True, cwd=directory)
    shutil.copyfile(RUNNERS / "native.rs", directory / "examples/whole_parser.rs")
    cargo = ["cargo", "+stable", "build", "--release", "--locked", "--target-dir", "target"]
    if features:
        cargo += ["--features", features]
    subprocess.run(cargo + ["--example", "whole_parser"], check=True, cwd=directory)
    subprocess.run(cargo + ["--target", "wasm32-unknown-unknown", "--lib"], check=True, cwd=directory)
    wasm = directory / "target/wasm32-unknown-unknown/release/lojban_peg_rs.wasm"
    return {
        "native": [directory / "target/release/examples/whole_parser"],
        "wasm": ["node", "--no-liftoff", str(RUNNERS / "wasm.mjs"), wasm],
    }, wasm.stat().st_size


def command(*args):
    return subprocess.check_output(args, cwd=ROOT, text=True).strip()


def measure(cmd, mode, data):
    output = subprocess.check_output(cmd + [mode, str(BATCH), str(SAMPLES)], input=data)
    result = json.loads(output)
    times = [ns / BATCH for ns in result.pop("elapsed_ns")]
    q1, _, q3 = statistics.quantiles(times, method="inclusive")
    timing = {"samples_ns": times, "median_ns": statistics.median(times), "iqr_ns": q3 - q1}
    return result, timing


def summarize(result, input_bytes):
    words = result["ast"]
    digest = hashlib.sha256(struct.pack(f"<{len(words)}I", *words)).hexdigest()
    return {**result, "accepted": result["end"] == input_bytes and result["error"] == 0,
            "ast": {"words": len(words), "sha256_le": digest}}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", default=BASE)
    parser.add_argument("--candidate", default="HEAD")
    parser.add_argument("--report", required=True, type=pathlib.Path)
    parser.add_argument("--baseline-features", default="")
    parser.add_argument("--candidate-features", default="")
    parser.add_argument("--require-identical", action="store_true")
    args = parser.parse_args()
    refs = {"baseline": args.baseline, "candidate": args.candidate}
    features = {"baseline": args.baseline_features, "candidate": args.candidate_features}
    shas = {v: command("git", "rev-parse", "--verify", f"{ref}^{{commit}}") for v, ref in refs.items()}
    report = {
        "revisions": shas, "features": features,
        "platform": platform.platform(), "architecture": platform.machine(),
        "rust": command("rustc", "+stable", "-vV"), "node": command("node", "--version"),
        "batch": BATCH, "samples": SAMPLES, "warmup_batches": 3, "wasm_bytes": {}, "cases": [],
    }
    with tempfile.TemporaryDirectory() as tmp:
        runners = {}
        for version, sha in shas.items():
            directory = pathlib.Path(tmp, version)
            directory.mkdir()
            runners[version], report["wasm_bytes"][version] = build(directory, sha, features[version])
        for i, (name, data) in enumerate(corpus()):
            for mode in ("parse", "ast"):
                row = {"case": name, "bytes": len(data), "mode": mode, "runs": {}}
                semantics = {}
                # Alternate which revision runs first to reduce order effects.
                versions = list(shas) if i % 2 == 0 else list(reversed(shas))
                for version in versions:
                    row["runs"][version] = {}
                    for target, cmd in runners[version].items():
                        result, timing = measure(cmd, mode, data)
                        memory = {k: result.pop(k) for k in ("memo_bytes", "memory_bytes", "parser_bytes") if k in result}
                        row["runs"][version][target] = {**timing, **memory}
                        if target == "native":
                            semantics[version] = result
                        elif semantics[version] != result:
                            raise ValueError(f"native/Wasm disagreement: {version} {name} {mode}")
                    row[version] = summarize(semantics[version], len(data))
                row["differences"] = [k for k in semantics["baseline"]
                                      if semantics["baseline"][k] != semantics["candidate"][k]]
                report["cases"].append(row)
    args.report.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    if args.require_identical and any(row["differences"] for row in report["cases"]):
        raise SystemExit("baseline/candidate semantic differences; inspect report")


if __name__ == "__main__":
    main()
