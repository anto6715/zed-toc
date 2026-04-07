use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_file_path(file_name: &str) -> PathBuf {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock should be after the unix epoch")
        .as_nanos();
    std::env::temp_dir().join(format!("zed-toc-{timestamp}-{file_name}"))
}

fn write_file(path: &Path, contents: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("failed to create temp directory");
    }
    fs::write(path, contents).expect("failed to write temp file");
}

#[test]
fn cli_updates_a_markdown_file_with_spaces_in_path() {
    let path = temp_file_path("guide with spaces.md");
    write_file(
        &path,
        "\
# Title

## Usage
",
    );

    let output = Command::new(env!("CARGO_BIN_EXE_zed-toc"))
        .arg(&path)
        .output()
        .expect("failed to run binary");

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let updated = fs::read_to_string(&path).expect("failed to read updated temp file");
    assert!(updated.contains("<!-- toc:start -->"));

    let _ = fs::remove_file(path);
}

#[test]
fn cli_rejects_non_markdown_files() {
    let path = temp_file_path("notes.txt");
    write_file(&path, "plain text");

    let output = Command::new(env!("CARGO_BIN_EXE_zed-toc"))
        .arg(&path)
        .output()
        .expect("failed to run binary");

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Markdown file"));

    let _ = fs::remove_file(path);
}

#[test]
fn cli_reports_missing_files() {
    let path = temp_file_path("missing.md");

    let output = Command::new(env!("CARGO_BIN_EXE_zed-toc"))
        .arg(&path)
        .output()
        .expect("failed to run binary");

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("failed to read"));
}

#[test]
fn cli_reports_noop_when_toc_is_current() {
    let path = temp_file_path("already-current.md");
    write_file(
        &path,
        "\
# Title

## Usage
",
    );

    let first = Command::new(env!("CARGO_BIN_EXE_zed-toc"))
        .arg(&path)
        .output()
        .expect("failed to run first binary invocation");
    assert!(first.status.success());

    let second = Command::new(env!("CARGO_BIN_EXE_zed-toc"))
        .arg(&path)
        .output()
        .expect("failed to run second binary invocation");

    assert!(second.status.success());
    assert!(String::from_utf8_lossy(&second.stdout).contains("already up to date"));

    let _ = fs::remove_file(path);
}

#[test]
fn cli_check_fails_without_rewriting_outdated_files() {
    let path = temp_file_path("outdated.md");
    write_file(
        &path,
        "\
# Title

## Usage
",
    );

    let output = Command::new(env!("CARGO_BIN_EXE_zed-toc"))
        .arg("--check")
        .arg(&path)
        .output()
        .expect("failed to run binary");

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("out of date"));

    let current = fs::read_to_string(&path).expect("failed to read temp file");
    assert!(!current.contains("<!-- toc:start -->"));

    let _ = fs::remove_file(path);
}

#[test]
fn cli_check_succeeds_for_current_files() {
    let path = temp_file_path("current.md");
    write_file(
        &path,
        "\
# Title

## Usage
",
    );

    let first = Command::new(env!("CARGO_BIN_EXE_zed-toc"))
        .arg(&path)
        .output()
        .expect("failed to run first binary invocation");
    assert!(first.status.success());

    let second = Command::new(env!("CARGO_BIN_EXE_zed-toc"))
        .arg("--check")
        .arg(&path)
        .output()
        .expect("failed to run second binary invocation");

    assert!(second.status.success());
    assert!(String::from_utf8_lossy(&second.stdout).contains("already up to date"));

    let _ = fs::remove_file(path);
}
