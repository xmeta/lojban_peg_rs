#!/usr/bin/env python3
"""Replay guarded-stack results without equating them to exact peak SP."""
import argparse
import gzip
import hashlib
import json
import re
import subprocess
from datetime import datetime
from pathlib import Path

from bench_parser import ROOT
from bench_all_native_stack import SOURCES, BUILD, LAYOUTS
from replay_all_memo import verify as verify_screen
from bench_memo_frontier import cases
from memo_measurement_provenance import validate_provenance
from summarize_memo_frontier import check_semantic, summarize as validate_timing


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def integer(x, minimum, maximum):
    if type(x) is not int or not minimum <= x <= maximum:
        raise ValueError("invalid integer measurement")
    return x


def verify(report, timing_raw, screen_raw, *, verify_git=True):
    timing = json.loads(timing_raw)
    validate_timing(timing)
    screen = json.loads(screen_raw)
    verify_screen(screen,timing_raw,verify_git=verify_git)
    if report.get("schema") != 1 or report.get("scope") != "seven-layout native guarded stack" or report.get("complete") is not True or report["build"] != BUILD:
        raise ValueError("wrong schema, incomplete, or wrong build")
    p = report["provenance"]
    validate_provenance(p)
    if (report["timing_raw_sha256"] != sha(timing_raw)
            or report["screen_raw_sha256"] != sha(screen_raw)
            or report["rust"] != p["rust"]):
        raise ValueError("wrong environment or timing link")
    a,b = (datetime.fromisoformat(report[k]) for k in ("started_at","finished_at"))
    if a.tzinfo is None or b.tzinfo is None or b < a:
        raise ValueError("invalid timestamps")
    expected_files = set(SOURCES)
    if set(report["files"]) != expected_files:
        raise ValueError("wrong source inventory")
    # Contradictory records must fail even when comparing separate environments.
    for path in p["files"].keys() & report["files"].keys():
        if p["files"][path] != report["files"][path]:
            raise ValueError("conflicting source hash: " + path)
    if verify_git:
        for path,h in {**p["files"],**report["files"]}.items():
            raw = subprocess.check_output(["git","show",report["revision"]+":"+path],cwd=ROOT)
            if sha(raw)!=h:
                raise ValueError("wrong source hash: "+path)
        subprocess.run(["git","diff","--quiet",screen["revision"],report["revision"],"--",
                        "src","Cargo.toml","Cargo.lock","build.rs","grammar"],cwd=ROOT,check=True)
    page=integer(report["page_bytes"],4096,65536)
    if page & (page-1) or (4*1024*1024)%page:
        raise ValueError("invalid page size")
    if set(report["layouts"]) != set(LAYOUTS):
        raise ValueError("layout missing")
    refs=timing["cases"]
    expected=[(n,r,m,b.hex()) for n,r,b in cases() for m in ("parse","ast")]
    summary={}
    successes=0
    failures=0
    def check_run(run,ref,active,paint):
        if type(run["exit"]) is not int or run["exit"]!=0 or run["page_bytes"]!=page or run["active_bytes"]!=active or run["paint"]!=paint:
            raise ValueError("invalid successful run")
        check_semantic(run["semantic"],ref["semantic"],ref["bytes"])
        return integer(run["write_extent_lower_bound_bytes"],1,active)
    for n,item in report["layouts"].items():
        if item["features"] != LAYOUTS[n] or not re.fullmatch(r"[0-9a-f]{64}",item["binary_sha256"]):
            raise ValueError("invalid binary digest")
        if len(item["calibration"])!=2:
            raise ValueError("calibration missing")
        pages=(8200+page-1)//page
        for c,paint in zip(item["calibration"],(165,90)):
            ok=c["successful"]
            if (c["paint"]!=paint or ok["paint"]!=paint or ok["end"]!=7
                or ok["page_bytes"]!=page or ok["active_bytes"]!=pages*page
                or ok["write_extent_lower_bound_bytes"]!=8200 or c["undersized_exit"]!=-11):
                raise ValueError("calibration mismatch")
        rs=item["rows"]
        if [(r["case"],r["rule"],r["mode"],r["input_hex"]) for r in rs]!=expected:
            raise ValueError("wrong corpus")
        for row,ref in zip(rs,refs,strict=True):
            if len(row["broad"])!=2:
                raise ValueError("missing broad probe")
            lower=max(check_run(v,ref,4*1024*1024,paint) for v,paint in zip(row["broad"],(165,90)))
            successes+=2
            if row["observed_write_extent_lower_bound_bytes"]!=lower:
                raise ValueError("wrong lower bound")
            pages=max(1,(lower+page-1)//page)
            trials=row["attempts"]
            if not trials:
                raise ValueError("no guard trial")
            for i,t in enumerate(trials):
                if t["pages"]!=pages or pages>4*1024*1024//page:
                    raise ValueError("wrong trial sequence")
                if i==len(trials)-1:
                    check_run(t,ref,pages*page,165)
                    successes+=1
                else:
                    if t["exit"]!=-11:
                        raise ValueError("wrong failed trial")
                    failures+=1
                    pages*=2
            if row["successful_guarded_capacity_bytes"]!=pages*page:
                raise ValueError("wrong successful capacity")
        summary[n]={m:{
            "max_observed_write_extent_lower_bound_bytes":max(r["observed_write_extent_lower_bound_bytes"] for r in rs if r["mode"]==m),
            "max_successful_guarded_capacity_bytes":max(r["successful_guarded_capacity_bytes"] for r in rs if r["mode"]==m)
        } for m in ("parse","ast")}
    if summary!=report["summary"]:
        raise ValueError("stored summary mismatch")
    return {"revision":report["revision"],"screen_revision":screen["revision"],
            "successful_parser_calls":successes,"failed_guard_trials":failures,
            "summary":summary,"formal_admission":"hold"}


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("stack",type=Path);p.add_argument("timing",type=Path);p.add_argument("screen",type=Path)
    a=p.parse_args()
    print(json.dumps(verify(json.loads(gzip.decompress(a.stack.read_bytes())),
                            gzip.decompress(a.timing.read_bytes()),gzip.decompress(a.screen.read_bytes())),indent=2))


if __name__=="__main__":
    main()
