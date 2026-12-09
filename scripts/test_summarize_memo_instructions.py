import copy
import json
import unittest

from bench_memo_frontier import LAYOUTS
from summarize_memo_instructions import sha, summarize
from test_summarize_memo_frontier import fixture


def counter_fixture():
    timing = fixture()
    raw = json.dumps(timing).encode()
    p = timing["provenance"]
    c = {"schema": 2, "complete": True, "production_revision": timing["revision"],
         "harness_revision": timing["revision"], "timing_raw_sha256": sha(raw),
         "corpus_sha256": timing["corpus_sha256"], "layouts": LAYOUTS,
         "cpu_affinity": timing["cpu_affinity"], "rust": timing["rust"],
         "provenance": copy.deepcopy(p), "started_at": timing["finished_at"],
         "finished_at": "2026-12-09T00:02:00+00:00",
         "harness_sha256": p["files"]["scripts/parser_bench/native_instructions.rs"],
         "driver_sha256": p["files"]["scripts/bench_memo_instructions.py"],
         "binaries": dict.fromkeys(LAYOUTS, "f"*64),
         "calibrations": {n: {"calibration": [[100, 100, 100], [1000, 1000, 1000]]}
                          for n in LAYOUTS}, "cases": []}
    for row in timing["cases"]:
        t = row["targets"]["native"]
        r = {"case": row["case"], "mode": row["mode"], "rule": row["rule"],
             "batch": t["batch"], "rounds": [], "paired_median_ratios": dict.fromkeys(LAYOUTS, 1)}
        for rd in t["rounds"]:
            r["rounds"].append({"order": rd["order"], "runs": {
                n: {"semantic": copy.deepcopy(row["semantic"]),
                    "counts_enabled_running": [[800, 100, 100] for _ in range(10)],
                    "median_instructions": 800/t["batch"]} for n in LAYOUTS}})
        c["cases"].append(r)
    return raw, c


class CounterTests(unittest.TestCase):
    def test_replay(self):
        raw, c = counter_fixture()
        r = summarize(raw, c)
        self.assertEqual(r["counter_batch_samples"], 10080)
        self.assertEqual(r["per_run_semantic_summaries_verified"], 1008)
        self.assertEqual(r["formal_decision"], "hold")

    def test_incomplete_or_wrong_revision(self):
        for k, v in (("complete", False), ("production_revision", "b"*40),
                     ("timing_raw_sha256", "0"*64), ("harness_sha256", "0"*64)):
            with self.subTest(key=k), self.assertRaises(ValueError):
                raw, c = counter_fixture()
                c[k] = v
                summarize(raw, c)

    def test_other_host(self):
        raw, c = counter_fixture()
        c["provenance"]["host_binding"] = "0"*64
        with self.assertRaises(ValueError):
            summarize(raw, c)

    def test_calibration(self):
        raw, c = counter_fixture()
        c["calibrations"]["packed"]["calibration"][1][0] = 100
        with self.assertRaises(ValueError):
            summarize(raw, c)

    def test_multiplexed_or_zero(self):
        for sample in ([100, 100, 99], [0, 100, 100], [100, True, True]):
            with self.subTest(sample=sample), self.assertRaises(ValueError):
                raw, c = counter_fixture()
                c["cases"][0]["rounds"][0]["runs"]["packed"]["counts_enabled_running"][0] = sample
                summarize(raw, c)

    def test_wrong_semantics(self):
        raw, c = counter_fixture()
        c["cases"][0]["rounds"][0]["runs"]["soa"]["semantic"]["ast"]["sha256_le"] = "b"*64
        with self.assertRaises(ValueError):
            summarize(raw, c)

    def test_wrong_median(self):
        raw, c = counter_fixture()
        c["cases"][0]["rounds"][0]["runs"]["default"]["median_instructions"] = 1
        with self.assertRaises(ValueError):
            summarize(raw, c)

    def test_wrong_paired_ratio(self):
        raw, c = counter_fixture()
        c["cases"][0]["paired_median_ratios"]["packed"] = 0.5
        with self.assertRaises(ValueError):
            summarize(raw, c)


if __name__ == "__main__":
    unittest.main()
