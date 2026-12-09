#!/usr/bin/env python3
import copy
import unittest

from pareto_admission import COMPUTE, GUARDS, LAYOUTS, MEMORY, METRICS, POLICY, evaluate


def candidate(memory, compute):
    return {
        "hard_constraints": True,
        "simultaneous_bounds_verified": True,
        "metrics": {k: [v, v, v] for keys, v in ((MEMORY, memory), (COMPUTE, compute)) for k in keys},
        "guards": {k: [1, 1, 1] for k in GUARDS},
    }


def manifest():
    return {
        "policy": POLICY, "baseline": "default", "revision": "a"*40,
        "corpus_sha256": "b"*64, "environment_sha256": "c"*64,
        "candidates": {"default": candidate(100, 100), "soa": candidate(90, 110),
                       "packed": candidate(90, 95)},
    }


class AdmissionTests(unittest.TestCase):
    def test_joint_improvement(self):
        r = evaluate(manifest())
        self.assertEqual(r["confirmed_frontier"], ["packed"])
        self.assertEqual(r["confirmed_dominated"]["default"], ["packed"])
        self.assertEqual(r["confirmed_dominated"]["soa"], ["packed"])
        self.assertEqual(r["selected_default"], "packed")

    def test_tradeoff_not_joint_improvement(self):
        d = manifest()
        d["candidates"]["packed"] = candidate(110, 90)
        r = evaluate(d)
        self.assertEqual(set(r["confirmed_frontier"]), set(LAYOUTS))
        self.assertEqual(r["selected_default"], "default")

    def test_equal_metric_is_not_dominance(self):
        d = manifest()
        d["candidates"] = {k: candidate(100, 100) for k in LAYOUTS}
        r = evaluate(d)
        self.assertEqual(set(r["confirmed_frontier"]), set(LAYOUTS))
        self.assertEqual(r["selected_default"], "default")

    def test_one_objective_improvement_not_automatic_default(self):
        d = manifest()
        d["candidates"]["packed"] = candidate(90, 100)
        r = evaluate(d)
        self.assertEqual(r["confirmed_frontier"], ["packed"])
        self.assertIsNone(r["selected_default"])

    def test_unverified_bounds(self):
        d = manifest()
        d["candidates"]["soa"]["simultaneous_bounds_verified"] = False
        self.assertEqual(evaluate(d)["status"], "hold")
        self.assertEqual(evaluate(d)["confirmed_frontier"], [])

    def test_missing_measurement(self):
        d = manifest()
        del d["candidates"]["soa"]["metrics"][METRICS[0]]
        r = evaluate(d)
        self.assertIsNone(r["selected_default"])
        self.assertIn("soa", r["unresolved"])

    def test_overlapping_intervals(self):
        d = manifest()
        d["candidates"]["packed"]["metrics"] = {k: [80, 90, 120] for k in METRICS}
        r = evaluate(d)
        self.assertEqual(r["status"], "hold")
        self.assertIn("packed", r["point_frontier_complete_subset"])
        self.assertNotIn("packed", r["confirmed_frontier"])

    def test_regression(self):
        d = manifest()
        d["candidates"]["packed"]["guards"][GUARDS[0]] = [1.06, 1.07, 1.08]
        r = evaluate(d)
        self.assertIn("packed", r["excluded"])
        self.assertEqual(r["selected_default"], "default")

    def test_uncertain_regression(self):
        d = manifest()
        d["candidates"]["packed"]["guards"][GUARDS[0]] = [0.9, 1.0, 1.06]
        r = evaluate(d)
        self.assertIsNone(r["selected_default"])
        self.assertIn("packed", r["unresolved"])

    def test_unverified_regression_not_exclusion(self):
        d = manifest()
        d["candidates"]["soa"]["simultaneous_bounds_verified"] = False
        d["candidates"]["soa"]["guards"][GUARDS[0]] = [1.06, 1.07, 1.08]
        r = evaluate(d)
        self.assertNotIn("soa", r["excluded"])
        self.assertIsNone(r["selected_default"])

    def test_failed_constraint(self):
        d = manifest()
        d["candidates"]["soa"]["hard_constraints"] = False
        r = evaluate(d)
        self.assertIn("soa", r["excluded"])
        self.assertEqual(r["selected_default"], "packed")

    def test_invalid_input(self):
        for value in ([0, 0, 0], [1, float("nan"), 2], [2, 1, 3], [True, 1, 1], [1, 2]):
            d = manifest()
            d["candidates"]["packed"]["metrics"][METRICS[0]] = value
            with self.subTest(value=value), self.assertRaises(ValueError):
                evaluate(d)

    def test_missing_candidate(self):
        d = manifest()
        del d["candidates"]["soa"]
        with self.assertRaises(ValueError):
            evaluate(d)

    def test_equal_balanced_score_hold(self):
        d = manifest()
        d["candidates"]["soa"] = candidate(80, 90)
        d["candidates"]["packed"] = candidate(90, 80)
        r = evaluate(d)
        self.assertEqual(r["status"], "hold_tied_default")
        self.assertIsNone(r["selected_default"])

    def test_input_not_mutated(self):
        d = manifest()
        before = copy.deepcopy(d)
        evaluate(d)
        self.assertEqual(d, before)


if __name__ == "__main__":
    unittest.main()
