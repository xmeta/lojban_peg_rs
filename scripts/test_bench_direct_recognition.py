#!/usr/bin/env python3
"""Replay the fixed direct recognition screen and reject corrupted evidence."""
import copy
import gzip
import json
from pathlib import Path
import unittest

from bench_direct_recognition import ROOT, verify

FIXTURE = ROOT / "benchmarks/memo-layouts-20261209/post-pr62/direct-recognition-ead036b.json.gz"


class ReplayTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.report = json.loads(gzip.decompress(FIXTURE.read_bytes()))

    def reject(self, mutate):
        report = copy.deepcopy(self.report)
        mutate(report)
        with self.assertRaises(ValueError):
            verify(report)

    def test_replay(self):
        result = verify(self.report)
        self.assertEqual(result["formal_admission"], "HOLD")
        self.assertEqual([v["parser_bytes"] for v in result["configs"].values()],
                         [13720, 7576, 4504])

    def test_source_identity(self):
        self.reject(lambda d: d["source_sha256"].update({"Cargo.toml": "0"*64}))

    def test_harness_identity(self):
        self.reject(lambda d: d["harness_sha256"].__setitem__(0, "0"*64))

    def test_provenance_identity(self):
        self.reject(lambda d: d["provenance"]["files"].update({"Cargo.toml": "0"*64}))

    def test_missing_measurement(self):
        self.reject(lambda d: d["configs"]["recognition-6k"]["rows"].pop())

    def test_limit_difference(self):
        self.reject(lambda d: d["configs"]["recognition-3k"]["limits"][0]["results"][0].update(end=0))

    def test_bad_counter(self):
        self.reject(lambda d: d["configs"]["recognition-3k"]["rows"][0]["counts"][0].__setitem__(0, 0))

    def test_wrong_capacity(self):
        self.reject(lambda d: d["configs"]["recognition-3k"].update(memo_bytes=6144))

    def test_summary_forgery(self):
        self.reject(lambda d: d["summary"]["configs"]["recognition-3k"].update(instructions_geomean_ratio=0.1))

    def test_wrong_smoke(self):
        self.reject(lambda d: d["configs"]["recognition-6k"]["smoke"]["ast"].update(exit=0))


if __name__ == "__main__":
    unittest.main()
