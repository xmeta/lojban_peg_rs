#!/usr/bin/env python3
"""Check metadata and optionally actual local artifacts of the HOLD-only pilot."""
import argparse
import json
from pathlib import Path
import re
import subprocess
from build_experimental_variants import ROOT, PATHS, PROFILES, BUILD, sha, transform, recognition_cli

DRIVERS=("scripts/build_experimental_variants.py","scripts/bench_recognition_core_v3.py",
         "scripts/bench_recognition_core_v2.py","scripts/bench_recognition_core.py")

def verify_metadata(m):
    if set(m)!={"schema","revision","platform","status","official_release","toolchain","cargo","drivers","artifacts"} or m["schema"]!=1 or m["platform"]!="linux-x86_64" or m["status"]!="HOLD" or m["official_release"] is not False:
        raise ValueError("wrong experimental manifest scope")
    rev=m["revision"]
    if not re.fullmatch(r"[0-9a-f]{40}",rev) or any(not isinstance(m[k],str) or not m[k] for k in ("toolchain","cargo")):
        raise ValueError("wrong identity")
    def blob(k):return subprocess.check_output(["git","show",rev+":"+k],cwd=ROOT)
    if m["drivers"]!={k:sha(blob(k)) for k in DRIVERS}:raise ValueError("wrong driver hash")
    original={k:blob(k) for k in (*PATHS,"src/main.rs")}
    if set(m["artifacts"])!=set(PROFILES):raise ValueError("wrong profile inventory")
    for n,(features,light,memo) in PROFILES.items():
        a=m["artifacts"][n]
        if set(a)!={"filename","bytes","sha256","features","capability","configured_memo_bytes","build","source_sha256","smoke"}:
            raise ValueError("wrong profile fields")
        if a["filename"]!="lojban-parse-"+n+"-experimental-linux-x86_64" or type(a["bytes"]) is not int or a["bytes"]<=0 or not re.fullmatch(r"[0-9a-f]{64}",a["sha256"]):
            raise ValueError("wrong artifact identity")
        if a["features"]!=features or a["capability"]!=("recognition" if light else "full") or a["configured_memo_bytes"]!=memo or a["build"]!=BUILD+(["--features",features] if features else []):
            raise ValueError("wrong build profile")
        src=dict(original)
        if light:
            src.update(transform({k:original[k] for k in PATHS}))
            src["src/main.rs"]=recognition_cli(original["src/main.rs"])
        if a["source_sha256"]!={k:sha(v) for k,v in src.items()}:raise ValueError("wrong source identity")
        s=a["smoke"]
        if set(s)!={"valid","invalid","stdin","ast"}:raise ValueError("missing smoke")
        for r in s.values():
            if set(r)!={"exit","stdout","stderr"} or type(r["exit"]) is not int or any(not isinstance(r[k],str) for k in ("stdout","stderr")):
                raise ValueError("bad smoke fields")
        if s["valid"]["exit"]!=0 or not s["valid"]["stdout"].startswith("VALID ") or s["invalid"]["exit"]!=1 or not s["invalid"]["stdout"].startswith("INVALID "):
            raise ValueError("bad parse smoke")
        if s["stdin"]["exit"]!=0 or s["stdin"]["stdout"]!="OK\nFAIL\n":raise ValueError("bad stdin smoke")
        if light:
            if s["ast"]["exit"]!=2 or s["ast"]["stdout"] or "AST unsupported" not in s["ast"]["stderr"]:raise ValueError("AST rejection missing")
        elif s["ast"]["exit"]!=0 or len(s["ast"]["stdout"].splitlines())<2:raise ValueError("AST smoke missing")
        control=m["artifacts"]["standard"]["smoke"]
        for key in ("valid","invalid","stdin")+( () if light else ("ast",)):
            if s[key]!=control[key]:raise ValueError("different CLI smoke")
    return m

def verify_files(m,folder):
    verify_metadata(m)
    expected={"manifest.json"}|{a["filename"] for a in m["artifacts"].values()}
    if {p.name for p in folder.iterdir()}!=expected:raise ValueError("unexpected output files")
    for a in m["artifacts"].values():
        p=folder/a["filename"]
        if p.is_symlink() or not p.is_file() or not p.stat().st_mode&0o111:raise ValueError("bad executable")
        data=p.read_bytes()
        if len(data)!=a["bytes"] or sha(data)!=a["sha256"]:raise ValueError("bad artifact digest")
    return m

if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("manifest",type=Path)
    p.add_argument("--files",action="store_true",help="also verify local binary bytes")
    a=p.parse_args()
    m=json.loads(a.manifest.read_bytes())
    if a.files:verify_files(m,a.manifest.parent)
    else:verify_metadata(m)
    print("Experimental manifest verified; binary bytes "+("verified" if a.files else "not available/verified")+"; HOLD")
