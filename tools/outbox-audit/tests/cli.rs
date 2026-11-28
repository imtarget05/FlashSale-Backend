use std::io::Write;
use std::process::{Command, Output, Stdio};

fn run(input: &[u8], args: &[&str]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_outbox-audit"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn accepts_created_and_refunded_payments() {
    let output = run(b"Succeeded\t1\t0\nRefunded\t1\t1\n", &[]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(output.stdout, b"checked=2 violations=0\n");
}

#[test]
fn reports_missing_duplicate_and_unexpected_events() {
    let output = run(b"Succeeded\t0\t0\nRefunded\t2\t1\nSucceeded\t1\t1\n", &[]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(output.stdout, b"checked=3 violations=3\n");
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("line 1: expected create=1 refund=0, got create=0 refund=0"));
    assert!(stderr.contains("line 2: expected create=1 refund=1, got create=2 refund=1"));
    assert!(stderr.contains("line 3: expected create=1 refund=0, got create=1 refund=1"));
}

#[test]
fn rejects_missing_invalid_and_extra_fields() {
    for input in [
        "Refunded\t1",
        "Refunded\tx\t1",
        "Refunded\t1\t1\textra",
        "Declined\t1\t0",
    ] {
        let output = run(input.as_bytes(), &[]);
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8(output.stderr).unwrap().contains("line 1"));
    }
}

#[test]
fn rejects_an_empty_snapshot() {
    let output = run(b"", &[]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
}

#[test]
fn rejects_non_utf8_input() {
    let output = run(b"Succeeded\t1\t0\n\xff", &[]);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8(output.stderr).unwrap().contains("line 2"));
}

#[test]
fn rejects_unexpected_arguments() {
    let output = run(b"", &["ignored.tsv"]);
    assert_eq!(output.status.code(), Some(2));
}
