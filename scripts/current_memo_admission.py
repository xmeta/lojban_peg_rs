#!/usr/bin/env python3
"""Current seven-layout evidence status; intentionally cannot grant admission.

Historical three-layout decision logic remains replayable, but cannot be
interpreted as a decision about the expanded candidate set. This status
generator does not implement a future approved inference/selection policy.
"""
import argparse
import gzip
import hashlib
import json
import subprocess
from pathlib import Path

from bench_parser import ROOT
from bench_all_memo import LAYOUTS, CAPACITY
from replay_all_memo import verify as verify_screen
from replay_all_memo_blocks import replay
from replay_all_native_stack import verify as verify_stack
from profile_current_memo_rules import verify as verify_profile
from bench_all_memo_rss import replay as replay_rss
from bench_memo_pool_rss import replay as replay_pool

POLICY="memo-pareto-seven-status-v2"
SCOPE="post-pr62-seven-layout-experimental"
REGISTERED=("default","soa","packed","tag","tag2","half","half_selective")
GROUPS=("native_parse","native_ast","wasm_parse","wasm_ast")
MISSING=("native_peak_rss_simultaneous_bounds","native_exact_stack_high_water",
         "wasm_engine_stack_scope","verified_simultaneous_timing_bounds",
         "individual_tail_uncertainty","owner_approved_guard_and_selection_policy",
         "independent_hard_constraint_and_evidence_acceptance",
         "independent_review_of_post_pr62_memo_rule_profile")
FIXED_RAW_SHA256={
    "pool":"d63fd1f37d18a1d63ed001c7192751d944c65f846a62debb1373cac517820c1e",
    "rss":"534613cd6db7a7d91239f85d261296fbe4fdceb3741f60ae60f492d68a66db5c",
    "profile":"14bd5b40b1c0327a047f05fccc9685c74f8ff85164afaa3e7612313b8c73d408",
    "blocks":"df1df72a6760d7c0f598de2cef180a7ddd47a73ec93b01e98b61e5faac9c468a",
    "screen":"9899c80bfb047083e1254da7a6f7cf6c9c675edca880385a17fab8361580dbe7",
    "stack":"2bf9c87b2d03bfec3ed22272122c522ce3534815c97b5a3d9df85d19591197c7",
    "timing":"fc4fa36177fae2d0cd9e71101c391644680af5c52db0a51ffcc8297f2ee4aef8",
}
ARCHIVE_NAMES={"pool":"post-pr62/pool-10fe134.json.gz",
               "rss":"post-pr62/rss-4cb580d.json.gz",
               "profile":"post-pr62/profile-acadea9.json.gz",
               "timing":"exact-dcae4b1/timing.json.gz",
               "screen":"post-pr62/screen-f367083.json.gz",
               "blocks":"post-pr62/blocks-af2b7e2.json.gz",
               "stack":"post-pr62/stack-f5421b1.json.gz"}


def registry_status(screen,blocks,stack,revision,evidence):
    if tuple(LAYOUTS)!=REGISTERED or set(CAPACITY)!=set(REGISTERED):
        raise ValueError("registered implementation changed; update scope before use")
    if set(screen["layouts"])!=set(REGISTERED) or set(stack["summary"])!=set(REGISTERED):
        raise ValueError("all seven layouts required")
    if blocks.get("simultaneous_bounds_verified") is not False:
        raise ValueError("unexpected statistical scope")
    candidates={}
    for n in REGISTERED:
        s=screen["layouts"][n]
        if s["memo_bytes"]!=CAPACITY[n]:
            raise ValueError("wrong registered memo capacity")
        timing=({g:blocks["conditional_median_ratio_bounds"][n+"_vs_default"][g] for g in GROUPS}
                if n!="default" else None)
        candidates[n]={
            "feature":LAYOUTS[n],"memo_capacity_bytes":CAPACITY[n],
            "hard_constraint_status":"not_independently_accepted",
            "guard_status":"not_approved_or_verified",
            "exclusion":None,"status":"unresolved",
            "descriptive_observations":{
                "native_parser_bytes":s["native_parser_bytes"],
                "native_process_peak_rss_bytes":s["observed_native_process_peak_rss_bytes"],
                "wasm_file_bytes":s["wasm_bytes"],
                "wasm_linear_bytes":s["wasm_linear_bytes"],
                "wasm_observed_stack_region_bytes":s["observed_wasm_stack_region_bytes"],
                "native_guarded_stack":stack["summary"][n],
                "count_ratios_vs_default":s["ratios"]["default"],
                "conditional_timing_summary_vs_default":timing,
            },
            "missing_admission_evidence":list(MISSING),
        }
    return {"policy":POLICY,"scope":SCOPE,"revision":revision,
            "evidence_raw_sha256":evidence,"baseline":"default",
            "registry":list(REGISTERED),"candidates":candidates,
            "owner_guard":None,"proposed_historical_guard":1.05,
            "confirmed_frontier":[],"confirmed_exclusions":[],"selected_default":None,
            "status":"hold","current_default":"default","formal_admission":False,
            "limitations":["finite observations only; no candidate excluded on point estimates",
                           "this registry does not authorize adoption",
                           "current code must be production-source equivalent to measured revision"]}


def verify_fixed_hashes(raw):
    observed={k:hashlib.sha256(v).hexdigest() for k,v in raw.items()}
    if observed!=FIXED_RAW_SHA256:
        raise ValueError("fixed current evidence digest mismatch")
    return observed


def load_status(root):
    raw={k:gzip.decompress((root/v).read_bytes()) for k,v in ARCHIVE_NAMES.items()}
    evidence=verify_fixed_hashes(raw)
    screen=json.loads(raw["screen"])
    s=verify_screen(screen,raw["timing"])
    b=replay(json.loads(raw["blocks"]),raw["timing"],raw["screen"])
    st=verify_stack(json.loads(raw["stack"]),raw["timing"],raw["screen"])
    subprocess.run(["git","diff","--quiet",screen["revision"],"HEAD","--",
                    "src","grammar","Cargo.toml","Cargo.lock","build.rs"],cwd=ROOT,check=True)
    profile=json.loads(raw["profile"])
    result=verify_profile(profile,raw["timing"])
    subprocess.run(["git","diff","--quiet",profile["revision"],"HEAD","--",
                    "src","grammar","Cargo.toml","Cargo.lock","build.rs"],cwd=ROOT,check=True)
    out=registry_status(s,b,st,screen["revision"],
                           evidence)
    out["post_pr62_rule_profile"]={k:result[k] for k in
        ("inventory_count","observed_count","unknown_observed_ids","zero_hit_candidates",
         "queries","hits","stores")}
    out["post_pr62_rule_profile"]["revision"]=profile["revision"]
    out["post_pr62_rule_profile"]["independently_accepted"]=False
    rss=json.loads(raw["rss"])
    rs=replay_rss(rss,raw["timing"],raw["screen"])
    subprocess.run(["git","diff","--quiet",rss["revision"],"HEAD","--",
                    "src","grammar","Cargo.toml","Cargo.lock","build.rs"],cwd=ROOT,check=True)
    out["repeated_native_rss"]={"revision":rss["revision"],
                              "blocks":rs["blocks"],"processes":rs["processes"],
                              "simultaneous_bounds_verified":False,
                              "independently_accepted":False,
                              "conditional_paired_block_max_median_bounds":rs["conditional_paired_block_max_median_bounds"]}
    for n in REGISTERED:
        v=rs["layouts"][n]
        out["candidates"][n]["descriptive_observations"]["repeated_native_rss"]={
            k:v[k] for k in ("observed_max_bytes","block_max_median_bytes",
                             "matched_row_delta_median_bytes","within_row_range_median_bytes")}
    pool=json.loads(raw["pool"])
    ps=replay_pool(pool,raw["timing"],raw["screen"])
    subprocess.run(["git","diff","--quiet",pool["revision"],"HEAD","--",
                    "src","grammar","Cargo.toml","Cargo.lock","build.rs"],cwd=ROOT,check=True)
    out["retained_parser_pool"]={"revision":pool["revision"],"processes":ps["processes"],
                                 "retained_instances_checked":ps["retained_instances_checked"],
                                 "simultaneous_bounds_verified":False,
                                 "independently_accepted":False,
                                 "not_a_single_parser_rss_gate":True,
                                 "conditional_paired_anon_increment_bounds":ps["conditional_paired_anon_increment_bounds"]}
    for n in REGISTERED:
        out["candidates"][n]["descriptive_observations"]["retained_parser_pool"]={
            k:v for k,v in ps["layouts"][n].items() if k!="anon_delta_bytes"}
    return out


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("archive_root",type=Path)
    a=p.parse_args()
    print(json.dumps(load_status(a.archive_root),indent=2,sort_keys=True,allow_nan=False))


if __name__=="__main__":
    main()
