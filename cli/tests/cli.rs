use std::io::Write;
use std::process::{Command, Output, Stdio};

fn invoke(args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_atto-optimizer-inspector"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("launch tool");
    if let Err(error) = child
        .stdin
        .take()
        .expect("pipe stdin")
        .write_all(input.as_bytes())
    {
        assert_eq!(error.kind(), std::io::ErrorKind::BrokenPipe);
    }
    child.wait_with_output().expect("collect output")
}

fn check(args: &[&str], input: &str, code: i32, expected: &str) {
    let result = invoke(args, input);
    let stderr = String::from_utf8(result.stderr).expect("UTF-8 diagnostics");
    assert_eq!(result.status.code(), Some(code), "{stderr}");
    if code == 2 {
        assert!(
            result.stdout.is_empty(),
            "invalid input published partial stdout"
        );
        assert!(
            stderr.contains(expected),
            "expected {expected:?} in {stderr:?}"
        );
    } else {
        assert!(stderr.is_empty(), "{stderr}");
        assert_eq!(String::from_utf8(result.stdout).unwrap(), expected);
    }
}

#[test]
fn empty_filter_matches_are_reported() {
    check(
        &["absent"],
        "chosen inline applied good reason\n",
        0,
        "applied=0 missed=0\n",
    );
}

#[test]
fn validates_rows_outside_selected_filter() {
    check(
        &["absent"],
        "chosen inline uncertain reason\n",
        2,
        "invalid remark",
    );
}

#[test]
fn rejects_oversized_standard_input_before_parsing() {
    check(
        &["render"],
        &" ".repeat(1024 * 1024 + 1),
        2,
        "input exceeds 1048576 bytes",
    );
}
