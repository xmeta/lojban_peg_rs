#!/usr/bin/env python3
import copy
import gzip
import json
import unittest
from bench_recognition_core import ROOT, PATHS, CONFIGS, DRIVERS, transform, harnesses, spec_rows, summarize_report
from bench_memo_blocks import rows

class Tests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.sources={p:(ROOT/p).read_bytes() for p in PATHS}
        p=ROOT/"benchmarks/memo-layouts-20261209"
        cls.refs=rows(json.loads(gzip.decompress((p/"exact-dcae4b1/timing.json.gz").read_bytes())))
        old=json.loads(gzip.decompress((p/"post-pr62/screen-f367083.json.gz").read_bytes()))["layouts"]["half_selective"]
        hosted=json.loads(gzip.decompress((p/"post-pr62/hosted-f52787a/layout-limits.json.gz").read_bytes()))
        specs=spec_rows()
        assert hosted["rows"]==specs
        cls.fixture={"complete":True,"rows":cls.refs,"limit_rows":specs,"configs":{}}
        for n in CONFIGS:
            m=[]
            for i,r in enumerate(old["native"]):
                if n=="recognition" and cls.refs[i]["mode"]!="parse":continue
                m.append({"index":i,"batch":r["batch"],"counts":r["counts"],"memo_bytes":12288,
                          "parser_bytes":r["parser_bytes"]-(131072 if n=="recognition" else 0),
                          "rss_bytes":r["peak_rss_bytes"],"semantic":r["semantic"]})
            lim=[{"index":i,"results":v} for i,v in enumerate(hosted["layouts"]["half_selective"]["results"])
                 if n!="recognition" or specs[i]["mode"]=="parse"]
            cls.fixture["configs"][n]={"measurements":m,"limits":lim,"calibration":old["calibration"]}
    def test_transform(self):
        out=transform(self.sources)
        self.assertEqual(set(out),set(PATHS))
        self.assertIn(b"pub type LojbanParser = ParserCore<AST_CAP>;",out[PATHS[0]])
        self.assertIn(b"pub type RecognitionParser = ParserCore<0>;",out[PATHS[0]])
        self.assertIn(b"ast_buf: [u32; N]",out[PATHS[0]])
        self.assertEqual(out[PATHS[0]].count(b"pub fn parse_bytes_ast"),1)
        self.assertIn(b"impl ParserCore<AST_CAP> {",out[PATHS[0]])
    def test_bad_anchor(self):
        for k in PATHS:
            d=dict(self.sources)
            a=b"impl LojbanParser {"
            d[k]=d[k].replace(a,b"impl Other {")
            with self.assertRaises(ValueError):transform(d)
    def test_harness(self):
        source=(ROOT/DRIVERS[1]).read_bytes()
        self.assertEqual(harnesses(source,"baseline"),harnesses(source,"generic_full"))
        for h in harnesses(source,"recognition"):
            self.assertIn(b"RecognitionParser as LojbanParser",h)
            self.assertNotIn(b"parse_bytes_ast",h)
    def test_aggregate(self):
        r=summarize_report(self.fixture,self.refs)
        self.assertEqual(r["configs"]["recognition"]["parser_bytes"],13720)
        self.assertEqual(r["configs"]["recognition"]["screen_rows"],28)
        self.assertEqual(r["configs"]["recognition"]["limit_rows"],1203)
        self.assertEqual(r["formal_admission"],"hold")
    def test_wrong_geometry(self):
        d=copy.deepcopy(self.fixture)
        for r in d["configs"]["recognition"]["measurements"]:r["parser_bytes"]+=8
        with self.assertRaises(ValueError):summarize_report(d,self.refs)
    def test_missing_row(self):
        d=copy.deepcopy(self.fixture);d["configs"]["recognition"]["limits"].pop()
        with self.assertRaises(ValueError):summarize_report(d,self.refs)
    def test_wrong_semantic(self):
        d=copy.deepcopy(self.fixture);d["configs"]["recognition"]["measurements"][0]["semantic"]["end"]+=1
        with self.assertRaises(ValueError):summarize_report(d,self.refs)
    def test_limit_mismatch(self):
        d=copy.deepcopy(self.fixture);d["configs"]["recognition"]["limits"][0]["results"][1]["error"]=99
        with self.assertRaises(ValueError):summarize_report(d,self.refs)
    def test_wrong_counter(self):
        d=copy.deepcopy(self.fixture);d["configs"]["recognition"]["measurements"][0]["counts"][0]=[1,2,1]
        with self.assertRaises(ValueError):summarize_report(d,self.refs)
if __name__=="__main__":unittest.main()
