"""Regression tests for the conservative recursive AOT eligibility check."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from analyze_peg_recursion import ROOT, PHONOLOGY_ROOTS, analyze, find_cycle
from peg_oracle import Grammar


class RecursionTests(unittest.TestCase):
    def check(self, source):
        return analyze(Grammar(source), ("root",))

    def test_consuming_direct_and_mutual_recursion(self):
        report = self.check("root <- [a] root / !.")
        self.assertIn("root", report["may_nullable"])
        self.assertEqual(report["zero_position_calls"]["root"], [])
        report = self.check("root <- next / [a]\nnext <- [b] root")
        self.assertEqual(report["zero_position_calls"], {"next": [], "root": ["next"]})

    def test_direct_indirect_and_predicate_cycles(self):
        for source in (
            "root <- root / [a]",
            "root <- next\nnext <- root / [a]",
            "root <- !root [a]",
            "root <- &root [a]",
            "root <- [a]? root / [b]",
            "root <- next root / [b]\nnext <- ![a]",
            "root <- (next / [a]) root / [b]\nnext <- !.",
        ):
            with self.subTest(source=source), self.assertRaisesRegex(ValueError, "zero-progress"):
                self.check(source)

    def test_predicate_after_consumption_is_safe(self):
        self.check("root <- [a] !root / [b]")
        self.check("root <- [a] &root / [b]")

    def test_nullable_repetition_rejected_transitively(self):
        for source in (
            "root <- ([a]?)*",
            "root <- next+\nnext <- ![a]",
            "root <- next*\nnext <- other\nother <- [a]?",
        ):
            with self.subTest(source=source), self.assertRaisesRegex(ValueError, "nullable"):
                self.check(source)

    def test_annotation_and_unknown_root(self):
        with self.assertRaisesRegex(ValueError, "stateful"):
            self.check("root <- next\nnext <- [a] #: PUSH")
        grammar = Grammar("root <- [a]")
        for roots in ((), ("root", "root"), ("unknown",)):
            with self.subTest(roots=roots), self.assertRaises(ValueError):
                analyze(grammar, roots)

    def test_repository_phonology(self):
        grammar = Grammar((ROOT / "grammar/lojban.peg").read_text(encoding="utf-8"))
        report = analyze(grammar, PHONOLOGY_ROOTS)
        # Reviewed against the source grammar, not generated from the analyzer.
        expected_edges = {
            # Every letter starts with comma* (#81).
            "a": ["comma"], "comma": [], "e": ["comma"], "i": ["comma"],
            "o": ["comma"], "u": ["comma"], "y": ["comma"],
            "diphthong": ["falling_diphthong"],
            "falling_diphthong": ["a", "e", "o"],
            "glide": ["i", "u"], "h": ["comma"],
            "nucleus": ["diphthong", "vowel", "y"],
            "vowel": ["a", "e", "i", "o", "u"],
        }
        expected = {
            "roots": list(PHONOLOGY_ROOTS),
            "rules": sorted(expected_edges),
            "may_nullable": [],
            "zero_position_calls": expected_edges,
        }
        self.assertEqual(report, expected)
        with tempfile.TemporaryDirectory() as temp:
            outputs = []
            for seed in ("1", "297", "42"):
                out = Path(temp) / f"report-{seed}.json"
                subprocess.run([sys.executable, str(ROOT / "scripts/analyze_peg_recursion.py"),
                                "--report", str(out)],
                               env={**os.environ, "PYTHONHASHSEED": seed},
                               check=True, timeout=60)
                outputs.append(out.read_bytes())
                self.assertEqual(json.loads(outputs[-1]), expected)
            self.assertEqual(outputs, [outputs[0]] * 3)

    def test_position_restoration_and_repetition_cycles(self):
        for source in (
            "root <- &([a] next) root / [b]\nnext <- [c]",
            "root <- ([a] [b] / &([a] [c])) root / [d]",
            "root <- root+ / [a]",
            "root <- root* [b]",
            "root <- first root / [a]\nfirst <- second\nsecond <- third\nthird <- [b]?",
        ):
            with self.subTest(source=source), self.assertRaisesRegex(ValueError, "zero-progress"):
                self.check(source)

    def test_multiple_roots_and_irrelevant_unsafe_rules(self):
        grammar = Grammar("root <- [a]\nsecond <- [b]\nunused <- unused / [c]\nannotated <- [d] #: PUSH")
        self.assertEqual(analyze(grammar, ("second", "root")), {
            "roots": ["second", "root"], "rules": ["root", "second"],
            "may_nullable": [], "zero_position_calls": {"root": [], "second": []},
        })
        with self.assertRaisesRegex(ValueError, "zero-progress"):
            analyze(grammar, ("root", "unused"))
        with self.assertRaisesRegex(ValueError, "stateful"):
            analyze(grammar, ("root", "annotated"))

    def test_cycle_witness_edges(self):
        graph = {"a": {"b"}, "b": {"c"}, "c": {"b"}, "d": set()}
        witness = find_cycle(graph)
        self.assertEqual(witness, ["b", "c", "b"])
        self.assertEqual(witness[0], witness[-1])
        self.assertTrue(all(v in graph[u] for u, v in zip(witness, witness[1:])))
        self.assertIsNone(find_cycle({"a": {"b"}, "b": set()}))


if __name__ == "__main__":
    unittest.main()
