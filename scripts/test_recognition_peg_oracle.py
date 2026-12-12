#!/usr/bin/env python3
"""Reproduce the independent PEG expectations; preserve unresolved limits."""
import copy
import gzip
import json
import sys
import unittest

from bench_recognition_peg_oracle import ROOT, verify, summarize

FIXTURE = ROOT / "benchmarks/memo-layouts-20261209/post-pr62/recognition-peg-oracle-7fb2cc9.json.gz"


class ReplayTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        sys.setrecursionlimit(100000)
        cls.report = json.loads(gzip.decompress(FIXTURE.read_bytes()))

    def reject(self, mutate, recompute=False):
        d = copy.deepcopy(self.report)
        mutate(d)
        with self.assertRaises(ValueError):
            verify(d,recompute=recompute)

    def test_recompute(self):
        s=verify(self.report,recompute=True)
        self.assertEqual(s["rows"],4123)
        self.assertEqual(s["oracle_evaluated"],4123)
        self.assertEqual(s["oracle_unsupported"],0)
        for v in s["configs"].values():
            self.assertEqual(v["counts"],{"calls":8246,"complete_matches":374,"match":8244,"resource_limit":2})
            self.assertEqual(v["gate"],"HOLD")
            self.assertEqual(len(v["findings"]),2)
            for f in v["findings"]:
                self.assertEqual(f["actual"],[-1,2,132])
                self.assertEqual(f["expected"],{"status":"evaluated","end":236})
        self.assertEqual(s["formal_admission"],"HOLD")

    def test_wrong_source(self):
        self.reject(lambda d:d["source_sha256"].update({"grammar/lojban.peg":"0"*64}))

    def test_missing_row(self):
        self.reject(lambda d:d["rows"].pop())

    def test_wrong_result(self):
        self.reject(lambda d:d["configs"]["bitmap"]["results"][0][0].__setitem__(0,-2))

    def test_forged_gate(self):
        self.reject(lambda d:d["summary"]["configs"]["12k"].update(gate="PASS"))

    def test_wrong_control(self):
        self.reject(lambda d:d["controls"]["vowel-a"].update(mutated=5))

    def test_wrong_recipe(self):
        self.reject(lambda d:d["configs"]["bitmap"]["build"].pop())

    def test_recomputed_oracle_detects_consistent_forgery(self):
        d=copy.deepcopy(self.report)
        i=next(i for i,v in enumerate(d["oracle"]) if v["end"]>0)
        d["oracle"][i]["end"]=-1
        # Even a consistently altered summary cannot make the oracle true.
        d["summary"]=summarize(d)
        with self.assertRaisesRegex(ValueError,"independent oracle replay mismatch"):
            verify(d,recompute=True)


if __name__=="__main__":
    unittest.main()
