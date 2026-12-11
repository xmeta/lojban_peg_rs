#!/usr/bin/env python3
"""Structural hash collisions, not dynamic workload frequencies."""
import argparse
import json
from collections import Counter
from trace_memo_collisions import bucket, HASHES
from profile_current_memo_rules import inventory, production_sources
from bench_parser import command

def pairs(bs):
    return sum(c*(c-1)//2 for c in Counter(bs).values())

def structure(ids):
    # Each candidate is a separable XOR (original/fold/mix) or modular sum
    # (add) of position and rule contributions. Therefore same-rule position
    # equality is independent of rule and same-position rule equality is
    # independent of position. Use one representative for those checks.
    ids=tuple(sorted(ids))
    if not ids:raise ValueError("empty rule inventory")
    def key(p,r):return (p<<32)|1024|r
    out=[]
    for n in (1024,512,256):
        for h in HASHES:
            def b(p,r):return bucket(key(p,r),n,h)
            alias=sum(b(p,ids[0])==b(p+n,ids[0]) for p in range(8192))
            adjacent=sum(b(p,ids[0])==b(p+1,ids[0]) for p in range(8192))
            same=pairs(b(0,r) for r in ids)
            windows=sum(pairs(b(p+i,r) for i in range(8) for r in ids) for p in range(0,8192,32))
            out.append({"slots":n,"hash":h,"period_aliases":alias*len(ids),
                        "period_checks":8192*len(ids),"adjacent_aliases":adjacent*len(ids),
                        "same_position_collision_pairs":same,
                        "window8_collision_pairs_mean":windows/256})
    return out

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("revision")
    a=p.parse_args()
    rev=command("git","rev-parse","--verify",a.revision+"^{commit}")
    ids=inventory(production_sources(rev))
    print(json.dumps({"revision":rev,"rule_ids":sorted(ids),"results":structure(ids),
       "scope":"structural synthetic enumeration; not dynamic cache behavior",
       "positions":"0..8191; 256 aligned eight-position windows, stride 32",
       "formal_admission":"hold"},indent=2))
if __name__=="__main__":main()
