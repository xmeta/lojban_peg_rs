#!/usr/bin/env python3
import copy
import gzip
import json
import unittest
from pathlib import Path
from bench_smaller_memo import ROOT, OLD, SLOTS, CAPACITY, LAYOUTS, variant, aggregate

class Tests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source=(ROOT/"src/lib.rs").read_bytes()
        p=ROOT/"benchmarks/memo-layouts-20261209"
        cls.timing=json.loads(gzip.decompress((p/"exact-dcae4b1/timing.json.gz").read_bytes()))
        raw=json.loads(gzip.decompress((p/"post-pr62/screen-f367083.json.gz").read_bytes()))
        cls.fixture={**raw,"layouts":{}}
        for n in LAYOUTS:
            v=copy.deepcopy(raw["layouts"]["default" if n=="default" else "half_selective"])
            v["features"]=LAYOUTS[n]
            for r in v["native"]:
                r["memo_bytes"]=CAPACITY[n]
                r["parser_bytes"]-=12288-CAPACITY[n] if n!="default" else 0
            v["wasm"]["memo_bytes"]=CAPACITY[n]
            cls.fixture["layouts"][n]=v
    def test_unpatched_controls(self):
        for n in ("default","half_selective"):
            self.assertEqual(variant(self.source,n),self.source)
    def test_exact_one_literal_changed(self):
        for n,slots in (("quarter_selective",512),("eighth_selective",256)):
            new=OLD.replace(b"1024",str(slots).encode())
            self.assertEqual(variant(self.source,n).replace(new,OLD,1),self.source)
            self.assertEqual(CAPACITY[n],slots*12)
    def test_reject_missing_or_duplicate_capacity(self):
        for s in (self.source.replace(OLD,b""),self.source+OLD):
            with self.assertRaises(ValueError):variant(s,"quarter_selective")
    def test_aggregate_fixture(self):
        r=aggregate(self.fixture,self.timing)
        self.assertEqual(r["native_counter_samples"],672)
        self.assertEqual(r["wasm_resource_calls"],672)
        self.assertEqual(r["formal_admission"],"hold")
    def test_reject_missing_candidate(self):
        d=copy.deepcopy(self.fixture);del d["layouts"]["eighth_selective"]
        with self.assertRaises(ValueError):aggregate(d,self.timing)
    def test_reject_wrong_capacity(self):
        d=copy.deepcopy(self.fixture);d["layouts"]["quarter_selective"]["native"][0]["memo_bytes"]=12288
        with self.assertRaises(ValueError):aggregate(d,self.timing)
    def test_reject_multiplexed_counter(self):
        d=copy.deepcopy(self.fixture);d["layouts"]["quarter_selective"]["native"][0]["counts"][0]=[1,2,1]
        with self.assertRaises(ValueError):aggregate(d,self.timing)

if __name__=="__main__":unittest.main()
