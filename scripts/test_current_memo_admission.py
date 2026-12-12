#!/usr/bin/env python3
import copy
import unittest
import json
import subprocess
import sys
import tempfile
from pathlib import Path

from bench_all_memo import CAPACITY
from current_memo_admission import REGISTERED, GROUPS, registry_status, verify_fixed_hashes
from test_pareto_admission import manifest


def fixture():
    screen={"layouts":{n:{"memo_bytes":CAPACITY[n],"native_parser_bytes":100000,
        "observed_native_process_peak_rss_bytes":2000000,"wasm_bytes":700000,
        "wasm_linear_bytes":1500000,"observed_wasm_stack_region_bytes":16000,
        "ratios":{"default":{g:{"geomean":0.9,"worst":1.0} for g in GROUPS}}}
        for n in REGISTERED}}
    blocks={"simultaneous_bounds_verified":False,
            "conditional_median_ratio_bounds":{n+"_vs_default":{g:{"point":.9} for g in GROUPS}
                                            for n in REGISTERED if n!="default"}}
    stack={"summary":{n:{} for n in REGISTERED}}
    return screen,blocks,stack,"a"*40,{}


class Tests(unittest.TestCase):
    def test_all_seven_registered_and_hold(self):
        out=registry_status(*fixture())
        self.assertEqual(tuple(out["candidates"]),REGISTERED)
        self.assertEqual(out["status"],"hold")
        self.assertIsNone(out["selected_default"])
        self.assertFalse(out["formal_admission"])
        self.assertIsNone(out["owner_guard"])
        self.assertEqual(out["confirmed_exclusions"],[])
        self.assertTrue(all(c["exclusion"] is None for c in out["candidates"].values()))

    def test_legacy_and_missing_candidate_rejected(self):
        for keys in (("default","soa","packed"),REGISTERED[:-1]):
            s,b,t,r,e=fixture()
            s["layouts"]={k:s["layouts"][k] for k in keys}
            with self.assertRaises(ValueError):
                registry_status(s,b,t,r,e)

    def test_extra_candidate_rejected(self):
        s,b,t,r,e=fixture()
        s["layouts"]["other"]=copy.deepcopy(s["layouts"]["default"])
        with self.assertRaises(ValueError):
            registry_status(s,b,t,r,e)

    def test_wrong_capacity_rejected(self):
        s,b,t,r,e=fixture()
        s["layouts"]["tag"]["memo_bytes"]+=1
        with self.assertRaises(ValueError):
            registry_status(s,b,t,r,e)

    def test_unexpected_bounds_claim_rejected(self):
        s,b,t,r,e=fixture()
        b["simultaneous_bounds_verified"]=True
        with self.assertRaises(ValueError):
            registry_status(s,b,t,r,e)

    def test_wrong_fixed_digest_rejected(self):
        with self.assertRaises(ValueError):
            verify_fixed_hashes({k:b"not recorded evidence" for k in ("timing","screen","blocks","stack")})

    def test_legacy_cli_requires_historical_scope(self):
        cli=Path(__file__).with_name("pareto_admission.py")
        with tempfile.TemporaryDirectory() as d:
            p=Path(d)/"manifest.json"
            p.write_text(json.dumps(manifest()))
            refused=subprocess.run([sys.executable,str(cli),str(p)],capture_output=True)
            self.assertNotEqual(refused.returncode,0)
            accepted=subprocess.run([sys.executable,str(cli),str(p),"--historical"],
                                    capture_output=True,check=True)
            r=json.loads(accepted.stdout)
            self.assertFalse(r["current_admission"])
            self.assertEqual(r["scope"],"historical-three-layout-only")
            self.assertEqual(r["historical_result"]["selected_default"],"packed")

    def test_missing_stack_rejected(self):
        s,b,t,r,e=fixture()
        del t["summary"]["half"]
        with self.assertRaises(ValueError):
            registry_status(s,b,t,r,e)


if __name__=="__main__":
    unittest.main()
