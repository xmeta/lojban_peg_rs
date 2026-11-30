"""Check the fixed-point abstraction independently against bounded PEG execution."""
import itertools
import json
import unittest
from generate_first import (byte_first, guarded_first, render, GRAMMAR, CONTRACT, LAYOUT, OUTPUT)
from peg_oracle import Grammar

class FirstAnalysis(unittest.TestCase):
    def test_bounded_soundness(self):
        grammar = Grammar("""
        start <- ([a] tail / [b])? ![b] end
        tail <- [a] tail? / &[b] [b]
        end <- [c]* !.
        choice <- [a] / [a] [b]
        pred <- ![a] &[b]
        """)
        values = byte_first(grammar)
        for size in range(6):
            for word in itertools.product(b"abc", repeat=size):
                value = bytes(word)
                for pos in range(len(value)+1):
                    parser = grammar.parser(value)
                    for name, (mask, nullable) in values.items():
                        end = parser.rule(name, pos)
                        if end == pos:
                            self.assertTrue(nullable, (name, value, pos))
                        elif end > pos:
                            self.assertTrue(mask & (1 << value[pos]), (name, value, pos))
        self.assertEqual(values["choice"], (1 << ord("a"), False))
        self.assertEqual(values["pred"], (0, True))
        self.assertEqual(values["tail"], ((1 << ord("a")) | (1 << ord("b")), False))

    def test_repository_contract_and_output(self):
        source = GRAMMAR.read_text(encoding="utf-8")
        contract = json.loads(CONTRACT.read_text(encoding="utf-8"))
        ids = json.loads(LAYOUT.read_text(encoding="utf-8"))["ids"]
        grammar = Grammar(source)
        values = guarded_first(grammar, source, contract, ids)
        self.assertEqual(len(values), 475)
        self.assertEqual(len(contract["guarded_rules"]), 54)
        self.assertEqual(values["pre_clause"], (0, True))
        self.assertEqual(values["relative_clause"], ((1 << ids["GOI"]) | (1 << ids["NOI"]), False))
        self.assertEqual(render(source, contract, ids), OUTPUT.read_text(encoding="utf-8"))
        # A changed nullable production cannot retain its old reject gate.
        changed = source.replace("relative_clause  <- GOI_clause free* term GEhU_elidable? free*",
                                 "relative_clause  <- GOI_clause? free* term? GEhU_elidable? free*")
        self.assertNotEqual(source, changed)
        with self.assertRaisesRegex(ValueError, "unsafe FIRST gate"):
            render(changed, contract, ids)

    def test_guard_assumption_changes_fail_closed(self):
        source = GRAMMAR.read_text(encoding="utf-8")
        contract = json.loads(CONTRACT.read_text(encoding="utf-8"))
        ids = json.loads(LAYOUT.read_text(encoding="utf-8"))["ids"]
        for old, new in (
            ("pre_clause      <- sa_clause? si_clause? BAhE_clause*", "pre_clause      <- SA?"),
            ("SA    <- &cmavo ( s a ) &post_word", "SA    <- &cmavo ( s a / s a i ) &post_word"),
        ):
            self.assertIn(old, source)
            changed = source.replace(old, new)
            with self.assertRaisesRegex(ValueError, "guard assumption changed|changed gate rule"):
                render(changed, contract, ids)

if __name__ == "__main__":
    unittest.main()
