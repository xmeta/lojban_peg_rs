#!/usr/bin/env python3
"""Negative controls for src/prop_tests.rs.

Each mutant re-introduces a historically fixed bug (or a closely related
defect) into the library and runs the property tests that are meant to
catch it. Every mutant must be KILLED. Files are restored afterwards.

  python3 scripts/mutation_controls.py            # all mutants
  python3 scripts/mutation_controls.py "#17"      # mutants whose name contains #17
"""
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
MUTANTS = [
  ("#18 vowel/h follower prefilter", "src/lib.rs",
   "(b's', b'a') if self.last_sa < 0 && !Self::isolated_vowel(suffix) =>",
   "(b's', b'a') if self.last_sa < 0 && !Self::isolated_vowel(suffix) && !suffix.first().is_some_and(|c| b\"aeiouhAEIOUH'\".contains(c)) =>",
   ["prop_erasure_scan_is_conservative", "prop_pruning_never_changes_the_parse"]),
  ("#17 trie retries shorter same-class spelling", "src/phonology.rs",
   """                        if cands[k + 1..ncand]
                            .iter()
                            .any(|&(long_sid, _)| long_sid == sid)""",
   """                        if false && cands[k + 1..ncand]
                            .iter()
                            .any(|&(long_sid, _)| long_sid == sid)""",
   ["prop_trie_classification_matches_peg_ordered_choice"]),
  ("#4 token cache survives generation wrap", "src/lib.rs",
   "            self.tok_gen = [0; TOK_SLOTS];\n            self.tok_pos = [-1; TOK_SLOTS];\n            self.tok_end = [-1; TOK_SLOTS];\n            self.tok_selmao = [0; TOK_SLOTS];\n", "",
   ["prop_token_classification_survives_no_generation_wrap", "prop_generation_wrap_never_revives_stale_results"]),
  ("#4 memo survives generation wrap", "src/lib.rs",
   "                slot.key = 0;\n", "",
   ["prop_generation_wrap_never_revives_stale_results"]),
  ("#7 limit error does not fail the parse", "src/lib.rs",
   "        if res < 0 || self.limit_error.is_some() {",
   "        if res < 0 {",
   ["prop_recursion_limit_is_all_or_nothing"]),
  ("#7 AST mode reuses memoized successes", "src/lib.rs",
   "        if slot.key == key && (!self.ast_mode || slot.val < 0) {",
   "        if slot.key == key {",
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
   "        if pos >= s.len() || CHAR_FLAGS[s[pos] as usize] & F_VY == 0 {\n            return eval_vy_run(s, pos, self);",
   "        if true {\n            return eval_vy_run(s, pos, self);",
   ["prop_public_vowel_run_work_is_linear", "prop_vowel_run_cache_matches_dp"]),
  ("v1.0.2 lujvo leaf records its internals", "src/grammar.rs",
   "        self.ast_mode = false;\n        let res = self.r_lujvo_impl_recognize(s, pos);",
   "        let res = self.r_lujvo_impl_recognize(s, pos);",
   ["prop_ast_is_transactional_well_formed_and_atomic"]),
  ("v1.0.2 ZO skips hesitation y before the quoted word", "src/grammar.rs",
   "            q6628 = optional!(self, s, q6628, r_initial_spaces);",
   "            q6628 = optional!(self, s, q6628, r_spaces);",
   ["prop_zo_quotes_exactly_the_next_word"]),
]
only = sys.argv[1:]
survivors = 0
for name, path, old, new, tests in MUTANTS:
    if only and not any(o in name for o in only): continue
    f = ROOT / path
    orig = f.read_text()
    assert orig.count(old) == 1, (name, orig.count(old))
    f.write_text(orig.replace(old, new))
    try:
        r = subprocess.run(["cargo", "test", "--release", "--lib", "-q", "--"] + tests,
                           cwd=ROOT, capture_output=True, text=True, timeout=1200)
        out = r.stdout + r.stderr
        killed = r.returncode != 0 and "error[" not in out
        detail = [l for l in out.splitlines() if "minimal:" in l or "reason:" in l or "error[" in l][:3]
        survivors += not killed
        print(f"{'KILLED' if killed else 'SURVIVED' if r.returncode == 0 else 'BUILD-ERROR'}: {name}")
        for d in detail: print("    ", d.strip()[:200])
    finally:
        f.write_text(orig)
sys.exit(1 if survivors else 0)
