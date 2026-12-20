#!/usr/bin/env python3
"""Negative controls for src/prop_tests.rs.

Each mutant re-introduces a historically fixed bug (or a closely related
defect) into the library and runs the property tests that are meant to
catch it. Every mutant must be KILLED. Files are restored afterwards.

  python3 scripts/mutation_controls.py            # all mutants
  python3 scripts/mutation_controls.py "#17"      # mutants whose name contains #17
"""
import json
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
MUTANTS = [
  ("out-of-range byte reads as r", "src/tables.rs",
   "    s.get(i).copied().unwrap_or(0)\n",
   "    s.get(i).copied().unwrap_or(b'r')\n",
   # Since #81 the comma-skipping rules return -1 at a negative position before
   # reading, so reads past the end of the input catch this mutant.
   ["prop_rules_are_total_at_negative_positions",
    "prop_every_rule_satisfies_the_contract_on_random_inputs"]),
  ("#18 vowel/h follower prefilter", "src/lib.rs",
   "(b's', b'a') if self.last_sa < 0 && !Self::isolated_vowel(suffix) =>",
   "(b's', b'a') if self.last_sa < 0 && !Self::isolated_vowel(suffix) && !suffix.first().is_some_and(|c| b\"aeiouhAEIOUH'\".contains(c)) =>",
   ["prop_erasure_scan_is_conservative", "prop_pruning_never_changes_the_parse"]),
  ("#17 trie retries shorter same-class spelling", "src/phonology.rs",
   "                        if longer.iter().any(|&(long_sid, _)| long_sid == sid) {\n",
   "                        if false && longer.iter().any(|&(long_sid, _)| long_sid == sid) {\n",
   ["prop_trie_classification_matches_peg_ordered_choice"]),
  ("#4 token cache survives generation wrap", "src/lib.rs",
   "            self.tok = [TOK_EMPTY; TOK_SLOTS];\n", "",
   ["prop_token_classification_survives_no_generation_wrap", "prop_generation_wrap_never_revives_stale_results"]),
  ("#4 memo survives generation wrap", "src/lib.rs",
   "                slot.key = 0;\n", "",
   ["prop_generation_wrap_never_revives_stale_results"]),
  ("#7 limit error does not fail the parse", "src/lib.rs",
   "        if res < 0 || self.limit_error.is_some() {",
   "        if res < 0 {",
   ["prop_recursion_limit_is_all_or_nothing"]),
  ("token cache hit ignores the position", "src/phonology.rs",
   "            if g == self.gen && p == pos {",
   "            if g == self.gen && p >= 0 {",
   ["prop_token_cache_only_removes_recursion_limit_hits"]),
  # Diagnostics only: a cache hit moves the farthest position but no parse result.
  ("token cache hit moves max_pos", "src/phonology.rs",
   "            if g == self.gen && p == pos {\n                return (sid, end);",
   "            if g == self.gen && p == pos {\n                self.note_max_pos(end + 1);\n                return (sid, end);",
   ["prop_token_cache_only_removes_recursion_limit_hits"]),
  ("#7 AST mode reuses memoized successes", "src/lib.rs",
   "            Some(slot) if slot.key == key && (!self.ast_mode || slot.val < 0) => Some(slot.val),",
   "            Some(slot) if slot.key == key => Some(slot.val),",
   ["prop_memoization_never_changes_the_parse"]),
  ("ZOI delimiter truncated to 256 bytes", "src/lib.rs",
   "        a.iter().copied().filter(|&b| b != b',')",
   "        a.iter().take(256).copied().filter(|&b| b != b',')",
   ["prop_long_zoi_delimiters_are_compared_in_full"]),
  ("ZOI delimiter comparison drops h normalization", "src/lib.rs",
   "                b'h' => b'\\'',", "                b'H' => b'\\'',",
   ["prop_zoi_delimiter_equality_is_a_normalized_equivalence"]),
  ("AST overflow not cleared on success", "src/lib.rs",
   "        if self.ast_truncated {\n            self.ast_len = 0;\n        }\n        res",
   "        res",
   ["prop_ast_is_transactional_well_formed_and_atomic"]),
  ("#3 vowel runs bypass the linear cache", "src/vy_cache.rs",
   "        if pos >= s.len() || cf(at(s, pos)) & F_VY == 0 {\n            return eval_vy_run(s, pos, self);",
   "        if true {\n            return eval_vy_run(s, pos, self);",
   ["prop_public_vowel_run_work_is_linear", "prop_vowel_run_cache_matches_dp"]),
  ("v1.0.2 lujvo leaf records its internals", "src/grammar.rs",
   "        self.ast_mode = false;\n        let res = self.r_lujvo_impl_recognize(s, pos);",
   "        let res = self.r_lujvo_impl_recognize(s, pos);",
   ["prop_ast_is_transactional_well_formed_and_atomic"]),
  ("v1.0.2 ZO skips hesitation y before the quoted word", "src/grammar.rs",
   "optional!(self, s, q6628, r_initial_spaces)",
   "optional!(self, s, q6628, r_spaces)",
   ["prop_zo_quotes_exactly_the_next_word"]),
]


def classify(test, code, out):
    """Only an identified property failure in one completed test is a kill."""
    name = f"prop_tests::{test}"
    summary = re.findall(r"^test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured;", out, re.M)
    status = re.findall(rf"^test {re.escape(name)} \.\.\. (ok|FAILED)$", out, re.M)
    marker = f"property {chr(96)}{test.removeprefix('prop_')}{chr(96)} failed"
    panic = re.search(rf"^thread '{re.escape(name)}'(?: \(\d+\))? panicked at (?:.*[/\\])?src[/\\]prop_tests\.rs:\d+:\d+:\n{re.escape(marker)}(?: |\n|$)", out, re.M)
    if code == 0 and summary == [("ok", "1", "0", "0", "0")] and status == ["ok"]:
        return "PASSED"
    if code == 101 and summary == [("FAILED", "0", "1", "0", "0")] and status == ["FAILED"] and panic:
        return "PROPERTY-FAILED"
    return "INFRA-ERROR"


def self_test():
    name = "prop_example"
    full = "prop_tests::prop_example"
    marker = "property " + chr(96) + "example" + chr(96)
    ok = f"running 1 test\ntest {full} ... ok\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 9 filtered out;\n"
    failed = f"running 1 test\ntest {full} ... FAILED\nthread '{full}' (123) panicked at src/prop_tests.rs:139:13:\n{marker} failed (case 0)\ntest result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 9 filtered out;\n"
    fixtures = [
        (0, ok, "PASSED"),
        (101, failed, "PROPERTY-FAILED"),
        (0, ok.replace("1 passed", "0 passed"), "INFRA-ERROR"),
        (101, "error: could not compile crate", "INFRA-ERROR"),
        (101, failed.replace(marker + " failed", "unexpected panic"), "INFRA-ERROR"),
        (101, failed.replace(marker, marker.replace("example", "other")), "INFRA-ERROR"),
        (101, failed.replace("src/prop_tests.rs", "src/lib.rs"), "INFRA-ERROR"),
        (-9, failed, "INFRA-ERROR"),
        (101, failed.split("test result:")[0], "INFRA-ERROR"),
        (101, failed.replace("1 failed", "2 failed"), "INFRA-ERROR"),
        (101, failed.replace(f"test {full}", "test another"), "INFRA-ERROR"),
        (0, failed, "INFRA-ERROR"),
    ]
    for code, out, expected in fixtures:
        actual = classify(name, code, out)
        if actual != expected:
            raise AssertionError((code, out, expected, actual))
    print(f"classifier: {len(fixtures)}/{len(fixtures)} cases passed")


def run(args):
    return subprocess.run(args, cwd=ROOT, capture_output=True, text=True,
                          errors="replace", timeout=1200)


def build():
    result = run(["cargo", "test", "--release", "--locked", "--lib", "--no-run", "--message-format=json"])
    if result.returncode != 0:
        raise RuntimeError(f"BUILD-ERROR: {result.stdout}\n{result.stderr}")
    executables = set()
    for line in result.stdout.splitlines():
        event = json.loads(line)
        target = event.get("target", {})
        if (event.get("reason") == "compiler-artifact" and event.get("profile", {}).get("test")
                and target.get("name") == "lojban_peg_rs"
                and pathlib.Path(target.get("src_path", "")).name == "lib.rs"
                and event.get("executable")):
            executables.add(event["executable"])
    if len(executables) != 1:
        raise RuntimeError(f"expected exactly one library test binary: {executables}")
    return executables.pop()


def check(binary, test):
    result = run([binary, "--exact", f"prop_tests::{test}", "--test-threads=1", "--color", "never"])
    out = result.stdout + result.stderr
    state = classify(test, result.returncode, out)
    if state == "INFRA-ERROR":
        raise RuntimeError(f"{state}: {test}\n{out}")
    print(f"  {test}: {state}", flush=True)
    if state == "PROPERTY-FAILED":
        print(out, flush=True)
    return state


def main(only):
    selected = [m for m in MUTANTS if not only or any(o in m[0] for o in only)]
    if not selected:
        raise RuntimeError("no mutants matched the filter")
    baseline = build()
    for test in sorted({test for m in selected for test in m[4]}):
        if check(baseline, test) != "PASSED":
            raise RuntimeError(f"BASELINE-FAILED: {test}")
    failed = 0
    for name, path, old, new, tests in selected:
        f = ROOT / path
        orig = f.read_bytes()
        old, new = old.encode(), new.encode()
        if orig.count(old) != 1:
            raise RuntimeError(f"mutation anchor count != 1: {name}")
        try:
            f.write_bytes(orig.replace(old, new))
            binary = build()
            results = [check(binary, test) for test in tests]
            killed = "PROPERTY-FAILED" in results
            failed += not killed
            print(f"{'KILLED' if killed else 'SURVIVED'}: {name}", flush=True)
        finally:
            f.write_bytes(orig)
    print(f"{len(selected) - failed}/{len(selected)} mutants killed", flush=True)
    return int(bool(failed))


if __name__ == "__main__":
    try:
        if sys.argv[1:] == ["--self-test"]:
            self_test()
        else:
            sys.exit(main(sys.argv[1:]))
    except (OSError, ValueError, RuntimeError, subprocess.TimeoutExpired) as exc:
        print(f"VALIDATION-ERROR: {exc}", file=sys.stderr)
        sys.exit(2)
