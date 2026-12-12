#!/usr/bin/env python3
"""Extend the immutable v1 memo profile with a fail-closed call-site inventory.

The source scan intentionally accepts only the known call shapes. It is not a
general Rust parser. New/unresolved call shapes or unknown observed IDs block
candidate selection; the historical measurement and ranking remain unchanged.
"""
import argparse
import copy
import gzip
import json
from pathlib import Path
import re
import subprocess

from bench_parser import ROOT
from profile_memo_rules import inventory, sha
from replay_memo_rule_profile import verify


CALL = re.compile(r"\.\s*(memo_key|eval_selmao_clause(?:_slow)?)\s*\(")
DIRECT = re.compile(r"self\.memo_key\(pos, (\d+)\)")
CLAUSE = re.compile(r"self\.eval_selmao_clause\(s, pos, (SELMAO_\w+), (\d+), (\d+)\)")
FORWARD = "self.eval_selmao_clause_slow(s, pos, selmao_id, ast_id, memo_rid)"
DYNAMIC = "self.memo_key(pos, memo_rid)"
FN = re.compile(r"(?m)^\s*(?:pub(?:\([^)]*\))?\s+)?(?:const\s+)?fn\s+(\w+)\s*\(")


def owner(source, offset):
    names = list(FN.finditer(source, 0, offset))
    if not names:
        raise ValueError("memo call outside recognized function")
    return names[-1].group(1)


def full_inventory(sources):
    g = sources["src/grammar.rs"]
    p = sources["src/phonology.rs"]
    result = {}
    def add(rid, name, path, kind, meta=None):
        rid = int(rid)
        if not 0 <= rid < 1024 or rid in result:
            raise ValueError("duplicate or invalid memo ID: " + str(rid))
        result[rid] = {"name": name, "path": path, "kind": kind,
                       "eligible": bool(meta and meta["pure"] and not meta["loop"]
                                        and len(meta["calls"]) <= 2)}
    known = inventory(g)
    dynamic, forward = 0, 0
    for path, source in sources.items():
        for call in CALL.finditer(source):
            # CALL begins at the dot, not at the receiver.
            start = call.start() - 4
            if start < 0 or source[start:call.start()] != "self":
                raise ValueError("unrecognized memo receiver: " + path)
            direct = DIRECT.match(source, start)
            clause = CLAUSE.match(source, start)
            name = owner(source, start)
            if direct and path == "src/grammar.rs":
                rid = int(direct.group(1))
                meta = known.get(rid)
                if not meta or meta["name"] != name:
                    raise ValueError("unresolved grammar memo call")
                add(rid, name, path, "grammar-direct", meta)
            elif direct and path == "src/phonology.rs":
                add(direct.group(1), name, path, "phonology-direct")
            elif clause and path == "src/grammar.rs":
                add(clause.group(3), name, path, "selmao-clause-dynamic")
            elif (path == "src/phonology.rs" and name == "eval_selmao_clause_slow"
                  and source.startswith(DYNAMIC, start)):
                dynamic += 1
            elif (path == "src/phonology.rs" and name == "eval_selmao_clause"
                  and source.startswith(FORWARD, start)):
                forward += 1
            else:
                raise ValueError("unresolved memo call: " + path + ":" + name)
    if dynamic != 1 or forward != 1:
        raise ValueError("unresolved dynamic memo forwarding")
    if set(known) != {r for r,v in result.items() if v["kind"] == "grammar-direct"}:
        raise ValueError("grammar inventory mismatch")
    if not any(v["kind"] == "selmao-clause-dynamic" for v in result.values()):
        raise ValueError("missing dynamic caller inventory")
    return result


def classify(summary, mapped):
    observed = summary["rule_counts"]
    unknown = sorted(int(k) for k in observed if int(k) not in mapped)
    if unknown:
        raise ValueError("unknown observed memo IDs: " + ",".join(map(str, unknown)))
    result = {}
    candidates = []
    for rid,meta in sorted(mapped.items()):
        c = observed.get(str(rid))
        totals = [sum(c[m][i] for m in ("parse","ast")) for i in range(3)] if c else [0,0,0]
        row = {**meta, "queries":totals[0], "hits":totals[1], "stores":totals[2],
               "observed":c is not None}
        result[str(rid)] = row
        if meta["eligible"] and totals[0] and totals[1] == 0:
            candidates.append({"rule":rid, "name":meta["name"], "queries":totals[0],
                               "hits":0, "stores":totals[2]})
    candidates.sort(key=lambda x:(-x["queries"],x["rule"]))
    for i,k in enumerate(("queries","hits","stores")):
        if sum(v[k] for v in result.values()) != summary[k]:
            raise ValueError("counter totals mismatch: "+k)
    return {"inventory_count":len(mapped), "observed_count":len(observed),
            "unknown_observed_ids":[], "rules":result,
            "zero_hit_candidates":candidates, "formal_admission":"hold"}


def sources_at(rev):
    # All production Rust files under src; the separate unit-test module
    # uses internal memo methods deliberately and is not a runtime caller.
    names = subprocess.check_output(["git","ls-tree","-r","--name-only",rev,"src"],
                                    cwd=ROOT,text=True).splitlines()
    paths = [n for n in names if n.endswith(".rs") and n != "src/tests.rs"]
    return {n:subprocess.check_output(["git","show",rev+":"+n],cwd=ROOT).decode()
            for n in paths}


def self_test(sources, summary, mapped):
    def rejects(fn, expected):
        try:
            fn()
        except ValueError as e:
            if expected not in str(e):
                raise
        else:
            raise AssertionError("negative control accepted: "+expected)
    # Exercise an unknown observation while keeping totals consistent.
    bad = copy.deepcopy(summary)
    unused = next(n for n in range(1024) if n not in mapped)
    bad["rule_counts"][str(unused)]={"parse":[1,0,1],"ast":[0,0,0],"rows":1}
    bad["queries"] += 1
    bad["stores"] += 1
    rejects(lambda:classify(bad,mapped),"unknown observed memo IDs")
    bad_sources = dict(sources)
    bad_sources["src/phonology.rs"] = sources["src/phonology.rs"].replace(DYNAMIC,
        "self.memo_key(pos, unknown_rid)",1)
    rejects(lambda:full_inventory(bad_sources),"unresolved memo call")
    bad_sources = dict(sources)
    bad_sources["src/phonology.rs"] = sources["src/phonology.rs"].replace(FORWARD,
        "self.eval_selmao_clause_slow(s, pos, selmao_id, ast_id, ast_id)",1)
    rejects(lambda:full_inventory(bad_sources),"unresolved memo call")
    bad_sources = dict(sources)
    bad_sources["src/phonology.rs"] = sources["src/phonology.rs"].replace(
        "self.memo_key(pos, 215)", "self.memo_key(pos, 20)",1)
    rejects(lambda:full_inventory(bad_sources),"duplicate or invalid memo ID")
    bad_sources = dict(sources)
    bad_sources["src/lib.rs"] += "\nfn unexpected() { self.memo_key(pos, 999); }\n"
    rejects(lambda:full_inventory(bad_sources),"unresolved memo call")
    return 5


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("profile",type=Path)
    parser.add_argument("timing",type=Path)
    parser.add_argument("--report",type=Path,required=True)
    args=parser.parse_args()
    raw=gzip.decompress(args.profile.read_bytes())
    report=json.loads(raw)
    summary=verify(report,gzip.decompress(args.timing.read_bytes()))
    sources=sources_at(report["revision"])
    mapped=full_inventory(sources)
    result=classify(summary,mapped)
    result.update(revision=report["revision"], raw_sha256=sha(raw),
                  source_hashes={p:sha(s.encode()) for p,s in sources.items()},
                  negative_controls=self_test(sources,summary,mapped))
    args.report.write_text(json.dumps(result,indent=2)+"\n")
    print(json.dumps({k:v for k,v in result.items() if k not in ("rules","source_hashes")},indent=2))


if __name__=="__main__":
    main()
