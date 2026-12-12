import collections
import copy
import hashlib
import itertools
import json
import unittest
from unittest.mock import patch

from bench_all_memo_blocks import BLOCKS, BUILD, CAPACITY, LAYOUTS, PAIRS, SOURCES, schedule, summarize
from replay_all_memo_blocks import replay
from test_replay_all_memo import fixture as screen_fixture


def fixture():
    screen, raw = screen_fixture()
    screen_raw = json.dumps(screen).encode()
    refs = screen["rows"][:2]
    assert {r["mode"] for r in refs} == {"parse", "ast"}
    provenance = copy.deepcopy(screen["provenance"])
    sources = dict.fromkeys(SOURCES, "e"*64)
    for name in sources.keys() & provenance["files"].keys():
        sources[name] = provenance["files"][name]
    blocks = []
    for order in schedule():
        targets = {}
        for target in ("native", "wasm"):
            targets[target] = {}
            for n,layout in enumerate(LAYOUTS):
                samples = []
                for ref in refs:
                    row = {"elapsed_ns":[(100+n)*ref["batches"][target]]*7,
                           "individual_ns":[100+n]*64,"memo_bytes":CAPACITY[layout],
                           "semantic":ref["semantic"]}
                    if target=="wasm":
                        row["memory_bytes"]=screen["layouts"][layout]["wasm"]["memory_bytes"]
                    samples.append(row)
                targets[target][layout] = samples
        blocks.append({"order":order,"targets":targets,
                       "started_at":"2026-12-11T01:00:00+00:00",
                       "finished_at":"2026-12-11T01:00:00+00:00"})
    r = {"schema":1,"scope":"seven-layout paired-block timing","build":BUILD,
         "revision":"a"*40,"sources":sources,"provenance":provenance,
         "screen_raw_sha256":hashlib.sha256(screen_raw).hexdigest(),
         "timing_raw_sha256":hashlib.sha256(raw).hexdigest(),
         "schedule":schedule(),"rows":refs,"blocks":blocks,"complete":True,
         "started_at":"2026-12-11T00:00:00+00:00","finished_at":"2026-12-11T02:00:00+00:00",
         "binaries":{n:{"native_sha256":"a"*64,"wasm_sha256":x["wasm_sha256"]}
                     for n,x in screen["layouts"].items()}}
    with patch("bench_all_memo_blocks.rows",return_value=refs):
        r["summary"]=summarize(r,json.loads(raw),screen)
    return r,raw,screen_raw


class Tests(unittest.TestCase):
    def test_schedule(self):
        p=schedule()
        self.assertEqual(len(p),BLOCKS)
        self.assertEqual(len(PAIRS),21)
        self.assertEqual(p,schedule())
        for group in (p[:14],p[14:]):
            self.assertEqual(len({tuple(b["layouts"]) for b in group}),14)
            self.assertEqual(collections.Counter(tuple(b["targets"]) for b in group),
                             {("native","wasm"):7,("wasm","native"):7})
            for i in range(7):
                self.assertEqual(collections.Counter(b["layouts"][i] for b in group),dict.fromkeys(LAYOUTS,2))
            carry=collections.Counter(x for b in group for x in zip(b["layouts"],b["layouts"][1:]))
            self.assertEqual(carry,dict.fromkeys(itertools.permutations(LAYOUTS,2),2))

    def check(self,r,t,s):
        with patch("bench_all_memo_blocks.rows",return_value=r["rows"]):
            return replay(r,t,s,verify_git=False)

    def test_valid(self):
        r,t,s=fixture()
        v=self.check(r,t,s)
        self.assertEqual(v["family_size"],84)
        self.assertEqual(v["blocks"],28)
        self.assertFalse(v["simultaneous_bounds_verified"])
        self.assertEqual(v["formal_admission"],"hold")
        self.assertAlmostEqual(v["conditional_median_ratio_bounds"]["soa_vs_default"]["native_parse"]["geometric_mean"][1],1.01)

    def test_missing_block(self):
        r,t,s=fixture();r["blocks"].pop()
        with self.assertRaises(ValueError): self.check(r,t,s)

    def test_wrong_order(self):
        r,t,s=fixture();r["blocks"][0]["order"]["layouts"].reverse()
        with self.assertRaises(ValueError): self.check(r,t,s)

    def test_wrong_binary(self):
        r,t,s=fixture();r["binaries"]["tag"]["wasm_sha256"]="f"*64
        with self.assertRaises(ValueError): self.check(r,t,s)

    def test_wrong_memory(self):
        r,t,s=fixture();r["blocks"][0]["targets"]["wasm"]["half"][0]["memory_bytes"]*=2
        with self.assertRaises(ValueError): self.check(r,t,s)

    def test_screen_link(self):
        r,t,s=fixture();r["screen_raw_sha256"]="f"*64
        with self.assertRaises(ValueError): self.check(r,t,s)

    def test_conflicting_source_hash(self):
        r,t,s=fixture()
        name=next(iter(r["sources"].keys() & r["provenance"]["files"].keys()))
        r["sources"][name]="f"*64
        with self.assertRaises(ValueError): self.check(r,t,s)

    def test_zero_tail(self):
        r,t,s=fixture()
        for b in r["blocks"]:
            b["targets"]["native"]["default"][0]["individual_ns"]=[0]*64
        with patch("bench_all_memo_blocks.rows",return_value=r["rows"]):
            v=summarize(r,json.loads(t),json.loads(s))
        self.assertIsNone(v["conditional_median_ratio_bounds"]["soa_vs_default"]["native_parse"]["individual_latency_point_ratios"]["50"]["geomean_ratio"])


if __name__=="__main__":
    unittest.main()
