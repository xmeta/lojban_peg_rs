#!/usr/bin/env python3
"""Performance budget of #51: a base revision against the working tree.

Both are built and measured in the same run on the corpus of the working tree
(benchmarks/regression/corpus.json) with the runners of scripts/regression_bench.
Only deterministic metrics can fail:

  - work_used of any case and mode (Native and Wasm) increases;
  - memo table bytes or Wasm linear memory of any case and mode increase;
  - Callgrind Ir increases by more than 3% for a case and mode, or the mean of
    the per-case ratios by more than 1% (a sum would be decided by the largest
    input alone);
  - the wasm-size profile Wasm grows by more than 1%.

--accepted (CI: the pull request label `perf-accepted`) reports budget findings
without failing; a run that cannot measure always fails. Needs valgrind. No timing is compared.
"""

import argparse
import json
import pathlib
import subprocess
import sys
import tempfile

import regression_bench as bench

IR_CASE_LIMIT = 1.03
IR_MEAN_LIMIT = 1.01
WASM_SIZE_LIMIT = 1.01
EXACT = ("work_native", "work_wasm", "memo_native", "memo_wasm", "linear_memory")


def evaluate(rows, wasm_bytes):
    """Budget violations. `rows` hold {"case", "mode", "base": metrics, "head": metrics}."""
    if not rows:
        return ["nothing was measured"]
    failures, ratios = [], []
    for row in rows:
        name, base, head = f"{row['case']} {row['mode']}", row["base"], row["head"]
        for key in EXACT:
            if head[key] > base[key]:
                failures.append(f"{name}: {key} {base[key]} -> {head[key]}")
        if base["ir"] <= 0 or head["ir"] <= 0:
            failures.append(f"{name}: invalid Ir {base['ir']} -> {head['ir']}")
            continue
        ratio = head["ir"] / base["ir"]
        ratios.append(ratio)
        if ratio > IR_CASE_LIMIT:
            failures.append(f"{name}: Ir {base['ir']} -> {head['ir']} ({ratio - 1:+.2%})")
    if ratios and sum(ratios) / len(ratios) > IR_MEAN_LIMIT:
        failures.append(f"mean Ir ratio {sum(ratios) / len(ratios) - 1:+.2%}")
    if wasm_bytes["head"] > wasm_bytes["base"] * WASM_SIZE_LIMIT:
        failures.append(f"wasm-size Wasm {wasm_bytes['base']} -> {wasm_bytes['head']} bytes")
    return failures


def metrics(commands, mode, data, tmp):
    native_cmd, wasm_cmd = commands
    native = bench.run(native_cmd, mode, data, 1, 0)
    wasm = bench.run(wasm_cmd, mode, data, 1, 0)
    return {"work_native": native["work"], "work_wasm": wasm["work"],
            "memo_native": native["memo_bytes"], "memo_wasm": wasm["memo_bytes"],
            "linear_memory": wasm["memory_bytes"],
            "ir": bench.instructions(native_cmd, mode, data, tmp),
            "result": bench.semantics(native)}


def git(*args):
    return subprocess.run(["git", "-C", str(bench.ROOT), *args], check=True,
                          capture_output=True, text=True).stdout.strip()


def measure(base_ref):
    data = bench.corpus_entries()
    problems = bench.check_corpus(data)
    if problems:
        raise ValueError("; ".join(problems))
    report = {"base": git("rev-parse", "--verify", f"{base_ref}^{{commit}}"),
              "environment": bench.environment(), "rows": [], "wasm_bytes": {}}
    with tempfile.TemporaryDirectory() as tmp:
        tmp = pathlib.Path(tmp)
        source = tmp / "base-source"
        git("worktree", "add", "--detach", str(source), report["base"])
        try:
            commands = {}
            for side, root in (("head", bench.ROOT), ("base", source)):
                directory = tmp / side
                directory.mkdir()
                native, wasm, sizes = bench.build(directory, root)
                commands[side] = (native, wasm)
                report["wasm_bytes"][side] = sizes["wasm-size"]
            for case in data["cases"]:
                value = bench.build_case(case)
                for mode in bench.MODES:
                    row = {"case": case["name"], "mode": mode}
                    for side in ("base", "head"):
                        row[side] = metrics(commands[side], mode, value, tmp)
                    report["rows"].append(row)
        finally:
            git("worktree", "remove", "--force", str(source))
    return report


def summary(report, accepted):
    lines = ["## Performance gate", "", f"base `{report['base']}`", ""]
    failures = report["failures"]
    if failures:
        lines.append("Over budget" + (", accepted by `perf-accepted`:" if accepted else ":"))
        lines += [f"- {f}" for f in failures]
    else:
        lines.append("Within budget.")
    changed = [r for r in report["rows"]
               if any(r["base"][k] != r["head"][k] for k in (*EXACT, "result"))
               or abs(r["head"]["ir"] - r["base"]["ir"]) > r["base"]["ir"] * 0.005]
    lines += ["", f"wasm-size bytes: {report['wasm_bytes']['base']} -> {report['wasm_bytes']['head']}"]
    if changed:
        lines += ["", "| case | mode | work | Ir | result changed |", "|---|---|---|---|---|"]
        for r in changed:
            b, h = r["base"], r["head"]
            lines.append(f"| {r['case']} | {r['mode']} | {b['work_native']} -> {h['work_native']} "
                         f"| {b['ir']} -> {h['ir']} | {'yes' if b['result'] != h['result'] else ''} |")
    return "\n".join(lines) + "\n"


def self_test():
    base = {"work_native": 100, "work_wasm": 100, "memo_native": 8, "memo_wasm": 8,
            "linear_memory": 64, "ir": 1000}

    def rows(*heads):
        return [{"case": f"c{i}", "mode": "parse", "base": base, "head": {**base, **h}}
                for i, h in enumerate(heads)]

    size = {"base": 1000, "head": 1010}
    assert evaluate(rows({}), size) == []  # size exactly at +1%
    assert evaluate(rows({"work_native": 99, "ir": 900}), size) == []
    for key in EXACT:
        assert len(evaluate(rows({key: base[key] + 1}), size)) == 1, key
    assert evaluate(rows({"ir": 1030}, {}, {}, {}), size) == []  # one case at +3%
    assert len(evaluate(rows({"ir": 1031}, {}, {}, {}), size)) == 1
    assert len(evaluate(rows({"ir": 1011}, {"ir": 1011}), size)) == 1  # mean only
    assert evaluate(rows({"ir": 1010}), size) == []
    assert len(evaluate(rows({"ir": 0}), size)) == 1
    assert len(evaluate(rows({}), {"base": 1000, "head": 1011})) == 1
    assert evaluate([], size) == ["nothing was measured"]
    # A measurement that cannot run fails, with or without the label.
    with tempfile.TemporaryDirectory() as tmp:
        for extra in ([], ["--accepted"]):
            out = pathlib.Path(tmp) / f"summary{len(extra)}.md"
            assert main(["--base", "no-such-revision", "--summary", str(out), *extra]) == 1
            assert "could not measure" in out.read_text(encoding="utf-8")
    print("performance gate negative controls passed")


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--base", help="revision to compare the working tree with")
    parser.add_argument("--accepted", action="store_true", help="report without failing")
    parser.add_argument("--report", type=pathlib.Path)
    parser.add_argument("--summary", type=pathlib.Path, help="append a Markdown summary here")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv)
    if args.self_test:
        self_test()
        return 0
    if not args.base:
        parser.error("--base is required")
    try:
        report = measure(args.base)
    except (RuntimeError, subprocess.CalledProcessError) as error:
        # For example a base that does not build with the current runners. The
        # label accepts a measured regression, never a missing measurement.
        message = f"performance gate could not measure: {error}"
        print(message, file=sys.stderr)
        if args.summary:
            with args.summary.open("a", encoding="utf-8") as out:
                out.write(f"## Performance gate\n\n{message}\n")
        return 1
    report["failures"] = evaluate(report["rows"], report["wasm_bytes"])
    report["accepted"] = args.accepted
    text = summary(report, args.accepted)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    if args.summary:
        with args.summary.open("a", encoding="utf-8") as out:
            out.write(text)
    print(text)
    return 1 if report["failures"] and not args.accepted else 0


if __name__ == "__main__":
    sys.exit(main())
