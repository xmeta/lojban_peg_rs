use lojban_peg_rs::{Ast, AstEvent, Cause, LojbanParser, Mode, Outcome, StartRule, AST_CAP};
use std::env;
use std::hint::black_box;
use std::io::{self, BufRead, Write};
use std::process;
use std::time::Instant;

const NARRATIVE: &str = "ca lo pu zi nicte lo nixli poi se cmene zoi gy. Alice .gy. cu sanli vi lo rirxe .i lo ractu poi blabi cu bajra klama .i ri cusku lu .oi mi lerci li'u .i la .alis. cu jundi lo nu lo ractu cu nenri lo kevna kei .ije ri klama lo kevna mu'i lo nu facki lo du'u ma fasnu";
const USAGE: &str = "Usage: lojban-parse [--mode M] [--work-budget N] [--ast | --json] <lojban_text> [rule] | [--mode M] [--work-budget N] [--json] --stdin [rule] | --bench
  (put --diagnose before --json, --stdin or the text to explain a rejected lojban_text)
  rule: lojban_text (default) | lujvo | fuhivla | gismu | brivla | cmevla | cmavo
  --ast: print the parse tree (rule name, byte span, source text) on success
  --json: print the result and the parse tree as one line of JSON (docs/PUBLIC_CONTRACT.md)
  --diagnose: say where and why a text is rejected (docs/DIAGNOSTICS.md)
  --mode M: peg (default) or camxes (follow ilmentufa camxes; in development)
  --work-budget N: stop with a resource limit after N work units (default: unlimited)";

/// 構文木の 1 節。`parent` は前順の番号。
struct Node {
    rule_id: u32,
    start: usize,
    end: usize,
    parent: Option<usize>,
    depth: usize,
}

/// AST イベント列を、前順に並べた節の列にする。
fn nodes(events: impl Iterator<Item = AstEvent>) -> Vec<Node> {
    let mut nodes: Vec<Node> = Vec::new();
    let mut stack: Vec<usize> = Vec::new();
    for event in events {
        let pos = event.pos as usize;
        if event.is_exit {
            // 終了位置は終了イベントで初めて分かる。
            let index = stack.pop().expect("balanced AST");
            nodes[index].end = pos;
        } else {
            let parent = stack.last().copied();
            let depth = stack.len();
            stack.push(nodes.len());
            nodes.push(Node {
                rule_id: event.rule_id,
                start: pos,
                end: pos,
                parent,
                depth,
            });
        }
    }
    nodes
}

/// 構文木をインデント付きで書き出す。
fn write_ast_tree(
    out: &mut impl Write,
    input: &[u8],
    events: impl Iterator<Item = AstEvent>,
) -> io::Result<()> {
    for node in nodes(events) {
        let name = lojban_peg_rs::ast_rule_name(node.rule_id).unwrap_or("?");
        let text = String::from_utf8_lossy(&input[node.start..node.end]);
        writeln!(
            out,
            "{:indent$}{name} [{}..{}] {:?}",
            "",
            node.start,
            node.end,
            text.trim_end(),
            indent = node.depth * 2
        )?;
    }
    Ok(())
}

/// 1 つの入力を解析し、結果を 1 行の JSON（docs/PUBLIC_CONTRACT.md の版 1）で書き出して、
/// 終了コードを返す。書き出す文字列は規則名などの ASCII の名前だけなので、エスケープは要らない。
fn write_json(
    out: &mut impl Write,
    parser: &mut LojbanParser,
    input: &[u8],
    rule: StartRule,
    diagnose: bool,
) -> io::Result<i32> {
    let mode = parser.mode().name();
    let outcome = parser.parse_ast_outcome(input, rule);
    let (result, end, limit, ast, code) = match outcome {
        Outcome::Accepted { ast } => ("accepted", Some(input.len()), None, Some(ast), 0),
        Outcome::Partial { end, ast } => ("partial", Some(end), None, Some(ast), 1),
        Outcome::Rejected => ("rejected", None, None, None, 1),
        Outcome::ResourceLimit(limit) => ("limit", None, Some(limit), None, 2),
    };
    write!(
        out,
        r#"{{"format":"lojban-peg-parse","version":1,"mode":"{mode}","start_rule":"{}","input_bytes":{},"result":"{result}","end":"#,
        rule.name(),
        input.len()
    )?;
    match end {
        Some(end) => write!(out, "{end}")?,
        None => write!(out, "null")?,
    }
    match limit {
        Some(limit) => write!(out, r#","limit":"{}""#, limit.name())?,
        None => write!(out, r#","limit":null"#)?,
    }
    let truncated = matches!(ast, Some(Ast::Truncated));
    write!(out, r#","ast_truncated":{truncated},"nodes":"#)?;
    if let Some(Ast::Events(events)) = ast {
        write!(out, "[")?;
        for (index, node) in nodes(events).iter().enumerate() {
            let separator = if index == 0 { "" } else { "," };
            let name = lojban_peg_rs::ast_rule_name(node.rule_id).expect("known rule");
            write!(
                out,
                r#"{separator}{{"rule":"{name}","start":{},"end":{},"parent":"#,
                node.start, node.end
            )?;
            match node.parent {
                Some(parent) => write!(out, "{parent}}}")?,
                None => write!(out, "null}}")?,
            }
        }
        write!(out, "]")?;
    } else {
        write!(out, "null")?;
    }
    if diagnose {
        write!(out, r#","diagnosis":"#)?;
        let found = match result {
            "rejected" => parser.diagnose(input).ok().flatten(),
            _ => None,
        };
        match found {
            Some(found) => write!(
                out,
                r#"{{"cause":"{}","start":{},"end":{},"read_to":{}}}"#,
                found.cause.name(),
                found.start,
                found.end,
                found.read_to
            )?,
            None => write!(out, "null")?,
        }
    }
    writeln!(out, "}}")?;
    Ok(if truncated { 2 } else { code })
}

/// 診断を人が読む形で 1 行に書く。
fn print_diagnosis(parser: &mut LojbanParser, input: &str) {
    let found = match parser.diagnose(input) {
        Ok(Some(found)) => found,
        Ok(None) => return,
        Err(limit) => {
            println!("DIAGNOSIS unavailable: {}", limit.name());
            return;
        }
    };
    let text = String::from_utf8_lossy(&input.as_bytes()[found.start..found.end]);
    let reason = match found.cause {
        Cause::NotAWord => "not a Lojban word",
        Cause::OpenQuote => "this quotation is not complete",
        _ => "cannot continue the text from this word on",
    };
    println!(
        "DIAGNOSIS {}: [{}..{}] {text:?}: {reason} (read as text: 0..{})",
        found.cause.name(),
        found.start,
        found.end,
        found.read_to
    );
}

fn run_benchmark(parser: &mut LojbanParser) {
    let mut big_doc = String::with_capacity(110_000);
    for i in 0..400 {
        if i > 0 {
            big_doc.push_str(" ni'o ");
        }
        big_doc.push_str(NARRATIVE);
    }

    // 検証兼ウォームアップ
    let end = parser.parse(&big_doc, StartRule::LojbanText);
    assert_eq!(
        parser.limit_error(),
        None,
        "benchmark exceeded parser resource limit"
    );
    assert_eq!(
        end,
        big_doc.len() as i32,
        "108 KB benchmark document failed to parse"
    );

    const ITERS: u32 = 20;
    let t0 = Instant::now();
    let mut sink: i64 = 0;
    for _ in 0..ITERS {
        sink += i64::from(parser.parse(black_box(&big_doc), StartRule::LojbanText));
    }
    black_box(sink);
    let avg_ms = t0.elapsed().as_secs_f64() * 1000.0 / f64::from(ITERS);
    let mb_s = (big_doc.len() as f64 / (1024.0 * 1024.0)) / (avg_ms / 1000.0);
    println!(
        "400 paragraphs, {} bytes: {:.3} ms/parse | {:.2} MiB/s | Memo RAM: {:.1} KB (O(1))",
        big_doc.len(),
        avg_ms,
        mb_s,
        parser.memo_bytes() as f64 / 1024.0
    );
}

fn run_stdin(parser: &mut LojbanParser, rule: StartRule, json: bool, diagnose: bool) {
    let stdin = io::stdin();
    let mut input = stdin.lock();
    let stdout = io::stdout();
    let mut output = stdout.lock();
    let mut line = Vec::new();
    loop {
        line.clear();
        match input.read_until(b'\n', &mut line) {
            Ok(0) => break,
            Ok(_) => {}
            Err(e) => {
                eprintln!("Input error: {e}");
                process::exit(2);
            }
        }
        if line.last() == Some(&b'\n') {
            line.pop();
            if line.last() == Some(&b'\r') {
                line.pop();
            }
        }
        let written = if json {
            write_json(&mut output, parser, &line, rule, diagnose).map(|_| ())
        } else {
            let status = match parser.parse_outcome(&line, rule) {
                Outcome::ResourceLimit(_) => "LIMIT",
                Outcome::Accepted { .. } => "OK",
                Outcome::Partial { .. } | Outcome::Rejected => "FAIL",
            };
            writeln!(output, "{status}")
        };
        // 対話的なサブプロセス呼び出し向けに 1 行ごとにフラッシュする
        if let Err(e) = written.and_then(|()| output.flush()) {
            eprintln!("Output error: {e}");
            process::exit(2);
        }
    }
    if let Err(e) = output.flush() {
        eprintln!("Output error: {e}");
        process::exit(2);
    }
}

fn main() {
    let mut parser = Box::new(LojbanParser::new());
    let args: Result<Vec<String>, _> = env::args_os().map(|arg| arg.into_string()).collect();
    let Ok(mut args) = args else {
        eprintln!("Arguments must be UTF-8; use --stdin for other input");
        process::exit(2);
    };
    let mut options = false;
    if args.get(1).map(String::as_str) == Some("--mode") {
        let Some(mode) = args.get(2).and_then(|name| Mode::from_name(name)) else {
            eprintln!("--mode needs peg or camxes");
            process::exit(2);
        };
        parser.set_mode(mode);
        args.drain(1..3);
        options = true;
    }
    if args.get(1).map(String::as_str) == Some("--work-budget") {
        let Some(budget) = args
            .get(2)
            .and_then(|n| n.parse::<u64>().ok())
            .filter(|&n| n > 0)
        else {
            eprintln!("--work-budget needs a positive integer");
            process::exit(2);
        };
        parser.set_work_budget(Some(budget));
        args.drain(1..3);
        options = true;
    }
    let diagnose = args.get(1).map(String::as_str) == Some("--diagnose");
    if diagnose {
        args.remove(1);
        options = true;
    }
    if options && (args.len() == 1 || args[1] == "--bench") {
        eprintln!("{USAGE}");
        process::exit(2);
    }
    if args.len() == 1 || (args.len() == 2 && matches!(args[1].as_str(), "--help" | "-h")) {
        println!("{USAGE}");
        return;
    }
    if args.len() == 2 && args[1] == "--bench" {
        run_benchmark(&mut parser);
        return;
    }
    let ast = args[1] == "--ast";
    let json = args[1] == "--json";
    let positional = &args[1 + usize::from(ast || json)..];
    if positional.is_empty()
        || positional.len() > 2
        || positional[0] == "--bench"
        || (ast && positional[0] == "--stdin")
    {
        eprintln!("{USAGE}");
        process::exit(2);
    }
    let name = positional
        .get(1)
        .map(String::as_str)
        .unwrap_or("lojban_text");
    let Some(rule) = StartRule::from_name(name) else {
        eprintln!("Unknown start rule: {name}");
        process::exit(2);
    };
    // `--stdin` の OK・FAIL・LIMIT の行には、診断を書く場所がない。
    if diagnose && (rule != StartRule::LojbanText || (positional[0] == "--stdin" && !json)) {
        eprintln!("--diagnose needs lojban_text, and --json with --stdin");
        process::exit(2);
    }
    if positional[0] == "--stdin" {
        run_stdin(&mut parser, rule, json, diagnose);
        return;
    }
    let input = &positional[0];
    if json {
        let mut output = io::BufWriter::new(io::stdout().lock());
        let written = write_json(&mut output, &mut parser, input.as_bytes(), rule, diagnose);
        match written.and_then(|code| output.flush().map(|()| code)) {
            Ok(code) => process::exit(code),
            Err(e) => {
                eprintln!("Output error: {e}");
                process::exit(2);
            }
        }
    }
    let end = if ast {
        parser.parse_bytes_ast(input.as_bytes(), rule)
    } else {
        parser.parse(input, rule)
    };
    if let Some(error) = parser.limit_error() {
        eprintln!("Parse resource limit: {error:?}");
        process::exit(2);
    }
    let ok = end >= 0 && end as usize == input.len();
    if ok {
        println!("VALID ({end}/{})", input.len());
    } else {
        println!("INVALID (max_pos={}/{})", parser.max_pos(), input.len());
        if diagnose {
            print_diagnosis(&mut parser, input);
        }
    }
    if ok && ast {
        if parser.ast_truncated() {
            eprintln!("AST exceeds fixed capacity ({AST_CAP} u32 entries)");
            process::exit(2);
        }
        let stdout = io::stdout();
        if let Err(e) = write_ast_tree(&mut stdout.lock(), input.as_bytes(), parser.ast_events()) {
            eprintln!("Output error: {e}");
            process::exit(2);
        }
    }
    process::exit(if ok { 0 } else { 1 });
}
