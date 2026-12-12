#!/usr/bin/env python3
"""Native CI for the direct, nonpublishing Cargo recognition package."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile

from build_experimental_variants import ROOT, command, host_target, smoke
from verify_experimental_variants import verify_files

PACKAGE = ROOT / "experiments/recognition-cli/Cargo.toml"
PROFILES = (("12k", []), ("6k", ["--features", "memo-6k"]), ("3k", ["--features", "memo-3k"]),
            ("1536", ["--features", "memo-1536"]), ("768", ["--features", "memo-768"]),
            ("hash-high-diagnostic", ["--features", "memo-1536,memo-hash-high"]),
            ("hash-fold-diagnostic", ["--features", "memo-1536,memo-hash-fold"]),
            ("key-clear-diagnostic", ["--features", "memo-key-clear"]),
            ("key-bitmap-diagnostic", ["--features", "memo-key-bitmap"]),
            ("key-epoch-diagnostic", ["--features", "memo-key-epoch"]))


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--target", required=True)
    p.add_argument("--manifest", type=Path, required=True)
    a = p.parse_args()
    if os.environ.get("CARGO_NET_OFFLINE") != "true":
        raise ValueError("offline required")
    if a.target != host_target(command("rustc", "+stable", "-vV")):
        raise ValueError("native target mismatch")
    manifest = json.loads(a.manifest.read_bytes())
    verify_files(manifest, a.manifest.parent)
    if manifest["target"] != a.target or manifest["revision"] != command("git", "rev-parse", "HEAD"):
        raise ValueError("wrong same-checkout pilot manifest")
    expected = manifest["artifacts"]["recognition"]["smoke"]
    suffix = ".exe" if os.name == "nt" else ""
    def recipe(verb, target_dir):
        return ["cargo", "+stable", verb, "--manifest-path", str(PACKAGE),
                "--locked", "--offline", "--target", a.target, "--target-dir", str(target_dir)]
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp)
        for name, features in PROFILES:
            target_dir = folder / name
            subprocess.run(recipe("build", target_dir) + ["--release", "--bin", "lojban-parse-recognition", *features],
                           cwd=ROOT, check=True)
            subprocess.run(recipe("test", target_dir) + ["--release", "--test", "differential", *features],
                           cwd=ROOT, check=True)
            if name in ("key-clear-diagnostic", "key-bitmap-diagnostic", "key-epoch-diagnostic"):
                subprocess.run(recipe("test", target_dir) + ["--release", "--test", "compact_key", *features],
                               cwd=ROOT, check=True)
            if name in ("12k", "key-bitmap-diagnostic", "key-epoch-diagnostic"):
                subprocess.run(recipe("test", target_dir) + ["--release", "--test", "boundaries", *features, "--", "--test-threads=1"],
                               cwd=ROOT, check=True)
            exe = target_dir / a.target / "release" / ("lojban-parse-recognition" + suffix)
            if smoke(exe, True) != expected:
                raise ValueError("CLI smoke differs: " + name)
            print("Direct Cargo profile", name, "CLI bytes", exe.stat().st_size, "HOLD", flush=True)
        for features, diagnostic in [
            (["--features", "memo-6k,memo-3k"], "recognition memo capacity features are mutually exclusive"),
            (["--features", "memo-768,memo-zero"], "recognition memo capacity features are mutually exclusive"),
            (["--features", "memo-hash-high"], "experimental memo hash requires exactly one hash and memo-1536"),
            (["--features", "memo-1536,memo-hash-high,memo-hash-fold"], "experimental memo hash requires exactly one hash and memo-1536"),
            (["--features", "memo-zero,memo-trace"], "memo trace requires a nonzero direct-mapped cache"),
            (["--features", "memo-two-choice"], "experimental memo policy requires memo-1536 and no other policy or trace"),
            (["--features", "memo-1536,memo-two-choice,memo-skip-stream"], "experimental memo policy requires memo-1536 and no other policy or trace"),
            (["--features", "memo-1536,memo-skip-stream,memo-trace"], "experimental memo policy requires memo-1536 and no other policy or trace"),
            (["--features", "memo-key-clear,memo-key-bitmap"], "compact key requires 1024 slots and exactly one key policy without other diagnostics"),
            (["--features", "memo-6k,memo-key-bitmap"], "compact key requires 1024 slots and exactly one key policy without other diagnostics"),
            (["--features", "memo-key-clear,memo-trace"], "compact key requires 1024 slots and exactly one key policy without other diagnostics"),
            (["--features", "memo-key-epoch,memo-key-bitmap"], "compact key requires 1024 slots and exactly one key policy without other diagnostics"),
            (["--features", "memo-3k,memo-key-epoch"], "compact key requires 1024 slots and exactly one key policy without other diagnostics"),
            (["--no-default-features"], "the recognition experiment requires its default features"),
        ]:
            bad = subprocess.run(recipe("check", folder / "negative") + features,
                                 cwd=ROOT, capture_output=True, text=True)
            if bad.returncode == 0 or diagnostic not in bad.stderr:
                raise ValueError("missing expected configuration refusal: " + bad.stderr)
        print("Direct Cargo recognition: all profiles and negative controls passed; HOLD", flush=True)


if __name__ == "__main__":
    main()
