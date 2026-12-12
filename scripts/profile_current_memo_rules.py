#!/usr/bin/env python3
"""Macro-aware post-PR62 packed profile. No production instrumentation."""
import argparse
from datetime import datetime
import gzip
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile

from bench_parser import ROOT, command, summarize
from bench_memo_blocks import rows
from memo_measurement_provenance import capture, require_same, timestamp, validate_provenance
from summarize_memo_frontier import check_semantic
from profile_memo_rules import HARNESS, instrument, aggregate, sha
from audit_memo_rule_inventory import full_inventory, classify, sources_at, owner, FN

EXCLUDED = ("invariant_tests", "prop_tests", "rule_contract_tests", "kani_proofs")
DRIVERS = ("scripts/profile_current_memo_rules.py", "scripts/profile_memo_rules.py",
           "scripts/audit_memo_rule_inventory.py", "scripts/bench_memo_blocks.py",
           "scripts/replay_memo_rule_profile.py")
BUILD = ["cargo","+stable","build","--release","--locked","--target-dir","target",
         "--features","compact-memo-packed","--example","memo_profile"]
MACRO_CALL = re.compile(r"\bmemo_lookup(?:_pure)?\s*!")
LITERAL = re.compile(r"memo_lookup(_pure)?!\(self, pos, (\d+)\)")
# Freeze expansion shape: if a macro changes, re-review the inventory logic.
def macro_definition(pure):
    suffix="_pure" if pure else ""
    return f"""macro_rules! memo_lookup{suffix} {{
    ($self:ident, $pos:expr, $rule:expr) => {{{{
        let idx = Self::memo_idx($pos, $rule);
        let key = $self.memo_key($pos, $rule);
        if let Some(v) = $self.memo_get{suffix}(idx, key) {{
            return v;
        }}
        (idx, key)
    }}}};
}}"""


def production_sources(rev):
    sources=sources_at(rev)
    for name in EXCLUDED:
        path="src/"+name+".rs"
        cfg="kani" if name=="kani_proofs" else 'all(test, not(target_arch = "wasm32"))'
        if sources["src/lib.rs"].count(f"#[cfg({cfg})]\nmod {name};")!=1 or path not in sources:
            raise ValueError("unverified test-only module: "+name)
        del sources[path]
    return sources


def inventory(sources):
    g=re.sub(r"(?m)^\s*//[^\n]*$", "", sources["src/grammar.rs"])
    for pure in (False,True):
        definition=macro_definition(pure)
        if g.count(definition)!=1:
            raise ValueError("unknown memo macro definition")
        g=g.replace(definition,"",1)
    # Use the historical direct-call resolver only after validating every macro
    # call and replacing it with its known equivalent. Keep owner positions.
    by_id={}
    for path,source in sources.items():
        if path!="src/grammar.rs" and MACRO_CALL.search(source):
            raise ValueError("memo macro outside grammar")
    for call in MACRO_CALL.finditer(g):
        m=LITERAL.match(g,call.start())
        if not m:
            raise ValueError("unknown memo macro call")
        rid=int(m.group(2))
        if rid in by_id:
            raise ValueError("duplicate macro ID")
        by_id[rid]=(owner(g,call.start()),bool(m.group(1)))
    if not by_id:
        raise ValueError("no macro inventory")
    if re.search(r"\.\s*memo_key\s*\(",g):
        raise ValueError("unexpected direct grammar key")
    # No unrecognized macro definition with a similar name or receiver.
    transformed=LITERAL.sub(lambda m:f"self.memo_key(pos, {m.group(2)})",g)
    mapped=full_inventory({**sources,"src/grammar.rs":transformed})
    if set(by_id)!={k for k,v in mapped.items() if v["kind"]=="grammar-direct"}:
        raise ValueError("macro inventory mismatch")
    starts=list(FN.finditer(g))
    functions={m.group(1):g[m.end():starts[i+1].start() if i+1<len(starts) else len(g)]
               for i,m in enumerate(starts)}
    for rid,(name,pure) in by_id.items():
        body=functions[name]
        # Include direct calls, callback references and optional! macro operands.
        # Conservative syntactic filter, not a transitive purity proof.
        calls=re.findall(r"\b(r_\w+)\b",body)
        loop=bool(re.search(r"\b(?:loop|while|for|repeat)\b",body))
        mapped[rid].update(kind="grammar-macro",pure=pure,calls=calls,loop=loop,
                           eligible=pure and not loop and len(calls)<=2)
    return mapped


def summary(report,mapped):
    counts=aggregate({"measurements":report["measurements"],"inventory":{}})
    return {**classify(counts,mapped),
            **{k:counts[k] for k in ("queries","hits","stores")}}


def verify(report,raw):
    if report.get("schema")!=2 or report.get("scope")!="post-pr62 packed macro profile" or report.get("complete") is not True or report["timing_raw_sha256"]!=sha(raw) or report["build"]!=BUILD:
        raise ValueError("wrong profile scope")
    rev=report["revision"]
    if not re.fullmatch(r"[0-9a-f]{40}",rev):
        raise ValueError("bad revision")
    p=report["provenance"];validate_provenance(p)
    sources=production_sources(rev)
    hashes={k:sha(v.encode()) for k,v in sources.items()}
    if hashes!=report["source_hashes"]:
        raise ValueError("wrong source inventory")
    for path,h in {**p["files"],**report["driver_hashes"]}.items():
        if path in p["files"] and path in report["driver_hashes"] and p["files"][path]!=report["driver_hashes"][path]:
            raise ValueError("conflicting source hash")
        if sha(subprocess.check_output(["git","show",rev+":"+path],cwd=ROOT))!=h:
            raise ValueError("wrong driver hash")
    if set(report["driver_hashes"])!=set(DRIVERS) or report["harness_sha256"]!=sha(HARNESS.encode()) or report["instrumented_sha256"]!=sha(instrument(sources["src/lib.rs"]).encode()):
        raise ValueError("wrong instrumentation")
    if not re.fullmatch(r"[0-9a-f]{64}",report["binary_sha256"]):
        raise ValueError("wrong binary digest")
    start,end=(datetime.fromisoformat(report[k]) for k in ("started_at","finished_at"))
    if start.tzinfo is None or end.tzinfo is None or end<start:
        raise ValueError("invalid timestamps")
    mapped=inventory(sources)
    refs=rows(json.loads(raw))
    if len(report["measurements"])!=len(refs):
        raise ValueError("wrong row count")
    for row,ref in zip(report["measurements"],refs,strict=True):
        if any(row[k]!=ref[k] for k in ("case","rule","mode","input_hex")):
            raise ValueError("wrong row identity")
        check_semantic(row["semantic"],ref["semantic"],len(bytes.fromhex(ref["input_hex"])))
        if any(len(c)!=3 or c[2]!=c[0]-c[1] for c in row["counts"]):
            raise ValueError("query/hit/store imbalance")
    result=summary(report,mapped)
    if result!=report["summary"]:
        raise ValueError("wrong summary")
    return result


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--revision");p.add_argument("--timing",type=Path,required=True)
    p.add_argument("--report",type=Path,required=True);p.add_argument("--cpu",type=int,default=2)
    p.add_argument("--replay",action="store_true")
    a=p.parse_args()
    raw=gzip.decompress(a.timing.read_bytes())
    if a.replay:
        report=json.loads(gzip.decompress(a.report.read_bytes()))
        result=verify(report,raw)
    else:
        rev=command("git","rev-parse","--verify",a.revision+"^{commit}")
        if rev!=command("git","rev-parse","HEAD"):
            raise ValueError("checkout exact revision")
        sources=production_sources(rev)
        mapped=inventory(sources)
        drivers={}
        for path in DRIVERS:
            b=subprocess.check_output(["git","show",rev+":"+path],cwd=ROOT)
            if b!=(ROOT/path).read_bytes():
                raise ValueError("dirty driver")
            drivers[path]=sha(b)
        source=instrument(sources["src/lib.rs"])
        prov=capture(rev,a.cpu)
        refs=rows(json.loads(raw))
        report={"schema":2,"scope":"post-pr62 packed macro profile","revision":rev,
                "provenance":prov,"started_at":timestamp(),"build":BUILD,
                "timing_raw_sha256":sha(raw),"source_hashes":{k:sha(v.encode()) for k,v in sources.items()},
                "driver_hashes":drivers,"harness_sha256":sha(HARNESS.encode()),
                "instrumented_sha256":sha(source.encode()),"measurements":[]}
        with tempfile.TemporaryDirectory() as tmp:
            folder=Path(tmp)
            subprocess.run(["git","archive","-o",folder/"source.tar",rev],cwd=ROOT,check=True)
            subprocess.run(["tar","-xf",folder/"source.tar"],cwd=folder,check=True)
            (folder/"src/lib.rs").write_text(source)
            (folder/"examples/memo_profile.rs").write_text(HARNESS)
            subprocess.run(BUILD,cwd=folder,check=True)
            exe=folder/"target/release/examples/memo_profile"
            report["binary_sha256"]=sha(exe.read_bytes())
            payload="".join(f"{r['rule']}\t{r['mode']}\t{r['input_hex']}\n" for r in refs).encode()
            affinity=os.sched_getaffinity(0)
            try:
                os.sched_setaffinity(0,{a.cpu})
                output=subprocess.check_output([exe],input=payload,timeout=180)
            finally:
                os.sched_setaffinity(0,affinity)
            parsed=[json.loads(x) for x in output.splitlines()]
            for r,ref in zip(parsed,refs,strict=True):
                counts=r.pop("counts");sem=summarize(r,len(bytes.fromhex(ref["input_hex"])))
                check_semantic(sem,ref["semantic"],len(bytes.fromhex(ref["input_hex"])))
                report["measurements"].append({**{k:ref[k] for k in ("case","rule","mode","input_hex")},
                                              "semantic":sem,"counts":counts})
        require_same(prov,capture(rev,a.cpu,prov["nonce"]))
        report["finished_at"]=timestamp();report["complete"]=True
        report["summary"]=summary(report,mapped)
        result=verify(report,raw)
        a.report.write_text(json.dumps(report,separators=(",",":"))+"\n")
    print(json.dumps({k:v for k,v in result.items() if k!="rules"},indent=2))


if __name__=="__main__":
    main()
