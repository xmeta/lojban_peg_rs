#!/usr/bin/env python3
"""Measure original wasm32 opcode execution and linker linear stack usage."""
import argparse
import hashlib
import json
import math
import os
from pathlib import Path
import statistics
import subprocess
import tempfile
from datetime import datetime, timezone

from bench_parser import ROOT, command
from bench_memo_frontier import cases, LAYOUTS
from wasm_stack_access_probe import instrument_access as instrument

SOURCES = ("scripts/bench_wasm_stack_access.py", "scripts/wasm_resource_probe.py",
           "scripts/wasm_stack_access_probe.py",
           "scripts/parser_bench/wasm_stack_access.mjs", "scripts/bench_memo_frontier.py",
           "scripts/bench_parser.py", "Cargo.toml", "Cargo.lock")
BUILD = ["cargo", "+stable", "build", "--release", "--locked", "--lib",
         "--target", "wasm32-unknown-unknown", "--target-dir", "target"]
WITNESS = ["cargo", "+stable", "rustc", "--release", "--locked", "--lib",
           "--target", "wasm32-unknown-unknown", "--target-dir", "witness"]
LINK = ["--", "-C", "link-arg=--export=__stack_pointer"]


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def aggregate(report):
    rows = report["layouts"]
    if set(rows) != set(LAYOUTS):
        raise ValueError("missing layout")
    reference = rows["default"]["result"]["rows"]
    expected = [(n, r, mode, b.hex()) for n, r, b in cases()
                for mode in ("parse", "ast")]
    if [(r["case"], r["rule"], r["mode"], r["input_hex"]) for r in reference] != expected:
        raise ValueError("wrong corpus")
    results = {}
    for name in LAYOUTS:
        data = rows[name]["result"]
        if (data["memo_bytes"] != (32768 if name == "default" else 24576)
                or data["memory_bytes"] <= 0 or data["stack_top"] <= 0
                or len(data["rows"]) != len(reference)):
            raise ValueError("invalid resource metadata")
        values = {"parse": [], "ast": []}
        peak = {"parse": 0, "ast": 0}
        for row, ref in zip(data["rows"], reference):
            if any(row[k] != ref[k] for k in ("case", "rule", "mode", "input_hex")):
                raise ValueError("row mismatch")
            if len(row["runs"]) != 3 or len(ref["runs"]) != 3:
                raise ValueError("missing replay")
            for run, baseline in zip(row["runs"], ref["runs"]):
                if run["semantic"] != baseline["semantic"]:
                    raise ValueError("cross-layout semantic mismatch")
                if any(type(run[k]) is not int for k in ("instructions", "linear_stack_bytes")):
                    raise ValueError("invalid resource type")
                if run["instructions"] <= 0 or not 0 <= run["linear_stack_bytes"] <= data["stack_top"]:
                    raise ValueError("invalid resource value")
                if row["case"] == "word-valid" and not run["semantic"]["accepted"]:
                    raise ValueError("positive word rejected")
                if row["case"] == "word-invalid" and run["semantic"]["accepted"]:
                    raise ValueError("negative word accepted")
            # Same long-lived request history, three calls per row. Preserve
            # generation-dependent variation, use worst stack and median count.
            ratio = statistics.median(r["instructions"] for r in row["runs"]) / statistics.median(
                r["instructions"] for r in ref["runs"])
            values[row["mode"]].append(ratio)
            peak[row["mode"]] = max(peak[row["mode"]], *(r["linear_stack_bytes"] for r in row["runs"]))
        results[name] = {"memo_bytes": data["memo_bytes"], "linear_memory_bytes": data["memory_bytes"],
                         "linear_stack_peak_bytes": peak,
                         "instruction_geomean_ratio": {m: math.exp(statistics.mean(map(math.log, v))) for m, v in values.items()},
                         "instruction_worst_ratio": {m: max(v) for m, v in values.items()}}
    return {"rows": len(reference), "semantic_resource_calls": len(reference)*3*len(LAYOUTS),
            "layouts": results, "formal_admission": "hold"}


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--revision", required=True)
    p.add_argument("--report", type=Path, required=True)
    args = p.parse_args()
    rev = command("git", "rev-parse", "--verify", args.revision + "^{commit}")
    if rev != command("git", "rev-parse", "HEAD"):
        raise ValueError("checkout exact revision")
    if os.environ.get("CARGO_NET_OFFLINE") != "true":
        raise ValueError("set CARGO_NET_OFFLINE=true")
    for key in os.environ:
        if os.environ[key] and (key in ("RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "RUSTC", "RUSTC_WRAPPER",
                                      "CARGO_BUILD_TARGET", "CARGO_BUILD_RUSTFLAGS", "CARGO_TARGET_DIR")
                                or key.startswith(("CARGO_PROFILE_", "CARGO_TARGET_"))):
            raise ValueError("unsupported build override: " + key)
    files = {}
    for path in SOURCES:
        raw = subprocess.check_output(["git", "show", rev + ":" + path], cwd=ROOT)
        if raw != (ROOT/path).read_bytes():
            raise ValueError("dirty source: " + path)
        files[path] = sha(raw)
    report = {"schema": 2, "revision": rev, "files": files,
              "rust": command("rustc", "+stable", "-vV"), "node": command("node", "--version"),
              "build": BUILD, "witness": WITNESS, "link": LINK,
              "started_at": datetime.now(timezone.utc).isoformat(),
              "limitations": ["instrumented dynamic original opcode count excludes else/end",
                              "observed global SP displacement and actual linear accesses below stack top; engine stack not measured",
                              "finite corpus; not worst-case proof; no timing or statistical claim"],
              "layouts": {}}
    requests = [{"case": n, "rule": r, "input_hex": b.hex(), "mode": mode}
                for n, r, b in cases() for mode in ("parse", "ast")]
    with tempfile.TemporaryDirectory() as tmp:
        for name, feat in LAYOUTS.items():
            folder = Path(tmp, name)
            folder.mkdir()
            archive = folder/"source.tar"
            subprocess.run(["git", "archive", "-o", archive, rev], cwd=ROOT, check=True)
            subprocess.run(["tar", "-xf", archive], cwd=folder, check=True)
            features = ["--features", feat] if feat else []
            subprocess.run(BUILD+features, cwd=folder, check=True)
            subprocess.run(WITNESS+features+LINK, cwd=folder, check=True)
            suffix = Path("wasm32-unknown-unknown/release/lojban_peg_rs.wasm")
            original, witness = folder/"target"/suffix, folder/"witness"/suffix
            raw, proof = original.read_bytes(), witness.read_bytes()
            probe, top = instrument(raw, proof)
            target = folder/"probe.wasm"
            target.write_bytes(probe)
            result = json.loads(subprocess.check_output(
                ["node", "--no-liftoff", ROOT/"scripts/parser_bench/wasm_stack_access.mjs",
                 original, target, str(top)], input=json.dumps(requests).encode(), timeout=180))
            report["layouts"][name] = {"features": feat, "original_sha256": sha(raw),
                                       "witness_sha256": sha(proof), "probe_sha256": sha(probe),
                                       "original_bytes": len(raw), "probe_bytes": len(probe),
                                       "result": result}
            print(name, len(result["rows"]), flush=True)
    report["summary"] = aggregate(report)
    for name, item in report["layouts"].items():
        summary = report["summary"]["layouts"][name]
        for field in ("stack_region_access_bytes", "combined_stack_region_bytes"):
            summary[field + "_max"] = {
                mode: max(run[field] for row in item["result"]["rows"] if row["mode"] == mode
                          for run in row["runs"]) for mode in ("parse", "ast")}
        for row in item["result"]["rows"]:
            for run in row["runs"]:
                access, combined, sp = (run[field] for field in
                    ("stack_region_access_bytes", "combined_stack_region_bytes", "linear_stack_bytes"))
                if not 0 <= access <= item["result"]["stack_top"] or combined != max(access, sp):
                    raise ValueError("invalid stack access summary")
    report["finished_at"] = datetime.now(timezone.utc).isoformat()
    args.report.write_text(json.dumps(report, indent=2)+"\n")
    print(json.dumps(report["summary"], indent=2))
    print("SHA256", sha(args.report.read_bytes()))


if __name__ == "__main__":
    main()
