#!/usr/bin/env python3
"""CI-only Rust generator parity and native CLI checks; not release admission."""
import argparse
import json
import hashlib
import os
from pathlib import Path
import subprocess
import tempfile

from build_experimental_variants import ROOT, PATHS, transform, recognition_cli, smoke, host_target, command
from verify_experimental_variants import verify_files


def verify_stage(stage):
    def blob(path):
        return subprocess.check_output(["git", "show", "HEAD:" + path], cwd=ROOT)
    paths = command("git", "ls-tree", "-r", "--name-only", "HEAD", "--", "src", "Cargo.toml", "Cargo.lock").splitlines()
    expected = {p: blob(p) for p in paths}
    expected.update(transform({p: expected[p] for p in PATHS}))
    expected["src/main.rs"] = recognition_cli(expected["src/main.rs"])
    actual = {p.relative_to(stage).as_posix(): p.read_bytes()
              for p in stage.rglob("*") if p.is_file()}
    if set(actual) != set(expected):
        raise ValueError("staged source inventory mismatch")
    for p, data in expected.items():
        if actual[p] != data:
            raise ValueError("staged source differs: " + p)
    print("Rust/Python generated source parity:", len(expected), "files", flush=True)
    return {p: hashlib.sha256(data).hexdigest() for p, data in expected.items()}


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--manifest", type=Path, required=True, help="trusted local pilot manifest")
    p.add_argument("--target", required=True)
    p.add_argument("--report", type=Path, help="optional local evidence JSON; must be new")
    a = p.parse_args()
    if a.target != host_target(command("rustc", "+stable", "-vV")):
        raise ValueError("native target mismatch")
    if os.environ.get("CARGO_NET_OFFLINE") != "true":
        raise ValueError("offline required")
    manifest_bytes = a.manifest.read_bytes()
    manifest = json.loads(manifest_bytes)
    if manifest["target"] != a.target or manifest["status"] != "HOLD":
        raise ValueError("wrong baseline manifest")
    verify_files(manifest, a.manifest.parent)
    baseline_info = manifest["artifacts"]["recognition"]
    baseline = a.manifest.parent / baseline_info["filename"]
    suffix = ".exe" if os.name == "nt" else ""
    for path in ("scripts/recognition_codegen.rs", "scripts/check_rust_recognition_codegen.py"):
        if (ROOT / path).read_bytes() != subprocess.check_output(["git", "show", "HEAD:" + path], cwd=ROOT):
            raise ValueError("dirty generator/checker: " + path)
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp)
        test = folder / ("generator-tests" + suffix)
        generator = folder / ("recognition-codegen" + suffix)
        source = ROOT / "scripts/recognition_codegen.rs"
        rustc = ["rustc", "+stable", "--edition", "2021", "-D", "warnings", source]
        subprocess.run(rustc + ["--test", "-o", test], cwd=ROOT, check=True)
        subprocess.run([test], check=True)
        subprocess.run(rustc + ["-o", generator], cwd=ROOT, check=True)
        stage = folder / "staged"
        subprocess.run([generator, ROOT, stage], check=True)
        source_hashes = verify_stage(stage)
        if source_hashes != baseline_info["source_sha256"]:
            raise ValueError("baseline source differs from current generated source")
        # A second invocation must reject an existing destination and leave it intact.
        p = subprocess.run([generator, ROOT, stage], capture_output=True)
        if p.returncode == 0:
            raise ValueError("existing destination was accepted")
        verify_stage(stage)
        build = ["cargo", "+stable", "build", "--release", "--locked", "--offline",
                 "--bin", "lojban-parse", "--target-dir", "target", "--target", a.target,
                 "--features", "compact-memo-half,selective-memo-rafsi"]
        subprocess.run(build, cwd=stage, check=True)
        exe = stage / "target" / a.target / "release" / ("lojban-parse" + suffix)
        checks = smoke(exe, True)
        if checks != smoke(baseline.resolve(), True):
            raise ValueError("Rust-generated CLI differs from previous generator")
        report = {
            "schema": 1, "status": "HOLD", "official_release": False,
            "revision": command("git", "rev-parse", "HEAD"),
            "target": a.target, "rustc": command("rustc", "+stable", "-vV"),
            "cargo": command("cargo", "+stable", "--version"),
            "generator_source_sha256": hashlib.sha256(source.read_bytes()).hexdigest(),
            "generator_executable_sha256": hashlib.sha256(generator.read_bytes()).hexdigest(),
            "baseline_manifest_sha256": hashlib.sha256(manifest_bytes).hexdigest(),
            "baseline_revision": manifest["revision"], "baseline_binary_sha256": baseline_info["sha256"],
            "staged_source_sha256": source_hashes, "build": build,
            "unit_tests_passed": True, "existing_output_rejected": True,
            "binary_bytes": exe.stat().st_size,
            "binary_sha256": hashlib.sha256(exe.read_bytes()).hexdigest(), "smoke": checks,
        }
        if a.report:
            with a.report.open("x", encoding="utf-8", newline="\n") as f:
                json.dump(report, f, indent=2, sort_keys=True)
                f.write("\n")
        print("Rust-generated recognition CLI verified:", exe.stat().st_size, "bytes; HOLD", flush=True)


if __name__ == "__main__":
    main()

