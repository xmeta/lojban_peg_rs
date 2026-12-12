#!/usr/bin/env python3
import copy
import gzip
import json
import unittest
from bench_recognition_core_v2 import ROOT, PATHS, DRIVERS, CONFIGS, transform, harnesses, summarize_report
from bench_memo_blocks import rows

class Tests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.sources={p:(ROOT/p).read_bytes() for p in PATHS}
        p=ROOT/"benchmarks/memo-layouts-20261209"
        cls.refs=rows(json.loads(gzip.decompress((p/"exact-dcae4b1/timing.json.gz").read_bytes())))
        d=json.loads(gzip.decompress((p/"post-pr62/recognition-cacda2d.json.gz").read_bytes()))
        for n,rec in d["configs"].items():
            rec["measurements"]=[r for r in rec["measurements"] if cls.refs[r["index"]]["mode"]=="parse"]
        screen=json.loads(gzip.decompress((p/"post-pr62/screen-f367083.json.gz").read_bytes()))["layouts"]["half_selective"]
        names=("memory","parse","parse_ast","ast_ptr","ast_len","ast_truncated","ast_rule_count",
               "ast_rule_name_ptr","ast_rule_name_len","input_ptr","input_cap","max_pos","parse_error","memo_bytes")
        w={"wasm_sha256":screen["wasm_sha256"],"witness_sha256":screen["witness_sha256"],
           "probe_sha256":screen["probe_sha256"],"bytes":screen["wasm_bytes"],
           "exports":{k:(2 if k=="memory" else 0) for k in names},
           "abi_test":"Wasm ABI and atomic AST regression tests passed","measurements":screen["wasm"]}
        d["wasm"]={"baseline":copy.deepcopy(w),"generic_full":copy.deepcopy(w)}
        cls.fixture=d
    def test_nongeneric_capacity(self):
        out=transform(self.sources)[PATHS[0]]
        self.assertIn(b"const MEMO_SLOTS: usize",out)
        self.assertIn(b"cache: [Slot; MEMO_SLOTS]",out)
        self.assertIn(b"cache: [Slot::ZERO; MEMO_SLOTS]",out)
        self.assertIn(b"pub const CACHE_SLOTS: usize = MEMO_SLOTS;",out)
        self.assertNotIn(b"cache: [Slot::ZERO; Self::CACHE_SLOTS]",out)
    def test_matched_parse_harness(self):
        source=(ROOT/DRIVERS[1]).read_bytes()
        a=harnesses(source,"baseline")[0]
        self.assertEqual(a,harnesses(source,"generic_full")[0])
        self.assertEqual(a,harnesses(source,"recognition")[0].replace(b"RecognitionParser as LojbanParser",b"LojbanParser"))
        self.assertNotIn(b"parse_bytes_ast",a)
    def test_aggregate(self):
        r=summarize_report(self.fixture,self.refs)
        self.assertEqual(r["configs"]["recognition"]["parser_bytes"],13720)
        self.assertEqual(r["configs"]["baseline"]["screen_rows"],28)
        self.assertEqual(r["wasm"]["baseline"]["calls"],168)
        self.assertEqual(r["formal_admission"],"hold")
    def test_missing_wasm(self):
        d=copy.deepcopy(self.fixture);del d["wasm"]["generic_full"]
        with self.assertRaises(ValueError):summarize_report(d,self.refs)
    def test_wrong_exports(self):
        d=copy.deepcopy(self.fixture);del d["wasm"]["generic_full"]["exports"]["parse_ast"]
        with self.assertRaises(ValueError):summarize_report(d,self.refs)
    def test_wrong_abi_status(self):
        d=copy.deepcopy(self.fixture);d["wasm"]["generic_full"]["abi_test"]=""
        with self.assertRaises(ValueError):summarize_report(d,self.refs)
    def test_wrong_wasm_semantics(self):
        d=copy.deepcopy(self.fixture);d["wasm"]["generic_full"]["measurements"]["rows"][0]["runs"][0]["semantic"]["end"]+=1
        with self.assertRaises(ValueError):summarize_report(d,self.refs)
    def test_wrong_stack(self):
        d=copy.deepcopy(self.fixture);d["wasm"]["generic_full"]["measurements"]["rows"][0]["runs"][0]["combined_stack_region_bytes"]+=1
        with self.assertRaises(ValueError):summarize_report(d,self.refs)
    def test_missing_native_row(self):
        d=copy.deepcopy(self.fixture);d["configs"]["recognition"]["measurements"].pop()
        with self.assertRaises(ValueError):summarize_report(d,self.refs)
if __name__=="__main__":unittest.main()
