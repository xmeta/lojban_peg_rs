#!/usr/bin/env python3
"""Local, nonpublishing multi-profile packaging pilot; all candidates HOLD."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import subprocess
import tempfile

from bench_recognition_core_v3 import ROOT, PATHS, transform, once
from bench_parser import command

PROFILES={
    "standard":("",False,32768),
    "compact":("compact-memo-half,selective-memo-rafsi",False,12288),
    "recognition":("compact-memo-half,selective-memo-rafsi",True,12288),
}
BUILD=["cargo","+stable","build","--release","--locked","--offline","--bin","lojban-parse","--target-dir","target"]

def sha(b):return hashlib.sha256(b).hexdigest()

def recognition_cli(raw):
    s=raw.decode()
    s=once(s,"use lojban_peg_rs::{AstEvent, LojbanParser, StartRule, AST_CAP};",
             "use lojban_peg_rs::{RecognitionParser as LojbanParser, StartRule};")
    a=s.index("const USAGE:");b=s.index("fn run_benchmark(",a)
    s=s[:a]+'''const USAGE: &str = "Usage: lojban-parse <lojban_text> [rule] | --stdin [rule] | --bench
  rule: lojban_text (default) | lujvo | fuhivla | gismu | brivla | cmevla | cmavo
  Recognition-only experimental build; --ast is unsupported.";

'''+s[b:]
    s=once(s,'    let ast = args[1] == "--ast";\n    let positional = &args[1 + usize::from(ast)..];',
        '''    if args[1] == "--ast" {
        eprintln!("AST unsupported by recognition-only build");
        process::exit(2);
    }
    let positional = &args[1..];''')
    s=once(s,'        || (ast && positional[0] == "--stdin")\n',"")
    a='''    let end = if ast {
        parser.parse_bytes_ast(input.as_bytes(), rule)
    } else {
        parser.parse(input, rule)
    };'''
    s=once(s,a,'    let end = parser.parse(input, rule);')
    a=s.index("    if ok && ast {");b=s.index("    process::exit(if ok",a)
    s=s[:a]+s[b:]
    if "parse_bytes_ast" in s or "ast_events()" in s:raise ValueError("AST entry retained")
    return s.encode()

def smoke(exe,recognition):
    def run(args,input=b""):
        p=subprocess.run([exe,*args],input=input,capture_output=True,timeout=30)
        return {"exit":p.returncode,"stdout":p.stdout.decode(),"stderr":p.stderr.decode()}
    ok=run(["klama","gismu"]);bad=run(["xyz","gismu"])
    stdin=run(["--stdin","gismu"],b"klama\r\nxyz\n")
    ast=run(["--ast","klama","gismu"])
    if ok["exit"]!=0 or not ok["stdout"].startswith("VALID ") or bad["exit"]!=1 or not bad["stdout"].startswith("INVALID "):
        raise ValueError("CLI parse smoke failed")
    if stdin["exit"]!=0 or stdin["stdout"]!="OK\nFAIL\n":raise ValueError("stdin smoke failed")
    if recognition:
        if ast["exit"]!=2 or ast["stdout"] or "AST unsupported" not in ast["stderr"]:
            raise ValueError("recognition AST rejection failed")
    elif ast["exit"]!=0 or len(ast["stdout"].splitlines())<2:raise ValueError("full AST smoke failed")
    return {"valid":ok,"invalid":bad,"stdin":stdin,"ast":ast}

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--revision",required=True);p.add_argument("--output",type=Path,required=True)
    a=p.parse_args()
    if platform.system()!="Linux" or platform.machine()!="x86_64":raise ValueError("pilot supports Linux x86_64 only")
    if os.environ.get("CARGO_NET_OFFLINE")!="true":raise ValueError("offline required")
    out=a.output.resolve()
    if out.exists():raise ValueError("output must be new")
    # Never stage experimental artifacts under the repository or release tree.
    if out==ROOT or ROOT in out.parents:raise ValueError("output must be outside repository")
    rev=command("git","rev-parse","--verify",a.revision+"^{commit}")
    if rev!=command("git","rev-parse","HEAD"):raise ValueError("checkout exact revision")
    def blob(k):return subprocess.check_output(["git","show",rev+":"+k],cwd=ROOT)
    paths=(*PATHS,"src/main.rs")
    original={k:blob(k) for k in paths}
    drivers=("scripts/build_experimental_variants.py","scripts/bench_recognition_core_v3.py",
        "scripts/bench_recognition_core_v2.py","scripts/bench_recognition_core.py")
    hashes={k:sha(blob(k)) for k in drivers}
    if any(sha((ROOT/k).read_bytes())!=h for k,h in hashes.items()):raise ValueError("dirty driver")
    manifest={"schema":1,"revision":rev,"platform":"linux-x86_64","status":"HOLD",
        "official_release":False,"toolchain":command("rustc","+stable","-vV"),
        "cargo":command("cargo","+stable","--version"),"drivers":hashes,
        "artifacts":{}}
    with tempfile.TemporaryDirectory() as t:
        files={}
        for n,(features,light,memo) in PROFILES.items():
            folder=Path(t,n);folder.mkdir()
            subprocess.run(["git","archive","-o",folder/"source.tar",rev],cwd=ROOT,check=True)
            subprocess.run(["tar","-xf",folder/"source.tar"],cwd=folder,check=True)
            src=dict(original)
            if light:
                src.update(transform({k:original[k] for k in PATHS}))
                src["src/main.rs"]=recognition_cli(original["src/main.rs"])
            for k,v in src.items():
                (folder/k).parent.mkdir(parents=True,exist_ok=True);(folder/k).write_bytes(v)
            cmd=BUILD+(["--features",features] if features else [])
            subprocess.run(cmd,cwd=folder,check=True)
            exe=folder/"target/release/lojban-parse"
            checks=smoke(exe,light)
            name="lojban-parse-"+n+"-experimental-linux-x86_64"
            data=exe.read_bytes();files[name]=data
            manifest["artifacts"][n]={"filename":name,"bytes":len(data),"sha256":sha(data),
                "features":features,"capability":"recognition" if light else "full",
                "configured_memo_bytes":memo,"build":cmd,"source_sha256":{k:sha(v) for k,v in src.items()},
                "smoke":checks}
            if n!="standard":
                control=manifest["artifacts"]["standard"]["smoke"]
                for key in ("valid","invalid","stdin")+( () if light else ("ast",)):
                    if checks[key]!=control[key]:raise ValueError("CLI differential mismatch "+n+" "+key)
            print("built and smoke-tested",n,len(data),flush=True)
        # Only create output after all builds/checks; exclusive directory
        # creation prevents overwriting existing artifacts.
        out.mkdir()
        for name,data in files.items():
            path=out/name
            with path.open("xb") as f:f.write(data)
            path.chmod(0o755)
        (out/"manifest.json").write_text(json.dumps(manifest,indent=2,sort_keys=True)+"\n")
    print(json.dumps(manifest,indent=2,sort_keys=True))
if __name__=="__main__":main()
