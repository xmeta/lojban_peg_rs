#!/usr/bin/env python3
"""CLL prose-derived case inventory, observation replay and negative controls."""
import copy
import gzip
import json
import unittest
from collections import Counter

from bench_recognition_cll import ROOT, cases, medial, INITIAL, CONSONANTS, summarize, verify

FIXTURE = ROOT / "benchmarks/memo-layouts-20261209/post-pr62/recognition-cll-6f418c5.json.gz"


class Tests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.report = json.loads(gzip.decompress(FIXTURE.read_bytes()))

    def test_phonotactics(self):
        self.assertEqual(len(INITIAL), 48)
        self.assertEqual(sum(medial(a,b) for a in CONSONANTS for b in CONSONANTS),179)
        for pair in ("bb","bf","cz","cx","kx","xc","xk","mz"):
            self.assertFalse(medial(*pair),pair)
        for pair in ("bl","lb","zm","zl","rb","pf"):
            self.assertTrue(medial(*pair),pair)
        self.assertNotIn("lb",INITIAL)

    def test_inventory(self):
        rows=cases()
        self.assertEqual(len(rows),9849)
        self.assertEqual(Counter((r["group"],r["expected_full"]) for r in rows),
                         {("CCVCV",True):816,("CCVCV",False):4097,
                          ("CVCCV",True):3043,("CVCCV",False):1870,
                          ("ZO",True):4,("ZO",False):1,("LU",True):6,
                          ("LOhU",True):3,("LOhU",False):3,("ZOI",True):3,("ZOI",False):3})

    def test_replay(self):
        s=verify(self.report)
        self.assertEqual((s["rows"],s["expected_positive"],s["expected_negative"]),(9849,3875,5974))
        for v in s["configs"].values():
            self.assertEqual(v["counts"],{"calls":19698,"match":19698})
            self.assertEqual(v["gate"],"PASS")
            self.assertEqual(v["findings"],[])
        self.assertEqual(s["formal_admission"],"HOLD")

    def reject(self,mutate):
        d=copy.deepcopy(self.report)
        mutate(d)
        with self.assertRaises(ValueError):
            verify(d)

    def test_wrong_source(self):
        self.reject(lambda d:d["source_sha256"].update({"grammar/lojban.peg":"0"*64}))

    def test_missing_case(self):
        self.reject(lambda d:d["rows"].pop())

    def test_forged_expectation(self):
        self.reject(lambda d:d["rows"][0].update(expected_full=not d["rows"][0]["expected_full"]))

    def test_forged_admission(self):
        self.reject(lambda d:d["summary"].update(formal_admission="ACCEPTED"))

    def test_wrong_recipe(self):
        self.reject(lambda d:d["configs"]["bitmap"]["build"].pop())

    def test_resource_error_is_not_a_negative_match(self):
        d=copy.deepcopy(self.report)
        i=next(i for i,r in enumerate(d["rows"]) if not r["expected_full"])
        d["configs"]["bitmap"]["results"][i][0]=[-1,2,0]
        s=summarize(d)["configs"]["bitmap"]
        self.assertEqual(s["counts"]["resource_limit"],1)
        self.assertEqual(s["gate"],"HOLD")

    def test_disagreement_not_silently_adjudicated(self):
        d=copy.deepcopy(self.report)
        i=next(i for i,r in enumerate(d["rows"]) if r["expected_full"])
        for v in d["configs"].values():
            v["results"][i]=[[-1,0,0],[-1,0,0]]
        s=summarize(d)
        for v in s["configs"].values():
            self.assertEqual(v["counts"]["cll_rule_difference"],2)
            self.assertEqual(v["gate"],"HOLD")


if __name__=="__main__": unittest.main()
