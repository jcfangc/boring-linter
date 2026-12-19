mod test_support_for_cli;

use std::fs;

use serde_json::Value;
use test_support_for_cli::{Fixture, cli};

#[test]
fn reopening_a_project_starts_with_its_original_source_and_no_exemptions() {
    let open = || Fixture::from_project("isolate-repeated-project-runs");
    let first = open();
    let path = first.path().to_path_buf();
    let original = first.read("src/nested.rs");
    assert_eq!(first.run_nesting_check(&[]).status.code(), Some(1));
    let exemption = first.run(
        "exempt",
        &[
            "6",
            "--file",
            "src/nested.rs",
            "--reason",
            "Exercise nested branches in a fixture.",
        ],
    );
    assert!(exemption.status.success(), "{exemption:?}");
    assert!(first.run_nesting_check(&[]).status.success());
    first.write("src/nested.rs", "fn run() {}\n");

    let second = open();
    assert_ne!(second.path(), path);
    assert_eq!(second.read("src/nested.rs"), original);
    assert!(!second.path().join("boring.lock").exists());
    assert_eq!(second.run_nesting_check(&[]).status.code(), Some(1));
    drop(first);
    assert!(!path.exists());
    assert!(second.path().exists());
}

#[test]
fn scoped_exemptions_choose_the_most_specific_match() {
    let fixture = Fixture::from_project("scoped-exemptions-prioritize-file-and-nearest-directory");
    let directory = fixture.path().to_path_buf();
    for (flag, path, reason) in [
        ("--directory", "src", "Generated sources"),
        ("--directory", "src/deep", "Imported source"),
        ("--file", "src/file.rs", "Specific API adapter"),
    ] {
        let output = fixture.run("exempt", &["6", flag, path, "--reason", reason]);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
    }
    let from_nested = cli()
        .current_dir(directory.join("src/deep"))
        .args(["check", "--rule", "6", "--format", "json"])
        .output()
        .unwrap();
    assert_eq!(from_nested.status.code(), Some(1), "{from_nested:?}");
    let findings: Vec<Value> = serde_json::from_slice(&from_nested.stdout).unwrap();
    for (path, reason) in [
        ("outside.rs", None),
        ("src/deep/lib.rs", Some("Imported source")),
        ("src/file.rs", Some("Specific API adapter")),
        ("src_backup/lib.rs", None),
    ] {
        let item = findings
            .iter()
            .find(|finding| finding["path"] == path)
            .unwrap();
        assert_eq!(item["rule_number"], 6);
        assert_eq!(item["exemption_reason"].as_str(), reason);
    }
    fixture.run(
        "exempt",
        &["6", "--repository", "--reason", "Repository exception"],
    );
    assert!(fixture.run("check-nesting", &[]).status.success());
    fs::remove_file(directory.join("boring.lock")).unwrap();
    assert_eq!(fixture.run_nesting_check(&[]).status.code(), Some(1));
    drop(fixture);
    assert!(!directory.exists());
}

#[test]
fn fingerprints_bind_scope_and_repository_rules_reject_file_exemptions() {
    let fixture = Fixture::from_project("fingerprint-invalidates-broadened-exemption");
    let catalog = fixture.run("rules", &["--file", "a.rs", "--format", "json"]);
    let rules: Vec<Value> = serde_json::from_slice(&catalog.stdout).unwrap();
    assert!(!rules.iter().any(|rule| rule["number"] == 1));
    let rule = rules.iter().find(|rule| rule["number"] == 6).unwrap();
    let fingerprint = rule["fingerprint"].as_str().unwrap();
    for args in [
        vec!["1", "--file", "a.rs", "--reason", "Reviewer"],
        vec!["6", "--file", "../a.rs", "--reason", "Outside scope"],
        vec!["6", "--file", "./a.rs", "--reason", "Unnormalized scope"],
        vec![
            "6",
            "--repository",
            "--reason",
            "Too broad",
            "--fingerprint",
            fingerprint,
        ],
        vec!["6", "--reason", "Unspecified scope"],
    ] {
        assert_eq!(
            fixture.run("exempt", &args).status.code(),
            Some(2),
            "{args:?}"
        );
        assert!(!fixture.path().join("boring.lock").exists());
    }
    assert!(
        fixture
            .run(
                "exempt",
                &[
                    "6",
                    "--file",
                    "a.rs",
                    "--reason",
                    "File only",
                    "--fingerprint",
                    fingerprint
                ]
            )
            .status
            .success()
    );
    let saved = fs::read(fixture.path().join("boring.lock")).unwrap();
    let mut records: Vec<Value> = serde_json::from_slice(&saved).unwrap();
    assert_eq!(records[0]["fingerprint"], fingerprint);
    records[0]["scope"] = serde_json::json!({"kind": "repository"});
    fixture.write("boring.lock", serde_json::to_vec(&records).unwrap());
    let result = fixture.run_nesting_check(&["--format", "json"]);
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert!(
        findings
            .iter()
            .all(|item| item["exemption_reason"].is_null())
    );
}

#[test]
fn a_file_scope_cannot_suppress_or_shadow_a_repository_reminder() {
    let fixture = Fixture::empty("repository-reminder-rejects-and-ignores-tampered-file-scope");
    let args = [
        "1",
        "--repository",
        "--reason",
        "Review requirements documented",
    ];
    assert!(fixture.run("exempt", &args).status.success());
    let saved = fs::read(fixture.path().join("boring.lock")).unwrap();
    let mut records: Vec<Value> = serde_json::from_slice(&saved).unwrap();
    records[0]["scope"] = serde_json::json!({"kind": "file", "path": "a.rs"});
    fixture.write("boring.lock", serde_json::to_vec(&records).unwrap());

    let warning = fixture.run("check-review-workflow", &["--format", "json"]);
    assert_eq!(warning.status.code(), Some(1), "{warning:?}");
    let findings: Vec<Value> = serde_json::from_slice(&warning.stdout).unwrap();
    assert!(findings[0]["exemption_reason"].is_null());

    assert!(fixture.run("exempt", &args).status.success());
    let repaired = fixture.run("check-review-workflow", &["--format", "json"]);
    assert!(repaired.status.success(), "{repaired:?}");
    let findings: Vec<Value> = serde_json::from_slice(&repaired.stdout).unwrap();
    assert_eq!(
        findings[0]["exemption_reason"],
        "Review requirements documented"
    );
}

#[test]
fn staged_check_uses_the_index_version_of_the_exemption() {
    let fixture = Fixture::from_project("stage-lock-with-source-and-ignore-unstaged-lock-changes");
    let git_add = |path| {
        assert!(
            std::process::Command::new("git")
                .current_dir(fixture.path())
                .args(["add", path])
                .status()
                .unwrap()
                .success()
        );
    };
    git_add("src.rs");
    assert!(
        fixture
            .run(
                "exempt",
                &["6", "--file", "src.rs", "--reason", "Staged adapter"]
            )
            .status
            .success()
    );
    assert!(fixture.run_nesting_check(&[]).status.success());
    assert_eq!(
        fixture.run_nesting_check(&["--staged"]).status.code(),
        Some(1)
    );
    git_add("boring.lock");
    fixture.write("boring.lock", "invalid worktree lock");
    let staged = fixture.run_nesting_check(&["--staged", "--format", "json"]);
    assert!(staged.status.success(), "{staged:?}");
    let findings: Vec<Value> = serde_json::from_slice(&staged.stdout).unwrap();
    assert_eq!(findings[0]["exemption_reason"], "Staged adapter");
    assert_eq!(fixture.run_nesting_check(&[]).status.code(), Some(2));

    // A directory pathspec can return one descendant, but it is not the lock blob.
    let lock = fixture.path().join("boring.lock");
    let valid_lock = std::process::Command::new("git")
        .current_dir(fixture.path())
        .args(["show", ":boring.lock"])
        .output()
        .unwrap();
    assert!(valid_lock.status.success());
    fs::remove_file(&lock).unwrap();
    fs::create_dir(&lock).unwrap();
    fs::write(lock.join("nested"), valid_lock.stdout).unwrap();
    git_add("boring.lock");
    let staged = fixture.run_nesting_check(&["--staged", "--format", "json"]);
    assert_eq!(staged.status.code(), Some(2), "{staged:?}");
    assert!(staged.stdout.is_empty());
}

#[test]
fn staged_lock_distinguishes_intent_to_add_from_an_empty_blob() {
    let fixture = Fixture::from_project("intent-only-lock-in-an-alternate-index");
    let git = |args: &[&str]| {
        let result = std::process::Command::new("git")
            .current_dir(fixture.path())
            .env("GIT_INDEX_FILE", "alternate-index")
            .args([
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.test",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(result.status.success(), "{result:?}");
    };
    let check = || {
        let index = fixture.path().join("alternate-index");
        let before = fs::read(&index).unwrap();
        let result = cli()
            .current_dir(fixture.path().join("src"))
            .env("GIT_INDEX_FILE", "alternate-index")
            .args(["check", "--rule", "6", "--staged", "--format", "json"])
            .output()
            .unwrap();
        assert_eq!(fs::read(index).unwrap(), before);
        result
    };
    let reason = "The adapter mirrors the upstream dispatch gates.";
    let exempt = fixture.run(
        "exempt",
        &["6", "--file", "src/adapter.rs", "--reason", reason],
    );
    assert!(exempt.status.success(), "{exempt:?}");
    git(&["config", "diff.relative", "true"]);
    git(&["add", "src/adapter.rs"]);
    git(&["add", "-N", "boring.lock"]);
    let intent = check();
    assert_eq!(intent.status.code(), Some(1), "{intent:?}");
    let findings: Vec<Value> = serde_json::from_slice(&intent.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["path"], "src/adapter.rs");
    assert_eq!(findings[0]["rule_number"], 6);
    assert_eq!(findings[0]["line"], 4);
    assert_eq!(findings[0]["severity"], "review");
    assert!(findings[0]["exemption_reason"].is_null());

    let valid = fixture.read("boring.lock");
    fixture.write("boring.lock", "");
    git(&["add", "boring.lock"]);
    fixture.write("boring.lock", valid);
    let empty = check();
    assert_eq!(empty.status.code(), Some(2), "{empty:?}");
    assert!(empty.stdout.is_empty());

    // The lock still applies after it stops appearing in the staged diff.
    git(&["add", "boring.lock"]);
    git(&["commit", "--no-gpg-sign", "-qm", "Record adapter exemption"]);
    fixture.write("boring.lock", "invalid worktree lock");
    let source = fixture.read("src/adapter.rs");
    fixture.write(
        "src/adapter.rs",
        format!("// Dispatch a pending request.\n{source}"),
    );
    git(&["add", "src/adapter.rs"]);
    let committed = check();
    assert!(committed.status.success(), "{committed:?}");
    let findings: Vec<Value> = serde_json::from_slice(&committed.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["severity"], "exempt");
    assert_eq!(findings[0]["exemption_reason"], reason);
}
