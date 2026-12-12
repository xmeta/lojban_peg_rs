#!/usr/bin/env python3
"""Check metadata and optionally actual local artifacts of the HOLD-only pilot."""
import argparse
import json
import os
from pathlib import Path
import re
import subprocess
from build_experimental_variants import (ROOT, PATHS, PROFILES, TARGETS, LEGACY_DRIVERS, DRIVERS,
    sha, transform, recognition_cli, host_target, filename, build_recipe, source_inputs, smoke, command)

def verify_metadata(m):
    fields={"schema","revision","platform","status","official_release","toolchain","cargo","drivers","artifacts"}
    schema=m.get("schema")
    if type(schema) is not int or schema not in (1,2) or set(m)!=fields|({"target"} if schema==2 else set()) or m["status"]!="HOLD" or m["official_release"] is not False:
        raise ValueError("wrong experimental manifest scope")
    rev=m["revision"]
    if not re.fullmatch(r"[0-9a-f]{40}",rev) or any(not isinstance(m[k],str) or not m[k] for k in ("toolchain","cargo")):
        raise ValueError("wrong identity")
    target=host_target(m["toolchain"]) if schema==2 else None
    if schema==2:
        if m["target"]!=target or m["platform"]!=TARGETS[target]:raise ValueError("wrong native target")
    elif m["platform"]!="linux-x86_64":raise ValueError("wrong legacy platform")
    def blob(k):return subprocess.check_output(["git","show",rev+":"+k],cwd=ROOT)
    if m["drivers"]!={k:sha(blob(k)) for k in (DRIVERS if schema==2 else LEGACY_DRIVERS)}:raise ValueError("wrong driver hash")
    original=source_inputs(rev,blob) if schema==2 else {k:blob(k) for k in (*PATHS,"src/main.rs")}
    if set(m["artifacts"])!=set(PROFILES):raise ValueError("wrong profile inventory")
    for n,(features,light,memo) in PROFILES.items():
        a=m["artifacts"][n]
        if set(a)!={"filename","bytes","sha256","features","capability","configured_memo_bytes","build","source_sha256","smoke"}:
            raise ValueError("wrong profile fields")
        if a["filename"]!=(filename(n,target) if target else "lojban-parse-"+n+"-experimental-linux-x86_64") or type(a["bytes"]) is not int or a["bytes"]<=0 or not re.fullmatch(r"[0-9a-f]{64}",a["sha256"]):
            raise ValueError("wrong artifact identity")
        if a["features"]!=features or a["capability"]!=("recognition" if light else "full") or a["configured_memo_bytes"]!=memo or a["build"]!=build_recipe(features,target):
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

def verify_files(m,folder,run_smoke=False):
    verify_metadata(m)
    expected={"manifest.json"}|{a["filename"] for a in m["artifacts"].values()}
    if {p.name for p in folder.iterdir()}!=expected:raise ValueError("unexpected output files")
    if run_smoke and (m["schema"]!=2 or host_target(command("rustc","+stable","-vV"))!=m["target"]):
        raise ValueError("smoke replay requires schema 2 and a matching native host")
    for a in m["artifacts"].values():
        p=folder/a["filename"]
        if p.is_symlink() or not p.is_file() or (os.name!="nt" and not a["filename"].endswith(".exe") and not p.stat().st_mode&0o111):raise ValueError("bad executable")
        data=p.read_bytes()
        if len(data)!=a["bytes"] or sha(data)!=a["sha256"]:raise ValueError("bad artifact digest")
    if run_smoke:
        for a in m["artifacts"].values():
            if smoke(folder/a["filename"],a["capability"]=="recognition")!=a["smoke"]:
                raise ValueError("local executable smoke mismatch")
    return m

if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("manifest",type=Path)
    p.add_argument("--files",action="store_true",help="also verify local binary bytes")
    p.add_argument("--run-smoke",action="store_true",help="execute only trusted locally built binaries; requires --files")
    a=p.parse_args()
    if a.run_smoke and not a.files:p.error("--run-smoke requires --files")
    m=json.loads(a.manifest.read_bytes())
    if a.files:verify_files(m,a.manifest.parent,a.run_smoke)
    else:verify_metadata(m)
    print("Experimental manifest verified; binary bytes "+("verified" if a.files else "not available/verified")+"; HOLD")
