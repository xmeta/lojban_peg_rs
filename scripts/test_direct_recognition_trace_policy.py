#!/usr/bin/env python3
"""Validate actual access streams, fixed-stream counterfactuals and policy evidence."""
import copy
import gzip
import json
import unittest

from bench_direct_recognition import ROOT, verify as verify_policy
from bench_direct_recognition_trace import EVENT, index, trace_stats, verify as verify_trace

DIR = ROOT / "benchmarks/memo-layouts-20261209/post-pr62"


class ReplayTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.trace = json.loads(gzip.decompress((DIR / "direct-recognition-trace-bd243a3.json.gz").read_bytes()))
        cls.policy = json.loads(gzip.decompress((DIR / "direct-recognition-policy-b60ad77.json.gz").read_bytes()))

    def test_trace(self):
        s = verify_trace(self.trace)
        self.assertEqual(s["formal_admission"], "HOLD")
        v = s["configs"]["1536"]
        self.assertEqual(v["counts"]["lookups"], 26295)
        self.assertEqual(v["counts"]["hit"], 755)
        self.assertEqual(v["counts"]["repeated_misses"], 69)
        self.assertEqual(v["fixed_stream_two_choice"]["hits"], 780)
        selected = [v["rules"][str(i)] for i in (11, 227, 262, 268, 276, 278)]
        self.assertEqual(sum(r["lookups"] for r in selected), 13848)
        self.assertEqual(sum(r.get("hit", 0) for r in selected), 0)
        self.assertEqual(sum(r["stores"] for r in selected), 13848)

    def test_synthetic_trace(self):
        # Positions differing by 128 alias for the same rule in a low-7 map.
        a = (3 << 32) | (1 << 10) | 11
        b = (131 << 32) | (1 << 10) | 11
        i = index(a, 128, "low")
        self.assertEqual(i, index(b, 128, "low"))
        raw = b"".join(EVENT.pack(*v) for v in [(0, i, a, 0), (2, i, a, 0),
                        (0, i, a, a), (0, i, b, a), (2, i, b, a), (1, i, a, b)])
        s = trace_stats(raw, 128, "low")
        self.assertEqual(s["counts"]["lookups"], 4)
        self.assertEqual(s["counts"]["hit"], 1)
        self.assertEqual(s["counts"]["collision_miss"], 2)
        self.assertEqual(s["counts"]["same_generation_eviction"], 1)
        self.assertEqual(s["counts"]["repeated_misses"], 1)
        self.assertEqual(s["fixed_stream_two_choice"]["hits"], 2)
        with self.assertRaises(ValueError):
            trace_stats(raw[:-1], 128, "low")
        with self.assertRaises(ValueError):
            trace_stats(EVENT.pack(0, i, a, b), 128, "low")

    def test_policy(self):
        s = verify_policy(self.policy)
        two = s["configs"]["recognition-1536-two"]
        skip = s["configs"]["recognition-1536-skip"]
        self.assertEqual(two["semantic_gate"], "PASS")
        self.assertEqual(skip["semantic_gate"], "FAIL")
        self.assertEqual(skip["limit_mismatch_count"], 2)
        self.assertEqual(two["parser_bytes"], 2968)
        self.assertGreater(two["instructions_geomean_vs_1536"], 1)
        self.assertGreater(skip["instructions_geomean_vs_1536"], 1)
        self.assertEqual([x["index"] for x in skip["first_limit_mismatches"]], [809, 809])
        self.assertEqual([x["invocation"] for x in skip["first_limit_mismatches"]], [0, 1])
        self.assertEqual(s["formal_admission"], "HOLD")

    def test_reject_trace_source(self):
        bad = copy.deepcopy(self.trace)
        bad["source_sha256"]["Cargo.toml"] = "0"*64
        with self.assertRaises(ValueError):
            verify_trace(bad)

    def test_reject_trace_event(self):
        bad = copy.deepcopy(self.trace)
        row = next(r for r in bad["configs"]["1536"]["rows"] if r["events"])
        row["trace_hex"] = "ff" + row["trace_hex"][2:]
        with self.assertRaises(ValueError):
            verify_trace(bad)

    def test_reject_trace_summary(self):
        bad = copy.deepcopy(self.trace)
        bad["summary"]["configs"]["1536"]["hit_rate"] = 1.0
        with self.assertRaises(ValueError):
            verify_trace(bad)

    def test_reject_policy_claim(self):
        bad = copy.deepcopy(self.policy)
        bad["summary"]["configs"]["recognition-1536-skip"]["semantic_gate"] = "PASS"
        with self.assertRaises(ValueError):
            verify_policy(bad)

    def test_reject_policy_recipe(self):
        bad = copy.deepcopy(self.policy)
        bad["configs"]["recognition-1536-two"]["build"].pop()
        with self.assertRaises(ValueError):
            verify_policy(bad)


if __name__ == "__main__":
    unittest.main()
