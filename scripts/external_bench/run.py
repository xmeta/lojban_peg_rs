#!/usr/bin/env python3
"""Native AST API comparison. Linux-only, no production dependency changes."""
import argparse
from collections import Counter
from datetime import datetime, timezone
import hashlib
import json
import math
import os
from pathlib import Path
import random
import resource
import signal
import shutil
import statistics
import subprocess
import tempfile
import time
import tomllib

ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).resolve().parent
NAMES = ("peg", "jbotci", "gencmu")
STATUSES = {
    "accept", "accept-warnings", "reject", "partial", "ast-truncated",
    "limit", "ambiguous", "reported-error", "unsupported", "engine-error",
}
PROFILE = {
    "CARGO_PROFILE_RELEASE_OPT_LEVEL": "3",
    "CARGO_PROFILE_RELEASE_LTO": "false",
    "CARGO_PROFILE_RELEASE_CODEGEN_UNITS": "16",
    "CARGO_PROFILE_RELEASE_STRIP": "true",
    "CARGO_PROFILE_RELEASE_DEBUG": "0",
    "CARGO_PROFILE_RELEASE_INCREMENTAL": "false",
    "CARGO_BUILD_JOBS": "2",
}


def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def load_json(path):
    return json.loads(Path(path).read_text(encoding="utf-8"))


def write_json(path, obj):
    Path(path).write_text(json.dumps(obj, ensure_ascii=False, indent=2,
                                    allow_nan=False) + "\n", encoding="utf-8")


def run(cmd, cwd=None, env=None):
    print("+", " ".join(map(str, cmd)), flush=True)
    subprocess.run(cmd, cwd=cwd, env=env, check=True)


def capture(cmd, cwd=None):
    return subprocess.check_output(cmd, cwd=cwd, text=True).strip()


def checkout(src, revision, dest):
    run(["git", "init", "-q", str(dest)])
    run(["git", "fetch", "--no-tags", "--depth=1", str(src), revision], dest)
    run(["git", "checkout", "--detach", "FETCH_HEAD"], dest)
    if capture(["git", "rev-parse", "HEAD"], dest) != revision:
        raise ValueError("checkout revision mismatch")


def registry_entries(lock):
    return {(p['name'], p['version'], p['source'], p.get('checksum'))
            for p in tomllib.loads(Path(lock).read_text())['package'] if 'source' in p}


def check_resolution(upstream_lock, harness_lock):
    """A new harness root may change lockfile shape, never dependency versions."""
    selected = registry_entries(harness_lock)
    pinned = registry_entries(upstream_lock) if upstream_lock.exists() else set()
    if not selected <= pinned:
        raise ValueError(f"dependency resolution drift: {selected - pinned}")


def fresh_output(path):
    """Do not let a failed run leave an old report looking like new evidence."""
    path.mkdir(parents=True, exist_ok=True)
    if any(path.iterdir()):
        raise ValueError(f"output directory must be empty: {path}")


def build(work, pins):
    revision = capture(["git", "rev-parse", "HEAD"], ROOT)
    if capture(["git", "status", "--porcelain", "--untracked-files=no"], ROOT):
        raise ValueError("tracked project files must be clean")
    tool = pins["toolchain"]
    cargo = ["cargo", "+" + tool]
    env = {k: v for k, v in os.environ.items()
           if not k.startswith(("CARGO_PROFILE_", "CARGO_BUILD_", "RUSTFLAGS",
                                "CARGO_ENCODED_RUSTFLAGS", "GH_TOKEN", "GITHUB_TOKEN"))}
    env.update(PROFILE)
    result = {}
    # Build the lightweight gencmu adapter before the expensive jbotci build,
    # so its independent build errors are not repeatedly masked by jbotci.
    for name in ("peg", "gencmu", "jbotci"):
        cfg = pins.get(name, {})
        rev = cfg.get("revision", revision)
        src = cfg.get("url", str(ROOT))
        checkout(src, rev, work / name)
        root = work / name
        crate = (root / "crates/jbotci-syntax" if name == "jbotci"
                 else root / "lib/rust" if name == "gencmu" else root)
        workspace = root if name == "jbotci" else crate
        # A separate Cargo workspace preserves upstream contract scanning and
        # lets Cargo resolve transitive Rust/native linkage for the adapter.
        adapter = HERE / (name + ".rs")
        lock = workspace / "Cargo.lock"
        if not lock.exists() and name != "gencmu":
            raise ValueError("missing upstream lockfile")
        target = work / ("target-" + name)
        harness = work / ("harness-" + name)
        harness.mkdir()
        (harness / "src").mkdir()
        shutil.copyfile(adapter, harness / "src/main.rs")
        shutil.copyfile(HERE / "common.rs", harness / "src/common.rs")
        dependencies = ({"jbotci-syntax": crate, "jbotci-morphology": root / "crates/jbotci-morphology"}
                        if name == "jbotci" else {"lojban_peg_rs" if name == "peg" else "gencmu": crate})
        manifest = ['[package]', 'name = "external_compare"', 'version = "0.0.0"',
                    'edition = "2021"', 'publish = false', '', '[workspace]', '', '[dependencies]']
        for package, path in dependencies.items():
            manifest.append(f'{package} = {{ path = {json.dumps(str(path))} }}')
        (harness / "Cargo.toml").write_text("\n".join(manifest) + "\n")
        harness_lock = harness / "Cargo.lock"
        if lock.exists():
            shutil.copyfile(lock, harness_lock)
        # Resolve the new root before building anything. Cargo may prune the
        # upstream workspace lock, but every external package must match it.
        metadata = json.loads(subprocess.check_output(
            cargo + ["metadata", "--format-version=1"], cwd=harness, env=env, text=True))
        check_resolution(lock, harness_lock)
        for package in metadata['packages']:
            if package['source'] is None:
                path = Path(package['manifest_path']).resolve()
                if not (path.is_relative_to(root.resolve()) or path.is_relative_to(harness.resolve())):
                    raise ValueError(f"unexpected path dependency: {path}")
        resolved_lock = sha(harness_lock)
        # Fail on public API/type errors before spending minutes on LLVM codegen.
        run(cargo + ["check", "--locked", "--release", "--target-dir", str(target)],
            harness, env)
        args = cargo + ["build", "--locked", "--release", "--target-dir", str(target),
                        "--message-format=json-render-diagnostics"]
        libraries = [package.replace('-', '_') for package in dependencies]
        print("+", " ".join(args), flush=True)
        messages = subprocess.check_output(args, cwd=harness, env=env, text=True)
        externs = {}
        for line in messages.splitlines():
            msg = json.loads(line)
            if msg.get("reason") == "compiler-artifact":
                lib = msg["target"]["name"]
                if lib in libraries:
                    for filename in msg["filenames"]:
                        if filename.endswith(".rlib"):
                            if lib in externs and externs[lib] != filename:
                                raise ValueError(f"ambiguous library artifact: {lib}")
                            externs[lib] = filename
            elif msg.get("reason") == "compiler-message":
                print(msg["message"].get("rendered") or "", end="", flush=True)
        if set(externs) != set(libraries):
            raise ValueError(f"missing library artifacts: {set(libraries) - set(externs)}")
        exe = target / "release/external_compare"
        if sha(harness_lock) != resolved_lock:
            raise ValueError("locked build changed harness lockfile")
        if capture(["git", "status", "--porcelain", "--untracked-files=no"], root):
            raise ValueError("upstream tracked source modified")
        result[name] = {
            "revision": rev, "source": "https://github.com/xmeta/lojban_peg_rs" if name == "peg" else src,
            "lock_sha256": resolved_lock,
            "upstream_lock_sha256": sha(lock) if lock.exists() else None,
            "binary_sha256": sha(exe),
            "binary_bytes": exe.stat().st_size, "path": str(exe),
            "adapter_sha256": sha(adapter),
            "library_sha256": {lib: sha(path) for lib, path in externs.items()},
            "license_sha256": sha(root / cfg["license"]) if cfg else None,
        }
    return result


def child_limits(cpu, mem):
    os.sched_setaffinity(0, {cpu})
    resource.setrlimit(resource.RLIMIT_AS, (mem, mem))
    stack = 64 * 1024 * 1024
    resource.setrlimit(resource.RLIMIT_STACK, (stack, stack))
    resource.setrlimit(resource.RLIMIT_CORE, (0, 0))


def validate_payload(obj, samples):
    if not isinstance(obj, dict) or set(obj) != {"status", "init_ns", "samples_ns"}:
        raise ValueError("invalid adapter response shape")
    if obj["status"] not in STATUSES:
        raise ValueError("invalid adapter status")
    t = obj["samples_ns"]
    if (type(obj["init_ns"]) is not int or obj["init_ns"] < 0
            or not isinstance(t, list) or len(t) != samples
            or any(type(x) is not int or x <= 0 for x in t)):
        raise ValueError("invalid timing samples")
    return obj


def measure(exe, data, warmups, samples, timeout, cpu, mem, tmp):
    # GNU time supplies per-child peak RSS, not the Python controller's RSS.
    rss_file = tmp / "rss.txt"
    rss_file.unlink(missing_ok=True)
    start = time.monotonic_ns()
    proc = subprocess.Popen(
        ["/usr/bin/time", "-f", "%M", "-o", str(rss_file), str(exe),
         str(warmups), str(samples)],
        stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
        start_new_session=True, preexec_fn=lambda: child_limits(cpu, mem),
        env={"PATH": "/usr/bin:/bin", "LANG": "C.UTF-8"},
    )
    try:
        out, err = proc.communicate(data, timeout=timeout)
    except subprocess.TimeoutExpired:
        try:
            os.killpg(proc.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        out, err = proc.communicate()
        return {"status": "timeout", "elapsed_ns": time.monotonic_ns() - start,
                "exit_code": proc.returncode, "stderr": err.decode(errors="replace")[-2000:]}
    elapsed = time.monotonic_ns() - start
    record = {"elapsed_ns": elapsed, "exit_code": proc.returncode}
    try:
        record["peak_rss_kib"] = int(rss_file.read_text().strip().splitlines()[-1])
    except (OSError, ValueError, IndexError):
        record["peak_rss_kib"] = None
    if proc.returncode:
        return dict(record, status="process-error", stderr=err.decode(errors="replace")[-2000:])
    try:
        return dict(record, **validate_payload(json.loads(out), samples))
    except (ValueError, TypeError, KeyError):
        return dict(record, status="protocol-error", stderr=err.decode(errors="replace")[-2000:])


def percentile(values, q):
    """Nearest rank, with sample count explicitly reported."""
    return sorted(values)[max(0, math.ceil(len(values) * q) - 1)]


def summary(rows):
    statuses = Counter(row["status"] for row in rows)
    # A crash/timeout/mismatch in any replicate prevents a success aggregate.
    if set(statuses) != {"accept"}:
        return {"statuses": dict(statuses), "timing": None}
    values = [x for row in rows for x in row["samples_ns"]]
    rss = [row.get("peak_rss_kib") for row in rows]
    return {
        "statuses": dict(statuses),
        "timing": {"n": len(values), "p50_ns": statistics.median(values),
                   "p95_ns": percentile(values, .95) if len(values) >= 20 else None,
                   "p99_ns": percentile(values, .99) if len(values) >= 100 else None,
                   "iqr_ns": percentile(values, .75) - percentile(values, .25)},
        "init_p50_ns": statistics.median(row["init_ns"] for row in rows),
        "peak_rss_kib": max(rss) if all(x is not None for x in rss) else None,
    }


def render_verified(raw):
    """Internal formatter. Public rendering must call report(), not this helper."""
    lines = [
        "# External parser benchmark (pilot, Native AST API)",
        "",
        "Generated from raw JSON. Working expectations are not a grammar oracle.",
        "Only cases annotated accept and accepted without warnings by every engine",
        "in every replicate enter the common-success timing table. AST schemas,",
        "diagnostics, allocations and grammar features differ; no claim of identical work.",
        "",
        "Measured: " + raw["environment"]["utc"],
        "",
        "| Implementation | Revision | Stripped harness bytes |",
        "|---|---|---:|",
    ]
    for name in NAMES:
        info = raw["implementations"][name]
        lines.append(f"| {name} | {info['revision']} | {info['binary_bytes']} |")
    lines += ["", "## Verdicts (all inputs, every replicate)", "",
              "| Case | Bytes | Working expectation | peg | jbotci | gencmu |",
              "|---|---:|---|---|---|---|"]
    for case in raw["cases"]:
        statuses = [" / ".join(f"{k}:{v}" for k, v in sorted(
            Counter(r["status"] for r in case["runs"][n]).items())) for n in NAMES]
        lines.append("| " + " | ".join([case["id"], str(case["bytes"]),
                                       case["expected"] or "unadjudicated", *statuses]) + " |")
    lines += ["", "## Common-success p50 latency", "",
              "| Case | peg µs | jbotci µs | gencmu µs | jbotci/peg | gencmu/peg |",
              "|---|---:|---:|---:|---:|---:|"]
    for case in raw["cases"]:
        stats = [summary(case["runs"][n]) for n in NAMES]
        if case["expected"] != "accept" or any(s["timing"] is None for s in stats):
            continue
        times = [s["timing"]["p50_ns"] for s in stats]
        lines.append(f"| {case['id']} | {times[0]/1000:.3f} | {times[1]/1000:.3f} | "
                     f"{times[2]/1000:.3f} | {times[1]/times[0]:.2f}× | {times[2]/times[0]:.2f}× |")
    lines += ["", "## Per-engine common-success detail", "",
              "Derived calls/s and MiB/s use inverse median latency, not batch throughput.",
              "RSS is whole-process peak including initialization; N/A means unavailable.", "",
              "| Case | Engine | n | p50 µs | p95 µs | p99 µs | IQR µs | Calls/s | MiB/s | Peak RSS KiB | Init p50 µs |",
              "|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|"]
    for case in raw["cases"]:
        stats = [summary(case["runs"][n]) for n in NAMES]
        if case["expected"] != "accept" or any(s["timing"] is None for s in stats):
            continue
        for name, s in zip(NAMES, stats):
            t = s["timing"]
            fmt = lambda value: "N/A" if value is None else f"{value/1000:.3f}"
            rate = 1e9 / t["p50_ns"]
            rss = s["peak_rss_kib"] if s["peak_rss_kib"] is not None else "N/A"
            lines.append(f"| {case['id']} | {name} | {t['n']} | {fmt(t['p50_ns'])} | "
                         f"{fmt(t['p95_ns'])} | {fmt(t['p99_ns'])} | {fmt(t['iqr_ns'])} | "
                         f"{rate:.1f} | {rate*case['bytes']/1048576:.3f} | {rss} | "
                         f"{fmt(s['init_p50_ns'])} |")
    lines += ["", "Raw JSON contains every individual timing, warm initialization,",
              "per-process peak RSS, verdict and environment. Timeout includes startup,",
              "warmups and all samples. CLI startup is not the warm API timing.",
              "The pilot corpus is not a representative accuracy or completeness claim.", ""]
    return "\n".join(lines)


def report(raw):
    from verify_artifact import verify
    verify(raw, raw['implementations']['peg']['revision'],
           raw['environment']['github_run_id'], fixed_ci=False)
    return render_verified(raw)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--output", type=Path, required=True)
    p.add_argument("--replicates", type=int, default=3)
    p.add_argument("--samples", type=int, default=40)
    p.add_argument("--warmups", type=int, default=3)
    p.add_argument("--timeout", type=int, default=15)
    p.add_argument("--memory-mib", type=int, default=2048)
    p.add_argument("--seed", type=int, default=51)
    p.add_argument("--render", type=Path, help="render existing raw JSON without executing parsers")
    args = p.parse_args()
    if args.render:
        fresh_output(args.output)
        (args.output / "external-parsers.md").write_text(report(load_json(args.render)), encoding="utf-8")
        return
    if min(args.replicates, args.samples, args.timeout, args.memory_mib) <= 0 or args.warmups < 0:
        p.error("positive limits and counts required")
    pins = load_json(HERE / "pins.json")
    corpus = load_json(HERE / "corpus.json")
    fresh_output(args.output)
    cpu = min(os.sched_getaffinity(0))
    with tempfile.TemporaryDirectory(prefix="lojban-external-") as tmp:
        work = Path(tmp)
        implementations = build(work, pins)
        cases = []
        for case in corpus["cases"]:
            data = case["text"].encode("utf-8")
            cases.append(dict(case, bytes=len(data), sha256=hashlib.sha256(data).hexdigest(),
                              runs={name: [] for name in NAMES}))
        raw = {
            "schema": 1, "corpus_sha256": sha(HERE / "corpus.json"),
            "pins_sha256": sha(HERE / "pins.json"), "common_sha256": sha(HERE / "common.rs"),
            "runner_sha256": sha(__file__),
            "environment": {
                "utc": datetime.now(timezone.utc).isoformat(), "uname": capture(["uname", "-a"]),
                "cpu": capture(["lscpu"]), "memory": Path("/proc/meminfo").read_text(),
                "rustc": capture(["rustc", "+" + pins["toolchain"], "-Vv"]),
                "cargo": capture(["cargo", "+" + pins["toolchain"], "-V"]),
                "cpu_affinity": cpu, "profile": PROFILE, "memory_mib": args.memory_mib,
                "warmups": args.warmups, "samples": args.samples, "replicates": args.replicates,
                "timeout_seconds_per_process": args.timeout, "seed": args.seed,
                "github_run_id": os.environ.get("GITHUB_RUN_ID"),
                "github_run_attempt": os.environ.get("GITHUB_RUN_ATTEMPT"),
            },
            "implementations": {k: {a: b for a, b in v.items() if a != "path"}
                                for k, v in implementations.items()},
            "cases": cases,
        }
        rng = random.Random(args.seed)
        for replica in range(args.replicates):
            order = [(case, name) for case in cases for name in NAMES]
            rng.shuffle(order)
            for case, name in order:
                row = measure(implementations[name]["path"], case["text"].encode("utf-8"),
                              args.warmups, args.samples, args.timeout, cpu,
                              args.memory_mib * 1024 * 1024, work)
                case["runs"][name].append(dict(row, replica=replica))
                print(case["id"], name, replica, row["status"], flush=True)
            write_json(args.output / "partial.json", raw)
        write_json(args.output / "raw.json", raw)
        # Preserve complete raw observations even if the publication gate fails.
        (args.output / "external-parsers.md").write_text(report(raw), encoding="utf-8")
        (args.output / "partial.json").unlink()


if __name__ == "__main__":
    main()
