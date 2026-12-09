#!/usr/bin/env python3
"""Negative controls for scripts/test_playground_props.mjs.

Each mutant puts a fixed Playground bug back into web/ and runs the property test,
which must fail. Files are restored afterwards.
"""
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
MUTANTS = [
    # #8 (aad9d8e) before the fix: a new edit neither cancels the running parse nor drops its answer.
    ("#8 stale verdict shown", "web/index.html", [
        ("      if (inFlight !== null) stopWorker();\n", ""),
        ("if (worker !== active || data.id !== revision || data.id !== inFlight) return;",
         "if (worker !== active) return;"),
    ]),
    ("ab2f190 LIMIT counted as INVALID in batch", "web/playground.html", [
        ('const status = w.error !== 0 ? "limit" : w.end === w.length ? "valid" : "invalid";',
         'const status = w.end === w.length ? "valid" : "invalid";'),
    ]),
    ("fcd5ec4 explicit vau not seen by its tail_terms", "web/playground.html", [
        ('if (n.rule === "tail_terms") return hasClause("VAU") ? "" : "vau";',
         'if (n.rule === "tail_terms") return "vau";'),
    ]),
    ("fcd5ec4 explicit ve'o not seen by its quantifier", "web/playground.html", [
        ('if (n.rule === "quantifier") return hasClause("VEI") && !hasClause("VEhO") ? "ve\'o" : "";',
         'if (n.rule === "quantifier") return hasClause("VEI") ? "ve\'o" : "";'),
    ]),
]


def main():
    killed = 0
    for name, rel, edits in MUTANTS:
        path = ROOT / rel
        original = path.read_text(encoding="utf-8")
        mutated = original
        for old, new in edits:
            if mutated.count(old) != 1:
                sys.exit(f"VALIDATION-ERROR: anchor count != 1: {name}")
            mutated = mutated.replace(old, new)
        path.write_text(mutated, encoding="utf-8")
        try:
            r = subprocess.run(["node", "scripts/test_playground_props.mjs", "12"], cwd=ROOT,
                               capture_output=True, text=True, timeout=900)
        finally:
            path.write_text(original, encoding="utf-8")
        failed = [l for l in r.stderr.splitlines() if l.startswith("property ")]
        if r.returncode != 0 and failed:
            killed += 1
            print(f"KILLED: {name}: {failed[0]}")
        else:
            print(f"SURVIVED: {name}\n{r.stdout}{r.stderr}")
    print(f"{killed}/{len(MUTANTS)} playground mutants killed")
    sys.exit(0 if killed == len(MUTANTS) else 1)


if __name__ == "__main__":
    main()
