import copy
import hashlib
import json
import unittest
from unittest.mock import patch

from bench_all_memo import LAYOUTS, CAPACITY, SOURCES, aggregate, rows
from replay_all_memo import verify
from test_summarize_memo_frontier import fixture as timing_fixture


def fixture():
    t=timing_fixture()
    raw=json.dumps(t).encode()
    refs=rows(t)
    r={"schema":1,"scope":"seven-layout post-integration screen","revision":"a"*40,"source_hashes":dict.fromkeys(SOURCES,"e"*64),
       "provenance":copy.deepcopy(t["provenance"]),"timing_raw_sha256":hashlib.sha256(raw).hexdigest(),
       "started_at":"2026-12-10T00:00:00+00:00","finished_at":"2026-12-10T00:01:00+00:00",
       "rows":refs,"layouts":{},"complete":True}
    for n,feat in LAYOUTS.items():
        for path in r["source_hashes"].keys() & r["provenance"]["files"].keys():
            r["source_hashes"][path]=r["provenance"]["files"][path]
        factor={"default":100,"soa":102,"packed":95,"tag":120,"tag2":115,"half":110,"half_selective":90}[n]
        native=[];wasm=[]
        for ref in refs:
            row={k:ref[k] for k in ("case","rule","mode","input_hex")}
            native.append({**row,"semantic":copy.deepcopy(ref["semantic"]),"batch":ref["batches"]["native"],
                           "counts":[[factor*ref["batches"]["native"],1000,1000]]*3,
                           "memo_bytes":CAPACITY[n],"parser_bytes":CAPACITY[n]+100000,"peak_rss_bytes":1048576})
            wasm.append({**row,"runs":[{"semantic":copy.deepcopy(ref["semantic"]),"instructions":factor,
                                      "linear_stack_bytes":100,"stack_region_access_bytes":90,
                                      "combined_stack_region_bytes":100} for _ in range(3)]})
        r["layouts"][n]={"features":feat,"native_sha256":"a"*64,"wasm_sha256":"b"*64,
                         "witness_sha256":"c"*64,"probe_sha256":"d"*64,"wasm_bytes":1000,
                         "calibration":{"calibration":[[100,10,10],[1000,10,10]]},
                         "native":native,"wasm":{"rows":wasm,"memory_bytes":65536,"stack_top":4096,
                         "memo_bytes":CAPACITY[n]}}
    r["summary"]=aggregate(r,t)
    return r,raw


class Tests(unittest.TestCase):
    def test_valid(self):
        r,t=fixture()
        s=verify(r,t,verify_git=False)
        self.assertEqual(s["native_counter_samples"],1176)
        self.assertEqual(s["wasm_resource_calls"],1176)
        self.assertAlmostEqual(s["layouts"]["half_selective"]["ratios"]["half"]["native_parse"]["geomean"],90/110)
        self.assertEqual(s["formal_admission"],"hold")

    def test_incomplete_layout(self):
        r,t=fixture()
        del r["layouts"]["tag"]
        with self.assertRaises(ValueError):
            verify(r,t,verify_git=False)

    def test_wrong_rss(self):
        r,t=fixture()
        r["layouts"]["tag"]["native"][0]["peak_rss_bytes"]=1
        with self.assertRaises(ValueError):
            verify(r,t,verify_git=False)

    def test_bad_object(self):
        r,t=fixture()
        r["layouts"]["tag"]["native"][0]["parser_bytes"]=1
        with self.assertRaises(ValueError):
            verify(r,t,verify_git=False)

    def test_multiplexed(self):
        r,t=fixture()
        r["layouts"]["half_selective"]["native"][0]["counts"][0]=[100,100,99]
        with self.assertRaises(ValueError):
            verify(r,t,verify_git=False)

    def test_bad_calibration(self):
        r,t=fixture()
        r["layouts"]["half_selective"]["calibration"]["calibration"][1]=[100,100,100]
        with self.assertRaises(ValueError):
            verify(r,t,verify_git=False)

    def test_semantic(self):
        r,t=fixture()
        r["layouts"]["half_selective"]["wasm"]["rows"][0]["runs"][0]["semantic"]["end"]=-999
        with self.assertRaises(ValueError):
            verify(r,t,verify_git=False)

    def test_source_conflict(self):
        r,t=fixture()
        path=next(iter(r["source_hashes"].keys() & r["provenance"]["files"].keys()))
        r["source_hashes"][path]="f"*64
        with patch("replay_all_memo.subprocess.check_output") as git:
            with self.assertRaisesRegex(ValueError,"conflicting source hash"):
                verify(r,t)
            git.assert_not_called()

    def test_wrong_summary(self):
        r,t=fixture()
        r["summary"]["formal_admission"]="approve"
        with self.assertRaises(ValueError):
            verify(r,t,verify_git=False)


if __name__=="__main__":
    unittest.main()
