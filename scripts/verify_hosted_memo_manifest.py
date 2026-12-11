#!/usr/bin/env python3
"""Check fixed hosted identity, manifest, original ZIP and raw/gzip bytes."""
import argparse
import gzip
import hashlib
import json
from pathlib import Path
import zipfile

FIXED={"revision":"f52787adf690987384786f7f95212429a6c9abd2",
       "run_id":48756775639,"event":"push","conclusion":"success",
       "artifacts":{
           "limits":{"id":16506657423,"member":"layout-limits.json",
                     "zip_sha256":"184cda13e0740492080409f240052115a538457fff6ad85137f5fe79b705c654",
                     "raw_sha256":"be6097a6677416d17b59f1ac327eb0a9bac616af17ff769c67151c8006a66112",
                     "gzip_sha256":"2ef50b59fccaf58c8b2a9f31f75051d6da42a74cb518017f858730a06702f786"},
           "wasm":{"id":16507186660,"member":"half-wasm-screen.json",
                   "zip_sha256":"0bcd2ed1fdb72f190a82ba60f3d92c33ba6d68cee6bc6cf7fe07b0cc592b4d2b",
                   "raw_sha256":"da1dc81b4fecf9693014d485e11d48fe41ac1c5a4688fa3453020f228a9b209c",
                   "gzip_sha256":"ef7afd8308a6bb814d7520d39db40b8f347d333631177fd8921da77056237571"}}}
def sha(b):return hashlib.sha256(b).hexdigest()
def verify(p):
    m=json.loads((p/"manifest.json").read_bytes())
    if m!=FIXED:raise ValueError("unexpected fixed hosted manifest")
    for name,item in m["artifacts"].items():
        z=p/(name+".zip"); gz=(p/(item["member"]+".gz")).read_bytes()
        if sha(z.read_bytes())!=item["zip_sha256"] or sha(gz)!=item["gzip_sha256"]:
            raise ValueError("archive hash mismatch")
        raw=gzip.decompress(gz)
        if sha(raw)!=item["raw_sha256"]:raise ValueError("raw hash mismatch")
        with zipfile.ZipFile(z) as f:
            if f.namelist()!=[item["member"]] or f.read(item["member"])!=raw:
                raise ValueError("ZIP member mismatch")
        if json.loads(raw)["revision"]!=m["revision"]:raise ValueError("wrong measured revision")
    return m
if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__);p.add_argument("directory",type=Path)
    print(json.dumps(verify(p.parse_args().directory),indent=2))
