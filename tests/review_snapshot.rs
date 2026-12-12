mod lab_for_cli;

use std::path::Path;
use std::process::Command;

use lab_for_cli::{Fixture, cli};
use serde_json::Value;

fn git(root: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .current_dir(root)
        .args([
            "-c",
            "user.name=Review test",
            "-c",
            "user.email=test@example.invalid",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(output.status.success(), "{args:?}: {output:?}");
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn review_binds_staged_changes_and_their_parent_to_the_commit() {
    let fixture = Fixture::new("review-snapshot-staged-change-and-commit");
    fixture.write("file with spaces.txt", "base");
    git(&fixture.0, &["add", "."]);
    git(&fixture.0, &["commit", "-m", "base"]);
    fixture.write("file with spaces.txt", "reviewed");
    fixture.write("other.txt", "reviewed addition");
    git(&fixture.0, &["add", "."]);
    let index = fixture.0.join(".git/index");
    let index_bytes = std::fs::read(&index).unwrap();

    let captured = fixture.run("review-snapshot", &[]);
    assert!(captured.status.success(), "{captured:?}");
    let record: Value = serde_json::from_slice(&captured.stdout).unwrap();
    assert_eq!(
        record["base"],
        git(&fixture.0, &["rev-parse", "HEAD"]).trim()
    );
    assert_eq!(std::fs::read(index).unwrap(), index_bytes);
    fixture.write("review.json", &captured.stdout);
    fixture.write("file with spaces.txt", "unrelated worktree edit");
    fixture.write("order.txt", "other.txt\n");
    git(&fixture.0, &["config", "diff.orderFile", "order.txt"]);

    let index = fixture.run("review-snapshot", &["--verify", "review.json"]);
    assert!(index.status.success(), "{index:?}");
    assert_eq!(index.stdout, captured.stdout);

    git(&fixture.0, &["add", "file with spaces.txt"]);
    let modified = fixture.run("review-snapshot", &["--verify", "review.json"]);
    assert_eq!(modified.status.code(), Some(1), "{modified:?}");
    fixture.write("file with spaces.txt", "reviewed");
    git(&fixture.0, &["add", "file with spaces.txt"]);
    git(&fixture.0, &["commit", "-m", "reviewed"]);
    let committed = fixture.run(
        "review-snapshot",
        &["--verify", "review.json", "--commit", "HEAD"],
    );
    assert!(committed.status.success(), "{committed:?}");
    assert_eq!(committed.stdout, captured.stdout);

    git(
        &fixture.0,
        &["commit", "--allow-empty", "-m", "other parent"],
    );
    let different = fixture.run(
        "review-snapshot",
        &["--verify", "review.json", "--commit", "HEAD"],
    );
    assert_eq!(different.status.code(), Some(1), "{different:?}");
}

#[test]
fn unborn_branch_snapshot_uses_the_selected_index() {
    let fixture = Fixture::new("review-snapshot-root-and-alternate-index");
    fixture.write("added.rs", "reviewed");
    fixture.write("intent.txt", "not a commit entry");
    git(&fixture.0, &["add", "-N", "intent.txt"]);
    let alternate = fixture.0.join("review.index");
    std::fs::copy(fixture.0.join(".git/index"), &alternate).unwrap();
    let stage = Command::new("git")
        .current_dir(&fixture.0)
        .env("GIT_INDEX_FILE", "review.index")
        .args(["add", "added.rs"])
        .status()
        .unwrap();
    assert!(stage.success());

    let staged = cli()
        .current_dir(&fixture.0)
        .env("GIT_INDEX_FILE", "review.index")
        .arg("review-snapshot")
        .output()
        .unwrap();
    assert!(staged.status.success(), "{staged:?}");
    let record: Value = serde_json::from_slice(&staged.stdout).unwrap();
    assert!(record["base"].is_null());
    assert_ne!(staged.stdout, fixture.run("review-snapshot", &[]).stdout);

    fixture.write("review.json", &staged.stdout);
    let commit = Command::new("git")
        .current_dir(&fixture.0)
        .env("GIT_INDEX_FILE", "review.index")
        .args([
            "-c",
            "user.name=Review test",
            "-c",
            "user.email=test@example.invalid",
        ])
        .args(["commit", "-m", "initial"])
        .output()
        .unwrap();
    assert!(commit.status.success(), "{commit:?}");
    let actual = fixture.run(
        "review-snapshot",
        &["--verify", "review.json", "--commit", "HEAD"],
    );
    assert!(actual.status.success(), "{actual:?}");
    assert_eq!(actual.stdout, staged.stdout);
}

#[test]
fn invalid_review_record_produces_no_partial_snapshot() {
    let fixture = Fixture::new("review-snapshot-invalid-record");
    fixture.write("record.json", r#"{"base":null,"staged_diff":"invalid"}"#);
    let output = fixture.run("review-snapshot", &["--verify", "record.json"]);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(output.stdout.is_empty());
}
