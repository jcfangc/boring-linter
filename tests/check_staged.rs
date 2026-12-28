pub mod cli;

use cli::{Fixture, command};
use serde_json::Value;
use std::fs;
use std::process::Command;

const DOT_RELATIVE_ALTERNATIVE_RS: &str = "./alternative.rs";
const DOT_RELATIVE_EXAMPLE_PY: &str = "./example.py";
const ALTERNATIVE_RS: &str = "alternative.rs";
const CASE_CHECK_STAGED_REGULAR_BLOB_AND_IGNORE_STAGED_LINK: &str =
    "check-staged-regular-blob-and-ignore-staged-link";
const CASE_IGNORE_DELETED_SOURCE_AND_CHECK_STAGED_RENAME_DESTINATION: &str =
    "ignore-deleted-source-and-check-staged-rename-destination";
const CASE_IGNORE_UNSTAGED_SOURCE_AND_INTENT_ONLY_INDEX_ENTRY: &str =
    "ignore-unstaged-source-and-intent-only-index-entry";
const CASE_REJECT_INVALID_STAGED_SOURCE_WITH_NO_PARTIAL_REPORT: &str =
    "reject-invalid-staged-source-with-no-partial-report";
const CASE_REPORT_STAGED_PYTHON_DESPITE_CLEAN_WORKING_COPY: &str =
    "report-staged-python-despite-clean-working-copy";
const CASE_RESPECT_HOOK_ALTERNATE_INDEX_FROM_SUBDIRECTORY: &str =
    "respect-hook-alternate-index-from-subdirectory";
const COMMIT: &str = "commit";
const DELETED_RS: &str = "deleted.rs";
const DESTINATION_RS: &str = "destination.rs";
const EXAMPLE_PY: &str = "example.py";
const GIT_CONFIG_OPTION: &str = "-c";
const GIT_INDEX: &str = ".git/index";
const INITIAL_SOURCES: &str = "Initial sources";
const NESTED_DIRECTORY: &str = "nested";
const INTENT_RS: &str = "intent.rs";
const INTENT_TO_ADD: &str = "-N";
const LINK_RS: &str = "link.rs";
const MV: &str = "mv";
const ORDINARY_RS: &str = "ordinary.rs";
const QUIET_COMMIT_MESSAGE: &str = "-qm";
const REGULAR_RS: &str = "regular.rs";
const RENAMED_RS: &str = "renamed.rs";
const RULE_6: &str = "6";
const SHORT_RS: &str = "short.rs";
const TARGET_RS: &str = "target.rs";
const USER_EMAIL_FIXTURE_EXAMPLE_TEST: &str = "user.email=fixture@example.test";
const USER_NAME_FIXTURE: &str = "user.name=Fixture";
const PYTHON_ASSIGNMENT: &str = "value = 1\n";
const Z_PY: &str = "z.py";

const NESTED: &str = "fn run() { if a { if b { if c {} } } }\n";

fn git(fixture: &Fixture, args: &[&str]) {
    let output = Command::new(cli::GIT)
        .current_dir(fixture.path())
        .args([
            GIT_CONFIG_OPTION,
            USER_NAME_FIXTURE,
            GIT_CONFIG_OPTION,
            USER_EMAIL_FIXTURE_EXAMPLE_TEST,
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output);
}

#[test]
fn reports_staged_python_nesting_hidden_by_shallow_worktree() {
    let fixture = Fixture::from_project(CASE_REPORT_STAGED_PYTHON_DESPITE_CLEAN_WORKING_COPY);
    git(&fixture, &[cli::GIT_ADD, EXAMPLE_PY]);
    fixture.revise(EXAMPLE_PY, PYTHON_ASSIGNMENT);

    // A shallow worktree edit must not hide a nested staged implementation.
    let output = fixture.run_nesting_check(&[
        cli::STAGED_FLAG,
        DOT_RELATIVE_EXAMPLE_PY,
        cli::FORMAT_FLAG,
        cli::JSON,
    ]);
    assert_eq!(output.status.code(), Some(1), "{:?}", output);
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["rule"], "NESTING_DEPTH");
    let ordinary = fixture.run_nesting_check(&[EXAMPLE_PY, cli::FORMAT_FLAG, cli::JSON]);
    assert_eq!(ordinary.status.code(), Some(0));
}

#[test]
fn ignores_unstaged_edits_and_new_intent_only_files() {
    let fixture = Fixture::from_project(CASE_IGNORE_UNSTAGED_SOURCE_AND_INTENT_ONLY_INDEX_ENTRY);
    git(&fixture, &[cli::GIT_ADD, SHORT_RS]);
    fixture.revise(SHORT_RS, NESTED);
    fixture.create(INTENT_RS, NESTED);
    git(&fixture, &[cli::GIT_ADD, INTENT_TO_ADD, INTENT_RS]);

    // An intent-to-add path has no staged content to inspect.
    let output = fixture.run_nesting_check(&[cli::STAGED_FLAG, cli::FORMAT_FLAG, cli::JSON]);
    assert_eq!(output.status.code(), Some(0), "{:?}", output);
    assert_eq!(output.stdout, b"[]\n");
}

#[test]
fn ignores_staged_deletions_and_checks_rename_destination() {
    let fixture =
        Fixture::from_project(CASE_IGNORE_DELETED_SOURCE_AND_CHECK_STAGED_RENAME_DESTINATION);
    git(&fixture, &[cli::GIT_ADD, cli::ROOT]);
    git(
        &fixture,
        &[
            COMMIT,
            cli::NO_GPG_SIGN_FLAG,
            QUIET_COMMIT_MESSAGE,
            INITIAL_SOURCES,
        ],
    );
    git(&fixture, &[cli::GIT_REMOVE, DELETED_RS]);
    git(&fixture, &[MV, RENAMED_RS, DESTINATION_RS]);

    // Report only the rename destination after excluding deleted entries.
    let output = fixture.run_nesting_check(&[cli::STAGED_FLAG, cli::FORMAT_FLAG, cli::JSON]);
    assert_eq!(output.status.code(), Some(1), "{:?}", output);
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["path"], "destination.rs");
}

#[test]
fn reads_relative_alternate_index_without_touching_either_index() {
    let fixture = Fixture::from_project(CASE_RESPECT_HOOK_ALTERNATE_INDEX_FROM_SUBDIRECTORY);
    git(&fixture, &[cli::GIT_ADD, ORDINARY_RS]);
    let result = Command::new(cli::GIT)
        .current_dir(fixture.path().join(NESTED_DIRECTORY))
        .env(cli::INDEX_ENV, cli::ALTERNATE_INDEX)
        .args([cli::GIT_ADD, ALTERNATIVE_RS])
        .output()
        .unwrap();
    assert!(result.status.success(), "{:?}", result);
    let default_index = fs::read(fixture.path().join(GIT_INDEX)).unwrap();
    let alternate_index = fs::read(fixture.path().join(cli::ALTERNATE_INDEX)).unwrap();
    let result = command()
        .current_dir(fixture.path().join(NESTED_DIRECTORY))
        .env(cli::INDEX_ENV, cli::ALTERNATE_INDEX)
        .args([
            cli::CHECK,
            cli::RULE_FLAG,
            RULE_6,
            cli::STAGED_FLAG,
            DOT_RELATIVE_ALTERNATIVE_RS,
            cli::FORMAT_FLAG,
            cli::JSON,
        ])
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(1), "{:?}", result);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(findings[0]["path"], "nested/alternative.rs");
    assert_eq!(
        fs::read(fixture.path().join(".git/index")).unwrap(),
        default_index
    );
    assert_eq!(
        fs::read(fixture.path().join("alternate-index")).unwrap(),
        alternate_index
    );
}

#[test]
fn invalid_utf8_in_staged_blob_fails_without_partial_output() {
    let fixture = Fixture::from_project(CASE_REJECT_INVALID_STAGED_SOURCE_WITH_NO_PARTIAL_REPORT);
    fixture.create(Z_PY, [cli::INVALID_UTF8]);
    git(&fixture, &[cli::GIT_ADD, cli::ROOT]);
    fixture.revise(Z_PY, PYTHON_ASSIGNMENT);

    // A malformed staged blob must invalidate the entire JSON report.
    let output = fixture.run_nesting_check(&[cli::STAGED_FLAG, cli::FORMAT_FLAG, cli::JSON]);
    assert_eq!(output.status.code(), Some(2), "{:?}", output);
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("z.py"));
}

#[cfg(unix)]
#[test]
fn checks_index_mode_and_never_follows_the_worktree_link() {
    let fixture = Fixture::from_project(CASE_CHECK_STAGED_REGULAR_BLOB_AND_IGNORE_STAGED_LINK);
    fixture.create(TARGET_RS, [cli::INVALID_UTF8]);
    std::os::unix::fs::symlink(TARGET_RS, fixture.path().join(LINK_RS)).unwrap();
    git(&fixture, &[cli::GIT_ADD, REGULAR_RS, LINK_RS]);
    fs::remove_file(fixture.path().join(REGULAR_RS)).unwrap();
    std::os::unix::fs::symlink(TARGET_RS, fixture.path().join(REGULAR_RS)).unwrap();

    // The index mode determines which blobs count as regular source files.
    let output = fixture.run_nesting_check(&[cli::STAGED_FLAG, cli::FORMAT_FLAG, cli::JSON]);
    assert_eq!(output.status.code(), Some(1), "{:?}", output);
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["path"], "regular.rs");
}

#[test]
fn replacement_refs_cannot_hide_an_invalid_lock_or_changed_source() {
    const CASE: &str = "replace-refs-cannot-hide-index";
    const REPLACE: &str = "replace";
    const LOCK: &str = ":boring.lock";
    const VALID: &str = ":empty.json";
    const SOURCE: &str = ":changed.py";
    const CLEAN: &str = ":clean.py";
    const RESET: &str = "rm";
    const CACHED: &str = "--cached";
    const RULE: &str = "23";
    let fixture = Fixture::from_project(CASE);
    const INVALID: &str = "invalid.txt";
    // Install the invalid lock without replacing an existing fixture or modifying its source.
    std::io::copy(
        &mut std::fs::File::open(fixture.path().join(INVALID)).unwrap(),
        &mut std::fs::File::create_new(fixture.path().join(cli::LOCK_FILE)).unwrap(),
    )
    .unwrap();
    git(&fixture, &[cli::GIT_ADD, cli::ROOT]);
    git(&fixture, &[REPLACE, LOCK, VALID]);
    git(&fixture, &[REPLACE, SOURCE, CLEAN]);
    let check = || {
        // Keep the staged source fixed while removing only the invalid lock.
        fixture.run(
            cli::CHECK,
            &[
                cli::STAGED_FLAG,
                cli::RULE_FLAG,
                RULE,
                cli::FORMAT_FLAG,
                cli::JSON,
            ],
        )
    };
    let invalid = check();
    assert_eq!(invalid.status.code(), Some(2), "{invalid:?}");
    assert!(invalid.stdout.is_empty());
    git(&fixture, &[RESET, CACHED, cli::LOCK_FILE]);
    let result = check();
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["path"], "changed.py");
}

#[test]
fn unresolved_source_cannot_be_reported_as_clean() {
    const CASE: &str = "unmerged-source";
    const OURS: &str = "version = 'ours'\n";
    const THEIRS: &str = "version = 'theirs'\n";
    const CURRENT: &[&str] = &["read-tree", "HEAD~1"];
    const MERGE: &[&str] = &["read-tree", "-i", "-m", "HEAD~2", "HEAD~1", "HEAD"];
    const OTHER: &str = "other.py";
    let fixture = Fixture::from_project(CASE);
    let commit = || {
        // Each tree differs at the same path so Git retains all three conflict stages.
        git(&fixture, &[cli::GIT_ADD, cli::ROOT]);
        git(
            &fixture,
            &[
                COMMIT,
                cli::NO_GPG_SIGN_FLAG,
                QUIET_COMMIT_MESSAGE,
                INITIAL_SOURCES,
            ],
        );
    };
    commit();
    fixture.revise(EXAMPLE_PY, OURS);
    commit();
    fixture.revise(EXAMPLE_PY, THEIRS);
    commit();
    git(&fixture, CURRENT);
    git(&fixture, MERGE);
    let check = |path: &str| {
        // Change only the selector while keeping the conflicted index intact.
        fixture.run_nesting_check(&[cli::STAGED_FLAG, path, cli::FORMAT_FLAG, cli::JSON])
    };
    assert!(check(OTHER).status.success());
    let result = check(EXAMPLE_PY);
    assert_eq!(result.status.code(), Some(2), "{result:?}");
    assert!(result.stdout.is_empty());
    assert!(String::from_utf8_lossy(&result.stderr).contains(EXAMPLE_PY));
}
