#!/usr/bin/env python3
"""Replay practical paired measurements; reject incomplete or forged evidence."""
import copy
import gzip
import json
import unittest

from bench_direct_recognition_practical import ROOT, verify, schedule

FIXTURE = ROOT / "benchmarks/memo-layouts-20261209/post-pr62/direct-recognition-practical-005db44.json.gz"


class ReplayTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.report = json.loads(gzip.decompress(FIXTURE.read_bytes()))

    def reject(self, mutate):
        d = copy.deepcopy(self.report)
        mutate(d)
        with self.assertRaises(ValueError):
            verify(d)

    def test_replay(self):
        s = verify(self.report)
        self.assertEqual(s["blocks"], 24)
        self.assertEqual(s["timing_samples"], 3024)
        self.assertEqual(s["pool_reuse_checks"], 49152)
        self.assertEqual(s["group_sizes"], {"short-composition": 48, "morphology": 48,
                                           "long-text": 12, "editor-edits": 135})
        self.assertEqual(s["formal_admission"], "HOLD")
        self.assertFalse(s["simultaneous_bounds_verified"])
        self.assertEqual(schedule().count(["12k", "bitmap"]), 12)
        self.assertEqual(schedule().count(["bitmap", "12k"]), 12)
        self.assertGreater(s["reuse_equal_group_geomean"]["geometric_mean"][0], 1)
        self.assertLess(s["fresh_equal_group_geomean"]["geometric_mean"][2], 1)
        self.assertLess(s["pool_anonymous_1024_ratio_median"], 1)

    def test_missing_block(self):
        self.reject(lambda d: d["blocks"].pop())

    def test_wrong_order(self):
        self.reject(lambda d: d["blocks"][0]["order"].reverse())

    def test_bad_timing(self):
        self.reject(lambda d: d["blocks"][0]["configs"]["bitmap"]["timings"][0].__setitem__(0,0))

    def test_wrong_geometry(self):
        self.reject(lambda d: d["blocks"][0]["configs"]["bitmap"]["geometry"].update(parser_bytes=1))

    def test_bad_semantics(self):
        self.reject(lambda d: d["blocks"][0]["configs"]["bitmap"]["semantics"][0][0].__setitem__(0,-2))

    def test_pool_reuse_difference(self):
        self.reject(lambda d: d["blocks"][0]["configs"]["bitmap"]["pool_semantics"].pop())

    def test_missing_source(self):
        self.reject(lambda d: d["source_sha256"].pop("Cargo.toml"))

    def test_forged_admission(self):
        self.reject(lambda d: d["summary"].update(formal_admission="ACCEPTED"))

    def test_forged_interval(self):
        self.reject(lambda d: d["summary"].update(simultaneous_bounds_verified=True))


if __name__ == "__main__":
    unittest.main()
