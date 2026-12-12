"""Versioned measurement provenance. Host binding is local evidence, not attestation."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import secrets
import subprocess
import tempfile
from datetime import datetime, timezone

from bench_parser import ROOT, command

FILES = ("Cargo.toml", "Cargo.lock", "scripts/bench_parser.py",
         "scripts/bench_memo_frontier.py", "scripts/memo_measurement_provenance.py",
         "scripts/parser_bench/native.rs", "scripts/parser_bench/wasm.mjs",
         "scripts/parser_bench/native_instructions.rs", "scripts/bench_memo_instructions.py",
         "scripts/summarize_memo_frontier.py", "scripts/pareto_admission.py")
BUILD = {
    "cargo": ["cargo", "+stable", "build", "--release", "--locked", "--target-dir", "target"],
    "network": "offline",
    "timing_target_dir": "target",
    "native_example": "whole_parser", "counter_example": "memo_instructions",
    "wasm": ["--target", "wasm32-unknown-unknown", "--lib"],
    "wasm_runtime": ["node", "--no-liftoff"],
}
# Refuse overrides rather than publish potentially sensitive environment values.
OVERRIDES = ("RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "RUSTC", "RUSTC_WRAPPER",
             "RUSTC_WORKSPACE_WRAPPER", "RUSTUP_TOOLCHAIN", "CARGO_BUILD_TARGET",
             "CARGO_BUILD_RUSTFLAGS", "CARGO_BUILD_RUSTC", "CARGO_BUILD_RUSTC_WRAPPER",
             "CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER", "CARGO_TARGET_DIR")


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def digest(obj):
    return sha(json.dumps(obj, sort_keys=True).encode())


def timestamp():
    return datetime.now(timezone.utc).isoformat()


def capture(revision, cpu, nonce=None):
    if nonce is None:
        nonce = secrets.token_hex(16)
    if not isinstance(nonce, str) or not re.fullmatch(r"[0-9a-f]{32}", nonce):
        raise ValueError("invalid session nonce")
    if cpu not in os.sched_getaffinity(0):
        raise ValueError("CPU unavailable")
    overrides = [key for key in os.environ if os.environ[key] and
                 (key in OVERRIDES or key.startswith(("CARGO_PROFILE_", "CARGO_TARGET_")))]
    if overrides:
        raise ValueError("unsupported build overrides: " + ", ".join(sorted(overrides)))
    if os.environ.get("CARGO_NET_OFFLINE", "").lower() != "true":
        raise ValueError("set CARGO_NET_OFFLINE=true for the controlled experiment")
    if Path(tempfile.gettempdir()).resolve() != Path("/tmp"):
        raise ValueError("controlled build requires /tmp")
    # Cargo config can change codegen outside the revision. Record content hashes
    # only, and reject configs in the archive's ancestor path (temporary builds).
    config = {}
    home = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
    for name in ("config", "config.toml"):
        p = home / name
        config[name] = sha(p.read_bytes()) if p.is_file() else None
        if config[name] is not None:
            raise ValueError("external Cargo config is not allowed for the controlled experiment")
    for parent in (Path("/tmp"), Path("/")):
        for name in ("config", "config.toml"):
            if (parent / ".cargo" / name).exists():
                raise ValueError("unexpected ancestor Cargo config")
    for name in (".cargo/config", ".cargo/config.toml"):
        present = subprocess.run(["git", "cat-file", "-e", revision + ":" + name],
                                 cwd=ROOT, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        if present.returncode == 0:
            raise ValueError("repository Cargo config needs a new reviewed build recipe")
    files = {}
    for name in FILES:
        expected = subprocess.check_output(["git", "show", revision + ":" + name], cwd=ROOT)
        if (ROOT / name).read_bytes() != expected:
            raise ValueError("dirty or mismatched measurement file: " + name)
        files[name] = sha(expected)
    # Never export raw machine/boot identifiers. Salt the binding per experiment,
    # including boot ID to reject a different boot/session even on the same host.
    machine = Path("/etc/machine-id").read_bytes().strip()
    boot = Path("/proc/sys/kernel/random/boot_id").read_bytes().strip()
    if not machine or not boot:
        raise ValueError("missing host binding")
    cpuinfo = Path("/proc/cpuinfo").read_text()
    blocks = [dict(line.split(":", 1) for line in block.splitlines() if ":" in line)
              for block in cpuinfo.split("\n\n") if block.strip()]
    fields = [{k.strip(): v.strip() for k, v in block.items()} for block in blocks]
    selected = next((f for f in fields if f.get("processor") == str(cpu)), None)
    if selected is None or not selected.get("model name"):
        raise ValueError("missing CPU model")
    return {
        "schema": 2, "nonce": nonce,
        "host_binding": sha(nonce.encode() + b"\0" + machine + b"\0" + boot),
        "platform": platform.platform(), "architecture": platform.machine(),
        "cpu_model": selected["model name"], "cpu": cpu,
        "cpu_flags_sha256": sha(selected.get("flags", "").encode()),
        "rust": command("rustc", "+stable", "-vV"),
        "cargo": command("cargo", "+stable", "--version"),
        "node": command("node", "--version"),
        "python": platform.python_version(), "build": BUILD,
        "cargo_config_sha256": config, "files": files,
    }


def validate_provenance(record):
    required = {"schema", "nonce", "host_binding", "platform", "architecture", "cpu_model",
                "cpu", "cpu_flags_sha256", "rust", "cargo", "node", "python", "build",
                "cargo_config_sha256", "files"}
    if not isinstance(record, dict) or set(record) != required or record["schema"] != 2:
        raise ValueError("missing or invalid v2 provenance")
    for key in ("host_binding", "cpu_flags_sha256"):
        if not isinstance(record[key], str) or not re.fullmatch(r"[0-9a-f]{64}", record[key]):
            raise ValueError("invalid provenance hash: " + key)
    if not isinstance(record["nonce"], str) or not re.fullmatch(r"[0-9a-f]{32}", record["nonce"]):
        raise ValueError("invalid nonce")
    if type(record["cpu"]) is not int or record["cpu"] < 0 or record["build"] != BUILD:
        raise ValueError("invalid CPU or build recipe")
    if set(record["files"]) != set(FILES) or any(
        not isinstance(x, str) or not re.fullmatch(r"[0-9a-f]{64}", x)
        for x in record["files"].values()
    ):
        raise ValueError("invalid file inventory")
    for k in ("platform", "architecture", "cpu_model", "rust", "cargo", "node", "python"):
        if not isinstance(record[k], str) or not record[k]:
            raise ValueError("missing " + k)
    if set(record["cargo_config_sha256"]) != {"config", "config.toml"} or any(
        x is not None and (not isinstance(x, str) or not re.fullmatch(r"[0-9a-f]{64}", x))
        for x in record["cargo_config_sha256"].values()
    ):
        raise ValueError("invalid Cargo config inventory")


def require_same(expected, actual):
    validate_provenance(expected)
    validate_provenance(actual)
    if expected != actual:
        raise ValueError("measurement provenance mismatch: " +
                         ", ".join(k for k in expected if expected[k] != actual[k]))
