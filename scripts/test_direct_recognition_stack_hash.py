#!/usr/bin/env python3
"""Replay equal-capacity hash and guarded-stack experiments, with negative controls."""
import copy
import gzip
import json
import unittest

from bench_direct_recognition import ROOT, verify as verify_hash
from bench_direct_recognition_stack import verify as verify_stack

DIR = ROOT / "benchmarks/memo-layouts-20261209/post-pr62"


class ReplayTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.stack = json.loads(gzip.decompress((DIR / "direct-recognition-stack-203e45c.json.gz").read_bytes()))
        cls.hash = json.loads(gzip.decompress((DIR / "direct-recognition-hash-203e45c.json.gz").read_bytes()))

    def reject(self, report, verify, mutate):
        bad = copy.deepcopy(report)
        mutate(bad)
        with self.assertRaises(ValueError):
            verify(bad)

    def test_stack(self):
        s = verify_stack(self.stack)
        self.assertEqual(s["successful_parser_calls"], 420)
        self.assertEqual(s["positive_calibrations"], 10)
        self.assertEqual(s["negative_calibrations"], 10)
        self.assertEqual(s["formal_admission"], "hold")
        for cfg in s["configs"].values():
            self.assertEqual(cfg["parse"]["max_write_extent_lower_bound_bytes"], 16096)
            self.assertEqual(cfg["parse"]["max_successful_guarded_capacity_bytes"], 16384)

    def test_hash(self):
        s = verify_hash(self.hash)
        self.assertEqual(s["formal_admission"], "HOLD")
        for v in s["configs"].values():
            self.assertEqual(v["semantic_gate"], "PASS")
        high = s["configs"]["recognition-1536-high"]
        fold = s["configs"]["recognition-1536-fold"]
        self.assertEqual(high["parser_bytes"], 2968)
        self.assertEqual(fold["parser_bytes"], 2968)
        self.assertLess(high["instructions_geomean_vs_1536"], 1)
        self.assertGreater(fold["instructions_geomean_vs_1536"], 1)

    def test_reject_stack_source(self):
        self.reject(self.stack, verify_stack, lambda d: d["source_sha256"].update({"Cargo.toml": "0"*64}))

    def test_reject_stack_calibration(self):
        self.reject(self.stack, verify_stack, lambda d: d["configs"]["recognition-12k"]["parse"]["calibration"][0].update(undersized_exit=0))

    def test_reject_stack_missing_row(self):
        self.reject(self.stack, verify_stack, lambda d: d["configs"]["recognition-768"]["parse"]["measurements"].pop())

    def test_reject_stack_claim(self):
        self.reject(self.stack, verify_stack, lambda d: d["summary"].update(formal_admission="ACCEPTED"))

    def test_reject_hash_recipe(self):
        self.reject(self.hash, verify_hash, lambda d: d["configs"]["recognition-1536-high"]["build"].pop())

    def test_reject_hash_claim(self):
        self.reject(self.hash, verify_hash, lambda d: d["summary"]["configs"]["recognition-1536-high"].update(instructions_geomean_vs_1536=0.5))

    def test_reject_hash_forged_gate(self):
        self.reject(self.hash, verify_hash, lambda d: d["summary"]["configs"]["recognition-1536-fold"].update(semantic_gate="FAIL"))

    def test_reject_hash_control_limit_difference(self):
        self.reject(self.hash, verify_hash, lambda d: d["configs"]["recognition-1536"]["limits"][0]["results"][0].update(end=-99))


if __name__ == "__main__":
    unittest.main()
