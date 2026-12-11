#!/usr/bin/env python3
"""Compile positive and negative external API examples against isolated concrete v3."""
import argparse
import json
import subprocess
import tempfile
from pathlib import Path
from bench_recognition_core_v3 import ROOT, PATHS, transform, sha, command, FEATURE

POSITIVE=r'''
use lojban_peg_rs::{LojbanParser, RecognitionParser, StartRule, AST_CAP};
const FULL: LojbanParser = LojbanParser::new();
const LIGHT: RecognitionParser = RecognitionParser::new();
fn send_sync<T: Send + Sync>() {}
fn main() {
    send_sync::<LojbanParser>(); send_sync::<RecognitionParser>();
    let mut full = FULL;
    let mut light = LIGHT;
    let _ = (full.parse_bytes(b"mi klama", StartRule::LojbanText),
             full.parse_bytes_ast(b"mi klama", StartRule::LojbanText),
             light.parse_bytes(b"mi klama", StartRule::LojbanText));
    let _: &[u32] = full.ast_slice();
    let _ = full.ast_events().count();
    let _ = (full.accepts("mi klama"), light.accepts("mi klama"));
    let _ = (full.parse("klama", StartRule::Gismu), light.parse("klama", StartRule::Gismu));
    full.set_recursion_limit(4); light.set_recursion_limit(4);
    let _ = (full.limit_error(), light.limit_error(), full.max_pos(), light.max_pos());
    let _: LojbanParser = Default::default();
    let _: RecognitionParser = Default::default();
    const _: () = assert!(core::mem::size_of::<LojbanParser>() -
                           core::mem::size_of::<RecognitionParser>() == AST_CAP * 4);
}
'''
NEGATIVE=r'''
use lojban_peg_rs::{RecognitionParser, StartRule};
fn main() {
    let mut p=RecognitionParser::new();
    let _ = p.parse_bytes_ast(b"mi klama",StartRule::LojbanText);
}
'''

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("revision"); a=p.parse_args()
    rev=command("git","rev-parse","--verify",a.revision+"^{commit}")
    originals={k:subprocess.check_output(["git","show",rev+":"+k],cwd=ROOT) for k in PATHS}
    patched=transform(originals)
    with tempfile.TemporaryDirectory() as t:
        folder=Path(t)
        subprocess.run(["git","archive","-o",folder/"src.tar",rev],cwd=ROOT,check=True)
        subprocess.run(["tar","-xf",folder/"src.tar"],cwd=folder,check=True)
        for k,v in patched.items():
            (folder/k).parent.mkdir(parents=True,exist_ok=True)
            (folder/k).write_bytes(v)
        for name,source in (("api_positive",POSITIVE),("api_negative",NEGATIVE)):
            (folder/"examples"/(name+".rs")).write_text(source)
        cmd=["cargo","+stable","check","--locked","--offline","--features",FEATURE,"--example"]
        positive=subprocess.run(cmd+["api_positive"],cwd=folder,capture_output=True,text=True)
        if positive.returncode or "const_evaluatable_unchecked" in positive.stderr:
            raise ValueError("positive API control failed: "+positive.stderr)
        negative=subprocess.run(cmd+["api_negative","--message-format=json"],cwd=folder,capture_output=True,text=True)
        errors=[x["message"] for x in map(json.loads,negative.stdout.splitlines())
                if x.get("reason")=="compiler-message" and x["message"]["level"]=="error"]
        if not negative.returncode or len(errors)!=1 or errors[0]["code"]["code"]!="E0599" or "parse_bytes_ast" not in errors[0]["message"]:
            raise ValueError("negative API control failed: "+negative.stdout+negative.stderr)
        print(json.dumps({"revision":rev,"features":FEATURE,"rust":command("rustc","+stable","-vV"),
            "sources":{k:sha(v) for k,v in patched.items()},"positive_sha256":sha(POSITIVE.encode()),
            "negative_sha256":sha(NEGATIVE.encode()),"positive":"passed",
            "negative":"E0599 parse_bytes_ast unavailable","scope":"selected public Rust API controls, not a complete compatibility audit",
            "formal_admission":"hold"},indent=2))
if __name__=="__main__":main()
