#!/usr/bin/env python3
import copy
import gzip
import json
import unittest
from bench_recognition_resources import ROOT, DRIVERS, CONFIGS, COUNTS, PLAN, OBJECT, SIZES, pool_source, dual_source, summary
from bench_memo_blocks import rows
class Tests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        p=ROOT/"benchmarks/memo-layouts-20261209/exact-dcae4b1/timing.json.gz"
        cls.refs=rows(json.loads(gzip.decompress(p.read_bytes())))
        parse=[r["semantic"] for r in cls.refs if r["mode"]=="parse"]
        cls.d={"complete":True,"plan":PLAN,"counts":list(COUNTS),"rows":cls.refs,
            "binaries":{n:{"sha256":"a"*64,"file_bytes":100} for n in SIZES},
            "dual_semantics":{n:[r["semantic"] for r in cls.refs] for n in CONFIGS},"blocks":[]}
        for order in PLAN:
            b={"order":order,"configs":{}}
            for n in CONFIGS:
                ss=[]
                for c in COUNTS:
                    delta=((c*OBJECT[n]+4095)//4096)*4096
                    s={"count":c,"rss":[1048576+delta,524288+delta,1048576+delta]}
                    if c:s.update(parser_bytes=OBJECT[n],memo_bytes=12288)
                    ss.append(s)
                b["configs"][n]={"snapshots":ss,"semantics":[parse[i%len(parse)] for i in range(1024)]}
            cls.d["blocks"].append(b)
    def test_harnesses(self):
        a=(ROOT/DRIVERS[1]).read_bytes();b=(ROOT/DRIVERS[2]).read_bytes()
        self.assertEqual(pool_source(a,"baseline"),pool_source(a,"separate_full"))
        self.assertEqual(pool_source(a,"recognition").replace(b"RecognitionParser as LojbanParser",b"LojbanParser"),pool_source(a,"baseline"))
        self.assertNotIn(b"parse_bytes_ast",pool_source(a,"recognition"))
        self.assertEqual(dual_source(b,"recognition").replace(b"RecognitionParser as ParseOnly",b"LojbanParser as ParseOnly"),dual_source(b,"baseline"))
    def test_plan(self):
        self.assertEqual(len(PLAN),12)
        for n in CONFIGS:
            self.assertEqual([sum(b[i]==n for b in PLAN) for i in range(3)],[4,4,4])
    def test_aggregate(self):
        r=summary(self.d,self.refs)
        self.assertEqual(r["retained_reuse_checks"],36864)
        self.assertEqual(r["dual_semantic_checks"],168)
        self.assertEqual(r["formal_admission"],"hold")
        self.assertLess(r["configs"]["recognition"]["paired_anon_ratio_median"],0.1)
    def test_wrong_order(self):
        d=copy.deepcopy(self.d);d["blocks"][0]["order"]=list(reversed(PLAN[0]))
        with self.assertRaises(ValueError):summary(d,self.refs)
    def test_missing_output(self):
        d=copy.deepcopy(self.d);d["blocks"][0]["configs"]["recognition"]["semantics"].pop()
        with self.assertRaises(ValueError):summary(d,self.refs)
    def test_wrong_geometry(self):
        d=copy.deepcopy(self.d);d["blocks"][0]["configs"]["recognition"]["snapshots"][1]["parser_bytes"]+=4
        with self.assertRaises(ValueError):summary(d,self.refs)
    def test_missing_resident_pool(self):
        d=copy.deepcopy(self.d);d["blocks"][0]["configs"]["recognition"]["snapshots"][-1]["rss"]=[1048576,524288,1048576]
        with self.assertRaises(ValueError):summary(d,self.refs)
    def test_wrong_dual_semantics(self):
        d=copy.deepcopy(self.d);d["dual_semantics"]["recognition"][0]["end"]+=1
        with self.assertRaises(ValueError):summary(d,self.refs)
    def test_bad_binary(self):
        d=copy.deepcopy(self.d);d["binaries"]["recognition_dual"]["file_bytes"]=0
        with self.assertRaises(ValueError):summary(d,self.refs)
if __name__=="__main__":unittest.main()
