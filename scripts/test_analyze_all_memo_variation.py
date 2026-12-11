#!/usr/bin/env python3
import math
import unittest
from bench_all_memo import LAYOUTS
from bench_all_memo_blocks import schedule
from analyze_all_memo_variation import diagnostics, correlation
from verify_memo_variation import compare


class Tests(unittest.TestCase):
    def setUp(self):
        self.orders=[r["layouts"] for r in schedule()]
        self.targets=[r["targets"].index("native") for r in schedule()]
        self.time=list(range(28))

    def run_matrix(self, matrix):
        return diagnostics(matrix,self.orders,self.targets,self.time)

    def test_additive_position_and_drift(self):
        matrix=[{n:0.03*i+0.1*j+0.02*o.index(n) for j,n in enumerate(LAYOUTS)}
                for i,o in enumerate(self.orders)]
        r=self.run_matrix(matrix)
        self.assertAlmostEqual(r["position_max_min_ratio"],math.exp(.12))
        self.assertAlmostEqual(r["common_second_vs_first_stratum"],math.exp(.42))
        self.assertAlmostEqual(r["common_block_time_correlation"],1)
        for j,n in enumerate(LAYOUTS):
            for x in r["candidate_stratum_ratios"][n]:
                self.assertAlmostEqual(x,math.exp(.1*j))

    def test_replay_comparison(self):
        compare({"x":[1,1.0]}, {"x":[1,1.0+1e-12]})
        for other in ({"x":[True,1.0]}, {"x":[1,1.001]}, {"y":[1,1.0]}):
            with self.assertRaises(ValueError):
                compare({"x":[1,1.0]},other)

    def test_constant_correlation_unresolved(self):
        self.assertIsNone(correlation([1,1,1],[1,2,3]))

    def test_target_order_effect(self):
        r=self.run_matrix([{n:0.1*k for n in LAYOUTS} for k in self.targets])
        self.assertAlmostEqual(r["common_target_second_vs_first"],math.exp(.1))

    def test_reject_order_corruption(self):
        self.orders[0]=self.orders[1]
        with self.assertRaises(ValueError):
            self.run_matrix([{n:0 for n in LAYOUTS} for _ in range(28)])

    def test_reject_missing_and_nonfinite(self):
        matrix=[{n:0 for n in LAYOUTS} for _ in range(28)]
        with self.assertRaises(ValueError):
            self.run_matrix(matrix[:-1])
        matrix[0]["default"]=float("nan")
        with self.assertRaises(ValueError):
            self.run_matrix(matrix)


if __name__=="__main__":
    unittest.main()
