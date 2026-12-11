#!/usr/bin/env python3
"""Negative controls for scripts/test_playground_props.mjs.

Each mutant puts a fixed Playground bug back into web/ and runs only the property that
guards it (and only that property's page setup). It counts as killed only if that property
fails with an assertion failure and the run reaches its completion marker; timeouts, page
errors, uncaught errors or failures of other properties are reported as inconclusive.
Files are restored afterwards.
"""
import os
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
MUTANTS = [
    # #8 (aad9d8e) before the fix: a new edit neither cancels the running parse nor drops its answer.
    ("#8 stale verdict shown", "web/index.html", "latest_input_wins", [
        ("      if (inFlight !== null) stopWorker();\n", ""),
        ("if (worker !== active || data.id !== revision || data.id !== inFlight) return;",
         "if (worker !== active) return;"),
    ]),
    ("ab2f190 LIMIT counted as INVALID in batch", "web/playground.html", "batch_matches_reference", [
        ('const status = w.error !== 0 ? "limit" : w.end === w.length ? "valid" : "invalid";',
         'const status = w.end === w.length ? "valid" : "invalid";'),
    ]),
    ("fcd5ec4 explicit vau not seen by its tail_terms", "web/playground.html",
     "elided_terminators_fill_owned_slots", [
        ('if (n.rule === "tail_terms") return hasClause("VAU") ? "" : "vau";',
         'if (n.rule === "tail_terms") return "vau";'),
    ]),
    ("fcd5ec4 explicit ve'o not seen by its quantifier", "web/playground.html",
     "elided_terminators_fill_owned_slots", [
        ('if (n.rule === "quantifier") return hasClause("VEI") && !hasClause("VEhO") ? "ve\'o" : "";',
         'if (n.rule === "quantifier") return hasClause("VEI") ? "ve\'o" : "";'),
    ]),
]


def classify(returncode, stdout, stderr, prop):
    """KILLED only for exactly one structured assertion failure of the expected property, in a
    run that reached its completion marker (so no uncaught error followed the failure)."""
    failed = [l for l in stderr.splitlines() if l.startswith("property ")]
    expected = f"property {prop} failed [assertion]:"
    done = [l for l in stdout.splitlines() if l.startswith("Playground properties finished:")]
    if returncode == 0:
        ok = not failed and f"ok {prop} " in stdout and done == ["Playground properties finished: failures=0"]
        return "SURVIVED" if ok else "INCONCLUSIVE"
    if returncode != 1 or len(failed) != 1 or done != ["Playground properties finished: failures=1"]:
        return "INCONCLUSIVE"  # abnormal exit, no completion, no failure line, or several failures
    return "KILLED" if failed[0].startswith(expected) else "INCONCLUSIVE"


PROPERTIES = ["latest_input_wins", "batch_matches_reference", "elided_terminators_fill_owned_slots"]


def baseline_ok(returncode, stdout):
    """The unmodified pages pass only if every property ran and passed."""
    return (returncode == 0 and "Playground properties finished: failures=0" in stdout
            and "Playground properties passed" in stdout
            and all(f"ok {p} (" in stdout for p in PROPERTIES))


def self_test():
    p = "latest_input_wins"
    d0 = "Playground properties finished: failures=0\n"
    d1 = "Playground properties finished: failures=1\n"
    cases = [
        ((1, d1, f"property {p} failed [assertion]: case=1"), "KILLED"),
        # The assertion line was printed, but an uncaught error then killed the run.
        ((1, "", f"property {p} failed [assertion]: case=1\nError: page crashed"), "INCONCLUSIVE"),
        ((1, d1, f"property {p} failed [error]: case=1 TimeoutError"), "INCONCLUSIVE"),
        ((1, d1, "property batch_matches_reference failed [assertion]: case=0"), "INCONCLUSIVE"),
        ((1, d1, f"property {p} failed [assertion]: x\nproperty other failed [assertion]: y"), "INCONCLUSIVE"),
        ((1, "", "Error: browser crashed"), "INCONCLUSIVE"),
        ((2, d1, f"property {p} failed [assertion]: x"), "INCONCLUSIVE"),
        ((0, f"ok {p} (12 cases)\n" + d0, ""), "SURVIVED"),
        ((0, f"ok {p} (12 cases)\n", ""), "INCONCLUSIVE"),
        ((0, "", ""), "INCONCLUSIVE"),
    ]
    for (code, out, err), want in cases:
        got = classify(code, out, err, p)
        assert got == want, (code, out, err, got, want)
    every = "".join(f"ok {q} (12 cases)\n" for q in PROPERTIES) + d0 + "Playground properties passed\n"
    partial = f"ok {p} (12 cases)\n{d0}Playground properties passed\n"  # e.g. a leaked filter
    baselines = [((0, every), True), ((0, partial), False), ((1, every), False), ((0, ""), False)]
    for (code, out), want in baselines:
        assert baseline_ok(code, out) == want, (code, out, want)
    print(f"classifier: {len(cases) + len(baselines)}/{len(cases) + len(baselines)} cases passed")


def run_props(prop=None):
    env = dict(os.environ)
    env.pop("LOJBAN_PLAYGROUND_ONLY", None)  # the baseline must run every property
    if prop:
        env["LOJBAN_PLAYGROUND_ONLY"] = prop
    return subprocess.run(["node", "scripts/test_playground_props.mjs", "12"], cwd=ROOT,
                          capture_output=True, text=True, timeout=900, env=env)


def main():
    self_test()
    if sys.argv[1:] == ["--self-test"]:
        return
    # The unmodified pages must pass; otherwise a "kill" would mean nothing.
    base = run_props()
    if not baseline_ok(base.returncode, base.stdout):
        sys.exit(f"BASELINE-FAILED: unmodified pages do not pass\n{base.stdout}{base.stderr}")
    print("baseline: unmodified pages pass")
    killed = 0
    for name, rel, prop, edits in MUTANTS:
        assert prop in PROPERTIES, (name, prop)
        path = ROOT / rel
        original = path.read_text(encoding="utf-8")
        mutated = original
        for old, new in edits:
            if mutated.count(old) != 1:
                sys.exit(f"VALIDATION-ERROR: anchor count != 1: {name}")
            mutated = mutated.replace(old, new)
        path.write_text(mutated, encoding="utf-8")
        try:
            r = run_props(prop)
        finally:
            path.write_text(original, encoding="utf-8")
        verdict = classify(r.returncode, r.stdout, r.stderr, prop)
        if verdict == "KILLED":
            killed += 1
            print(f"KILLED: {name}: " + next(l for l in r.stderr.splitlines() if l.startswith("property ")))
        else:
            print(f"{verdict}: {name} (expected an assertion failure of {prop})\n{r.stdout}{r.stderr}")
    print(f"{killed}/{len(MUTANTS)} playground mutants killed")
    sys.exit(0 if killed == len(MUTANTS) else 1)


if __name__ == "__main__":
    main()
