#!/usr/bin/env python3
import gzip
import json
import unittest
from pathlib import Path
from bench_memo_pool_rss import COUNTS, PLAN, LAYOUTS, CAPACITY, summarize, validate_snapshots
from bench_memo_blocks import rows

ROOT=Path(__file__).resolve().parents[1]
ARCHIVE=ROOT/"benchmarks/memo-layouts-20261209"

def fixture():
    t=json.loads(gzip.decompress((ARCHIVE/"exact-dcae4b1/timing.json.gz").read_bytes()))
    refs=rows(t)
    s={"layouts":{n:{"native_parser_bytes":CAPACITY[n]+132512} for n in LAYOUTS}}
    layouts={}
    for n in LAYOUTS:
        size=s["layouts"][n]["native_parser_bytes"]
        snapshots=[{"count":0,"rss":[2048*1024,1024*1024,1536*1024]}]
        for c in COUNTS[1:]:
            d=c*size
            snapshots.append({"count":c,"rss":[2048*1024+d,1024*1024+d,1536*1024+d],
                              "memo_bytes":CAPACITY[n],"parser_bytes":size})
        layouts[n]={"snapshots":snapshots,"semantics":[{"index":i,"semantic":refs[i%len(refs)]["semantic"]}
                                                       for i in range(COUNTS[-1])]}
    d={"complete":True,"plan":PLAN,"counts":list(COUNTS),"rows":refs,
       "blocks":[{"order":o,"layouts":layouts} for o in PLAN]}
    return d,t,s

class Tests(unittest.TestCase):
    def test_fixed_pool(self):
        d,t,s=fixture()
        r=summarize(d,t,s)
        self.assertEqual(r["processes"],98)
        self.assertEqual(r["retained_instances_checked"],100352)
        self.assertEqual(r["layouts"]["half"]["median_anon_delta_per_parser_bytes"],CAPACITY["half"]+132512)
        self.assertFalse(r["simultaneous_bounds_verified"])
        self.assertEqual(r["formal_admission"],"hold")
    def test_missing_block(self):
        d,t,s=fixture();d["blocks"].pop()
        with self.assertRaises(ValueError):summarize(d,t,s)
    def test_invalid_anon(self):
        d,t,s=fixture();r=d["blocks"][0]["layouts"]["half"]["snapshots"][-1]
        r["rss"][1]=r["rss"][0]+1024
        with self.assertRaises(ValueError):summarize(d,t,s)
    def test_unobserved_pool(self):
        d,t,s=fixture();r=d["blocks"][0]["layouts"]["half"]["snapshots"][-1]
        r["rss"]=[2048*1024,1024*1024,1536*1024]
        with self.assertRaises(ValueError):summarize(d,t,s)
    def test_wrong_object_size(self):
        d,t,s=fixture();d["blocks"][0]["layouts"]["half"]["snapshots"][-1]["parser_bytes"]+=8
        with self.assertRaises(ValueError):summarize(d,t,s)
    def test_missing_semantics(self):
        d,t,s=fixture();d["blocks"][0]["layouts"]["half"]["semantics"].pop()
        with self.assertRaises(ValueError):summarize(d,t,s)
    def test_wrong_index(self):
        d,t,s=fixture();d["blocks"][0]["layouts"]["half"]["semantics"][0]["index"]=1
        with self.assertRaises(ValueError):summarize(d,t,s)
    def test_wrong_layout(self):
        d,t,s=fixture();del d["blocks"][0]["layouts"]["half"]
        with self.assertRaises(ValueError):summarize(d,t,s)
if __name__=="__main__":unittest.main()
