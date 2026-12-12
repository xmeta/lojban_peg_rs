#!/usr/bin/env python3
"""Direct cache trace and fixed-stream counterfactual placement diagnostics.

The observed stream is endogenous to the policy. Counterfactual simulation
on it is not a measured parser hit rate or a performance prediction.
"""
import argparse
from collections import Counter, defaultdict
import gzip
import json
import os
from pathlib import Path
import re
import struct
import subprocess
import tempfile

from bench_direct_recognition import ROOT, PKG, TARGET, REF_SHA, blob, inventory, references, sha
from bench_parser import command, summarize
from memo_measurement_provenance import capture, require_same, timestamp, validate_provenance
from summarize_memo_frontier import check_semantic

DRIVER = "scripts/bench_direct_recognition_trace.py"
HARNESS = "scripts/parser_bench/native_recognition_trace.rs"
CONFIGS = {
    "12k": ("memo-trace", 1024, "low"),
    "1536": ("memo-1536,memo-trace", 128, "low"),
    "1536-high": ("memo-1536,memo-hash-high,memo-trace", 128, "high"),
    "1536-fold": ("memo-1536,memo-hash-fold,memo-trace", 128, "fold"),
}
EVENT = struct.Struct("<BHQQ")
MAX_EVENTS = 2_000_000
BUILD = ["cargo", "+stable", "build", "--release", "--locked", "--offline",
         "--target", TARGET, "--target-dir", "target", "--example", "trace_probe"]


def source_inventory(rev):
    return {**inventory(rev), **{p: sha(blob(rev, p)) for p in (DRIVER, HARNESS)}}


def recipe(n):
    return BUILD + ["--features", CONFIGS[n][0]]


def generation(k):
    return (k & 0xffffffff) >> 10


def rule(k):
    return k & 1023


def index(k, slots, kind):
    p, r = k >> 32, rule(k)
    h = ((p * 2654435761) ^ (r * (2246822519 if kind == "high" else 40503))) & 0xffffffff
    if kind == "high":
        return h >> 25
    if kind == "fold":
        h ^= (h >> 8) ^ (h >> 16)
    return h & (slots - 1)


def same_gen(old, key):
    return old != 0 and generation(old) == generation(key)


def trace_stats(raw, slots, kind):
    if len(raw) % EVENT.size or len(raw) // EVENT.size > MAX_EVENTS:
        raise ValueError("invalid event stream size")
    table = [0] * slots
    total = Counter()
    rules = defaultdict(Counter)
    # Distinct lookup keys seen in each generation; the intervening number
    # of lookup events is a reuse interval, not distinct-key reuse distance.
    seen = {}
    hist = Counter()
    evicted_rules = Counter()
    # Alternative two-choice insertion on *this same observed stream*:
    # full-key lookup at primary and paired index (xor 64), update existing,
    # prefer stale slot, otherwise overwrite primary. No extra metadata.
    shadow = [0] * 128
    shadow_count = Counter()
    for op, idx, key, old in EVENT.iter_unpack(raw):
        if op not in (0, 1, 2) or idx >= slots or key == 0 or generation(key) == 0 or index(key, slots, kind) != idx:
            raise ValueError("bad event identity")
        if table[idx] != old:
            raise ValueError("resident key inconsistent with previous stores")
        r = rule(key)
        c = rules[r]
        if op in (0, 1):
            tag = "hit" if key == old else ("collision_miss" if same_gen(old, key) else "cold_or_stale_miss")
            lookup = total["lookups"]
            if key in seen:
                distance = lookup - seen[key]
                hist[str(distance.bit_length()-1)] += 1
                total["repeated_lookups"] += 1
                if tag != "hit":
                    total["repeated_misses"] += 1
            seen[key] = lookup
            total["lookups"] += 1
            c["lookups"] += 1
        else:
            tag = "same_key_store" if key == old else ("same_generation_eviction" if same_gen(old, key) else "cold_or_stale_store")
            total["stores"] += 1
            c["stores"] += 1
            table[idx] = key
            if tag == "same_generation_eviction":
                evicted_rules[rule(old)] += 1
        total[tag] += 1
        c[tag] += 1
        a = index(key, 128, "low")
        b = a ^ 64
        if op in (0, 1):
            shadow_count["lookups"] += 1
            shadow_count["hits" if key in (shadow[a], shadow[b]) else "misses"] += 1
        else:
            if shadow[a] == key or shadow[b] == key:
                dest = a if shadow[a] == key else b
            elif not same_gen(shadow[a], key):
                dest = a
            elif not same_gen(shadow[b], key):
                dest = b
            else:
                dest = a
            shadow[dest] = key
    return {"events": len(raw)//EVENT.size, "counts": dict(total),
            "rules": {str(r): dict(c) for r, c in sorted(rules.items())},
            "evicted_rules": {str(r): c for r,c in sorted(evicted_rules.items())},
            "lookup_reuse_interval_log2": dict(hist),
            "fixed_stream_two_choice": dict(shadow_count)}


def summary(d):
    _, pairs, _ = references()
    if d["complete"] is not True or set(d["configs"]) != set(CONFIGS):
        raise ValueError("wrong trace coverage")
    out = {}
    for n, (_, slots, kind) in CONFIGS.items():
        item = d["configs"][n]
        if item["build"] != recipe(n) or len(item["rows"]) != len(pairs):
            raise ValueError("wrong trace recipe/rows")
        total, shadow, evicted = Counter(), Counter(), Counter()
        rules = defaultdict(Counter)
        by_row = []
        for got, (i, ref) in zip(item["rows"], pairs, strict=True):
            if got["index"] != i or got["memo_bytes"] != slots*12 or got["parser_bytes"] != slots*12+1432:
                raise ValueError("wrong trace geometry")
            check_semantic(got["semantic"], ref["semantic"], len(bytes.fromhex(ref["input_hex"])))
            raw = bytes.fromhex(got["trace_hex"])
            s = trace_stats(raw, slots, kind)
            if s["events"] != got["events"] or sha(raw) != got["trace_sha256"]:
                raise ValueError("wrong event count/hash")
            total.update(s["counts"])
            shadow.update(s["fixed_stream_two_choice"])
            evicted.update(s["evicted_rules"])
            for r, v in s["rules"].items():
                rules[r].update(v)
            by_row.append({"index": i, "case": ref["case"], "rule": ref["rule"],
                           "counts": s["counts"], "fixed_stream_two_choice": s["fixed_stream_two_choice"]})
        out[n] = {"counts": dict(total),
                  "rules": {r: dict(v) for r,v in sorted(rules.items(), key=lambda p:int(p[0]))},
                  "evicted_rules": dict(evicted), "rows": by_row,
                  "hit_rate": total["hit"]/total["lookups"],
                  "fixed_stream_two_choice": dict(shadow),
                  "fixed_stream_two_choice_hit_rate": shadow["hits"]/shadow["lookups"]}
    return {"configs": out, "formal_admission": "HOLD",
            "limitations": ["instrumented one-parse fresh-process traces, no timing or instruction claims",
                            "same-generation conflict miss does not imply prior access to that key",
                            "reuse interval counts lookup events, not distinct-key stack distance",
                            "fixed-stream two-choice simulation is not an actual parser execution",
                            "trace stream changes with cache policy; aggregate rates are workload-weighted",
                            "finite fixed corpus, no limit-gate or formal adoption"]}


def verify(d):
    rev = d["revision"]
    if d["schema"] != 1 or d["reference_sha256"] != REF_SHA or d["target"] != TARGET or not re.fullmatch(r"[0-9a-f]{40}", rev):
        raise ValueError("wrong trace identity")
    if d["source_sha256"] != source_inventory(rev) or d["harness_sha256"] != sha(blob(rev,HARNESS)):
        raise ValueError("wrong source identity")
    p = d["provenance"]
    validate_provenance(p)
    if p["architecture"] != "x86_64" or any(sha(blob(rev,k)) != h for k,h in p["files"].items()):
        raise ValueError("wrong provenance")
    for v in d["configs"].values():
        if not re.fullmatch(r"[0-9a-f]{64}",v["binary_sha256"]):
            raise ValueError("bad binary identity")
    result = summary(d)
    if d["summary"] != result:
        raise ValueError("summary mismatch")
    return result


def run(args):
    rev = command("git","rev-parse","HEAD")
    if command("git","status","--porcelain") or args.report.exists():
        raise ValueError("clean checkout and new output required")
    hashes = source_inventory(rev)
    if any(sha((ROOT/p).read_bytes()) != h for p,h in hashes.items()):
        raise ValueError("dirty source")
    p = capture(rev,args.cpu)
    _, pairs, _ = references()
    h = blob(rev,HARNESS)
    d = {"schema":1,"revision":rev,"target":TARGET,"reference_sha256":REF_SHA,
         "source_sha256":hashes,"harness_sha256":sha(h),"provenance":p,
         "started_at":timestamp(),"complete":False,"configs":{}}
    with tempfile.TemporaryDirectory() as tmp:
        for n, (_, slots, kind) in CONFIGS.items():
            stage = Path(tmp,n)
            stage.mkdir()
            archive = stage/"source.tar"
            subprocess.run(["git","archive","-o",archive,rev],cwd=ROOT,check=True)
            subprocess.run(["tar","-xf",archive],cwd=stage,check=True)
            folder = stage/PKG
            (folder/"examples").mkdir()
            (folder/"examples/trace_probe.rs").write_bytes(h)
            subprocess.run(recipe(n),cwd=folder,check=True)
            exe=folder/"target"/TARGET/"release/examples/trace_probe"
            item={"build":recipe(n),"binary_sha256":sha(exe.read_bytes()),"rows":[]}
            affinity=os.sched_getaffinity(0)
            try:
                os.sched_setaffinity(0,{args.cpu})
                for i,ref in pairs:
                    data=bytes.fromhex(ref["input_hex"])
                    head,raw=subprocess.check_output([exe,str(ref["rule"])],input=data,timeout=60).split(b"\n",1)
                    v=json.loads(head)
                    geo={k:v.pop(k) for k in ("memo_bytes","parser_bytes","events")}
                    sem=summarize(v,len(data))
                    check_semantic(sem,ref["semantic"],len(data))
                    s=trace_stats(raw,slots,kind)
                    if s["events"] != geo["events"]:
                        raise ValueError("event count mismatch")
                    item["rows"].append({"index":i,**geo,"semantic":sem,
                                         "trace_hex":raw.hex(),"trace_sha256":sha(raw)})
            finally:
                os.sched_setaffinity(0,affinity)
            d["configs"][n]=item
            print("Traced",n,sum(r["events"] for r in item["rows"]),flush=True)
    require_same(p,capture(rev,args.cpu,nonce=p["nonce"]))
    d["complete"]=True
    d["finished_at"]=timestamp()
    d["summary"]=summary(d)
    verify(d)
    with args.report.open("xb") as f:
        f.write(gzip.compress((json.dumps(d,sort_keys=True,separators=(",",":"))+"\n").encode(),mtime=0))
    print(json.dumps(compact(d["summary"]),indent=2),flush=True)


def compact(s):
    return {**s,"configs":{n:{k:v for k,v in x.items() if k not in ("rules","rows","evicted_rules")}
                           for n,x in s["configs"].items()}}


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--report",type=Path,required=True)
    p.add_argument("--cpu",type=int,default=2)
    p.add_argument("--replay",action="store_true")
    a=p.parse_args()
    if a.replay:
        print(json.dumps(compact(verify(json.loads(gzip.decompress(a.report.read_bytes())))),indent=2))
    else:
        run(a)


if __name__=="__main__":
    main()
