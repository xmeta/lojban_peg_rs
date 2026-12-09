#!/usr/bin/env python3
"""Linux x86_64 development harness smoke, not a benchmark or admission gate."""
import argparse
import json
import os
from pathlib import Path
import resource
import shutil
import subprocess
import tempfile

from bench_native_stack import BUILD, HARNESS, run
from bench_parser import ROOT


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--feature",choices=("compact-memo","compact-memo-packed"))
    a=p.parse_args()
    resource.setrlimit(resource.RLIMIT_CORE,(0,0))
    page=os.sysconf("SC_PAGE_SIZE")
    with tempfile.TemporaryDirectory() as tmp:
        root=Path(tmp)
        archive=root/"source.tar"
        subprocess.run(["git","archive","-o",archive,"HEAD"],cwd=ROOT,check=True)
        subprocess.run(["tar","-xf",archive],cwd=root,check=True)
        shutil.copyfile(ROOT/HARNESS,root/"examples/memo_stack.rs")
        subprocess.run(BUILD+(["--features",a.feature] if a.feature else []),cwd=root,check=True,
                       env={**os.environ,"CARGO_NET_OFFLINE":"true"})
        exe=root/"target/release/examples/memo_stack"
        pages=(8200+page-1)//page
        for paint in (165,90):
            ok=json.loads(subprocess.check_output([exe,"calibrate","0",str(pages),str(paint)],input=b"",timeout=30))
            assert ok["end"]==7 and ok["write_extent_lower_bound_bytes"]==8200
            bad=subprocess.run([exe,"calibrate","0",str(pages-1),str(paint)],input=b"",capture_output=True,timeout=30)
            assert bad.returncode==-11
        for mode in ("parse","ast"):
            data=b"mi klama le zarci"
            measurements=[run(exe,0,mode,data,64,paint) for paint in (165,90)]
            assert all(x["exit"]==0 and x["semantic"]["accepted"] for x in measurements)
            assert measurements[0]["semantic"]==measurements[1]["semantic"]
            assert (measurements[0]["semantic"]["ast"]["words"]>0)==(mode=="ast")
        print("Native guarded-stack smoke:",a.feature or "default","calibration/negative guard/semantic checks passed")


if __name__=="__main__":
    main()
