#!/usr/bin/env python3
"""Compare exact-revision practical screens on distinct environments.

This compares observed within-host ratios, never pools timings or admits a
profile. Batch-average tails are not individual parse latency percentiles.
"""
import argparse
import gzip
import json
import math
from pathlib import Path
from statistics import median

from bench_direct_recognition_practical import ROOT, METRICS, CONFIGS, verify
from bench_direct_recognition import sha

BASE = ROOT / "benchmarks/memo-layouts-20261209/post-pr62/direct-recognition-practical-005db44.json.gz"
BASE_SHA = "58c12e6182f8a9e2333c7e246145611a5e0c05809604e86287de0f4a0ff9ff6b"
REV = "005db44d9da995742c60477eaff8337c032db863"


def load(path, digest=None):
    raw = path.read_bytes()
    h = sha(raw)
    if digest is not None and h != digest:
        raise ValueError("fixed baseline digest differs")
    return json.loads(gzip.decompress(raw)), h


def direction(bounds):
    lo, _, hi = bounds
    return "bitmap-faster" if hi < 1 else "12k-faster" if lo > 1 else "unresolved"


def describe(d):
    s = verify(d)
    if d["revision"] != REV:
        raise ValueError("replication must measure exact historical revision")
    tails = {}
    for n in CONFIGS:
        tails[n] = {}
        for j, m in enumerate(METRICS):
            den = 1024 if j == 0 else 4 * len(d["rows"][(j-1)//2])
            vals = sorted(x / den for b in d["blocks"] for x in b["configs"][n]["timings"][j])
            tails[n][m] = {"count":len(vals), "median_ns_per_operation":median(vals),
                           "p95_batch_average_ns_per_operation":vals[math.ceil(.95*len(vals))-1],
                           "max_batch_average_ns_per_operation":vals[-1]}
    p = d["provenance"]
    return {"environment": {k:p[k] for k in ("cpu_model","cpu_flags_sha256","platform","architecture","cpu","rust","cargo","python")},
            "revision":d["revision"],"timing_ratios":s["ratios_bitmap_vs_12k"],
            "reuse_geomean":s["reuse_equal_group_geomean"],"fresh_geomean":s["fresh_equal_group_geomean"],
            "anonymous_pool_1024_ratio":s["pool_anonymous_1024_ratio_median"],
            "batch_average_tail":tails}


def compare(base, replica):
    a,b = describe(base),describe(replica)
    for k in ("revision","target","source_sha256","rows","schedule","reference_sha256","standard_semantics"):
        if base[k]!=replica[k]:
            raise ValueError("replication differs: "+k)
    p,q=base["provenance"],replica["provenance"]
    if p["nonce"]==q["nonce"] or p["host_binding"]==q["host_binding"] or base["blocks"]==replica["blocks"]:
        raise ValueError("not a distinct measurement")
    cpu_diff=p["cpu_model"]!=q["cpu_model"] or p["cpu_flags_sha256"]!=q["cpu_flags_sha256"]
    same_toolchain=p["rust"]==q["rust"] and p["cargo"]==q["cargo"]
    return {"schema":1,"baseline":a,"replica":b,"different_reported_cpu":cpu_diff,
            "same_reported_rust_toolchain":same_toolchain,
            "binary_hashes_equal":{n:base["binaries"][n]["sha256"]==replica["binaries"][n]["sha256"] for n in base["binaries"]},
            "directions":{m:{"baseline":direction(a["timing_ratios"][m]),"replica":direction(b["timing_ratios"][m])}
                          for m in METRICS},
            "formal_admission":"HOLD","confirmed_frontier":[],"independent_review":False,
            "limitations":["host identity binding is salted per run, not proof of distinct physical hosts",
                           "different CPU model/flags indicate reported environment difference; shared runner noise may vary",
                           "Rust/toolchain differences are reported, not attributed to CPU alone",
                           "no pooled confidence interval; original bounds remain conditional",
                           "batch-average tails are not single-call latency, peak RSS or stack",
                           "no guard or default selection approved"]}


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--replica",type=Path,required=True)
    p.add_argument("--output",type=Path,required=True)
    a=p.parse_args()
    base,ha=load(BASE,BASE_SHA)
    replica,hb=load(a.replica)
    result=compare(base,replica)
    result["raw_sha256"]={"baseline":ha,"replica":hb}
    with a.output.open("x",encoding="utf-8") as f:
        json.dump(result,f,indent=2,sort_keys=True,allow_nan=False)
        f.write("\n")
    print(json.dumps({k:result[k] for k in ("different_reported_cpu","same_reported_rust_toolchain","directions","formal_admission")},indent=2))


if __name__=="__main__":
    main()
