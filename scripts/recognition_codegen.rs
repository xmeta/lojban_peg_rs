//! Experimental Rust-only recognition source staging; no production adoption.
#![forbid(unsafe_code)]
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::ExitCode,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn once(text: &mut String, from: &str, to: &str) -> Result<()> {
    if text.matches(from).count() != 1 {
        return Err(format!("unexpected source anchor: {from:?}").into());
    }
    *text = text.replacen(from, to, 1);
    Ok(())
}

const DECLARATION: &str = r#"
// Isolated experiment only: no new Wasm export or implementation.
#[cfg(not(target_arch = "wasm32"))]
mod recognition;
#[cfg(not(target_arch = "wasm32"))]
pub use recognition::RecognitionParser;
"#;

const PREFIX: &str = r#"//! Generated isolated recognition-only core. Do not edit.
use super::{AstEvent, ParseLimit, StartRule, AST_CAP, AST_RULE_COUNT,
    DEFAULT_RECURSION_LIMIT, MAX_INPUT_LEN, TOK_EMPTY, TOK_SLOTS, TokSlot, vy_cache};
#[cfg(not(any(feature = "compact-memo", feature = "compact-memo-tag")))]
use super::Slot;
#[cfg(feature = "compact-memo-tag")]
use super::TagSlot;
use crate::tables::{at, cf, F_H, F_SPACE, F_VOWEL};
mod grammar;
mod phonology;
const N: usize = 0;

"#;

pub(crate) fn core(source: &str) -> Result<String> {
    let anchor = "#[repr(C)]\npub struct LojbanParser {";
    if source.matches(anchor).count() != 1 {
        return Err("unexpected parser boundary".into());
    }
    let mut text = source[source.find(anchor).ok_or("missing parser boundary")?..].to_owned();
    let capacity = r#"    pub const CACHE_SLOTS: usize = if cfg!(all(
        feature = "compact-memo-half",
        not(any(feature = "compact-memo", feature = "compact-memo-tag"))
    )) {
        1024
    } else {
        2048
    };"#;
    once(
        &mut text,
        capacity,
        "    pub const CACHE_SLOTS: usize = MEMO_SLOTS;",
    )?;
    text = format!(
        "{}\n\n{text}",
        capacity.replace("    pub const CACHE_SLOTS", "const MEMO_SLOTS")
    );
    once(
        &mut text,
        "pub struct LojbanParser {",
        "pub struct RecognitionParser {",
    )?;
    once(
        &mut text,
        "impl LojbanParser {",
        "\nimpl RecognitionParser {",
    )?;
    once(
        &mut text,
        "impl Default for LojbanParser {",
        "impl Default for RecognitionParser {",
    )?;
    once(
        &mut text,
        "cache: [Slot; LojbanParser::CACHE_SLOTS]",
        "cache: [Slot; MEMO_SLOTS]",
    )?;
    once(
        &mut text,
        "cache: [Slot::ZERO; Self::CACHE_SLOTS]",
        "cache: [Slot::ZERO; MEMO_SLOTS]",
    )?;
    once(
        &mut text,
        "    pub(crate) ast_buf: [u32; AST_CAP],",
        "    pub(crate) ast_buf: [u32; N],",
    )?;
    once(
        &mut text,
        "            ast_buf: [0u32; AST_CAP],",
        "            ast_buf: [0u32; N],",
    )?;
    once(
        &mut text,
        r#"    /// バイト列を指定の開始規則で解析し、AST イベント列を記録する。失敗時は -1。
    #[inline]
    pub fn parse_bytes_ast(&mut self, s: &[u8], rule: StartRule) -> i32 {
        self.parse_internal(s, rule, true)
    }
"#,
        "",
    )?;
    once(
        &mut text,
        "        self.ast_mode = record_ast;",
        "        self.ast_mode = N != 0 && record_ast;",
    )?;
    for signature in [
        "pub(crate) fn ast_push_enter(&mut self, rule_id: u32, pos: i32) {",
        "pub(crate) fn ast_push_exit(&mut self, rule_id: u32, end_pos: i32) {",
        "pub(crate) fn ast_push_leaf(&mut self, rule_id: u32, pos: i32, end_pos: i32) {",
        "    pub(crate) fn ast_restore(&mut self, mark: (usize, bool)) {",
    ] {
        once(
            &mut text,
            signature,
            &format!("{signature}\n        if N == 0 {{ return; }}"),
        )?;
    }
    once(
        &mut text,
        "        (self.ast_len, self.ast_truncated)",
        "        if N == 0 { (0, false) } else { (self.ast_len, self.ast_truncated) }",
    )?;
    text = text.replace("LojbanParser::", "RecognitionParser::");
    if text.contains("LojbanParser")
        || text.contains("ParserCore")
        || text.contains("parse_bytes_ast")
    {
        return Err("unexpected full parser or AST entry in recognition core".into());
    }
    Ok(format!("{PREFIX}{text}"))
}

pub(crate) fn child(source: &str) -> Result<String> {
    let mut text = source.to_owned();
    once(
        &mut text,
        "use crate::LojbanParser;",
        "use super::RecognitionParser;",
    )?;
    once(&mut text, "impl LojbanParser {", "impl RecognitionParser {")?;
    if text.contains("LojbanParser") {
        return Err("unexpected full parser reference in child".into());
    }
    Ok(text)
}

fn cut(text: &mut String, from: &str, to: &str, replacement: &str) -> Result<()> {
    if text.matches(from).count() != 1 || text.matches(to).count() != 1 {
        return Err("ambiguous CLI range".into());
    }
    let a = text.find(from).ok_or("missing CLI range start")?;
    let b = text.find(to).ok_or("missing CLI range end")?;
    if b <= a {
        return Err("reversed CLI range".into());
    }
    text.replace_range(a..b, replacement);
    Ok(())
}

pub(crate) fn cli(source: &str) -> Result<String> {
    let mut text = source.to_owned();
    once(
        &mut text,
        "use lojban_peg_rs::{AstEvent, LojbanParser, StartRule, AST_CAP};",
        "use lojban_peg_rs::{RecognitionParser as LojbanParser, StartRule};",
    )?;
    cut(
        &mut text,
        "const USAGE:",
        "fn run_benchmark(",
        r#"const USAGE: &str = "Usage: lojban-parse <lojban_text> [rule] | --stdin [rule] | --bench
  rule: lojban_text (default) | lujvo | fuhivla | gismu | brivla | cmevla | cmavo
  Recognition-only experimental build; --ast is unsupported.";

"#,
    )?;
    once(
        &mut text,
        "    let ast = args[1] == \"--ast\";\n    let positional = &args[1 + usize::from(ast)..];",
        r#"    if args[1] == "--ast" {
        eprintln!("AST unsupported by recognition-only build");
        process::exit(2);
    }
    let positional = &args[1..];"#,
    )?;
    once(
        &mut text,
        "        || (ast && positional[0] == \"--stdin\")\n",
        "",
    )?;
    once(
        &mut text,
        r#"    let end = if ast {
        parser.parse_bytes_ast(input.as_bytes(), rule)
    } else {
        parser.parse(input, rule)
    };"#,
        "    let end = parser.parse(input, rule);",
    )?;
    cut(
        &mut text,
        "    if ok && ast {",
        "    process::exit(if ok",
        "",
    )?;
    if text.contains("parse_bytes_ast") || text.contains("ast_events()") {
        return Err("AST entry retained in CLI".into());
    }
    Ok(text)
}

// Read regular files only; never follow symlinks in a supplied snapshot.
fn read_file(path: &Path) -> Result<Vec<u8>> {
    if !fs::symlink_metadata(path)?.file_type().is_file() {
        return Err(format!("not a regular file: {}", path.display()).into());
    }
    Ok(fs::read(path)?)
}

fn collect(dir: &Path, relative: &Path, files: &mut Vec<(PathBuf, Vec<u8>)>) -> Result<()> {
    if !fs::symlink_metadata(dir)?.file_type().is_dir() {
        return Err("not a regular source directory".into());
    }
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = relative.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            collect(&entry.path(), &path, files)?;
        } else {
            files.push((path, read_file(&entry.path())?));
        }
    }
    Ok(())
}

fn stage(source: &Path, output: &Path) -> Result<()> {
    let mut files = vec![
        (
            PathBuf::from("Cargo.toml"),
            read_file(&source.join("Cargo.toml"))?,
        ),
        (
            PathBuf::from("Cargo.lock"),
            read_file(&source.join("Cargo.lock"))?,
        ),
    ];
    collect(&source.join("src"), Path::new("src"), &mut files)?;
    let read = |name: &str| -> Result<String> {
        let bytes = files
            .iter()
            .find(|(p, _)| p == Path::new(name))
            .ok_or("missing source file")?;
        Ok(String::from_utf8(bytes.1.clone())?)
    };
    let lib = read("src/lib.rs")?;
    if lib.contains("mod recognition;")
        || files.iter().any(|(p, _)| p.starts_with("src/recognition"))
    {
        return Err("recognition source already present".into());
    }
    // Complete all transformations before creating any output.
    let generated = [
        ("src/recognition/mod.rs", core(&lib)?),
        (
            "src/recognition/grammar.rs",
            child(&read("src/grammar.rs")?)?,
        ),
        (
            "src/recognition/phonology.rs",
            child(&read("src/phonology.rs")?)?,
        ),
    ];
    let main = cli(&read("src/main.rs")?)?;
    for (p, content) in &mut files {
        if p == Path::new("src/lib.rs") {
            *content = format!("{lib}{DECLARATION}").into_bytes();
        } else if p == Path::new("src/main.rs") {
            *content = main.as_bytes().to_vec();
        }
    }
    files.extend(
        generated
            .into_iter()
            .map(|(p, s)| (PathBuf::from(p), s.into_bytes())),
    );
    fs::create_dir(output)?; // exclusive; never overwrite a checkout or artifact
    for (path, content) in files {
        let dest = output.join(path);
        fs::create_dir_all(dest.parent().ok_or("missing destination parent")?)?;
        fs::write(dest, content)?;
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if args.len() != 2 {
        eprintln!("Usage: recognition-codegen SOURCE_SNAPSHOT NEW_OUTPUT_DIRECTORY");
        return ExitCode::FAILURE;
    }
    match stage(Path::new(&args[0]), Path::new(&args[1])) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Recognition staging failed: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const LIB: &str = include_str!("../src/lib.rs");
    const MAIN: &str = include_str!("../src/main.rs");

    #[test]
    fn core_has_zero_ast_capacity() {
        let text = core(LIB).unwrap();
        assert!(text.contains("const N: usize = 0;"));
        assert!(!text.contains("parse_bytes_ast"));
        assert!(!text.contains("LojbanParser"));
    }

    #[test]
    fn reject_missing_and_duplicate_anchors() {
        assert!(core(&LIB.replace("pub struct LojbanParser", "pub struct Wrong")).is_err());
        assert!(core(&format!("{LIB}\n#[repr(C)]\npub struct LojbanParser {{")).is_err());
        assert!(child("use crate::LojbanParser;").is_err());
    }

    #[test]
    fn cli_rejects_ast_and_bad_range() {
        let text = cli(MAIN).unwrap();
        assert!(text.contains("AST unsupported"));
        assert!(!text.contains("parse_bytes_ast"));
        assert!(cli(&MAIN.replace("fn run_benchmark(", "fn wrong(")).is_err());
    }
}
