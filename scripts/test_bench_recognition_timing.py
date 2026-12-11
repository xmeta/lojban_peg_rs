#!/usr/bin/env python3
import copy
import gzip
import json
import unittest
from bench_recognition_timing import ROOT, DRIVERS, MODES, BLOCKS, schedule, runner_source, summary, validate_sample
from bench_memo_blocks import rows

class Tests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        p=ROOT/"benchmarks/memo-layouts-20261209/exact-dcae4b1/timing.json.gz"
        cls.refs=rows(json.loads(gzip.decompress(p.read_bytes())))
        cls.d={"complete":True,"rows":cls.refs,"schedule":schedule(),"blocks":[]}
        for order in schedule():
            b={"order":order,"modes":{}}
            for m,ns in MODES.items():
                r=[r for r in cls.refs if r["mode"]==m]
                b["modes"][m]={n:[{"row":i,"batch":v["batches"]["native"],"memo_bytes":12288,
                                   "elapsed_ns":[90 if n=="recognition" else 100]*7,
                                   "individual_ns":[9 if n=="recognition" else 10]*64,
                                   "semantic":v["semantic"]} for i,v in enumerate(r)] for n in ns}
            cls.d["blocks"].append(b)
    def test_schedule(self):
        plan=schedule();self.assertEqual(len(plan),BLOCKS)
        for group in (plan[i:i+6] for i in range(0,BLOCKS,6)):
            self.assertEqual(len({tuple(b["parse"]) for b in group}),6)
            self.assertEqual(sum(b["modes"][0]=="parse" for b in group),3)
            self.assertEqual(sum(b["ast"][0]=="baseline" for b in group),3)
    def test_matched_runner(self):
        a=(ROOT/DRIVERS[1]).read_bytes()
        p=runner_source(a,"baseline","parse")
        self.assertEqual(p,runner_source(a,"separate_full","parse"))
        self.assertEqual(p,runner_source(a,"recognition","parse").replace(b"RecognitionParser as LojbanParser",b"LojbanParser"))
        self.assertNotIn(b"parse_bytes_ast",p)
        self.assertEqual(runner_source(a,"baseline","ast"),runner_source(a,"separate_full","ast"))
        with self.assertRaises(ValueError):runner_source(a,"recognition","ast")
    def test_aggregate(self):
        r=summary(self.d,self.refs)
        self.assertEqual(r["family_size"],112)
        self.assertEqual(r["processes"],120)
        self.assertEqual(r["batch_samples"],23520)
        self.assertEqual(r["individual_samples"],215040)
        self.assertAlmostEqual(r["comparisons"]["parse"]["recognition_vs_baseline"]["geometric_mean"][1],0.9)
        self.assertEqual(r["formal_admission"],"hold")
        self.assertFalse(r["simultaneous_bounds_verified"])
    def test_bad_plan(self):
        d=copy.deepcopy(self.d);d["blocks"].pop()
        with self.assertRaises(ValueError):summary(d,self.refs)
    def test_bad_row(self):
        d=copy.deepcopy(self.d);d["blocks"][0]["modes"]["parse"]["recognition"][0]["row"]=1
        with self.assertRaises(ValueError):summary(d,self.refs)
    def test_bad_batch(self):
        d=copy.deepcopy(self.d);d["blocks"][0]["modes"]["parse"]["recognition"][0]["batch"]+=1
        with self.assertRaises(ValueError):summary(d,self.refs)
    def test_zero_batch(self):
        d=copy.deepcopy(self.d);d["blocks"][0]["modes"]["parse"]["recognition"][0]["elapsed_ns"][0]=0
        with self.assertRaises(ValueError):summary(d,self.refs)
    def test_zero_individual(self):
        d=copy.deepcopy(self.d)
        for b in d["blocks"]:b["modes"]["parse"]["recognition"][0]["individual_ns"]=[0]*64
        r=summary(d,self.refs)
        self.assertEqual(r["individual_zero_observations"],64*BLOCKS)
        self.assertIsNone(r["comparisons"]["parse"]["recognition_vs_baseline"]["individual_point_ratios"]["50"]["geomean"])
    def test_bad_semantic(self):
        d=copy.deepcopy(self.d);d["blocks"][0]["modes"]["parse"]["recognition"][0]["semantic"]["end"]+=1
        with self.assertRaises(ValueError):summary(d,self.refs)
if __name__=="__main__":unittest.main()
