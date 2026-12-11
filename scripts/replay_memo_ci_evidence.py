#!/usr/bin/env python3
"""Replay hosted half-cache Wasm and limit evidence, not hardware attestation."""
import argparse
from datetime import datetime
import gzip
import hashlib
import json
from pathlib import Path
import re
import subprocess

from bench_parser import ROOT
from bench_half_wasm_ci import SOURCES, LAYOUTS as WASM_LAYOUTS, aggregate
from audit_memo_layout_limits import HARNESS, LIMITS, LAYOUTS, corpus, classify
from memo_measurement_provenance import validate_provenance
from summarize_memo_frontier import validate_semantic


def sha(data):
    return hashlib.sha256(data).hexdigest()


def require_digest(value):
    if not isinstance(value,str) or not re.fullmatch(r"[0-9a-f]{64}",value):
        raise ValueError("invalid digest")


def blob(revision,path):
    return subprocess.check_output(["git","show",revision+":"+path],cwd=ROOT)


def verify_wasm(report, timing_raw, revision, *, verify_git=True):
    if (report.get("schema")!=1 or report.get("complete") is not True
            or report["revision"]!=revision or report["timing_raw_sha256"]!=sha(timing_raw)
            or report["native_counter_status"]!="NOT_MEASURED"):
        raise ValueError("wrong Wasm evidence scope, revision or corpus")
    p=report["provenance"]
    validate_provenance(p)
    sources=report["source_hashes"]
    if set(sources)!=set(SOURCES):
        raise ValueError("wrong source inventory")
    for path in sources.keys() & p["files"].keys():
        if sources[path]!=p["files"][path]:
            raise ValueError("conflicting source digest: "+path)
    for path,digest in {**p["files"],**sources}.items():
        require_digest(digest)
        if verify_git and sha(blob(revision,path))!=digest:
            raise ValueError("wrong source digest: "+path)
    a,b=(datetime.fromisoformat(report[k]) for k in ("started_at","finished_at"))
    if a.tzinfo is None or b.tzinfo is None or b<a:
        raise ValueError("wrong measurement timestamps")
    if set(report["layouts"])!=set(WASM_LAYOUTS):
        raise ValueError("wrong layout inventory")
    for item in report["layouts"].values():
        for k in ("wasm_sha256","witness_sha256","probe_sha256"):
            require_digest(item[k])
        if type(item["wasm_bytes"]) is not int or item["wasm_bytes"]<=0:
            raise ValueError("invalid Wasm size")
    result=aggregate(report,json.loads(timing_raw))
    if result!=report["summary"]:
        raise ValueError("wrong stored Wasm summary")
    return result


def verify_limits(report, revision, *, verify_git=True):
    if (report.get("schema")!=1 or report.get("complete") is not True
            or report["revision"]!=revision or report["formal_admission"]!="hold"
            or tuple(report["limits"])!=LIMITS):
        raise ValueError("wrong limit evidence identity")
    if report["harness_sha256"]!=sha(HARNESS.encode()):
        raise ValueError("wrong harness")
    require_digest(report["source_sha256"])
    if verify_git and report["source_sha256"]!=sha(blob(revision,"scripts/audit_memo_layout_limits.py")):
        raise ValueError("wrong audit source")
    rows=corpus()
    payload="".join(f"{r}\t{m}\t{l}\t{d.hex()}\n" for _,r,m,l,d in rows).encode()
    expected=[{"case":n,"rule":r,"mode":m,"limit":l,"bytes":len(d),"input_sha256":sha(d)}
              for n,r,m,l,d in rows]
    if report["rows"]!=expected or report["payload_sha256"]!=sha(payload):
        raise ValueError("wrong limit corpus")
    if set(report["layouts"])!=set(LAYOUTS):
        raise ValueError("wrong limit layouts")
    differences=[]
    baseline=report["layouts"]["default"]["results"]
    for name,(feat,capacity) in LAYOUTS.items():
        item=report["layouts"][name]
        require_digest(item["binary_sha256"])
        if item["features"]!=feat or item["memo_bytes"]!=capacity or len(item["results"])!=len(rows):
            raise ValueError("wrong layout metadata")
        for i,(pair,row) in enumerate(zip(item["results"],rows,strict=True)):
            if len(pair)!=2:
                raise ValueError("wrong fresh/reused pair")
            reused,fresh=pair
            for sem in pair:
                validate_semantic(sem,len(row[4]))
            d=classify(fresh,reused)
            if d:
                differences.append({"layout":name,"row":i,"comparison":"fresh/reused",**d})
            if name!="default":
                d=classify(baseline[i][1],fresh)
                if d:
                    differences.append({"layout":name,"row":i,"comparison":"default/fresh",**d})
    if differences!=report["differences"]:
        raise ValueError("wrong recorded differences")
    return {"rows_per_layout":len(rows),"parser_calls":len(rows)*len(LAYOUTS)*2,
            "differences":len(differences),"formal_admission":"hold"}


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--revision",required=True)
    p.add_argument("--wasm",type=Path,required=True)
    p.add_argument("--limits",type=Path,required=True)
    p.add_argument("--timing",type=Path,required=True)
    a=p.parse_args()
    result={"wasm":verify_wasm(json.loads(gzip.decompress(a.wasm.read_bytes())),
                               gzip.decompress(a.timing.read_bytes()),a.revision),
            "limits":verify_limits(json.loads(gzip.decompress(a.limits.read_bytes())),a.revision)}
    print(json.dumps(result,indent=2))
    if result["limits"]["differences"]:
        raise SystemExit("resource/semantic differences remain")


if __name__=="__main__":
    main()
