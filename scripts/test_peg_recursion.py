"""Regression tests for the conservative recursive AOT eligibility check."""
import unittest

from analyze_peg_recursion import ROOT, PHONOLOGY_ROOTS, analyze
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
        self.assertTrue(set(PHONOLOGY_ROOTS) <= set(report["rules"]))
        self.assertEqual(report, analyze(grammar, PHONOLOGY_ROOTS))
        self.assertIn("vowel", report["zero_position_calls"]["nucleus"])
        self.assertNotIn("nucleus", report["zero_position_calls"]["vowel"])
        self.assertNotIn("y", report["zero_position_calls"]["y"])


if __name__ == "__main__":
    unittest.main()
