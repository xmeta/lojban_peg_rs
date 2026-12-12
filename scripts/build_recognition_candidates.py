#!/usr/bin/env python3
"""Build/verify two local HOLD-only recognition candidates; never publish."""
import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import tarfile
import tempfile

from build_experimental_variants import TARGETS, host_target, smoke
from current_recognition_status import ROOT, PILOT, status, production_hashes
from bench_direct_recognition import blob, sha, PKG
from bench_parser import command

DRIVERS = ("scripts/build_recognition_candidates.py", "scripts/current_recognition_status.py")
PROFILES = {"recognition-12k": ("", 12288), "recognition-key-bitmap": ("memo-key-bitmap", 8320)}
EXPECTED_SMOKE = {
    "valid": {"exit": 0, "stdout": "VALID (5/5)\n", "stderr": ""},
    "invalid": {"exit": 1, "stdout": "INVALID (max_pos=0/3)\n", "stderr": ""},
    "stdin": {"exit": 0, "stdout": "OK\nFAIL\n", "stderr": ""},
    "ast": {"exit": 2, "stdout": "", "stderr": "AST unsupported by recognition-only build\n"},
}


def filename(n, target):
    return "lojban-parse-" + n + "-experimental-" + TARGETS[target] + (".exe" if target.endswith("-msvc") else "")


def recipe(n,target):
    feature,_=PROFILES[n]
    return ["cargo","+stable","build","--release","--locked","--offline","--target",target,
            "--target-dir","target","--bin","lojban-parse-recognition"] + (["--features",feature] if feature else [])


def verify_metadata(m, s):
    fields={"schema","revision","target","toolchain","cargo","status","official_release",
            "source_sha256","drivers","evidence","artifacts"}
    if set(m)!=fields or type(m["schema"]) is not int or m["schema"]!=1 or m["status"]!="HOLD" or m["official_release"] is not False:
        raise ValueError("invalid experimental manifest scope")
    rev=m["revision"]
    target=host_target(m["toolchain"])
    if target!=m["target"] or rev!=s["head"] or not isinstance(m["cargo"],str) or not m["cargo"]:
        raise ValueError("wrong checkout or target")
    if m["source_sha256"]!=s["production_sha256"] or m["evidence"]!=s["evidence"] or m["drivers"]!={p:sha(blob(rev,p)) for p in DRIVERS}:
        raise ValueError("wrong source or evidence identity")
    if set(m["artifacts"])!=set(PROFILES) or set(PILOT)!=set(PROFILES):
        raise ValueError("wrong candidate inventory")
    for n,a in m["artifacts"].items():
        f,cap=PROFILES[n]
        if not s["candidates"][n]["local_pilot_allowed"]:
            raise ValueError("candidate not allowed in local pilot")
        if set(a)!={"filename","sha256","bytes","features","memo_bytes","capability","build","smoke"}:
            raise ValueError("wrong artifact fields")
        if (a["filename"]!=filename(n,target) or not re.fullmatch(r"[0-9a-f]{64}",a["sha256"]) or type(a["bytes"]) is not int or a["bytes"]<=0
                or a["features"]!=f or a["memo_bytes"]!=cap or a["capability"]!="recognition-only"
                or a["build"]!=recipe(n,target) or a["smoke"]!=EXPECTED_SMOKE):
            raise ValueError("wrong artifact identity or profile")
    return m


def verify_files(m, folder, s, run_smoke=False):
    verify_metadata(m,s)
    names={"manifest.json"}|{a["filename"] for a in m["artifacts"].values()}
    if {p.name for p in folder.iterdir()}!=names or (folder/"manifest.json").is_symlink():
        raise ValueError("unexpected output directory contents")
    if run_smoke and host_target(command("rustc","+stable","-vV"))!=m["target"]:
        raise ValueError("smoke requires native target")
    for a in m["artifacts"].values():
        p=folder/a["filename"]
        if p.is_symlink() or not p.is_file() or (os.name!="nt" and not p.name.endswith(".exe") and not p.stat().st_mode&0o111):
            raise ValueError("bad executable")
        raw=p.read_bytes()
        if len(raw)!=a["bytes"] or sha(raw)!=a["sha256"]:
            raise ValueError("bad artifact digest")
        if run_smoke and smoke(p,True)!=a["smoke"]:
            raise ValueError("artifact smoke differs")
    return m


def build(out, target=None):
    out=out.resolve()
    if out.exists() or out==ROOT or ROOT in out.parents:
        raise ValueError("new output outside repository required")
    if os.environ.get("CARGO_NET_OFFLINE")!="true":
        raise ValueError("offline required")
    if command("git","status","--porcelain"):
        raise ValueError("clean checkout required")
    s=status()
    rev=s["head"]
    toolchain=command("rustc","+stable","-vV")
    host=host_target(toolchain)
    if target is not None and target!=host:
        raise ValueError("native target required")
    target=host
    m={"schema":1,"revision":rev,"target":target,"toolchain":toolchain,
       "cargo":command("cargo","+stable","--version"),"status":"HOLD","official_release":False,
       "source_sha256":production_hashes(rev),"drivers":{p:sha(blob(rev,p)) for p in DRIVERS},
       "evidence":s["evidence"],"artifacts":{}}
    files={}
    with tempfile.TemporaryDirectory() as tmp:
        for n,(feature,cap) in PROFILES.items():
            folder=Path(tmp,n)
            folder.mkdir()
            archive=folder/"source.tar"
            subprocess.run(["git","archive","-o",archive,rev],cwd=ROOT,check=True)
            with tarfile.open(archive) as tar:
                tar.extractall(folder,filter="data")
            if any(sha((folder/p).read_bytes())!=h for p,h in m["source_sha256"].items()):
                raise ValueError("archived source identity differs")
            subprocess.run(recipe(n,target),cwd=folder/PKG,check=True)
            exe=folder/PKG/"target"/target/"release"/("lojban-parse-recognition"+(".exe" if target.endswith("-msvc") else ""))
            checks=smoke(exe,True)
            if checks!=EXPECTED_SMOKE:
                raise ValueError("candidate smoke failed")
            name=filename(n,target)
            raw=exe.read_bytes()
            files[name]=raw
            m["artifacts"][n]={"filename":name,"sha256":sha(raw),"bytes":len(raw),
                              "features":feature,"memo_bytes":cap,"capability":"recognition-only",
                              "build":recipe(n,target),"smoke":checks}
            print("Built local HOLD candidate",n,len(raw),flush=True)
        verify_metadata(m,s)
        out.mkdir()
        for name,data in files.items():
            p=out/name
            with p.open("xb") as f:
                f.write(data)
            p.chmod(0o755)
        with (out/"manifest.json").open("x",encoding="utf-8") as f:
            json.dump(m,f,indent=2,sort_keys=True,allow_nan=False)
            f.write("\n")
        verify_files(m,out,s,True)
    return m


def main():
    p=argparse.ArgumentParser(description=__doc__)
    g=p.add_mutually_exclusive_group(required=True)
    g.add_argument("--output",type=Path)
    g.add_argument("--verify",type=Path)
    p.add_argument("--target",choices=TARGETS)
    p.add_argument("--run-smoke",action="store_true",help="execute trusted locally built binaries when verifying")
    a=p.parse_args()
    if a.output:
        if a.run_smoke:
            p.error("--run-smoke is only needed with --verify")
        m=build(a.output,a.target)
    else:
        if a.target:
            p.error("--target is only needed with --output")
        m=json.loads(a.verify.read_bytes())
        verify_files(m,a.verify.parent,status(),a.run_smoke)
    print(json.dumps(m,indent=2,sort_keys=True,allow_nan=False))


if __name__=="__main__":
    main()
