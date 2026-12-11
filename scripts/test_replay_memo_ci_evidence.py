"""Negative controls against archived hosted evidence."""
import copy
import gzip
import json
import unittest
from unittest.mock import patch

from bench_parser import ROOT
from replay_memo_ci_evidence import verify_wasm, verify_limits

REV="e31b91a1b55993d28edc30f10abba97bcbf22542"
DIR=ROOT/"benchmarks/memo-layouts-20261209"
ARCHIVE=DIR/"hosted-e31b91a"


class Tests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.timing=gzip.decompress((DIR/"exact-dcae4b1/timing.json.gz").read_bytes())
        cls.wasm=json.loads(gzip.decompress((ARCHIVE/"half-wasm-screen.json.gz").read_bytes()))
        cls.limits=json.loads(gzip.decompress((ARCHIVE/"layout-limits.json.gz").read_bytes()))

    def test_valid(self):
        self.assertEqual(verify_wasm(self.wasm,self.timing,REV)["wasm_calls"],672)
        s=verify_limits(self.limits,REV)
        self.assertEqual(s["parser_calls"],33684)
        self.assertEqual(s["differences"],0)

    def test_wrong_scope(self):
        d=copy.deepcopy(self.wasm)
        d["native_counter_status"]="SUCCESS"
        with self.assertRaises(ValueError):
            verify_wasm(d,self.timing,REV,verify_git=False)

    def test_conflicting_hash(self):
        d=copy.deepcopy(self.wasm)
        path="Cargo.toml"
        d["source_hashes"][path]="f"*64
        with patch("replay_memo_ci_evidence.SOURCES",tuple(d["source_hashes"])), patch("replay_memo_ci_evidence.blob") as git:
            with self.assertRaisesRegex(ValueError,"conflicting source digest"):
                verify_wasm(d,self.timing,REV)
            git.assert_not_called()

    def test_wrong_wasm_summary(self):
        d=copy.deepcopy(self.wasm)
        d["summary"]["native_counter_status"]="SUCCESS"
        with self.assertRaises(ValueError):
            verify_wasm(d,self.timing,REV,verify_git=False)

    def test_wrong_revision(self):
        with self.assertRaises(ValueError):
            verify_limits(self.limits,"a"*40,verify_git=False)

    def test_wrong_corpus(self):
        d=copy.deepcopy(self.limits)
        d["rows"][0]["limit"]=999
        with self.assertRaises(ValueError):
            verify_limits(d,REV,verify_git=False)

    def test_missing_layout(self):
        d=copy.deepcopy(self.limits)
        del d["layouts"]["half"]
        with self.assertRaises(ValueError):
            verify_limits(d,REV,verify_git=False)

    def test_unrecorded_difference(self):
        d=copy.deepcopy(self.limits)
        rows=d["layouts"]["half"]["results"]
        # Use a different but structurally valid diagnostic at a nonempty row.
        for pair,row in zip(rows,d["rows"]):
            if row["bytes"]>0:
                sem=pair[0]
                sem["max_pos"]=1 if sem["max_pos"]==0 else 0
                break
        with self.assertRaisesRegex(ValueError,"wrong recorded differences"):
            verify_limits(d,REV,verify_git=False)


if __name__=="__main__":
    unittest.main()
