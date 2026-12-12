#!/usr/bin/env python3
"""Independent interpreter of the committed PEG vs native recognition candidates.

No Rust output is used to define expected consumed prefixes. This is a
shared-specification oracle, not an independent external dialect specification.
"""
import argparse
from collections import Counter
import gzip
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tarfile
import tempfile

from audit_arbitrary_peg import RULES, corpus as arbitrary
from audit_text_peg import FIXED_CASES
from peg_oracle import Grammar, Unsupported
from bench_direct_recognition import ROOT, PKG, TARGET, inventory, blob, sha
from bench_direct_recognition_expanded import validate
from bench_parser import command
from memo_measurement_provenance import capture, require_same, timestamp, validate_provenance

DRIVER = "scripts/bench_recognition_peg_oracle.py"
HARNESS = "scripts/parser_bench/native_recognition_expanded.rs"
GRAMMAR = "grammar/lojban.peg"
INPUTS = (DRIVER, HARNESS, GRAMMAR, "scripts/peg_oracle.py", "scripts/peg_source.py",
          "scripts/audit_arbitrary_peg.py", "scripts/audit_text_peg.py",
          "scripts/differential_audit.py", "scripts/bench_direct_recognition_expanded.py",
          "scripts/external_bench/corpus.json")
SEED = 202612121541
COUNT = 512
LIMIT = 128
CONFIGS = {"standard": ("", 32768, 165280), "12k": ("", 12288, 13720),
           "bitmap": ("memo-key-bitmap", 8320, 9752)}
BUILD = ["cargo", "+stable", "build", "--release", "--locked", "--offline",
         "--target", TARGET, "--target-dir", "target", "--example", "oracle_probe"]


def sources(rev):
    return {**inventory(rev), **{p: sha(blob(rev,p)) for p in INPUTS}}


def recipe(n):
    feature = CONFIGS[n][0]
    return BUILD + (["--features",feature] if feature else [])


def harness(rev,n):
    raw = blob(rev,HARNESS)
    if n == "standard":
        return raw
    old = b"LojbanParser as Parser"
    if raw.count(old) != 1:
        raise ValueError("wrong harness anchor")
    return raw.replace(old,b"RecognitionParser as Parser")


def cases(rev):
    # Preserve named quote/erasure witnesses separately from random byte
    # samples. External-pilot inputs are only seeds, not gold verdicts.
    rows = {}
    def add(group, data):
        for rule,_ in RULES:
            rows.setdefault((rule,data.hex()),group)
    for text,_ in FIXED_CASES:
        add("fixed",text.encode())
    for c in json.loads(blob(rev,"scripts/external_bench/corpus.json"))["cases"]:
        data = c["text"].encode()
        if len(data) <= 256:
            add("external-pilot-input",data)
    for data in arbitrary(COUNT,SEED):
        add("generated",data)
    return [{"rule":r,"input_hex":h,"group":g} for (r,h),g in sorted(rows.items())]


def expected(rev, rows):
    grammar = Grammar(blob(rev,GRAMMAR).decode())
    result = []
    for row in rows:
        data = bytes.fromhex(row["input_hex"])
        name = dict(RULES)[row["rule"]]
        try:
            end = grammar.parser(data,stateful=True).rule(name)
        except (Unsupported,RecursionError) as exc:
            result.append({"status":"unsupported","reason":str(exc)})
            continue
        if type(end) is not int or not -1 <= end <= len(data):
            raise ValueError("invalid independent oracle observation")
        result.append({"status":"evaluated","end":end})
    return result


def controls(rev):
    source = blob(rev,GRAMMAR).decode()
    g = Grammar(source)
    tests = [
        ("vowel-a", "gismu", b"klama", "a", ("class",frozenset())),
        ("cu-clause", "lojban_text", b"mi cu klama", "CU_clause", ("class",frozenset())),
        ("quote-close", "lojban_text", b"zoi gy hello xy", "zoi_close", None),
    ]
    out = {}
    for label,name,data,rule,mutation in tests:
        before = g.parser(data,stateful=True).rule(name)
        mutated = Grammar(source)
        if mutation is None:
            if mutated.annotations.pop(rule,None) is None:
                raise ValueError("missing quote annotation")
        else:
            if rule not in mutated.rules:
                raise ValueError("missing control rule")
            mutated.rules[rule] = mutation
        after = mutated.parser(data,stateful=True).rule(name)
        if before == after:
            raise ValueError("undetected oracle mutation: "+label)
        out[label] = {"rule":name,"input_hex":data.hex(),"original":before,"mutated":after}
    return out


def summarize(d):
    rows = cases(d["revision"])
    if d["complete"] is not True or d["rows"] != rows or d["limit"] != LIMIT or set(d["configs"]) != set(CONFIGS):
        raise ValueError("wrong corpus or config coverage")
    oracle = d["oracle"]
    if len(oracle)!=len(rows):
        raise ValueError("wrong oracle coverage")
    out = {}
    for n,(_,cap,obj) in CONFIGS.items():
        v = d["configs"][n]
        if v["geometry"] != {"memo_bytes":cap,"parser_bytes":obj} or len(v["results"]) != len(rows):
            raise ValueError("wrong geometry/results")
        counts, per_rule, groups = Counter(), Counter(), Counter()
        findings = []
        for row, want, pair, reference in zip(rows,oracle,v["results"],d["configs"]["standard"]["results"],strict=True):
            size = len(bytes.fromhex(row["input_hex"]))
            if len(pair)!=2 or len(reference)!=2:
                raise ValueError("wrong invocation count")
            if want.get("status") == "evaluated":
                if set(want)!={"status","end"} or type(want["end"]) is not int or not -1 <= want["end"] <= size:
                    raise ValueError("invalid oracle end")
            elif want.get("status") != "unsupported" or set(want)!={"status","reason"} or not want["reason"]:
                raise ValueError("invalid oracle status")
            for j,(got,ref) in enumerate(zip(pair,reference,strict=True)):
                validate(got,size)
                validate(ref,size)
                counts["calls"] += 1
                if got!=ref:
                    counts["standard_differences"]+=1
                if pair[0]!=pair[1]:
                    counts["fresh_reuse_differing_calls"]+=1
                if want["status"]=="unsupported":
                    kind="unsupported"
                elif got[1]!=0:
                    # Interpreter has no Rust recursion limit. Not a pass.
                    kind="resource_limit"
                elif got[0]!=want["end"]:
                    kind="oracle_mismatch"
                else:
                    kind="match"
                    per_rule[str(row["rule"])]+=1
                    groups[row["group"]]+=1
                    if got[0]==size:
                        counts["complete_matches"]+=1
                counts[kind]+=1
                if kind!="match" or got!=ref or pair[0]!=pair[1]:
                    findings.append({**row,"invocation":("reused","fresh")[j],
                                     "kind":kind,"actual":got,"expected":want,"standard":ref})
        out[n]={"counts":dict(counts),"matches_by_rule":dict(per_rule),
                "matches_by_group":dict(groups),"findings":findings,
                "gate":"PASS" if counts["match"]==counts["calls"] and not counts["standard_differences"] and not counts["fresh_reuse_differing_calls"] else "HOLD"}
    return {"rows":len(rows),"groups":dict(Counter(x["group"] for x in rows)),
            "oracle_evaluated":sum(x["status"]=="evaluated" for x in oracle),
            "oracle_unsupported":sum(x["status"]=="unsupported" for x in oracle),
            "configs":out,"formal_admission":"HOLD",
            "limitations":["independent interpreter implementation, shared project PEG specification",
                           "external-pilot inputs do not carry gold labels or adjudicated dialect verdicts",
                           "oracle has no equivalent recursion limit or max_pos; those compare only to standard",
                           "finite synthetic corpus; resource errors and unsupported evaluations not matches",
                           "not CLL/BPFK conformance, not independent reviewer acceptance"]}


def verify(d, recompute=False):
    rev=d["revision"]
    if d["schema"]!=1 or d["target"]!=TARGET or not re.fullmatch(r"[0-9a-f]{40}",rev):
        raise ValueError("wrong report identity")
    if d["source_sha256"]!=sources(rev):
        raise ValueError("wrong source identity")
    p=d["provenance"]
    validate_provenance(p)
    if p["architecture"]!="x86_64" or any(sha(blob(rev,k))!=h for k,h in p["files"].items()):
        raise ValueError("wrong provenance")
    for n,v in d["configs"].items():
        if v["build"]!=recipe(n) or v["harness_sha256"]!=sha(harness(rev,n)) or not re.fullmatch(r"[0-9a-f]{64}",v["binary_sha256"]):
            raise ValueError("wrong binary/harness identity")
    if d["controls"]!=controls(rev):
        raise ValueError("wrong oracle mutation controls")
    if recompute:
        # Imported oracle modules must match the recorded revision, not a
        # silently changed interpreter in the current checkout.
        for path in INPUTS:
            if path.endswith(".py") and sha((ROOT/path).read_bytes())!=sha(blob(rev,path)):
                raise ValueError("oracle source changed: "+path)
        if d["oracle"]!=expected(rev,d["rows"]):
            raise ValueError("independent oracle replay mismatch")
    s=summarize(d)
    if s!=d["summary"]:
        raise ValueError("summary mismatch")
    return s


def run(a):
    rev=command("git","rev-parse","HEAD")
    if command("git","status","--porcelain") or a.report.exists():
        raise ValueError("clean checkout and new report required")
    hashes=sources(rev)
    if any(sha((ROOT/p).read_bytes())!=h for p,h in hashes.items()):
        raise ValueError("dirty source")
    p=capture(rev,a.cpu)
    rows=cases(rev)
    d={"schema":1,"revision":rev,"target":TARGET,"source_sha256":hashes,"provenance":p,
       "started_at":timestamp(),"rows":rows,"limit":LIMIT,"complete":False,"configs":{}}
    d["controls"]=controls(rev)
    d["oracle"]=expected(rev,rows)
    print("Independent oracle evaluated",sum(v["status"]=="evaluated" for v in d["oracle"]),"of",len(rows),flush=True)
    payload="".join(f"{v['rule']}\t{LIMIT}\t{v['input_hex']}\n" for v in rows).encode()
    with tempfile.TemporaryDirectory() as tmp:
        for n in CONFIGS:
            stage=Path(tmp,n)
            stage.mkdir()
            archive=stage/"source.tar"
            subprocess.run(["git","archive","-o",archive,rev],cwd=ROOT,check=True)
            with tarfile.open(archive) as t:
                t.extractall(stage,filter="data")
            folder=stage if n=="standard" else stage/PKG
            (folder/"examples").mkdir(exist_ok=True)
            h=harness(rev,n)
            (folder/"examples/oracle_probe.rs").write_bytes(h)
            subprocess.run(recipe(n),cwd=folder,check=True)
            exe=folder/"target"/TARGET/"release/examples/oracle_probe"
            affinity=os.sched_getaffinity(0)
            try:
                os.sched_setaffinity(0,{a.cpu})
                lines=subprocess.check_output([exe],input=payload,timeout=180).splitlines()
            finally:
                os.sched_setaffinity(0,affinity)
            if len(lines)!=len(rows)+1:
                raise ValueError("wrong native result coverage")
            d["configs"][n]={"geometry":json.loads(lines[0]),"results":[json.loads(x) for x in lines[1:]],
                             "build":recipe(n),"harness_sha256":sha(h),"binary_sha256":sha(exe.read_bytes())}
            print("Native",n,2*len(rows),"calls",flush=True)
    require_same(p,capture(rev,a.cpu,nonce=p["nonce"]))
    d["complete"]=True
    d["finished_at"]=timestamp()
    d["summary"]=summarize(d)
    verify(d)
    with a.report.open("xb") as f:
        f.write(gzip.compress((json.dumps(d,sort_keys=True,separators=(",",":"))+"\n").encode(),mtime=0))
    print(json.dumps(compact(d["summary"]),indent=2),flush=True)


def compact(s):
    return {**s,"configs":{n:{k:v for k,v in c.items() if k!="findings"} for n,c in s["configs"].items()}}


def main():
    sys.setrecursionlimit(100000)
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--report",type=Path,required=True)
    p.add_argument("--cpu",type=int,default=2)
    p.add_argument("--replay",action="store_true")
    a=p.parse_args()
    if a.replay:
        print(json.dumps(compact(verify(json.loads(gzip.decompress(a.report.read_bytes())),recompute=True)),indent=2))
    else:
        run(a)


if __name__=="__main__":
    main()
