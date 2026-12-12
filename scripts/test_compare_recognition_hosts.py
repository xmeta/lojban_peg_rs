#!/usr/bin/env python3
"""Synthetic verification controls, not cross-host measurement evidence."""
import copy
import unittest

from compare_recognition_hosts import BASE, BASE_SHA, load, compare, describe, direction
from bench_direct_recognition_practical import summary


class Tests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.base,_=load(BASE,BASE_SHA)
        cls.replica=copy.deepcopy(cls.base)
        cls.replica["provenance"].update(nonce="1"*32,host_binding="2"*64,cpu_model="synthetic control CPU")
        # All timing observations are synthetic, never archived as a real run.
        for b in cls.replica["blocks"]:
            for n in b["configs"]:
                for seq in b["configs"][n]["timings"]:
                    seq[:]=[2*x for x in seq]
        cls.replica["summary"]=summary(cls.replica)

    def test_replication_control(self):
        d=compare(self.base,self.replica)
        self.assertTrue(d["different_reported_cpu"])
        self.assertTrue(d["same_reported_rust_toolchain"])
        self.assertEqual(d["formal_admission"],"HOLD")
        self.assertEqual(d["confirmed_frontier"],[])
        self.assertTrue(all(v["baseline"]==v["replica"] for v in d["directions"].values()))
        a=d["baseline"]["batch_average_tail"]["12k"]["construct-drop"]
        b=d["replica"]["batch_average_tail"]["12k"]["construct-drop"]
        self.assertEqual(a["count"],168)
        self.assertEqual(b["p95_batch_average_ns_per_operation"],2*a["p95_batch_average_ns_per_operation"])

    def test_same_report_refused(self):
        with self.assertRaisesRegex(ValueError,"not a distinct measurement"):
            compare(self.base,self.base)

    def test_semantic_forgery_refused(self):
        d=copy.deepcopy(self.replica)
        d["blocks"][0]["configs"]["bitmap"]["semantics"][0][0][0]=-2
        with self.assertRaises(ValueError): compare(self.base,d)

    def test_source_change_refused(self):
        d=copy.deepcopy(self.replica)
        d["source_sha256"]["Cargo.toml"]="0"*64
        with self.assertRaises(ValueError): compare(self.base,d)

    def test_direction_boundaries(self):
        self.assertEqual(direction([.8,.9,1]),"unresolved")
        self.assertEqual(direction([1,1.1,1.2]),"unresolved")
        self.assertEqual(direction([.8,.9,.99]),"bitmap-faster")
        self.assertEqual(direction([1.01,1.1,1.2]),"12k-faster")

    def test_same_cpu_not_claimed_different(self):
        d=copy.deepcopy(self.replica)
        d["provenance"]["cpu_model"]=self.base["provenance"]["cpu_model"]
        self.assertFalse(compare(self.base,d)["different_reported_cpu"])

    def test_wrong_baseline_hash(self):
        with self.assertRaisesRegex(ValueError,"fixed baseline digest"):
            load(BASE,"0"*64)


if __name__=="__main__":
    unittest.main()
