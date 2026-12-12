#!/usr/bin/env python3
"""Replay positive and tampered direct timing/pool evidence."""
import copy
from collections import Counter
import gzip
import json
import unittest

from bench_direct_recognition_runtime import ROOT, CONFIGS, BLOCKS, schedule, verify

FIXTURE = ROOT / "benchmarks/memo-layouts-20261209/post-pr62/direct-recognition-runtime-a17224e.json.gz"


class ReplayTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.report = json.loads(gzip.decompress(FIXTURE.read_bytes()))

    def reject(self, mutate):
        report = copy.deepcopy(self.report)
        mutate(report)
        with self.assertRaises(ValueError):
            verify(report)

    def test_plan(self):
        plan = schedule()
        self.assertEqual(len(plan), BLOCKS)
        self.assertTrue(all(set(row) == set(CONFIGS) for row in plan))
        for i in range(len(CONFIGS)):
            self.assertEqual(Counter(row[i] for row in plan), dict.fromkeys(CONFIGS, 5))

    def test_replay(self):
        result = verify(self.report)
        self.assertEqual(result["formal_admission"], "HOLD")
        self.assertFalse(result["simultaneous_bounds_verified"])
        self.assertEqual(result["family_size"], 280)
        self.assertEqual(result["reuse_checks"], 128000)

    def test_reject_missing_block(self):
        self.reject(lambda d: d["blocks"].pop())

    def test_reject_changed_order(self):
        self.reject(lambda d: d["blocks"][0]["order"].reverse())

    def test_reject_source_hash(self):
        self.reject(lambda d: d["source_sha256"].update({"Cargo.lock": "0" * 64}))

    def test_reject_wrong_batch(self):
        self.reject(lambda d: d["blocks"][0]["configs"][CONFIGS[0]]["timing"][0].update(batch=1))

    def test_reject_invalid_measurement(self):
        self.reject(lambda d: d["blocks"][0]["configs"][CONFIGS[0]]["timing"][0]["elapsed_ns"].__setitem__(0, 0))

    def test_reject_semantic_difference(self):
        self.reject(lambda d: d["blocks"][0]["configs"][CONFIGS[0]]["pool"]["semantics"][0].update(end=-1))

    def test_reject_wrong_pool_geometry(self):
        self.reject(lambda d: d["blocks"][0]["configs"][CONFIGS[0]]["pool"]["snapshots"][1].update(parser_bytes=1))

    def test_reject_claim_of_formal_acceptance(self):
        self.reject(lambda d: d["summary"].update(formal_admission="ACCEPTED"))

    def test_reject_claim_of_verified_bounds(self):
        self.reject(lambda d: d["summary"].update(simultaneous_bounds_verified=True))


if __name__ == "__main__":
    unittest.main()
