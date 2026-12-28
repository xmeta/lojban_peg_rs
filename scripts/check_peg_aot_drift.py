#!/usr/bin/env python3
"""Clean regeneration and drift check for the PEG->Rust AOT generator (#41).

The generated code is not committed (production is not switched), so drift is
checked against scripts/peg_aot_lock.json, which records the SHA-256 and line
count of three outputs: the acyclic pilot, the recursive word closure, and all
seven production start rules with ZOI scopes and AST events. The check

  1. regenerates each output through the command line in a new, empty
     directory, twice, with different PYTHONHASHSEED values, and requires the
     same bytes as the in-process generator (no dependence on hash order, the
     working directory or leftover files; LF line ends, final newline);
  2. compares the result with the lock. A change to the grammar or the
     generator that changes generated code fails until the lock is updated
     with --update, so every such change is visible in review.

--self-test checks that the comparison detects a changed output, a hash-order
dependence, CRLF line ends and a missing final newline, and that a one-word
grammar edit changes the locked start-rule output.
"""

import argparse
import hashlib
import json
import os
import pathlib
import subprocess
import sys
import tempfile

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

from generate_peg_aot import (  # noqa: E402
    PILOT_ROOTS, RECURSIVE_ROOTS, ROOT, render, render_recursive)
from peg_oracle import Grammar  # noqa: E402

GENERATOR = ROOT / "scripts/generate_peg_aot.py"
LOCK = ROOT / "scripts/peg_aot_lock.json"
START_ROOTS = ("lojban_text", "lujvo", "fuhivla", "gismu", "BRIVLA", "CMEVLA", "CMAVO")
# name -> (command-line arguments, roots)
OUTPUTS = {
    "pilot": ([], PILOT_ROOTS),
    "recursive": (["--recursive"], RECURSIVE_ROOTS),
    "start_rules_ast": (["--recursive", "--ast"], START_ROOTS),
}
HASH_SEEDS = ("0", "4041")


def in_process(source=None):
    from audit_text_peg import AstSpec
    if source is None:
        source = (ROOT / "grammar/lojban.peg").read_text(encoding="utf-8")
    grammar = Grammar(source)
    spec = AstSpec(grammar, source)
    return {"pilot": render(grammar, PILOT_ROOTS),
            "recursive": render_recursive(grammar, RECURSIVE_ROOTS),
            "start_rules_ast": render_recursive(grammar, START_ROOTS,
                                                ast=(spec.ids, spec.atomic))}


def regenerate(name, seed):
    """Run the generator's command line in a fresh, empty directory."""
    args, roots = OUTPUTS[name]
    with tempfile.TemporaryDirectory() as tmp:
        out = pathlib.Path(tmp) / "generated.rs"
        env = dict(os.environ, PYTHONHASHSEED=seed)
        roots_args = [arg for root in roots for arg in ("--root", root)]
        subprocess.run([sys.executable, str(GENERATOR), *args, *roots_args, "--out", str(out)],
                       cwd=tmp, env=env, check=True, timeout=600)
        if sorted(p.name for p in pathlib.Path(tmp).iterdir()) != ["generated.rs"]:
            raise RuntimeError(f"{name}: the generator left other files behind")
        return out.read_bytes()


def entry(data):
    return {"sha256": hashlib.sha256(data).hexdigest(), "lines": data.count(b"\n")}


def problems(name, expected, runs, locked):
    """Differences for one output: expected bytes (in process), CLI runs, lock entry."""
    found = []
    for seed, data in runs.items():
        if data != expected:
            found.append(f"{name}: command line with PYTHONHASHSEED={seed} differs "
                         "from the in-process output")
    if b"\r" in expected or not expected.endswith(b"\n"):
        found.append(f"{name}: output must use LF line ends and end with a newline")
    if locked != entry(expected):
        found.append(f"{name}: generated code drifted from {LOCK.name}: locked {locked}, "
                     f"now {entry(expected)}; review the change, then run "
                     "python3 scripts/check_peg_aot_drift.py --update")
    return found


def self_test():
    base = b"fn a() {}\n"
    lock = entry(base)
    cases = {
        "same": (base, {"0": base, "1": base}, lock, 0),
        "changed output": (base + b"//\n", {"0": base + b"//\n"}, lock, 1),
        "hash order": (base, {"0": base, "1": b"fn b() {}\n"}, lock, 1),
        "crlf": (b"fn a() {}\r\n", {"0": b"fn a() {}\r\n"}, entry(b"fn a() {}\r\n"), 1),
        "no final newline": (b"fn a() {}", {"0": b"fn a() {}"}, entry(b"fn a() {}"), 1),
    }
    for label, (expected, runs, locked, want) in cases.items():
        got = len(problems("t", expected, runs, locked))
        if got != want:
            raise SystemExit(f"self-test {label}: {got} problems, expected {want}")
    # A real grammar edit (LA'O spelled la'u) must change the locked output.
    source = (ROOT / "grammar/lojban.peg").read_text(encoding="utf-8")
    edited = source.replace("&cmavo ( z o i / l a h o )", "&cmavo ( z o i / l a h u )", 1)
    if edited == source:
        raise SystemExit("self-test: grammar edit site not found")
    lock = json.loads(LOCK.read_text(encoding="utf-8"))
    data = in_process(edited)["start_rules_ast"].encode("utf-8")
    if not problems("start_rules_ast", data, {}, lock["start_rules_ast"]):
        raise SystemExit("self-test: a grammar edit did not change the locked output")
    print(f"drift self-test: {len(cases) + 1} cases OK")


def main():
    parser = argparse.ArgumentParser(description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--update", action="store_true", help=f"rewrite {LOCK.name}")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return 0
    outputs = {name: text.encode("utf-8") for name, text in in_process().items()}
    lock = {} if args.update else json.loads(LOCK.read_text(encoding="utf-8"))
    found = []
    if set(lock) - set(outputs):
        found.append(f"{LOCK.name} names unknown outputs: {sorted(set(lock) - set(outputs))}")
    for name, data in outputs.items():
        runs = {seed: regenerate(name, seed) for seed in HASH_SEEDS}
        locked = entry(data) if args.update else lock.get(name)
        here = problems(name, data, runs, locked)
        found += here
        print(f"{name}: {entry(data)['lines']} lines, sha256 {entry(data)['sha256'][:16]}, "
              f"{len(runs)} clean regenerations: {'FAIL' if here else 'OK'}")
    if args.update and not found:
        LOCK.write_text(json.dumps({name: entry(data) for name, data in outputs.items()},
                                   indent=2) + "\n", encoding="utf-8", newline="\n")
        print(f"wrote {LOCK.relative_to(ROOT)}")
    for problem in found:
        print(problem, file=sys.stderr)
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
