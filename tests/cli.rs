//! End-to-end CLI tests driving the compiled binary against a temp data dir.

use std::process::Command;

use assert_cmd::prelude::*;
use predicates::prelude::*;
use tempfile::TempDir;

fn cmd(dir: &TempDir) -> Command {
    let mut c = Command::cargo_bin("issues-cli").unwrap();
    c.env("ISSUES_CLI_DIR", dir.path());
    c
}

#[test]
fn create_list_and_show_flow() {
    let dir = tempfile::tempdir().unwrap();

    cmd(&dir)
        .args(["new", "--title", "First issue", "--body", "hello"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Created issue #1: First issue"));

    cmd(&dir)
        .arg("list")
        .assert()
        .success()
        .stdout(predicate::str::contains("#1 [open] First issue"));

    cmd(&dir)
        .args(["show", "1"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Status:  open"))
        .stdout(predicate::str::contains("hello"));
}

#[test]
fn comment_and_attachment_appear_in_show() {
    let dir = tempfile::tempdir().unwrap();
    let attachment = dir.path().join("note.txt");
    std::fs::write(&attachment, b"data").unwrap();

    cmd(&dir)
        .args(["new", "--title", "With extras"])
        .assert()
        .success();
    cmd(&dir)
        .args(["comment", "1", "looks good"])
        .assert()
        .success();
    cmd(&dir)
        .args(["edit", "1", "--attach"])
        .arg(&attachment)
        .assert()
        .success();

    cmd(&dir)
        .args(["show", "1"])
        .assert()
        .success()
        .stdout(predicate::str::contains("looks good"))
        .stdout(predicate::str::contains("note.txt"));
}

#[test]
fn done_requires_commit_id() {
    let dir = tempfile::tempdir().unwrap();
    cmd(&dir)
        .args(["new", "--title", "Finish me"])
        .assert()
        .success();

    // Without a commit id, the transition is rejected.
    cmd(&dir)
        .args(["status", "1", "done"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("commit id is required"));

    // With a commit id, it succeeds.
    cmd(&dir)
        .args(["status", "1", "done", "--commit", "abc123"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Issue #1 -> done (abc123)"));
}

#[test]
fn no_delete_subcommand_exists() {
    let dir = tempfile::tempdir().unwrap();
    cmd(&dir).args(["delete", "1"]).assert().failure().stderr(
        predicate::str::contains("unrecognized subcommand")
            .or(predicate::str::contains("unexpected argument")),
    );
}
