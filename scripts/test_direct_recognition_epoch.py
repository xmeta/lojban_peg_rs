#!/usr/bin/env python3
"""Epoch-key replay and tamper controls, keeping formal admission HOLD."""
import copy
import gzip
import json
import unittest
from bench_direct_recognition import ROOT, verify as verify_instructions
from bench_direct_recognition_expanded import verify as verify_expanded

DIR = ROOT / "benchmarks/memo-layouts-20261209/post-pr62"
NAME = "recognition-key-epoch"


class ReplayTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.expanded = json.loads(gzip.decompress((DIR / "direct-recognition-epoch-expanded-03bfad9.json.gz").read_bytes()))
        cls.instructions = json.loads(gzip.decompress((DIR / "direct-recognition-epoch-instructions-388c439.json.gz").read_bytes()))

    def test_expanded(self):
        s = verify_expanded(self.expanded)
        self.assertEqual(s["input_count"], 5615)
        self.assertEqual(s["calls_per_config"], 123530)
        self.assertEqual(s["formal_admission"], "HOLD")
        v = s["configs"][NAME]
        self.assertEqual((v["parser_bytes"], v["memo_bytes"]), (9632, 8196))
        self.assertEqual(v["mismatch_calls"], 0)
        self.assertEqual(v["fresh_reuse_differences"], 0)
        self.assertEqual(v["semantic_gate"], "PASS")

    def test_instructions(self):
        s = verify_instructions(self.instructions)
        self.assertEqual(s["formal_admission"], "HOLD")
        v = s["configs"][NAME]
        self.assertEqual((v["parser_bytes"], v["memo_bytes"]), (9632, 8196))
        self.assertEqual(v["limit_calls"], 2406)
        self.assertEqual(v["semantic_gate"], "PASS")
        self.assertGreater(v["instructions_geomean_ratio"], 1)

    def reject(self, report, verify, mutate):
        d = copy.deepcopy(report)
        mutate(d)
        with self.assertRaises(ValueError):
            verify(d)

    def test_reject_expanded_forged_admission(self):
        self.reject(self.expanded, verify_expanded, lambda d: d["summary"].update(formal_admission="ACCEPTED"))

    def test_reject_wrong_schema(self):
        self.reject(self.expanded, verify_expanded, lambda d: d.update(schema=2))
        self.reject(self.instructions, verify_instructions, lambda d: d.update(schema=6))

    def test_reject_source(self):
        self.reject(self.expanded, verify_expanded, lambda d: d["source_sha256"].update({"Cargo.toml": "0"*64}))

    def test_reject_instruction_forgery(self):
        self.reject(self.instructions, verify_instructions,
                    lambda d: d["summary"]["configs"][NAME].update(instructions_geomean_ratio=.5))

    def test_reject_instruction_wrong_recipe(self):
        self.reject(self.instructions, verify_instructions, lambda d: d["configs"][NAME]["build"].pop())


if __name__ == "__main__":
    unittest.main()
