//! End-to-end tests: run the real compiled `rgrep` binary.
//!
//! Cargo builds the binary for integration tests and exposes its path through
//! the `CARGO_BIN_EXE_<name>` environment variable.

use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_rgrep");

/// A throw-away directory, unique per test, removed on drop.
struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("rgrep-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        TempDir(dir)
    }

    fn file(&self, name: &str, contents: &str) -> String {
        let path = self.0.join(name);
        fs::write(&path, contents).unwrap();
        path.to_str().unwrap().to_string()
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn rgrep(args: &[&str], stdin: Option<&str>) -> Output {
    let mut child = Command::new(BIN)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to start rgrep");
    if let Some(input) = stdin {
        child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    } else {
        drop(child.stdin.take()); // close stdin so a program that reads it sees EOF
    }
    child.wait_with_output().unwrap()
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn searches_a_single_file() {
    let dir = TempDir::new("single");
    let file = dir.file("poem.txt", "one fish\ntwo fish\nred fish\nblue fish\n");
    let out = rgrep(&["-n", "red", &file], None);
    assert_eq!(stdout(&out), "3:red fish\n");
    assert_eq!(out.status.code(), Some(0));
}

#[test]
fn prefixes_file_names_when_searching_several_files() {
    let dir = TempDir::new("multi");
    let a = dir.file("a.txt", "needle in a\nhay\n");
    let b = dir.file("b.txt", "hay\nneedle in b\n");
    let out = rgrep(&["needle", &a, &b], None);
    assert_eq!(stdout(&out), format!("{a}:needle in a\n{b}:needle in b\n"));
}

#[test]
fn counts_per_file() {
    let dir = TempDir::new("count");
    let a = dir.file("a.txt", "x\nx\ny\n");
    let b = dir.file("b.txt", "y\n");
    let out = rgrep(&["-c", "x", &a, &b], None);
    assert_eq!(stdout(&out), format!("{a}:2\n{b}:0\n"));
}

#[test]
fn reads_standard_input() {
    let out = rgrep(&["-i", "HELLO"], Some("hello world\nbye\nHello again\n"));
    assert_eq!(stdout(&out), "hello world\nHello again\n");
    assert_eq!(out.status.code(), Some(0));
}

#[test]
fn invert_match_on_stdin() {
    let out = rgrep(&["-v", "a"], Some("apple\nbanana\nkiwi\nplum\n"));
    assert_eq!(stdout(&out), "kiwi\nplum\n");
}

#[test]
fn exit_code_is_1_when_nothing_matches() {
    let out = rgrep(&["zzz"], Some("abc\n"));
    assert_eq!(out.status.code(), Some(1));
    assert!(stdout(&out).is_empty());
}

#[test]
fn exit_code_is_2_and_message_when_a_file_is_missing() {
    let dir = TempDir::new("missing");
    let real = dir.file("real.txt", "hello\n");
    let out = rgrep(&["hello", "/no/such/file", &real], None);
    assert_eq!(out.status.code(), Some(2));
    assert!(
        stderr(&out).starts_with("rgrep: /no/such/file: "),
        "stderr: {}",
        stderr(&out)
    );
    assert_eq!(
        stdout(&out),
        format!("{real}:hello\n"),
        "the readable file is still searched"
    );
}

#[test]
fn usage_errors_exit_2_with_help_text() {
    let out = rgrep(&[], None);
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("missing PATTERN"));
    assert!(stderr(&out).contains("Usage: rgrep"));

    let out = rgrep(&["--nope", "x"], None);
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("unknown option `--nope`"));
}

#[test]
fn help_exits_0_and_prints_usage_on_stdout() {
    let out = rgrep(&["--help"], None);
    assert_eq!(out.status.code(), Some(0));
    assert!(stdout(&out).starts_with("Usage: rgrep"));
}
