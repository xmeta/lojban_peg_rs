#!/usr/bin/env python3
"""Prospective expanded recognition differential screen; no performance or adoption claim."""
import argparse
from collections import Counter
import gzip
import itertools
import json
import os
from pathlib import Path
import random
import re
import subprocess
import tempfile

from bench_direct_recognition import ROOT, PKG, TARGET, SMALL_CONFIGS, KEY_CONFIGS, EPOCH_CONFIGS, blob, inventory, references, sha
from bench_parser import command
from audit_memo_layout_limits import corpus as historical_limits
from memo_measurement_provenance import capture, require_same, timestamp, validate_provenance

DRIVER = "scripts/bench_direct_recognition_expanded.py"
HARNESS = "scripts/parser_bench/native_recognition_expanded.rs"
GRAMMAR = "grammar/lojban.peg"
LIMITS = (1, 2, 4, 6, 8, 12, 16, 24, 32, 64, 128)
SEED = 202612120939
CONFIGS = {"standard": ("", 32768), **SMALL_CONFIGS}
KEY_SCREEN = {"standard": CONFIGS["standard"], **KEY_CONFIGS}


EPOCH_SCREEN = {"standard": CONFIGS["standard"], **EPOCH_CONFIGS}


def configurations(schema):
    if type(schema) is not int or schema not in (1,2,3):
        raise ValueError("wrong expanded schema")
    return {1: CONFIGS, 2: KEY_SCREEN, 3: EPOCH_SCREEN}[schema]


BUILD = ["cargo", "+stable", "build", "--release", "--locked", "--offline",
         "--target", TARGET, "--target-dir", "target", "--example", "expanded_probe"]


def source_inventory(rev):
    files = command("git", "ls-tree", "-r", "--name-only", rev, "--", "tests/corpus/regression").splitlines()
    return {**inventory(rev), **{p: sha(blob(rev, p)) for p in (DRIVER, HARNESS, GRAMMAR, *files)}}


def corpus(rev):
    grammar = blob(rev, GRAMMAR).decode()
    words = sorted({re.sub(r"\s+", "", w).replace("h", "'")
                    for a in re.findall(r"(?m)^[A-Z][A-Za-z]*\s*<-\s*&cmavo\s*\(([^)]*)\)\s*&post_word", grammar)
                    for w in a.split("/")})
    if len(words) != 597:
        raise ValueError("unexpected grammar word extraction")
    seen = set()
    out = []
    _, old, _ = references()
    known = {(r["rule"], bytes.fromhex(r["input_hex"])) for _, r in old}
    known.update((rule, data) for _, rule, mode, _, data in historical_limits() if mode == "parse")

    def add(group, rule, data):
        if isinstance(data, str):
            data = data.encode()
        key = (rule, data)
        if key in seen or key in known:
            return
        seen.add(key)
        out.append({"group": group, "rule": rule, "input_hex": data.hex()})

    for w in words:
        add("lexical", 6, w)
        add("lexical", 6, w.upper())
        add("context", 0, "mi " + w + " cadzu")
        add("context", 0, "zo " + w + " cu valsi")
        add("context", 0, w + " do broda")
    rng = random.Random(SEED)
    for _ in range(320):
        a, b = rng.sample(words, 2)
        for sep in ("", " ", "\t"):
            add("cmavo-pair", 0, a + sep + b)
    heads = ("mi", "do", "lo mlatu", "la .alis.", "lo prenu poi tavla ku'o")
    predicates = ("citka lo plise", "viska lo blanu mlatu", "djuno lo nu do cadzu kei",
                  "cusku lu do tavla li'u", "tavla fi lo skami", "na se viska")
    for h, p in itertools.product(heads, predicates):
        base = h + " " + p
        for text in (base, base + " .i do cusku zo coi", "ge " + base + " gi do cadzu",
                     base + " si cadzu", base + " sa do tavla", "lo nu " + base + " kei cu fasnu"):
            add("composition", 0, text)
    for n in (1, 2, 3, 5, 7, 11, 17, 25, 33, 65, 129):
        for prefix, middle, suffix in (
            ("lu ", "do tavla lo mlatu", " li'u"),
            ("lo nu ", "do cadzu", " kei ku cu fasnu"),
            ("ke ", "blanu mlatu", " ke'e"),
            ("to ", "do tavla", " toi"),
            ("lo ", "mlatu", " ku cu cadzu"),
        ):
            add("nesting", 0, prefix*n + middle + suffix*n)
            add("nesting", 0, prefix*n + middle + suffix*(n-1))
    for n in (63, 64, 65, 127, 128, 129, 255, 256, 257, 511, 512, 513, 1023, 1024, 1025):
        unit = b"do tavla lo mlatu .i "
        text = (unit * ((n+len(unit)-1)//len(unit)))[:n]
        add("position", 0, text)
        add("position", 0, text + b" mi sa do cadzu")
    forms = ("blanygerku", "rinsybakni", "nuntavla", "cidjrspageti", "xagzmadu",
             "barda", "blanu", "klani", "spageti", "djan", ".alis.", "sauy", "suiy",
             "y'y", "aiy", "buiy", "ba'e", "zoi", "zei", "bu", "lo'u", "le'u")
    for w in forms:
        raw = w.encode()
        variants = {raw, raw.upper(), raw+b"!", raw[:-1], raw[:1]+b","+raw[1:],
                    raw[:1]+b"\xff"+raw[1:], raw+b"\0"}
        for v in sorted(variants):
            for rule in range(7):
                add("morphology", rule, v)
    for _ in range(256):
        raw = rng.choice(forms).encode() + b" " + rng.choice(words).encode()
        pos = rng.randrange(len(raw)+1)
        v = raw[:pos] + bytes([rng.randrange(256)]) + raw[pos:]
        add("mutation", rng.randrange(7), v)
    for p in command("git","ls-tree","-r","--name-only",rev,"--","tests/corpus/regression").splitlines():
        if p.endswith(".bin"):
            raw = blob(rev,p)
            # Larger fixtures only use text start rule; all small ones use every rule.
            for rule in range(7 if len(raw) <= 256 else 1):
                add("repository-regression", rule, raw)
    # Interleave limits and unrelated inputs deterministically; reuse of a
    # parser across changes in both input and limit is part of the protocol.
    rng.shuffle(out)
    return out


def plan(cases):
    # Every input is checked at every limit; rotate the starting limit
    # across cases so that state recovery is not tested in only one order.
    return [(i, limit) for i in range(len(cases))
            for limit in LIMITS[i % len(LIMITS):] + LIMITS[:i % len(LIMITS)]]


def recipe(n, schema=1):
    feature, _ = configurations(schema)[n]
    return BUILD + (["--features", feature] if feature else [])


def source(rev,n):
    raw = blob(rev,HARNESS)
    if n == "standard":
        return raw
    old = b"LojbanParser as Parser"
    if raw.count(old) != 1:
        raise ValueError("wrong harness anchor")
    return raw.replace(old,b"RecognitionParser as Parser")


def validate(v, size):
    if (not isinstance(v,list) or len(v)!=3 or any(type(x) is not int for x in v)
            or not -1 <= v[0] <= size or v[1] not in (0,1,2) or not 0 <= v[2] <= size
            or (v[1] and v[0] != -1)):
        raise ValueError("invalid semantic observation")


def classify(a,b):
    if a[1] != b[1]:
        return "resource-limit-transition"
    if a[1] or b[1]:
        return "resource-limit-diagnostic"
    if a[0] != b[0]:
        return "recognition"
    return "diagnostic"


def summary(d):
    configs = configurations(d["schema"])
    cases = corpus(d["revision"])
    rows = plan(cases)
    if d["complete"] is not True or d["cases"] != cases or d["limits"] != list(LIMITS) or set(d["configs"]) != set(configs):
        raise ValueError("wrong expanded coverage")
    out = {}
    ref = d["configs"]["standard"]["results"]
    for n, (_, capacity) in configs.items():
        item = d["configs"][n]
        if item["build"] != recipe(n,d["schema"]) or item["memo_bytes"] != capacity or len(item["results"]) != len(rows):
            raise ValueError("wrong recipe, geometry or results count")
        if type(item["parser_bytes"]) is not int or item["parser_bytes"] < capacity:
            raise ValueError("wrong object geometry")
        counts, groups, limits, accepted, errors = Counter(), Counter(), Counter(), Counter(), Counter()
        fresh_reuse = 0
        bad_cases = set()
        first = []
        for (i,lim), actual, expected in zip(rows,item["results"],ref,strict=True):
            case = cases[i]
            size = len(bytes.fromhex(case["input_hex"]))
            if len(actual) != 2 or len(expected) != 2:
                raise ValueError("wrong invocation count")
            if actual[0] != actual[1]:
                fresh_reuse += 1
            for j,(a,b) in enumerate(zip(actual,expected,strict=True)):
                validate(a,size)
                validate(b,size)
                if a[0] == size and a[1] == 0:
                    accepted[str(lim)] += 1
                if a[1]:
                    errors[str(lim)] += 1
                if a != b:
                    k = classify(b,a)
                    counts[k] += 1
                    groups[case["group"]] += 1
                    limits[str(lim)] += 1
                    bad_cases.add(i)
                    if len(first)<12:
                        first.append({"case":i,"group":case["group"],"rule":case["rule"],"limit":lim,
                                      "invocation":["reused","fresh"][j],"input_hex":case["input_hex"],
                                      "kind":k,"reference":b,"actual":a})
        out[n] = {"parser_bytes":item["parser_bytes"],"memo_bytes":capacity,
                  "mismatch_calls":sum(counts.values()),"mismatch_inputs":len(bad_cases),
                  "mismatch_kinds":dict(counts),"mismatch_groups":dict(groups),"mismatch_limits":dict(limits),
                  "fresh_reuse_differences":fresh_reuse,"accepted_calls_by_limit":dict(accepted),
                  "error_calls_by_limit":dict(errors),"first_mismatches":first,
                  "semantic_gate":"FAIL" if counts or fresh_reuse else "PASS"}
    return {"input_count":len(cases),"groups":dict(Counter(c["group"] for c in cases)),
            "rows_per_config":len(rows),"calls_per_config":2*len(rows),"configs":out,
            "formal_admission":"HOLD",
            "limitations":["standard full parser at identical revision is a regression reference, not grammar oracle",
                           "generated expanded corpus, excludes exact old benchmark pairs; not independently held-out or proof",
                           "finite limits and inputs; no maximum-input allocation, generation-wrap or elapsed-time claim",
                           "replay of a failed diagnostic does not make it pass"]}


def verify(d):
    rev = d["revision"]
    configurations(d["schema"])
    if d["target"] != TARGET or not re.fullmatch(r"[0-9a-f]{40}",rev):
        raise ValueError("wrong expanded experiment identity")
    if d["source_sha256"] != source_inventory(rev):
        raise ValueError("wrong source inventory")
    p = d["provenance"]
    validate_provenance(p)
    if p["architecture"] != "x86_64" or any(sha(blob(rev,k))!=v for k,v in p["files"].items()):
        raise ValueError("wrong provenance")
    for n,item in d["configs"].items():
        if item["harness_sha256"] != sha(source(rev,n)) or not re.fullmatch(r"[0-9a-f]{64}",item["binary_sha256"]):
            raise ValueError("wrong harness identity")
    s = summary(d)
    if s != d["summary"]:
        raise ValueError("summary mismatch")
    return s


def run(args):
    rev = command("git","rev-parse","HEAD")
    if command("git","status","--porcelain") or args.report.exists():
        raise ValueError("clean checkout and new report required")
    hashes = source_inventory(rev)
    if any(sha((ROOT/p).read_bytes())!=h for p,h in hashes.items()):
        raise ValueError("dirty source")
    p = capture(rev,args.cpu)
    cases = corpus(rev)
    rows = plan(cases)
    payload = "".join(f"{cases[i]['rule']}\t{lim}\t{cases[i]['input_hex']}\n" for i,lim in rows).encode()
    d = {"schema":args.schema,"revision":rev,"target":TARGET,"source_sha256":hashes,"provenance":p,
         "started_at":timestamp(),"cases":cases,"limits":list(LIMITS),"configs":{},"complete":False}
    print("Expanded inputs",len(cases),"calls per config",len(rows)*2,flush=True)
    with tempfile.TemporaryDirectory() as tmp:
        for n,(_,cap) in configurations(args.schema).items():
            stage = Path(tmp,n)
            stage.mkdir()
            archive = stage/"source.tar"
            subprocess.run(["git","archive","-o",archive,rev],cwd=ROOT,check=True)
            subprocess.run(["tar","-xf",archive],cwd=stage,check=True)
            folder = stage if n=="standard" else stage/PKG
            (folder/"examples").mkdir(exist_ok=True)
            h = source(rev,n)
            (folder/"examples/expanded_probe.rs").write_bytes(h)
            subprocess.run(recipe(n,args.schema),cwd=folder,check=True)
            exe = folder/"target"/TARGET/"release/examples/expanded_probe"
            affinity=os.sched_getaffinity(0)
            try:
                os.sched_setaffinity(0,{args.cpu})
                lines = subprocess.check_output([exe],input=payload,timeout=300).splitlines()
            finally:
                os.sched_setaffinity(0,affinity)
            geo = json.loads(lines[0])
            if geo["memo_bytes"] != cap or len(lines)!=len(rows)+1:
                raise ValueError("wrong result coverage")
            results = [json.loads(x) for x in lines[1:]]
            d["configs"][n] = {"build":recipe(n,args.schema),"harness_sha256":sha(h),
                              "binary_sha256":sha(exe.read_bytes()),**geo,"results":results}
            diffs=sum(a!=b for ar,br in zip(results,d["configs"]["standard"]["results"],strict=True) for a,b in zip(ar,br,strict=True))
            print("Measured",n,"calls",2*len(results),"mismatches",diffs,flush=True)
    require_same(p,capture(rev,args.cpu,nonce=p["nonce"]))
    d["complete"]=True
    d["finished_at"]=timestamp()
    d["summary"]=summary(d)
    verify(d)
    with args.report.open("xb") as f:
        f.write(gzip.compress((json.dumps(d,sort_keys=True,separators=(",",":"))+"\n").encode(),mtime=0))
    print(json.dumps(compact(d["summary"]),indent=2),flush=True)


def compact(s):
    return {**s,"configs":{n:{k:v for k,v in x.items() if k not in ("first_mismatches","accepted_calls_by_limit","error_calls_by_limit")}
                            for n,x in s["configs"].items()}}


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--report",type=Path,required=True)
    p.add_argument("--cpu",type=int,default=2)
    p.add_argument("--replay",action="store_true")
    p.add_argument("--schema",type=int,choices=(1,2,3),default=1)
    a=p.parse_args()
    if a.replay:
        print(json.dumps(compact(verify(json.loads(gzip.decompress(a.report.read_bytes())))),indent=2))
    else:
        run(a)


if __name__=="__main__":
    main()
