//! Matched two-mode CLI for full-only versus full+recognition linkage.
use lojban_peg_rs::{LojbanParser, LojbanParser as ParseOnly, ParseLimit, StartRule};
use std::io::{self, BufRead};
fn main() {
    let mut full=Box::new(LojbanParser::new());
    let mut light=Box::new(ParseOnly::new());
    for line in io::stdin().lock().lines() {
        let line=line.unwrap();
        let f: Vec<_>=line.split('\t').collect();
        assert_eq!(f.len(),3);
        let rule=StartRule::from_id(f[0].parse().unwrap()).unwrap();
        let bytes:Vec<u8>=f[2].as_bytes().chunks_exact(2).map(|b|
            u8::from_str_radix(std::str::from_utf8(b).unwrap(),16).unwrap()).collect();
        let (end,err,pos,truncated,ast)=match f[1] {
            "parse" => (light.parse_bytes(&bytes,rule),light.limit_error(),light.max_pos(),light.ast_truncated(),light.ast_slice()),
            "ast" => (full.parse_bytes_ast(&bytes,rule),full.limit_error(),full.max_pos(),full.ast_truncated(),full.ast_slice()),
            _=>panic!("mode"),
        };
        let error=match err {None=>0,Some(ParseLimit::InputTooLong)=>1,Some(ParseLimit::RecursionLimit)=>2};
        println!(r#"{{"end":{end},"error":{error},"max_pos":{pos},"truncated":{truncated},"ast":{ast:?}}}"#);
    }
}
