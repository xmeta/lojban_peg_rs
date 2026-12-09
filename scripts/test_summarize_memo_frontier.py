#!/usr/bin/env python3
import itertools
import unittest

from bench_memo_frontier import cases, LAYOUTS
from summarize_memo_frontier import digest, summarize


def fixture():
    corpus = [{"case": n, "rule": r, "input_hex": b.hex()} for n, r, b in cases()]
    report = {"complete": True, "layouts": LAYOUTS, "revision": "a"*40,
              "platform": "test", "rust": "test", "node": "test", "cpu_affinity": [0],
              "corpus": corpus, "corpus_sha256": digest(corpus),
              "samples": 10, "rounds": 6, "warmup_batches": 3, "cases": []}
    for n, rule, data in cases():
        for mode in ("parse", "ast"):
            row = {"case": n, "rule": rule, "mode": mode, "bytes": len(data), "targets": {}}
            row["semantic"] = {"end": len(data), "error": 0, "max_pos": len(data),
                               "truncated": False, "accepted": True,
                               "ast": {"words": 0, "sha256_le": "a"*64}}
            if n == "word-invalid":
                row["semantic"].update(end=-1, accepted=False)
            for target in ("native", "wasm"):
                rounds = []
                for order in itertools.permutations(LAYOUTS):
                    runs = {}
                    for name, time in zip(LAYOUTS, (100, 110, 95)):
                        memo = 32768 if name == "default" else 24576
                        m = {"memo_bytes": memo, "samples_ns": [time]*10, "median_ns": time}
                        if target == "native":
                            m.update(parser_bytes=memo+131072, peak_rss_bytes=2**20)
                        else:
                            m["memory_bytes"] = 2**20
                        runs[name] = m
                    rounds.append({"order": order, "runs": runs})
                row["targets"][target] = {"batch": 8, "rounds": rounds,
                                         "paired_median_ratios": dict(zip(LAYOUTS, (1, 1.1, .95)))}
            report["cases"].append(row)
    return report


class SummaryTests(unittest.TestCase):
    def test_projection_not_admission(self):
        r = summarize(fixture())
        self.assertEqual(r["exploratory_projection_frontier"], ["packed"])
        self.assertEqual(r["case_modes"], 56)
        self.assertEqual(r["samples"], 20160)
        self.assertEqual(r["formal_decision"]["status"], "hold")
        self.assertIsNone(r["formal_decision"]["selected_default"])

    def test_incomplete_report(self):
        d = fixture()
        d["complete"] = False
        with self.assertRaises(ValueError):
            summarize(d)

    def test_missing_row(self):
        d = fixture()
        d["cases"].pop()
        with self.assertRaises(ValueError):
            summarize(d)

    def test_tampered_median(self):
        d = fixture()
        d["cases"][0]["targets"]["native"]["rounds"][0]["runs"]["soa"]["median_ns"] = 1
        with self.assertRaises(ValueError):
            summarize(d)

    def test_tampered_ratio(self):
        d = fixture()
        d["cases"][0]["targets"]["native"]["paired_median_ratios"]["soa"] = .1
        with self.assertRaises(ValueError):
            summarize(d)

    def test_wrong_capacity(self):
        d = fixture()
        d["cases"][0]["targets"]["wasm"]["rounds"][0]["runs"]["packed"]["memo_bytes"] = 32768
        with self.assertRaises(ValueError):
            summarize(d)

    def test_unbalanced_orders(self):
        d = fixture()
        rounds = d["cases"][0]["targets"]["wasm"]["rounds"]
        rounds[-1]["order"] = rounds[0]["order"]
        with self.assertRaises(ValueError):
            summarize(d)

    def test_mislabeled_positive_is_visible(self):
        d = fixture()
        row = next(r for r in d["cases"] if r["case"] == "word-valid" and r["rule"] == 5)
        row["semantic"].update(end=-1, accepted=False)
        result = summarize(d)
        self.assertEqual(result["semantic_caveats"], [{"case": "word-valid", "rule": 5,
                                                       "mode": "parse", "accepted": False}])
        self.assertIsNone(result["formal_decision"]["selected_default"])

    def test_corrupt_corpus(self):
        d = fixture()
        d["corpus"][0]["rule"] = 6
        with self.assertRaises(ValueError):
            summarize(d)


if __name__ == "__main__":
    unittest.main()
