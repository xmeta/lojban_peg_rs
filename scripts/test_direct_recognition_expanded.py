#!/usr/bin/env python3
"""Replay and preserve expanded limit-equivalence failures without admitting them."""
import copy
import gzip
import json
import unittest

from bench_direct_recognition_expanded import ROOT, CONFIGS, LIMITS, plan, verify, validate

FIXTURE = ROOT / "benchmarks/memo-layouts-20261209/post-pr62/direct-recognition-expanded-6612b95.json.gz"


class ReplayTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.report = json.loads(gzip.decompress(FIXTURE.read_bytes()))

    def reject(self, mutate):
        d = copy.deepcopy(self.report)
        mutate(d)
        with self.assertRaises(ValueError):
            verify(d)

    def test_replay_and_gate(self):
        s = verify(self.report)
        self.assertEqual(s["input_count"], 5615)
        self.assertEqual(s["calls_per_config"], 123530)
        self.assertEqual(s["formal_admission"], "HOLD")
        expected = {"standard": 0, "recognition-12k": 0, "recognition-6k": 234,
                    "recognition-3k": 244, "recognition-1536": 1222, "recognition-768": 1274}
        self.assertEqual(set(expected), set(CONFIGS))
        for n, count in expected.items():
            v = s["configs"][n]
            self.assertEqual(v["mismatch_calls"], count)
            self.assertEqual(v["semantic_gate"], "FAIL" if count else "PASS")
            self.assertEqual(v["fresh_reuse_differences"], 0)
            self.assertEqual(v["mismatch_kinds"], {"resource-limit-transition": count} if count else {})
            self.assertNotIn("128", v["mismatch_limits"])

    def test_counterexamples(self):
        cases = self.report["cases"]
        row_index = {r: i for i, r in enumerate(plan(cases))}
        for n, data, limit in (("recognition-6k", b"zo le cu valsi", 12),
                               ("recognition-3k", b"zo o cu valsi", 12),
                               ("recognition-1536", b"mi si cadzu", 12),
                               ("recognition-768", b"sauy", 12)):
            i = next(i for i,c in enumerate(cases) if c["rule"] == 0 and c["input_hex"] == data.hex())
            j = row_index[i,limit]
            ref = self.report["configs"]["standard"]["results"][j]
            self.assertEqual(ref, self.report["configs"]["recognition-12k"]["results"][j])
            self.assertEqual(ref[0], ref[1])
            actual = self.report["configs"][n]["results"][j]
            self.assertEqual(actual[0], actual[1])
            self.assertEqual(actual[0][0:2], [-1,2])
            self.assertEqual(ref[0][1], 0)

    def test_reject_forged_admission(self):
        self.reject(lambda d: d["summary"].update(formal_admission="ACCEPTED"))

    def test_reject_forged_small_gate(self):
        self.reject(lambda d: d["summary"]["configs"]["recognition-1536"].update(semantic_gate="PASS"))

    def test_reject_wrong_source(self):
        self.reject(lambda d: d["source_sha256"].update({"Cargo.toml":"0"*64}))

    def test_reject_missing_input(self):
        self.reject(lambda d: d["cases"].pop())

    def test_reject_missing_limit(self):
        self.reject(lambda d: d["limits"].pop())

    def test_reject_missing_result(self):
        self.reject(lambda d: d["configs"]["recognition-3k"]["results"].pop())

    def test_validate_semantic_shape(self):
        for v in ([1,2,1],[-2,0,0],[-1,3,0],[-1,0,2],[-1,0,False]):
            with self.assertRaises(ValueError):
                validate(v,1)


if __name__ == "__main__":
    unittest.main()
