#!/usr/bin/env python3
import itertools
import copy
import unittest

from bench_memo_frontier import cases, LAYOUTS
from summarize_memo_frontier import digest, summarize
from test_memo_measurement_provenance import fixture as provenance_fixture


def fixture():
    corpus = [{"case": n, "rule": r, "input_hex": b.hex()} for n, r, b in cases()]
    provenance = provenance_fixture()
    report = {"schema": 2, "provenance": provenance,
              "started_at": "2026-12-09T00:00:00+00:00", "finished_at": "2026-12-09T00:01:00+00:00",
              "complete": True, "layouts": LAYOUTS, "revision": "a"*40,
              "platform": provenance["platform"], "rust": provenance["rust"], "node": provenance["node"], "cpu_affinity": [0],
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
                        m["semantic"] = copy.deepcopy(row["semantic"])
                        runs[name] = m
                    rounds.append({"order": order, "runs": runs})
                row["targets"][target] = {"batch": 8, "rounds": rounds,
                                         "pilot_semantic": copy.deepcopy(row["semantic"]),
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

    def test_mislabeled_positive_is_rejected(self):
        d = fixture()
        row = next(r for r in d["cases"] if r["case"] == "word-valid" and r["rule"] == 5)
        row["semantic"].update(end=-1, accepted=False)
        with self.assertRaises(ValueError):
            summarize(d)

    def test_missing_per_run_semantic(self):
        d = fixture()
        del d["cases"][0]["targets"]["native"]["rounds"][0]["runs"]["packed"]["semantic"]
        with self.assertRaises(ValueError):
            summarize(d)

    def test_per_run_ast_mismatch(self):
        d = fixture()
        d["cases"][0]["targets"]["wasm"]["rounds"][5]["runs"]["soa"]["semantic"]["ast"]["sha256_le"] = "b"*64
        with self.assertRaises(ValueError):
            summarize(d)

    def test_per_run_semantic_wrong_type(self):
        d = fixture()
        d["cases"][0]["targets"]["native"]["rounds"][0]["runs"]["default"]["semantic"]["error"] = False
        with self.assertRaises(ValueError):
            summarize(d)

    def test_missing_pilot(self):
        d = fixture()
        del d["cases"][0]["targets"]["native"]["pilot_semantic"]
        with self.assertRaises(ValueError):
            summarize(d)

    def test_schema_downgrade(self):
        d = fixture()
        del d["schema"]
        with self.assertRaises(ValueError):
            summarize(d)

    def test_inconsistent_environment(self):
        d = fixture()
        d["provenance"]["cpu"] = 2
        with self.assertRaises(ValueError):
            summarize(d)

    def test_bad_time_range(self):
        d = fixture()
        d["finished_at"] = "2025-01-01T00:00:00+00:00"
        with self.assertRaises(ValueError):
            summarize(d)

    def test_corrupt_corpus(self):
        d = fixture()
        d["corpus"][0]["rule"] = 6
        with self.assertRaises(ValueError):
            summarize(d)


if __name__ == "__main__":
    unittest.main()
