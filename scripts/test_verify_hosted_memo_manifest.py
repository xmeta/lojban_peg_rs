#!/usr/bin/env python3
import json
import shutil
import tempfile
import unittest
from pathlib import Path
from verify_hosted_memo_manifest import verify,FIXED
ROOT=Path(__file__).resolve().parents[1]/"benchmarks/memo-layouts-20261209/post-pr62/hosted-f52787a"
class Tests(unittest.TestCase):
    def test_positive(self):self.assertEqual(verify(ROOT),FIXED)
    def test_changed_manifest(self):
        with tempfile.TemporaryDirectory() as t:
            p=Path(t)
            for k,v in (("revision","0"*40),("run_id",1)):
                m=json.loads((ROOT/"manifest.json").read_bytes());m[k]=v
                (p/"manifest.json").write_text(json.dumps(m))
                with self.assertRaises(ValueError):verify(p)
            for k,v in (("id",1),("raw_sha256","0"*64),("zip_sha256","0"*64),("gzip_sha256","0"*64)):
                m=json.loads((ROOT/"manifest.json").read_bytes());m["artifacts"]["limits"][k]=v
                (p/"manifest.json").write_text(json.dumps(m))
                with self.assertRaises(ValueError):verify(p)
    def test_changed_archive(self):
        with tempfile.TemporaryDirectory() as t:
            p=Path(t)
            for f in ROOT.iterdir():shutil.copyfile(f,p/f.name)
            with (p/"limits.zip").open("ab") as f:f.write(b"changed")
            with self.assertRaises(ValueError):verify(p)
if __name__=="__main__":unittest.main()
