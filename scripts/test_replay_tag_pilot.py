import copy
import hashlib
import json
import unittest
from unittest.mock import patch

from bench_tag_pilot import LAYOUTS, CAPACITIES, SOURCES, ORDERS, rows, aggregate
from replay_tag_pilot import verify
from test_summarize_memo_frontier import fixture as timing_fixture


def fixture():
    timing=timing_fixture()
    raw=json.dumps(timing).encode()
    refs=rows(timing)
    report={"schema":1,"revision":"a"*40,"source_hashes":dict.fromkeys(SOURCES,"e"*64),
            "provenance":copy.deepcopy(timing["provenance"]),
            "timing_raw_sha256":hashlib.sha256(raw).hexdigest(),
            "started_at":"2026-12-09T00:00:00+00:00","finished_at":"2026-12-09T00:01:00+00:00",
            "rows":refs,"orders":ORDERS,"layouts":{},"blocks":[],"complete":True}
    for n,feature in LAYOUTS.items():
        rr=[]
        for ref in refs:
            rr.append({**{k:ref[k] for k in ("case","rule","mode","input_hex")},
                        "runs":[{"semantic":copy.deepcopy(ref["semantic"]),"instructions":1000,
                                 "linear_stack_bytes":100,"stack_region_access_bytes":90,
                                 "combined_stack_region_bytes":100} for _ in range(3)]})
        report["layouts"][n]={"features":feature,"native_sha256":"a"*64,"wasm_sha256":"b"*64,
                              "witness_sha256":"c"*64,"probe_sha256":"d"*64,"wasm_bytes":10000,
                              "wasm_resources":{"memo_bytes":CAPACITIES[n],"memory_bytes":65536,
                                                "stack_top":4096,"rows":rr}}
    for i,order in enumerate(ORDERS):
        b={"order":order,"targets":{}}
        for t in (("native","wasm") if i%2==0 else ("wasm","native")):
            b["targets"][t]={}
            for n in order:
                rs=[]
                for ref in refs:
                    item={"semantic":copy.deepcopy(ref["semantic"]),"memo_bytes":CAPACITIES[n],
                          "elapsed_ns":[1000]*7,"individual_ns":[0, *([100]*63)]}
                    if t=="native":
                        item["parser_bytes"]=131072+CAPACITIES[n]
                    else:
                        item["memory_bytes"]=65536
                    rs.append(item)
                b["targets"][t][n]={"rows":rs}
                if t=="native":
                    b["targets"][t][n]["peak_rss_bytes"]=2**20
        report["blocks"].append(b)
    report["summary"]=aggregate(report,timing)
    return report,raw


class Tests(unittest.TestCase):
    def test_valid(self):
        d,t=fixture()
        r=verify(d,t,verify_git=False)
        self.assertEqual(r["summary"]["timing_batch_samples"],12544)
        self.assertEqual(r["individual_observations_retained"],114688)
        self.assertEqual(r["formal_admission"],"hold")

    def test_missing_layout(self):
        d,t=fixture()
        d["layouts"].pop("tag")
        with self.assertRaises(ValueError):
            verify(d,t,verify_git=False)

    def test_conflicting_source(self):
        d,t=fixture()
        d["source_hashes"]["Cargo.toml"]="f"*64
        with patch("replay_tag_pilot.SOURCES",tuple(d["source_hashes"])):
            with self.assertRaisesRegex(ValueError,"conflicting source hash: Cargo.toml"):
                verify(d,t,verify_git=True)

    def test_wrong_order(self):
        d,t=fixture()
        b=d["blocks"][0]
        b["targets"]={"wasm":b["targets"]["wasm"],"native":b["targets"]["native"]}
        with self.assertRaises(ValueError):
            verify(d,t,verify_git=False)

    def test_negative_individual(self):
        d,t=fixture()
        d["blocks"][0]["targets"]["native"]["tag"]["rows"][0]["individual_ns"][0]=-1
        with self.assertRaises(ValueError):
            verify(d,t,verify_git=False)

    def test_bad_stack(self):
        d,t=fixture()
        d["layouts"]["tag"]["wasm_resources"]["rows"][0]["runs"][0]["linear_stack_bytes"]=-1
        with self.assertRaises(ValueError):
            verify(d,t,verify_git=False)


if __name__=="__main__":
    unittest.main()
