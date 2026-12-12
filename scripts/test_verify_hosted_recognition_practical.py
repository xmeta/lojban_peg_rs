#!/usr/bin/env python3
import shutil
import tempfile
import unittest
from pathlib import Path

from verify_hosted_recognition_practical import FIXTURE, check_archive, verify


class Tests(unittest.TestCase):
    def test_replay(self):
        d=verify()
        self.assertTrue(d["different_reported_cpu"])
        self.assertTrue(d["same_reported_rust_toolchain"])
        self.assertEqual(d["formal_admission"],"HOLD")
        self.assertEqual(d["confirmed_frontier"],[])
        self.assertFalse(d["independent_review"])
        self.assertEqual(sum(v["baseline"]==v["replica"] for v in d["directions"].values()),7)
        self.assertTrue(all(not x for x in d["binary_hashes_equal"].values()))

    def test_tampering(self):
        with tempfile.TemporaryDirectory() as tmp:
            p=Path(tmp)/"archive"
            shutil.copytree(FIXTURE,p)
            for name in ("artifact.zip","replica.json.gz","comparison.json","run.json","SHA256SUMS"):
                f=p/name
                original=f.read_bytes()
                f.write_bytes(original+b"x")
                with self.assertRaisesRegex(ValueError,"fixed artifact digest differs"):
                    check_archive(p)
                f.write_bytes(original)

    def test_extra_file(self):
        with tempfile.TemporaryDirectory() as tmp:
            p=Path(tmp)/"archive"
            shutil.copytree(FIXTURE,p)
            (p/"unexpected").write_text("x")
            with self.assertRaisesRegex(ValueError,"unexpected artifact inventory"):
                check_archive(p)


if __name__=="__main__":
    unittest.main()
