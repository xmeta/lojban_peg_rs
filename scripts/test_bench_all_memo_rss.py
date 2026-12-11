#!/usr/bin/env python3
"""Synthetic positive/negative controls for the preregistered RSS protocol."""
import gzip
import json
import unittest
from pathlib import Path

from bench_all_memo_rss import BLOCKS, CALLS, CAPACITY, LAYOUTS, PLAN, PAIRS, calibration, summarize, validate_rss
from bench_memo_blocks import rows

ROOT = Path(__file__).resolve().parents[1]
ARCHIVE = ROOT / "benchmarks/memo-layouts-20261209"


def fixture():
    timing=json.loads(gzip.decompress((ARCHIVE/"exact-dcae4b1/timing.json.gz").read_bytes()))
    refs=rows(timing)
    screen={"layouts":{n:{"native_parser_bytes":CAPACITY[n]+132512} for n in LAYOUTS}}
    def cal():
        return {"baseline":{"touched_bytes":0,"peak_rss_bytes":2048*1024},
                "touched":{"touched_bytes":8*1024*1024,"peak_rss_bytes":10240*1024}}
    doc={"complete":True,"schedule":PLAN,"calls_per_process":CALLS,"rows":refs,
         "calibration":{n:{"before":cal(),"after":cal()} for n in LAYOUTS},"blocks":[]}
    for i,o in enumerate(PLAN):
        layouts={}
        for n in LAYOUTS:
            layouts[n]=[{**{k:r[k] for k in ("case","rule","mode","input_hex")},
                          "semantic":r["semantic"],"memo_bytes":CAPACITY[n],
                          "parser_bytes":screen["layouts"][n]["native_parser_bytes"],
                          "peak_rss_bytes":(2048+j+i+(0 if n=="default" else -32))*1024}
                         for j,r in enumerate(refs)]
        doc["blocks"].append({"order":o,"layouts":layouts})
    return doc,timing,screen


class Tests(unittest.TestCase):
    def test_complete(self):
        d,t,s=fixture()
        r=summarize(d,t,s)
        self.assertEqual(r["processes"],5488)
        self.assertEqual(r["parser_calls"],43904)
        self.assertEqual(r["family_size"],21)
        self.assertEqual(r["layouts"]["half"]["matched_row_delta_median_bytes"],-32768)
        self.assertEqual(r["layouts"]["half"]["within_row_range_median_bytes"],13*1024)
        self.assertEqual(r["layouts"]["default"]["observed_max_bytes"],(2048+55+13)*1024)
        self.assertFalse(r["simultaneous_bounds_verified"])
        self.assertEqual(r["formal_admission"],"hold")

    def test_incomplete(self):
        d,t,s=fixture();d["blocks"].pop()
        with self.assertRaises(ValueError):summarize(d,t,s)

    def test_bad_order(self):
        d,t,s=fixture();d["blocks"][0]["order"]={"layouts":[]}
        with self.assertRaises(ValueError):summarize(d,t,s)

    def test_wrong_geometry(self):
        d,t,s=fixture();d["blocks"][0]["layouts"]["tag"][0]["memo_bytes"]+=1
        with self.assertRaises(ValueError):summarize(d,t,s)

    def test_bad_row_identity(self):
        d,t,s=fixture();d["blocks"][0]["layouts"]["tag"][0]["rule"]=-1
        with self.assertRaises(ValueError):summarize(d,t,s)

    def test_invalid_rss(self):
        for v in (0,-1024,True,1025,1024.0):
            with self.assertRaises(ValueError):validate_rss(v)

    def test_failed_calibration(self):
        d,t,s=fixture()
        d["calibration"]["tag"]["after"]["touched"]["peak_rss_bytes"]=2048*1024
        with self.assertRaises(ValueError):summarize(d,t,s)

    def test_missing_layout(self):
        d,t,s=fixture();del d["blocks"][0]["layouts"]["tag2"]
        with self.assertRaises(ValueError):summarize(d,t,s)

if __name__=="__main__":
    unittest.main()
