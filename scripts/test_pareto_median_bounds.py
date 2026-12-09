from fractions import Fraction
from math import comb
import unittest

from pareto_median_bounds import aggregate, median_order_index, simultaneous_median_bounds


class BoundsTests(unittest.TestCase):
    def test_insufficient_six_rounds(self):
        self.assertIsNone(median_order_index(6, 224))
        self.assertIsNone(median_order_index(13, 224))
        self.assertEqual(median_order_index(14, 224), 1)

    def test_exact_coverage_and_maximality(self):
        for n in range(1, 65):
            for m in (1, 2, 224, 336):
                k = median_order_index(n, m)
                def failure(j):
                    return Fraction(2*sum(comb(n, i) for i in range(j)), 2**n)
                if k is None:
                    self.assertGreater(failure(1), Fraction(1, 20*m))
                else:
                    self.assertLessEqual(failure(k), Fraction(1, 20*m))
                    if k < (n+1)//2:
                        self.assertGreater(failure(k+1), Fraction(1, 20*m))

    def test_interval_and_aggregate(self):
        family = {"a": [0.8]*14, "b": [1.2]*14}
        bounds = simultaneous_median_bounds(family, ["a", "b"])
        self.assertEqual(bounds, {"a": [0.8]*3, "b": [1.2]*3})
        result = aggregate(list(bounds.values()))
        self.assertEqual(result["worst_case"], [1.2]*3)
        self.assertAlmostEqual(result["geometric_mean"][1], (0.8*1.2)**0.5)

    def test_missing_extra_duplicate_unbalanced(self):
        for family, keys in (({"a": [1]}, ["a", "b"]), ({"a": [1]}, ["a", "a"]),
                             ({"a": [1], "b": [1]}, ["a"]),
                             ({"a": [1], "b": [1, 1]}, ["a", "b"])):
            with self.subTest(keys=keys), self.assertRaises(ValueError):
                simultaneous_median_bounds(family, keys)

    def test_bad_ratios(self):
        for x in (0, -1, float("inf"), float("nan"), True):
            with self.subTest(x=x), self.assertRaises(ValueError):
                simultaneous_median_bounds({"a": [x]}, ["a"])


if __name__ == "__main__":
    unittest.main()
