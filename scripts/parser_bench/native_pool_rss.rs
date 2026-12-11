//! Development-only Linux pool experiment: retain boxed parsers simultaneously.
use lojban_peg_rs::{LojbanParser, ParseLimit, StartRule};
use std::hint::black_box;
use std::io::{self, BufRead};
use std::fs;

fn snapshot() -> io::Result<[u64; 3]> {
    let text = fs::read_to_string("/proc/self/smaps_rollup")?;
    let read = |key: &str| -> u64 {
        let line = text.lines().find(|x| x.starts_with(key)).expect(key);
        let mut words = line.split_whitespace();
        assert_eq!(words.next(), Some(key));
        let kib: u64 = words.next().unwrap().parse().unwrap();
        assert_eq!(words.next(), Some("kB"));
        kib * 1024
    };
    Ok([read("Rss:"), read("Anonymous:"), read("Pss:")])
}

fn main() -> io::Result<()> {
    let rows: Vec<_> = io::stdin().lock().lines().map(|line| {
        let line = line.unwrap();
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(),3);
        let rule = StartRule::from_id(f[0].parse().unwrap()).unwrap();
        let ast = match f[1] {"parse" => false, "ast" => true, _ => panic!("mode")};
        let bytes: Vec<u8> = f[2].as_bytes().chunks_exact(2).map(|b|
            u8::from_str_radix(std::str::from_utf8(b).unwrap(),16).unwrap()).collect();
        (rule,ast,bytes)
    }).collect();
    assert_eq!(rows.len(),56);
    // All instances have stable heap addresses, remain simultaneously live,
    // and are revisited after the final snapshot to prevent lifetime elision.
    let mut pool: Vec<Box<LojbanParser>> = Vec::with_capacity(1024);
    let before = snapshot()?;
    println!(r#"{{"count":0,"rss":{:?}}}"#, before);
    for count in [64,256,1024] {
        while pool.len()<count {
            let mut p=Box::new(LojbanParser::new());
            let (rule,ast,bytes)=&rows[pool.len()%rows.len()];
            let end=if *ast {p.parse_bytes_ast(bytes,*rule)} else {p.parse_bytes(bytes,*rule)};
            black_box(end);
            pool.push(p);
        }
        black_box(&pool);
        let rss=snapshot()?;
        println!(r#"{{"count":{count},"rss":{rss:?},"parser_bytes":{},"memo_bytes":{}}}"#,
            std::mem::size_of::<LojbanParser>(),pool[0].memo_bytes());
    }
    // Revisit every retained parser, record full semantic output after reuse.
    for (i,p) in pool.iter_mut().enumerate() {
        let (rule,ast,bytes)=&rows[i%rows.len()];
        let end=if *ast {p.parse_bytes_ast(bytes,*rule)} else {p.parse_bytes(bytes,*rule)};
        let error=match p.limit_error(){None=>0,Some(ParseLimit::InputTooLong)=>1,Some(ParseLimit::RecursionLimit)=>2};
        println!(r#"{{"index":{i},"end":{end},"error":{error},"max_pos":{},"truncated":{},"ast":{:?}}}"#,
            p.max_pos(),p.ast_truncated(),p.ast_slice());
    }
    black_box(&pool);
    Ok(())
}
