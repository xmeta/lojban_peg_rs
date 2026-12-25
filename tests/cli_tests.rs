use std::io::Write;
use std::process::{Command, Stdio};

#[test]
fn rejects_unknown_start_rule() {
    let output = Command::new(env!("CARGO_BIN_EXE_lojban-parse"))
        .args(["mi klama", "typo"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("Unknown start rule"));
}

#[test]
fn stdin_has_one_result_per_line_and_supports_rule() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_lojban-parse"))
        .args(["--stdin", "gismu"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"klama\r\nmi\nklama")
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .collect::<Vec<_>>(),
        ["OK", "FAIL", "OK"]
    );
}

#[test]
fn ast_flag_prints_named_tree() {
    let output = Command::new(env!("CARGO_BIN_EXE_lojban-parse"))
        .args(["--ast", "mi klama"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8(output.stdout).unwrap();
    let lines: Vec<_> = stdout.lines().collect();
    assert_eq!(lines[0], "VALID (8/8)");
    assert_eq!(lines[1], "text [0..8] \"mi klama\"");
    assert!(lines.iter().any(|l| l.trim_start() == "KOhA [0..2] \"mi\""));
    assert!(lines
        .iter()
        .any(|l| l.trim_start() == "gismu [3..8] \"klama\""));
}

#[test]
fn ast_flag_with_start_rule_and_rejection() {
    let bin = env!("CARGO_BIN_EXE_lojban-parse");
    let output = Command::new(bin)
        .args(["--ast", "blanygerku", "lujvo"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "VALID (10/10)\nlujvo [0..10] \"blanygerku\"\n"
    );
    let output = Command::new(bin)
        .args(["--ast", "klama", "cmavo"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stdout).starts_with("INVALID"));
}

#[test]
fn ast_flag_reports_capacity_overflow_as_resource_error() {
    let input = format!("mi klama{}", " .i mi klama".repeat(600));
    let output = Command::new(env!("CARGO_BIN_EXE_lojban-parse"))
        .args(["--ast", &input])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("AST exceeds fixed capacity"));
}

#[test]
fn json_flag_prints_one_document_per_input() {
    let bin = env!("CARGO_BIN_EXE_lojban-parse");
    let run = |args: &[&str]| Command::new(bin).args(args).output().unwrap();
    // The format is checked by scripts/test_contract.mjs; here, the exit codes.
    for (args, code, result) in [
        (&["--json", "klama", "gismu"][..], 0, "accepted"),
        (&["--json", "klama mi", "gismu"], 1, "partial"),
        (&["--json", "lo gerku cu"], 1, "rejected"),
        (&["--work-budget", "5", "--json", "mi klama"], 2, "limit"),
    ] {
        let out = run(args);
        assert_eq!(out.status.code(), Some(code), "{args:?}");
        assert!(out.stderr.is_empty(), "{args:?}");
        let stdout = String::from_utf8(out.stdout).unwrap();
        assert_eq!(stdout.lines().count(), 1, "{args:?}");
        assert!(
            stdout.contains(&format!(r#""result":"{result}""#)),
            "{stdout}"
        );
    }
    for bad in [
        &["--json"][..],
        &["--json", "mi", "typo"],
        &["--json", "--bench"],
        &["--json", "--ast", "mi"],
    ] {
        let out = run(bad);
        assert_eq!(out.status.code(), Some(2), "{bad:?}");
        assert!(out.stdout.is_empty(), "{bad:?}");
    }
}

#[test]
fn ast_flag_requires_text() {
    for args in [&["--ast"][..], &["--ast", "--stdin"]] {
        let output = Command::new(env!("CARGO_BIN_EXE_lojban-parse"))
            .args(args)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2), "{args:?}");
    }
}

#[test]
fn work_budget_flag_stops_with_a_resource_error() {
    let bin = env!("CARGO_BIN_EXE_lojban-parse");
    let run = |args: &[&str]| Command::new(bin).args(args).output().unwrap();
    let ok = run(&["--work-budget", "100000", "mi klama le zarci"]);
    assert_eq!(ok.status.code(), Some(0));
    let limited = run(&["--work-budget", "5", "mi klama le zarci"]);
    assert_eq!(limited.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&limited.stderr).contains("WorkBudget"));
    for bad in [
        &["--work-budget", "0", "mi"][..],
        &["--work-budget", "x", "mi"],
        &["--work-budget", "10"],
        &["--work-budget", "10", "--bench"],
    ] {
        let out = run(bad);
        assert_eq!(out.status.code(), Some(2), "{bad:?}");
        assert!(out.stdout.is_empty(), "{bad:?}");
    }
}

#[test]
fn mode_flag_selects_the_grammar() {
    let bin = env!("CARGO_BIN_EXE_lojban-parse");
    let code = |args: &[&str]| Command::new(bin).args(args).output().unwrap().status.code();
    assert_eq!(code(&["li 2"]), Some(1));
    assert_eq!(code(&["--mode", "peg", "li 2"]), Some(1));
    assert_eq!(code(&["--mode", "camxes", "li 2"]), Some(0));
    assert_eq!(code(&["--mode", "camxes", "--ast", "li 2"]), Some(0));
    let budget = ["--mode", "camxes", "--work-budget", "3", "li 2"];
    assert_eq!(code(&budget), Some(2));
    for bad in [
        &["--mode", "cll", "mi"][..],
        &["--mode"],
        &["--mode", "camxes"],
        &["--mode", "camxes", "--bench"],
    ] {
        let out = Command::new(bin).args(bad).output().unwrap();
        assert_eq!(out.status.code(), Some(2), "{bad:?}");
        assert!(out.stdout.is_empty(), "{bad:?}");
    }
}

#[cfg(unix)]
#[test]
fn arguments_that_are_not_utf8_are_a_usage_error() {
    use std::os::unix::ffi::OsStrExt;
    let bad = std::ffi::OsStr::from_bytes(b"\xff");
    for flags in [&[][..], &["--json"], &["--ast"]] {
        let out = Command::new(env!("CARGO_BIN_EXE_lojban-parse"))
            .args(flags)
            .arg(bad)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2), "{flags:?}");
        assert!(out.stdout.is_empty(), "{flags:?}");
    }
}

#[test]
fn diagnose_flag_explains_a_rejected_text() {
    let cli = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_lojban-parse"))
            .args(args)
            .output()
            .unwrap()
    };
    let output = cli(&["--diagnose", "mi klama le bantcu"]);
    assert_eq!(output.status.code(), Some(1));
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.starts_with("INVALID "), "{text}");
    assert!(text.contains("DIAGNOSIS not_a_word: [12..18]"), "{text}");
    let output = cli(&["--diagnose", "mi klama"]);
    assert_eq!(output.status.code(), Some(0));
    assert!(!String::from_utf8_lossy(&output.stdout).contains("DIAGNOSIS"));
    for args in [
        &["--diagnose"][..],
        &["--diagnose", "--bench"],
        &["--diagnose", "--stdin"],
        &["--diagnose", "klama", "gismu"],
    ] {
        let output = cli(args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
    }
}
