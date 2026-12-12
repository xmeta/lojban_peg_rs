#!/usr/bin/env python3
"""External CLL rule-derived conformance screen, not an exhaustive dialect oracle."""
import argparse
from collections import Counter
import gzip
import itertools
import json
import os
from pathlib import Path
import re
import subprocess
import tarfile
import tempfile

from bench_recognition_peg_oracle import CONFIGS, TARGET, ROOT, PKG, harness, recipe, sources as oracle_sources
from bench_direct_recognition import blob, sha
from bench_direct_recognition_expanded import validate
from bench_parser import command
from memo_measurement_provenance import capture, require_same, timestamp, validate_provenance

DRIVER = "scripts/bench_recognition_cll.py"
# Factual phonotactic inventory from CLL 3.6, 3.7; not copied parser tables.
CONSONANTS = "bcdfgjklmnprstvxz"
INITIAL = frozenset("bl br cf ck cl cm cn cp cr ct dj dr dz fl fr gl gr jb jd jg jm jv kl kr ml mr pl pr sf sk sl sm sn sp sr st tc tr ts vl vr xl xr zb zd zg zm zv".split())
VOICED = frozenset("bdgjvz")
UNVOICED = frozenset("ptkfcsx")
SIBILANTS = frozenset("cjsz")
FORBIDDEN = frozenset(("cx","kx","xc","xk","mz"))
SOURCES = {
    "medial": "https://lojban.github.io/cll/3/6/",
    "initial": "https://lojban.github.io/cll/3/7/",
    "gismu": "https://lojban.github.io/cll/4/4/",
    "lu-lohu": "https://lojban.github.io/cll/19/9/",
    "zo-zoi": "https://lojban.github.io/cll/19/10/",
}
LIMIT = 128


def medial(a,b):
    return (a != b and not (a in VOICED and b in UNVOICED or a in UNVOICED and b in VOICED)
            and not (a in SIBILANTS and b in SIBILANTS) and a+b not in FORBIDDEN)


def cases():
    if len(CONSONANTS)!=17 or len(INITIAL)!=48 or not all(medial(*p) for p in INITIAL):
        raise ValueError("CLL inventory inconsistent")
    rows=[]
    def add(group, rule, text, accept, refs):
        rows.append({"group":group,"rule":rule,"input_hex":text.encode().hex(),
                     "expected_full":accept,"sources":refs})
    # Both root-word templates, every consonant triple, one fixed vowel pair.
    # Shape legality only: not dictionary membership, stress or semantics.
    for a,b,c in itertools.product(CONSONANTS,repeat=3):
        add("CCVCV",3,a+b+"a"+c+"e",a+b in INITIAL,["gismu","initial"])
        add("CVCCV",3,a+"a"+b+c+"e",medial(b,c),["gismu","medial"])
    # Project-authored text cases derived from the cited quote rules.
    # Avoid compound cmavo, punctuation normalization and disputed dialects.
    for word in ("klama","coi","si","do"):
        add("ZO",0,"mi cusku zo "+word,True,["zo-zoi"])
    add("ZO",0,"mi cusku zo",False,["zo-zoi"])
    for text in ("do tavla","mi klama","lo mlatu cu citka"):
        add("LU",0,"mi cusku lu "+text+" li'u",True,["lu-lohu"])
        add("LU",0,"mi cusku lu "+text,True,["lu-lohu"])
    for text in ("lo","mi cu","do le"):
        add("LOhU",0,"mi cusku lo'u "+text+" le'u",True,["lu-lohu"])
        add("LOhU",0,"mi cusku lo'u "+text,False,["lu-lohu"])
    for delim,other in (("gy","by"),("dy","cy"),("ky","my")):
        add("ZOI",0,"mi cusku zoi "+delim+". Hello! ."+delim+".",True,["zo-zoi"])
        add("ZOI",0,"mi cusku zoi "+delim+". Hello! ."+other+".",False,["zo-zoi"])
    if len({(r["rule"],r["input_hex"]) for r in rows})!=len(rows):
        raise ValueError("duplicate row")
    return rows


def sources(rev):
    return {**oracle_sources(rev),DRIVER:sha(blob(rev,DRIVER))}


def summarize(d):
    rows=cases()
    if d["rows"]!=rows or d["sources"]!=SOURCES or d["limit"]!=LIMIT or d["complete"] is not True or set(d["configs"])!=set(CONFIGS):
        raise ValueError("wrong fixed coverage")
    out={}
    for n,(_,cap,obj) in CONFIGS.items():
        v=d["configs"][n]
        if v["geometry"]!={"memo_bytes":cap,"parser_bytes":obj} or len(v["results"])!=len(rows):
            raise ValueError("wrong geometry/results")
        counts=Counter()
        groups={}
        findings=[]
        for row,pair,reference in zip(rows,v["results"],d["configs"]["standard"]["results"],strict=True):
            size=len(bytes.fromhex(row["input_hex"]))
            if len(pair)!=2 or len(reference)!=2:
                raise ValueError("wrong invocation coverage")
            for j,(got,ref) in enumerate(zip(pair,reference,strict=True)):
                validate(got,size)
                validate(ref,size)
                counts["calls"]+=1
                if got!=ref: counts["standard_differences"]+=1
                if pair[0]!=pair[1]: counts["fresh_reuse_differences"]+=1
                actual=got[0]==size and got[1]==0
                kind="resource_limit" if got[1] else ("match" if actual==row["expected_full"] else "cll_rule_difference")
                counts[kind]+=1
                groups.setdefault(row["group"],Counter())[kind]+=1
                if kind!="match" or got!=ref or pair[0]!=pair[1]:
                    findings.append({**row,"invocation":("reused","fresh")[j],"kind":kind,"actual":got,"standard":ref})
        out[n]={"counts":dict(counts),"groups":{k:dict(v) for k,v in groups.items()},
                "findings":findings,"gate":"PASS" if counts["match"]==counts["calls"] and not counts["standard_differences"] and not counts["fresh_reuse_differences"] else "HOLD"}
    return {"rows":len(rows),"expected_positive":sum(r["expected_full"] for r in rows),
            "expected_negative":sum(not r["expected_full"] for r in rows),"configs":out,"formal_admission":"HOLD",
            "limitations":["external prose-rule-derived tests authored by implementation side, not independently adjudicated gold",
                           "gismu word shape with two fixed vowels, not dictionary membership, all vowel combinations, stress or semantics",
                           "full consumption at public start rules, not AST semantics",
                           "CLL and project PEG dialects may differ; preserve every discrepancy pending adjudication",
                           "no automatic release admission"]}


def verify(d):
    rev=d["revision"]
    if d["schema"]!=1 or d["target"]!=TARGET or not re.fullmatch(r"[0-9a-f]{40}",rev):
        raise ValueError("wrong identity")
    if d["source_sha256"]!=sources(rev):
        raise ValueError("wrong source inventory")
    p=d["provenance"]
    validate_provenance(p)
    if p["architecture"]!="x86_64" or any(sha(blob(rev,k))!=h for k,h in p["files"].items()):
        raise ValueError("wrong provenance")
    for n,v in d["configs"].items():
        if v["build"]!=recipe(n) or v["harness_sha256"]!=sha(harness(rev,n)) or not re.fullmatch(r"[0-9a-f]{64}",v["binary_sha256"]):
            raise ValueError("wrong build identity")
    s=summarize(d)
    if s!=d["summary"]: raise ValueError("summary mismatch")
    return s


def run(a):
    rev=command("git","rev-parse","HEAD")
    if command("git","status","--porcelain") or a.report.exists():
        raise ValueError("clean checkout and new report required")
    hashes=sources(rev)
    if any(sha((ROOT/p).read_bytes())!=h for p,h in hashes.items()):
        raise ValueError("dirty source")
    p=capture(rev,a.cpu)
    rows=cases()
    d={"schema":1,"revision":rev,"target":TARGET,"source_sha256":hashes,"provenance":p,
       "started_at":timestamp(),"rows":rows,"sources":SOURCES,"limit":LIMIT,"complete":False,"configs":{}}
    payload="".join(f"{v['rule']}\t{LIMIT}\t{v['input_hex']}\n" for v in rows).encode()
    print("Fixed rule-derived cases",len(rows),"positive",sum(r["expected_full"] for r in rows),flush=True)
    with tempfile.TemporaryDirectory() as tmp:
        for n in CONFIGS:
            stage=Path(tmp,n)
            stage.mkdir()
            archive=stage/"source.tar"
            subprocess.run(["git","archive","-o",archive,rev],cwd=ROOT,check=True)
            with tarfile.open(archive) as t: t.extractall(stage,filter="data")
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
            if len(lines)!=len(rows)+1: raise ValueError("wrong coverage")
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
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--report",type=Path,required=True)
    p.add_argument("--cpu",type=int,default=2)
    p.add_argument("--replay",action="store_true")
    a=p.parse_args()
    if a.replay: print(json.dumps(compact(verify(json.loads(gzip.decompress(a.report.read_bytes())))),indent=2))
    else: run(a)


if __name__=="__main__": main()
