import copy
import hashlib
import json
import unittest
from unittest.mock import patch

from bench_native_stack import HARNESS, DRIVER, BUILD
from bench_memo_frontier import cases, LAYOUTS
from replay_native_stack import verify
from test_summarize_memo_frontier import fixture


def synthetic():
    t=fixture()
    raw=json.dumps(t).encode()
    report={"schema":2,"complete":True,"revision":"a"*40,"build":BUILD,
            "provenance":copy.deepcopy(t["provenance"]),"same_timing_environment":True,
            "rust":t["rust"],"timing_raw_sha256":hashlib.sha256(raw).hexdigest(),
            "started_at":"2026-12-09T00:00:00+00:00","finished_at":"2026-12-09T00:01:00+00:00",
            "files":dict.fromkeys((HARNESS,DRIVER,"Cargo.toml","Cargo.lock","scripts/bench_parser.py",
                                  "scripts/bench_memo_frontier.py"),"b"*64),
            "page_bytes":4096,"layouts":{},"summary":{}}
    for path in report["files"].keys() & report["provenance"]["files"].keys():
        report["files"][path]=report["provenance"]["files"][path]
    for n in LAYOUTS:
        rows=[]
        for (name,rule,data) in cases():
            for mode in ("parse","ast"):
                ref=next(r for r in t["cases"] if (r["case"],r["rule"],r["mode"])==(name,rule,mode))
                def success(active,paint):
                    return {"exit":0,"semantic":copy.deepcopy(ref["semantic"]),"page_bytes":4096,
                            "active_bytes":active,"paint":paint,"write_extent_lower_bound_bytes":3000}
                rows.append({"case":name,"rule":rule,"mode":mode,"input_hex":data.hex(),
                             "broad":[success(4194304,p) for p in (165,90)],
                             "attempts":[{"pages":1,**success(4096,165)}],
                             "observed_write_extent_lower_bound_bytes":3000,
                             "successful_guarded_capacity_bytes":4096})
        report["layouts"][n]={"binary_sha256":"c"*64,"rows":rows,
             "calibration":[{"paint":p,"successful":{"paint":p,"end":7,"page_bytes":4096,
                  "active_bytes":12288,"write_extent_lower_bound_bytes":8200},"undersized_exit":-11} for p in (165,90)]}
        report["summary"][n]={m:{"max_observed_write_extent_lower_bound_bytes":3000,
            "max_successful_guarded_capacity_bytes":4096} for m in ("parse","ast")}
    return report,raw


class ReplayTests(unittest.TestCase):
    def test_positive(self):
        d,t=synthetic()
        r=verify(d,t,verify_git=False)
        self.assertEqual(r["successful_parser_calls"],504)
        self.assertEqual(r["formal_admission"],"hold")

    def test_provenance(self):
        d,t=synthetic()
        d["provenance"]["host_binding"]="e"*64
        with self.assertRaises(ValueError):
            verify(d,t,verify_git=False)
        d["same_timing_environment"]=False
        self.assertFalse(verify(d,t,verify_git=False)["same_timing_environment"])

    def test_conflicting_source_digest_both_directions(self):
        for side in ("provenance", "report"):
            for verify_git in (False, True):
                with self.subTest(side=side,verify_git=verify_git):
                    d,t=synthetic()
                    if side=="provenance":
                        d["provenance"]["files"]["Cargo.toml"]="e"*64
                        d["same_timing_environment"]=False
                    else:
                        d["files"]["Cargo.toml"]="e"*64
                    # Must reject the exact conflict before invoking Git, even
                    # with the production verification path enabled.
                    with patch("replay_native_stack.subprocess.check_output") as git:
                        with self.assertRaisesRegex(ValueError,"conflicting source hash: Cargo.toml"):
                            verify(d,t,verify_git=verify_git)
                        git.assert_not_called()

    def test_calibration(self):
        d,t=synthetic()
        d["layouts"]["packed"]["calibration"][0]["undersized_exit"]=0
        with self.assertRaises(ValueError):
            verify(d,t,verify_git=False)

    def test_corpus(self):
        d,t=synthetic()
        d["layouts"]["packed"]["rows"].pop()
        with self.assertRaises(ValueError):
            verify(d,t,verify_git=False)

    def test_semantics(self):
        d,t=synthetic()
        d["layouts"]["packed"]["rows"][0]["broad"][0]["semantic"]["ast"]["sha256_le"]="e"*64
        with self.assertRaises(ValueError):
            verify(d,t,verify_git=False)

    def test_invalid_trial(self):
        d,t=synthetic()
        d["layouts"]["packed"]["rows"][0]["attempts"][0]["pages"]=2
        with self.assertRaises(ValueError):
            verify(d,t,verify_git=False)

    def test_lower_bound(self):
        d,t=synthetic()
        d["layouts"]["packed"]["rows"][0]["observed_write_extent_lower_bound_bytes"]=1
        with self.assertRaises(ValueError):
            verify(d,t,verify_git=False)

    def test_wrong_summary(self):
        d,t=synthetic()
        d["summary"]["packed"]["ast"]["max_successful_guarded_capacity_bytes"]=1
        with self.assertRaises(ValueError):
            verify(d,t,verify_git=False)


if __name__=="__main__":
    unittest.main()
