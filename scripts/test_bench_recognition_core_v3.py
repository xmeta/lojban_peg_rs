#!/usr/bin/env python3
import copy
import gzip
import json
import unittest
from bench_recognition_core_v3 import ROOT, PATHS, DRIVERS, DECLARATION, transform, harnesses, summarize_report
from bench_memo_blocks import rows

class Tests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.sources={p:(ROOT/p).read_bytes() for p in PATHS}
        p=ROOT/"benchmarks/memo-layouts-20261209"
        cls.refs=rows(json.loads(gzip.decompress((p/"exact-dcae4b1/timing.json.gz").read_bytes())))
        cls.fixture=json.loads(gzip.decompress((p/"post-pr62/recognition-v2-65e0978.json.gz").read_bytes()))
        for key in ("configs","wasm"):
            cls.fixture[key]["separate_full"]=cls.fixture[key].pop("generic_full")
    def test_original_preserved(self):
        out=transform(self.sources)
        self.assertEqual(out["src/lib.rs"],self.sources["src/lib.rs"]+DECLARATION)
        for p in PATHS[1:]:
            self.assertEqual(out[p],self.sources[p])
            self.assertEqual(out["src/recognition/"+p.rsplit("/",1)[1]],self.sources[p].replace(b"use crate::LojbanParser;",b"use super::RecognitionParser;").replace(b"impl LojbanParser {",b"impl RecognitionParser {"))
        self.assertEqual(len(out),6)
    def test_concrete_type(self):
        s=transform(self.sources)["src/recognition/mod.rs"]
        self.assertIn(b"const N: usize = 0;",s)
        self.assertIn(b"pub struct RecognitionParser {",s)
        self.assertNotIn(b"ParserCore",s)
        self.assertNotIn(b"parse_bytes_ast",s)
        self.assertEqual(s.count(b"pub struct"),1)
        self.assertEqual(DECLARATION.count(b'#[cfg(not(target_arch = "wasm32"))]'),2)
    def test_deterministic_generation(self):
        self.assertEqual(transform(self.sources),transform(dict(reversed(list(self.sources.items())))))
    def test_missing_anchor(self):
        d=dict(self.sources);d["src/grammar.rs"]=d["src/grammar.rs"].replace(b"impl LojbanParser {",b"impl Missing {")
        with self.assertRaises(ValueError):transform(d)
    def test_matched_harness(self):
        s=(ROOT/DRIVERS[1]).read_bytes()
        a=harnesses(s,"baseline")[0]
        self.assertEqual(a,harnesses(s,"separate_full")[0])
        self.assertEqual(a,harnesses(s,"recognition")[0].replace(b"RecognitionParser as LojbanParser",b"LojbanParser"))
    def test_aggregate(self):
        r=summarize_report(self.fixture,self.refs)
        self.assertEqual(r["configs"]["recognition"]["parser_bytes"],13720)
        self.assertEqual(r["configs"]["separate_full"]["limit_calls"],4812)
        self.assertEqual(r["wasm"]["separate_full"]["calls"],168)
        self.assertEqual(r["formal_admission"],"hold")
    def test_identity_is_not_assumed(self):
        d=copy.deepcopy(self.fixture)
        d["wasm"]["separate_full"]["wasm_sha256"]="f"*64
        self.assertFalse(summarize_report(d,self.refs)["wasm"]["separate_full"]["wasm_binary_identical"])
        d["wasm"]["separate_full"]["wasm_sha256"]=d["wasm"]["baseline"]["wasm_sha256"]
        self.assertTrue(summarize_report(d,self.refs)["wasm"]["separate_full"]["wasm_binary_identical"])
    def test_wrong_semantics(self):
        d=copy.deepcopy(self.fixture);d["wasm"]["separate_full"]["measurements"]["rows"][0]["runs"][0]["semantic"]["end"]+=1
        with self.assertRaises(ValueError):summarize_report(d,self.refs)
    def test_missing_limit(self):
        d=copy.deepcopy(self.fixture);d["configs"]["recognition"]["limits"].pop()
        with self.assertRaises(ValueError):summarize_report(d,self.refs)
if __name__=="__main__":unittest.main()
