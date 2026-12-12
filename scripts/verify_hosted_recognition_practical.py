#!/usr/bin/env python3
"""Replay fixed hosted practical artifact; local integrity, not attestation."""
import json
from pathlib import Path
import zipfile
from compare_recognition_hosts import ROOT, BASE, BASE_SHA, load, compare
from bench_direct_recognition import sha

FIXTURE = ROOT / "benchmarks/memo-layouts-20261209/post-pr62/hosted-practical-48945448805"
HASHES = {
    "artifact.zip": "c5c7f58ba73a9cc139f47fd99fad212b0b60c3ec514f6331f540a4f2fed3bcd8",
    "replica.json.gz": "09fc9621e8b23ab4d9432e73a0844ca52c3f3c1401826c6c97102a4ecb562c0a",
    "comparison.json": "ed0d5363a2c4b771742f0aa0075c6a32321c878f49bb8ced1d231bec89b7241a",
    "run.json": "3ccfc76b6b145ef1dfac80ca5c697abed64e6f26a64583bedf04dcc18b9fbc5b",
    "SHA256SUMS": "02d5ba0594c96ff84d768d711ca597c897adf4b580348b5740aeaef76e56f423",
}
RUN = {"GITHUB_RUN_ID":"48945448805","GITHUB_RUN_ATTEMPT":"1",
       "GITHUB_SHA":"d1c4d3d633eb7e77978175cb8006ca999d4b8c5b",
       "GITHUB_EVENT_NAME":"push","RUNNER_OS":"Linux","RUNNER_ARCH":"X64"}


def check_archive(folder):
    if {p.name for p in folder.iterdir()} != set(HASHES):
        raise ValueError("unexpected artifact inventory")
    for n,h in HASHES.items():
        p=folder/n
        if p.is_symlink() or not p.is_file() or sha(p.read_bytes())!=h:
            raise ValueError("fixed artifact digest differs: "+n)
    with zipfile.ZipFile(folder/"artifact.zip") as z:
        names=sorted(set(HASHES)-{"artifact.zip"})
        if sorted(z.namelist())!=names:
            raise ValueError("unexpected zip inventory")
        for n in names:
            if z.read(n)!=(folder/n).read_bytes():
                raise ValueError("zip member differs")
    sums="".join(HASHES[n]+"  "+n+"\n" for n in ("replica.json.gz","comparison.json","run.json"))
    if (folder/"SHA256SUMS").read_bytes()!=sums.encode():
        raise ValueError("unexpected checksum manifest")
    if json.loads((folder/"run.json").read_bytes())!=RUN:
        raise ValueError("wrong workflow run binding")


def verify(folder=FIXTURE):
    check_archive(folder)
    base,ha=load(BASE,BASE_SHA)
    replica,hb=load(folder/"replica.json.gz",HASHES["replica.json.gz"])
    result=compare(base,replica)
    result["raw_sha256"]={"baseline":ha,"replica":hb}
    if result!=json.loads((folder/"comparison.json").read_bytes()):
        raise ValueError("hosted comparison replay differs")
    return result


if __name__=="__main__":
    d=verify()
    print(json.dumps({k:d[k] for k in ("different_reported_cpu","same_reported_rust_toolchain","directions","formal_admission")},indent=2))
