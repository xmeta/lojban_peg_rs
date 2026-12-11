import copy
import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch
from build_experimental_variants import ROOT, recognition_cli
from verify_experimental_variants import verify_metadata, verify_files, sha

class Tests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.m=json.loads((ROOT/"benchmarks/memo-layouts-20261209/post-pr62/variant-pilot-f684705.json").read_bytes())
    def test_metadata(self):
        self.assertEqual(verify_metadata(self.m),self.m)
    def test_recognition_cli(self):
        src=recognition_cli((ROOT/"src/main.rs").read_bytes())
        self.assertNotIn(b"parse_bytes_ast",src)
        self.assertIn(b"AST unsupported",src)
        self.assertIn(b"process::exit(2)",src)
    def reject(self,fn):
        m=copy.deepcopy(self.m);fn(m)
        with self.assertRaises(ValueError):verify_metadata(m)
    def test_publication_rejected(self):
        self.reject(lambda m:m.update(official_release=True))
    def test_approved_status_rejected(self):
        self.reject(lambda m:m.update(status="APPROVED"))
    def test_missing_profile(self):
        self.reject(lambda m:m["artifacts"].pop("recognition"))
    def test_wrong_feature(self):
        self.reject(lambda m:m["artifacts"]["compact"].update(features=""))
    def test_bad_source(self):
        self.reject(lambda m:m["artifacts"]["recognition"]["source_sha256"].update({"src/main.rs":"0"*64}))
    def test_wrong_ast_exit(self):
        self.reject(lambda m:m["artifacts"]["recognition"]["smoke"]["ast"].update(exit=0))
    def test_inconsistent_output(self):
        self.reject(lambda m:m["artifacts"]["recognition"]["smoke"]["valid"].update(stdout="VALID wrong"))
    def test_files(self):
        m=copy.deepcopy(self.m)
        with tempfile.TemporaryDirectory() as tmp:
            folder=Path(tmp)
            (folder/"manifest.json").write_text("{}")
            # Synthetic byte fixtures: test file verification, not a compiler run.
            for n,a in m["artifacts"].items():
                data=n.encode();a.update(bytes=len(data),sha256=sha(data))
                p=folder/a["filename"];p.write_bytes(data);p.chmod(0o755)
            self.assertEqual(verify_files(m,folder),m)
            p.write_bytes(b"tampered")
            with self.assertRaises(ValueError):verify_files(m,folder)
if __name__=="__main__":unittest.main()
