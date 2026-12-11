#!/usr/bin/env python3
"""Compare a reproduced diagnostic record with the archived record."""
import argparse
import json
import math
from pathlib import Path


def compare(a,b,path="root"):
    if type(a) is not type(b):
        raise ValueError("type mismatch at "+path)
    if isinstance(a,dict):
        if a.keys()!=b.keys():
            raise ValueError("keys mismatch at "+path)
        for k in a:
            compare(a[k],b[k],path+"."+k)
    elif isinstance(a,list):
        if len(a)!=len(b):
            raise ValueError("length mismatch at "+path)
        for i,(x,y) in enumerate(zip(a,b,strict=True)):
            compare(x,y,path+"."+str(i))
    elif isinstance(a,float):
        if not math.isclose(a,b,rel_tol=1e-10,abs_tol=1e-12):
            raise ValueError("numeric mismatch at "+path)
    elif a!=b:
        raise ValueError("value mismatch at "+path)


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("archived",type=Path)
    p.add_argument("reproduced",type=Path)
    a=p.parse_args()
    compare(json.loads(a.archived.read_text()),json.loads(a.reproduced.read_text()))
    print("variation report replay matched")
