mod test_support_for_cli;

use serde_json::Value;
use std::fs;
use std::process::Command;
use test_support_for_cli::{Fixture, cli};

const NESTED: &str = "fn run() { if a { if b { if c {} } } }\n";

fn git(fixture: &Fixture, args: &[&str]) {
    let output = Command::new("git")
        .current_dir(&fixture.0)
        .args([
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.test",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output);
}

#[test]
fn reports_staged_python_nesting_hidden_by_shallow_worktree() {
    let fixture = Fixture::new("report-staged-python-despite-clean-working-copy");
    fixture.write(
        "example.py",
        "if a:\n    if b:\n        if c:\n            pass\n",
    );
    git(&fixture, &["add", "example.py"]);
    fixture.write("example.py", "value = 1\n");

    let output = fixture.run_nesting_check(&["--staged", "./example.py", "--format", "json"]);
    assert_eq!(output.status.code(), Some(1), "{:?}", output);
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["rule"], "NESTING_DEPTH");
    let ordinary = fixture.run_nesting_check(&["example.py", "--format", "json"]);
    assert_eq!(ordinary.status.code(), Some(0));
}

#[test]
fn ignores_unstaged_edits_and_new_intent_only_files() {
    let fixture = Fixture::new("ignore-unstaged-source-and-intent-only-index-entry");
    fixture.write("short.rs", "fn example() {}\n");
    git(&fixture, &["add", "short.rs"]);
    fixture.write("short.rs", NESTED);
    fixture.write("intent.rs", NESTED);
    git(&fixture, &["add", "-N", "intent.rs"]);

    let output = fixture.run_nesting_check(&["--staged", "--format", "json"]);
    assert_eq!(output.status.code(), Some(0), "{:?}", output);
    assert_eq!(output.stdout, b"[]\n");
}

#[test]
fn ignores_staged_deletions_and_checks_rename_destination() {
    let fixture = Fixture::new("ignore-deleted-source-and-check-staged-rename-destination");
    fixture.write("deleted.rs", NESTED);
    fixture.write("renamed.rs", NESTED);
    git(&fixture, &["add", "."]);
    git(
        &fixture,
        &["commit", "--no-gpg-sign", "-qm", "Initial sources"],
    );
    git(&fixture, &["rm", "deleted.rs"]);
    git(&fixture, &["mv", "renamed.rs", "destination.rs"]);

    let output = fixture.run_nesting_check(&["--staged", "--format", "json"]);
    assert_eq!(output.status.code(), Some(1), "{:?}", output);
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["path"], "destination.rs");
}

#[test]
fn reads_relative_alternate_index_without_touching_either_index() {
    let fixture = Fixture::new("respect-hook-alternate-index-from-subdirectory");
    fs::create_dir(fixture.0.join("nested")).unwrap();
    fixture.write("ordinary.rs", "fn example() {}\n");
    git(&fixture, &["add", "ordinary.rs"]);
    fixture.write("nested/alternative.rs", NESTED);
    let result = Command::new("git")
        .current_dir(fixture.0.join("nested"))
        .env("GIT_INDEX_FILE", "alternate-index")
        .args(["add", "alternative.rs"])
        .output()
        .unwrap();
    assert!(result.status.success(), "{:?}", result);
    let default_index = fs::read(fixture.0.join(".git/index")).unwrap();
    let alternate_index = fs::read(fixture.0.join("alternate-index")).unwrap();
    let result = cli()
        .current_dir(fixture.0.join("nested"))
        .env("GIT_INDEX_FILE", "alternate-index")
        .args([
            "check",
            "--rule",
            "6",
            "--staged",
            "./alternative.rs",
            "--format",
            "json",
        ])
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(1), "{:?}", result);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(findings[0]["path"], "nested/alternative.rs");
    assert_eq!(
        fs::read(fixture.0.join(".git/index")).unwrap(),
        default_index
    );
    assert_eq!(
        fs::read(fixture.0.join("alternate-index")).unwrap(),
        alternate_index
    );
}

#[test]
fn invalid_utf8_in_staged_blob_fails_without_partial_output() {
    let fixture = Fixture::new("reject-invalid-staged-source-with-no-partial-report");
    fixture.write("a.rs", NESTED);
    fixture.write("z.py", [0xff]);
    git(&fixture, &["add", "."]);
    fixture.write("z.py", "value = 1\n");

    let output = fixture.run_nesting_check(&["--staged", "--format", "json"]);
    assert_eq!(output.status.code(), Some(2), "{:?}", output);
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("z.py"));
}

#[cfg(unix)]
#[test]
fn checks_index_mode_and_never_follows_the_worktree_link() {
    let fixture = Fixture::new("check-staged-regular-blob-and-ignore-staged-link");
    fixture.write("regular.rs", NESTED);
    fixture.write("target.rs", [0xff]);
    std::os::unix::fs::symlink("target.rs", fixture.0.join("link.rs")).unwrap();
    git(&fixture, &["add", "regular.rs", "link.rs"]);
    fs::remove_file(fixture.0.join("regular.rs")).unwrap();
    std::os::unix::fs::symlink("target.rs", fixture.0.join("regular.rs")).unwrap();

    let output = fixture.run_nesting_check(&["--staged", "--format", "json"]);
    assert_eq!(output.status.code(), Some(1), "{:?}", output);
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["path"], "regular.rs");
}
