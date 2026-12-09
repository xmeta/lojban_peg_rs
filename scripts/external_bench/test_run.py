import json
import os
from pathlib import Path
import tempfile
import unittest

from run import (HERE, NAMES, fresh_output, measure, percentile, render_verified, report,
                 summary, validate_payload, load_json, check_resolution)


class BenchmarkTests(unittest.TestCase):
    def test_output_refuses_stale_evidence(self):
        with tempfile.TemporaryDirectory() as tmp:
            output = Path(tmp) / 'fresh'
            fresh_output(output)
            old = output / 'external-parsers.md'
            old.write_text('previous run')
            with self.assertRaises(ValueError):
                fresh_output(output)
            self.assertEqual(old.read_text(), 'previous run')

    def test_corpus(self):
        cases = load_json(HERE / "corpus.json")["cases"]
        self.assertEqual(len(cases), len({x["id"] for x in cases}))
        self.assertTrue({"accept", "reject", None} <= {x["expected"] for x in cases})
        self.assertTrue(all(isinstance(x["text"], str) for x in cases))

    def test_protocol(self):
        good = {"status": "accept", "init_ns": 0, "samples_ns": [1, 2]}
        self.assertEqual(validate_payload(good, 2), good)
        for bad in (
            dict(good, status="timeout"), dict(good, status="unknown"),
            dict(good, samples_ns=[1]), dict(good, samples_ns=[0, 1]),
            dict(good, samples_ns=[True, 1]), dict(good, init_ns=-1),
            dict(good, unexpected=1),
        ):
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                validate_payload(bad, 2)

    def test_no_failed_fast_path(self):
        success = {"status": "accept", "init_ns": 1, "samples_ns": list(range(1, 101)),
                   "peak_rss_kib": 10}
        self.assertEqual(summary([success])["timing"]["p99_ns"], 99)
        self.assertIsNone(summary([dict(success, samples_ns=[1])])["timing"]["p99_ns"])
        for status in ("reject", "partial", "ast-truncated", "limit", "ambiguous",
                       "reported-error", "unsupported", "engine-error", "accept-warnings",
                       "timeout", "process-error", "protocol-error"):
            with self.subTest(status=status):
                self.assertIsNone(summary([success, {"status": status}])["timing"])

    def test_report_does_not_rank_mismatched_cases(self):
        s = {"status": "accept", "init_ns": 1, "samples_ns": [1000],
             "peak_rss_kib": 1}
        cases = []
        for id_, expectation, status in (
            ("common", "accept", "accept"), ("truncated", "accept", "ast-truncated"),
            ("unadjudicated", None, "accept"), ("false-positive", "reject", "accept"),
        ):
            cases.append({"id": id_, "bytes": 1, "expected": expectation,
                          "runs": {n: [dict(s, status=status if n == "gencmu" else "accept")]
                                   for n in NAMES}})
        md = render_verified({"environment": {"utc": "test"}, "cases": cases,
                     "implementations": {n: {"revision": n, "binary_bytes": 1}
                                         for n in NAMES}})
        timing = md.split("## Common-success p50 latency")[1]
        self.assertIn("| common |", timing)
        for id_ in ("truncated", "unadjudicated", "false-positive"):
            self.assertNotIn("| " + id_ + " |", timing)

    def test_lock_resolution_rejects_drift(self):
        with tempfile.TemporaryDirectory() as tmp:
            source = Path(tmp) / 'source.lock'
            harness = Path(tmp) / 'harness.lock'
            original = ('[[package]]\nname="a"\nversion="1.0.0"\n'
                        'source="registry+https://example.invalid"\nchecksum="abc"\n')
            source.write_text(original)
            harness.write_text(original + '\n[[package]]\nname="harness"\nversion="0.0.0"\n')
            check_resolution(source, harness)
            for bad in (original.replace('1.0.0', '1.0.1'), original.replace('abc', 'def')):
                harness.write_text(bad)
                with self.assertRaises(ValueError):
                    check_resolution(source, harness)

    def test_process_failure_timeout_protocol_and_success(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            executable = root / "fake"
            for code, expected in (
                ("print('{\"status\":\"accept\",\"init_ns\":1,\"samples_ns\":[100]}')", "accept"),
                ("print('garbage')", "protocol-error"),
                ("raise SystemExit(7)", "process-error"),
                ("import time; time.sleep(10)", "timeout"),
            ):
                executable.write_text("#!/usr/bin/python3\n" + code + "\n")
                executable.chmod(0o700)
                row = measure(executable, b"test", 0, 1, 1,
                              min(os.sched_getaffinity(0)), 256 * 1024 * 1024, root)
                self.assertEqual(row["status"], expected)
                if expected == "accept":
                    self.assertEqual(row["samples_ns"], [100])
                    self.assertGreater(row["peak_rss_kib"], 0)


if __name__ == "__main__":
    unittest.main()
