#!/usr/bin/env python3
"""Post-hoc descriptive diagnostics, never an independent-block certification."""
import argparse
import gzip
import hashlib
import json
import math
import statistics as st
from pathlib import Path

from bench_all_memo import LAYOUTS
from replay_all_memo_blocks import replay


def geometric(values):
    return math.exp(st.mean(values))


def correlation(x, y):
    if len(x) != len(y) or len(x) < 2:
        raise ValueError("invalid series")
    a = [v - st.mean(x) for v in x]
    b = [v - st.mean(y) for v in y]
    denominator = math.sqrt(sum(v*v for v in a)*sum(v*v for v in b))
    return sum(u*v for u,v in zip(a,b))/denominator if denominator else None


def diagnostics(matrix, orders, target_orders, elapsed):
    """Matrix of equal-case log costs, rows=blocks, columns=layouts."""
    names = list(LAYOUTS)
    if len(matrix) != 28 or len(orders) != 28 or len(target_orders) != 28 or len(elapsed) != 28:
        raise ValueError("incomplete diagnostics")
    if any(set(row) != set(names) or any(not math.isfinite(v) for v in row.values()) for row in matrix):
        raise ValueError("invalid matrix")
    for first in (0, 14):
        stratum = orders[first:first+14]
        if any(sorted(o) != sorted(names) for o in stratum):
            raise ValueError("invalid order")
        if any(sum(o[pos]==n for o in stratum)!=2 for n in names for pos in range(7)):
            raise ValueError("unbalanced position")
        if any(sum(sum((a,b)==(n,m) for a,b in zip(o,o[1:])) for o in stratum)!=2
               for n in names for m in names if n!=m):
            raise ValueError("unbalanced carryover")
        if sorted(target_orders[first:first+14]) != [0]*7+[1]*7:
            raise ValueError("unbalanced target order")
    block_mean = [st.mean(row.values()) for row in matrix]
    layout_mean = {n:st.mean(row[n] for row in matrix) for n in names}
    grand = st.mean(block_mean)
    residual = [{n:row[n]-block_mean[i]-layout_mean[n]+grand for n in names}
                for i,row in enumerate(matrix)]
    positions = [st.mean(residual[i][o[p]] for i,o in enumerate(orders)) for p in range(7)]
    # Balanced columns and positions; residual removes additive block/layout effects.
    # It cannot identify all layout-by-order, carryover, or load interactions.
    transitions = {n:{m:geometric([residual[i][m] for i,o in enumerate(orders)
                       if (n,m) in zip(o,o[1:])]) for m in names if n!=m} for n in names}
    common = [x-grand for x in block_mean]
    return {
        "position_adjusted_cost_ratios": [math.exp(x) for x in positions],
        "position_max_min_ratio": math.exp(max(positions)-min(positions)),
        "predecessor_adjusted_cost_ratios": transitions,
        "common_second_vs_first_stratum": geometric(common[14:])/geometric(common[:14]),
        "common_target_second_vs_first": geometric([v for v,k in zip(common,target_orders) if k==1])/
                                         geometric([v for v,k in zip(common,target_orders) if k==0]),
        "common_block_time_correlation": correlation(common,elapsed),
        "common_lag1_correlation": correlation(common[:-1],common[1:]),
        "candidate_stratum_ratios": {n:[geometric([r[n]-r["default"] for r in matrix[j:j+14]])
                                        for j in (0,14)] for n in names},
        "candidate_target_order_ratios": {n:[geometric([r[n]-r["default"] for r,k in zip(matrix,target_orders) if k==j])
                                            for j in (0,1)] for n in names},
        "block_common_cost_ratios": [math.exp(v) for v in common],
    }


def analyze(blocks, timing_raw, screen_raw):
    replay(blocks,timing_raw,screen_raw)
    screen=json.loads(screen_raw)
    rows=blocks["rows"]
    from datetime import datetime
    start=datetime.fromisoformat(blocks["blocks"][0]["started_at"])
    elapsed=[(datetime.fromisoformat(b["started_at"])-start).total_seconds() for b in blocks["blocks"]]
    orders=[b["order"]["layouts"] for b in blocks["blocks"]]
    out={}
    for target in ("native","wasm"):
        target_orders=[b["order"]["targets"].index(target) for b in blocks["blocks"]]
        for mode in ("parse","ast"):
            indices=[i for i,r in enumerate(rows) if r["mode"]==mode]
            matrix=[{n:st.mean(math.log(st.median(b["targets"][target][n][i]["elapsed_ns"])/
                                      rows[i]["batches"][target]) for i in indices) for n in LAYOUTS}
                    for b in blocks["blocks"]]
            out[target+"_"+mode]=diagnostics(matrix,orders,target_orders,elapsed)
    rss={}
    base=screen["layouts"]["default"]["native"]
    for n in LAYOUTS:
        data=screen["layouts"][n]["native"]
        delta=[r["peak_rss_bytes"]-b["peak_rss_bytes"] for r,b in zip(data,base,strict=True)]
        values=[r["peak_rss_bytes"] for r in data]
        rss[n]={"min_bytes":min(values),"median_bytes":st.median(values),"max_bytes":max(values),
                "matched_row_delta_min_bytes":min(delta),"matched_row_delta_median_bytes":st.median(delta),
                "matched_row_delta_max_bytes":max(delta),"matched_row_lower":sum(x<0 for x in delta),
                "matched_row_equal":delta.count(0),"matched_row_higher":sum(x>0 for x in delta)}
    return {"schema":1,"revision":blocks["revision"],"screen_revision":screen["revision"],
            "timing_diagnostics":out,"rss_descriptive":rss,"rss_rows_per_layout":len(base),
            "independence_verified":False,"rss_uncertainty_verified":False,"formal_admission":"hold",
            "limitations":["post-hoc descriptive analysis, not preregistered inference",
            "block and layout additive adjustment does not remove interactions or establish independence",
            "lag-one and time correlations are descriptive, no hypothesis test",
            "RSS has one process per distinct workload row; rows are not repeated measurements",
            "no parser-exclusive RSS or confidence bound inferred"]}


def main():
    p=argparse.ArgumentParser(description=__doc__)
    for n in ("blocks","timing","screen"):
        p.add_argument(n,type=Path)
    a=p.parse_args()
    raw=[gzip.decompress(x.read_bytes()) for x in (a.blocks,a.timing,a.screen)]
    report=analyze(json.loads(raw[0]),raw[1],raw[2])
    report["input_raw_sha256"]={n:hashlib.sha256(v).hexdigest() for n,v in zip(("blocks","timing","screen"),raw)}
    print(json.dumps(report,indent=2,sort_keys=True,allow_nan=False))


if __name__=="__main__":
    main()
