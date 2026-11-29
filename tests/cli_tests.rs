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
