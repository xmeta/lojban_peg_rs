#!/usr/bin/env python3
import copy
import gzip
import json
import unittest
from bench_ast_memo_store import ROOT, ANCHOR, NONPURE, CAPACITY, LAYOUTS, variant, aggregate, check_inventory
from bench_smaller_memo import variant as capacity_variant
class Tests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source=(ROOT/"src/lib.rs").read_bytes()
        p=ROOT/"benchmarks/memo-layouts-20261209"
        cls.timing=json.loads(gzip.decompress((p/"exact-dcae4b1/timing.json.gz").read_bytes()))
        raw=json.loads(gzip.decompress((p/"post-pr62/smaller-db61510.json.gz").read_bytes()))
        cls.fixture={**raw,"layouts":{}}
        for n in LAYOUTS:
            base="half_selective" if CAPACITY[n]==12288 else "quarter_selective"
            cls.fixture["layouts"][n]=copy.deepcopy(raw["layouts"][base])
    def test_inventory(self):
        check_inventory("425de8ba504d2584184d61d73f164c999b3641a2")
        self.assertEqual(len(set(NONPURE)),110)
    def test_controls(self):
        for n in ("half_selective","quarter_selective"):
            self.assertEqual(variant(self.source,n),capacity_variant(self.source,n))
    def test_exact_store_patch(self):
        for n in ("half","quarter"):
            base=variant(self.source,n+"_selective")
            changed=variant(self.source,n+"_ast_skip")
            patch=("\n        if self.ast_mode && val >= 0 && matches!(key as u32 & 1023, "+" | ".join(map(str,NONPURE))+") {\n            return;\n        }").encode()
            self.assertEqual(changed,base.replace(ANCHOR,ANCHOR+patch,1))
            self.assertEqual(changed.replace(patch,b"",1),base)
    def test_bad_anchor(self):
        for s in (self.source.replace(ANCHOR,b""),self.source+ANCHOR):
            with self.assertRaises(ValueError):variant(s,"half_ast_skip")
    def test_unknown_variant(self):
        with self.assertRaises(ValueError):variant(self.source,"bad")
    def test_aggregate(self):
        r=aggregate(self.fixture,self.timing)
        self.assertEqual(r["native_counter_samples"],672)
        self.assertEqual(r["wasm_resource_calls"],672)
        self.assertEqual(r["formal_admission"],"hold")
    def test_missing_layout(self):
        d=copy.deepcopy(self.fixture);del d["layouts"]["half_ast_skip"]
        with self.assertRaises(ValueError):aggregate(d,self.timing)
    def test_bad_capacity(self):
        d=copy.deepcopy(self.fixture);d["layouts"]["quarter_ast_skip"]["native"][0]["memo_bytes"]=12288
        with self.assertRaises(ValueError):aggregate(d,self.timing)
    def test_bad_counter(self):
        d=copy.deepcopy(self.fixture);d["layouts"]["half_ast_skip"]["native"][0]["counts"][0]=[1,2,1]
        with self.assertRaises(ValueError):aggregate(d,self.timing)
    def test_bad_semantic(self):
        d=copy.deepcopy(self.fixture);d["layouts"]["quarter_ast_skip"]["native"][0]["semantic"]["end"]+=1
        with self.assertRaises(ValueError):aggregate(d,self.timing)
if __name__=="__main__":unittest.main()
