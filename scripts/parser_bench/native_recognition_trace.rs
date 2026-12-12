//! Diagnostic-only: one fresh parser, full key-access stream in binary.
use lojban_peg_rs::{take_memo_trace, ParseLimit, RecognitionParser, StartRule};
use std::io::{self, Read, Write};

fn main() -> io::Result<()> {
    let rule = StartRule::from_id(std::env::args().nth(1).unwrap().parse().unwrap()).unwrap();
    let mut data = Vec::new();
    io::stdin().read_to_end(&mut data)?;
    let mut p = RecognitionParser::new();
    let end = p.parse_bytes(&data, rule);
    let error = match p.limit_error() {
        None => 0,
        Some(ParseLimit::InputTooLong) => 1,
        Some(ParseLimit::RecursionLimit) => 2,
    };
    let events = take_memo_trace();
    let mut out = io::BufWriter::new(io::stdout().lock());
    writeln!(
        out,
        r#"{{"end":{end},"error":{error},"max_pos":{},"truncated":{},"ast":{:?},"memo_bytes":{},"parser_bytes":{},"events":{}}}"#,
        p.max_pos(),
        p.ast_truncated(),
        p.ast_slice(),
        p.memo_bytes(),
        std::mem::size_of::<RecognitionParser>(),
        events.len()
    )?;
    for (op, idx, key, resident) in events {
        out.write_all(&[op])?;
        out.write_all(&idx.to_le_bytes())?;
        out.write_all(&key.to_le_bytes())?;
        out.write_all(&resident.to_le_bytes())?;
    }
    out.flush()
}
