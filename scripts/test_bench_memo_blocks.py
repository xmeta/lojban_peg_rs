import copy
import unittest
from collections import Counter

from bench_memo_blocks import BLOCKS, TARGETS, LAYOUTS, rows, schedule, summarize
from test_summarize_memo_frontier import fixture


def synthetic():
    timing=fixture()
    refs=rows(timing)
    report={"complete":True,"schedule":schedule(),"rows":refs,"blocks":[]}
    for order in schedule():
        block={"order":order,"targets":{}}
        for target in TARGETS:
            block["targets"][target]={}
            for n in LAYOUTS:
                data=[]
                for ref in refs:
                    factor={"default":100,"soa":110,"packed":90}[n]
                    m={"elapsed_ns":[factor*ref["batches"][target]]*7,
                       "individual_ns":[factor]*64,"semantic":copy.deepcopy(ref["semantic"]),
                       "memo_bytes":32768 if n=="default" else 24576}
                    if target=="wasm":
                        m["memory_bytes"]=1507328
                    data.append(m)
                block["targets"][target][n]=data
        report["blocks"].append(block)
    return report,timing


class Tests(unittest.TestCase):
    def test_schedule(self):
        s=schedule()
        self.assertEqual(len(s),24)
        self.assertEqual(set(Counter(tuple(x["layouts"]) for x in s).values()),{4})
        self.assertEqual(set(Counter(tuple(x["targets"]) for x in s).values()),{12})
        self.assertEqual(s,schedule())

    def test_full_synthetic(self):
        r,t=synthetic()
        s=summarize(r,t)
        self.assertEqual(s["family_size"],336)
        self.assertEqual(s["batch_samples"],56448)
        self.assertEqual(s["individual_samples"],516096)
        self.assertAlmostEqual(s["conditional_median_ratio_bounds"]["packed_vs_default"]["native_parse"]["geometric_mean"][1],.9)
        self.assertFalse(s["simultaneous_bounds_verified"])
        self.assertEqual(s["formal_admission"],"hold")

    def test_missing_block(self):
        r,t=synthetic()
        r["blocks"].pop()
        with self.assertRaises(ValueError):
            summarize(r,t)

    def test_invalid_semantic(self):
        r,t=synthetic()
        r["blocks"][0]["targets"]["native"]["packed"][0]["semantic"]["end"]=-999
        with self.assertRaises(ValueError):
            summarize(r,t)

    def test_invalid_samples(self):
        r,t=synthetic()
        r["blocks"][0]["targets"]["wasm"]["packed"][0]["individual_ns"][0]=-1
        with self.assertRaises(ValueError):
            summarize(r,t)

    def test_zero_timer_observation(self):
        r,t=synthetic()
        for b in r["blocks"]:
            b["targets"]["native"]["packed"][0]["individual_ns"]=[0]*64
        out=summarize(r,t)
        self.assertEqual(out["individual_zero_observations"]["packed"]["native"],24*64)
        self.assertIsNone(out["conditional_median_ratio_bounds"]["packed_vs_default"]["native_parse"]["individual_latency_point_ratios"]["99"]["geomean_ratio"])
        self.assertEqual(out["formal_admission"],"hold")

    def test_zero_batch_rejected(self):
        r,t=synthetic()
        r["blocks"][0]["targets"]["native"]["packed"][0]["elapsed_ns"][0]=0
        with self.assertRaises(ValueError):
            summarize(r,t)

    def test_wrong_order(self):
        r,t=synthetic()
        r["blocks"][0]["order"]=r["blocks"][1]["order"]
        if r["blocks"][0]["order"]==r["schedule"][0]:
            r["blocks"][0]["order"]={"layouts":[],"targets":[]}
        with self.assertRaises(ValueError):
            summarize(r,t)


if __name__=="__main__":
    unittest.main()
