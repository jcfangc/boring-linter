// boring:reason[110] Keep overlapping scopes and stale-lock behavior beside the shared precedence oracle for index and worktree scans.
pub mod cli;

use std::fs;

use cli::{Fixture, command};
use serde_json::Value;

const A_RS: &str = "a.rs";
const CASE_FINGERPRINT_INVALIDATES_BROADENED_EXEMPTION: &str =
    "fingerprint-invalidates-broadened-exemption";
const CASE_INTENT_ONLY_LOCK_IN_AN_ALTERNATE_INDEX: &str = "intent-only-lock-in-an-alternate-index";
const CASE_ISOLATE_REPEATED_PROJECT_RUNS: &str = "isolate-repeated-project-runs";
const CASE_REPOSITORY_REMINDER_REJECTS_AND_IGNORES_TAMPERED_FILE_SCOPE: &str =
    "repository-reminder-rejects-and-ignores-tampered-file-scope";
const CASE_SCOPED_EXEMPTIONS_PRIORITIZE_FILE_AND_NEAREST_DIRECTORY: &str =
    "scoped-exemptions-prioritize-file-and-nearest-directory";
const CASE_STAGE_LOCK_WITH_SOURCE_AND_IGNORE_UNSTAGED_LOCK_CHANGES: &str =
    "stage-lock-with-source-and-ignore-unstaged-lock-changes";
const COMMIT: &str = "commit";
const CONFIG: &str = "config";
const DIFF_RELATIVE: &str = "diff.relative";
const EMPTY: &str = "";
const EXERCISE_NESTED_BRANCHES_IN_A_FIXTURE: &str = "Exercise nested branches in a fixture.";
const FN_RUN: &str = "fn run() {}\n";
const GENERATED_SOURCES: &str = "Generated sources";
const GIT_CONFIG_OPTION: &str = "-c";
const IMPORTED_SOURCE: &str = "Imported source";
const INDEX_LOCK: &str = ":boring.lock";
const INTENT_TO_ADD: &str = "-N";
const INVALID_WORKTREE_LOCK: &str = "invalid worktree lock";
const NESTED: &str = "nested";
const OUTSIDE_RS: &str = "outside.rs";
const QUIET_COMMIT_MESSAGE: &str = "-qm";
const REASON_THE_ADAPTER_MIRRORS_THE_UPSTREAM_DISPATCH_GATES: &str =
    "The adapter mirrors the upstream dispatch gates.";
const RECORD_ADAPTER_EXEMPTION: &str = "Record adapter exemption";
const REPOSITORY_EXCEPTION: &str = "Repository exception";
const REVIEW_REQUIREMENTS_DOCUMENTED: &str = "Review requirements documented";
const RULE_1: &str = "1";
const RULE_6: &str = "6";
const SCOPE_KEY: &str = "scope";
const SHOW: &str = "show";
const SPECIFIC_API_ADAPTER: &str = "Specific API adapter";
const SRC_ADAPTER_RS: &str = "src/adapter.rs";
const SRC_BACKUP_LIB_RS: &str = "src_backup/lib.rs";
const SRC_DEEP: &str = "src/deep";
const SRC_DEEP_LIB_RS: &str = "src/deep/lib.rs";
const SRC_FILE_RS: &str = "src/file.rs";
const SRC_NESTED_RS: &str = "src/nested.rs";
const SRC_RS: &str = "src.rs";
const TRUE_TEXT: &str = "true";
const USER_EMAIL_FIXTURE_EXAMPLE_TEST: &str = "user.email=fixture@example.test";
const USER_NAME_FIXTURE: &str = "user.name=Fixture";

// Expected explanations distinguish inherited decisions from uncovered sibling paths.
struct Resolution {
    path: &'static str,
    reason: Option<&'static str>,
}
const RESOLUTIONS: &[Resolution] = &[
    Resolution {
        path: OUTSIDE_RS,
        reason: None,
    },
    Resolution {
        path: SRC_DEEP_LIB_RS,
        reason: Some(IMPORTED_SOURCE),
    },
    Resolution {
        path: SRC_FILE_RS,
        reason: Some(SPECIFIC_API_ADAPTER),
    },
    Resolution {
        path: SRC_BACKUP_LIB_RS,
        reason: None,
    },
];

#[test]
fn reopening_a_project_starts_with_its_original_source_and_no_exemptions() {
    let open = || Fixture::from_project(CASE_ISOLATE_REPEATED_PROJECT_RUNS);
    let first = open();
    let path = first.path().to_path_buf();
    let original = first.read(SRC_NESTED_RS);
    assert_eq!(first.run_nesting_check(&[]).status.code(), Some(1));
    let exemption = first.run(
        cli::EXEMPT,
        &[
            RULE_6,
            cli::FILE_FLAG,
            SRC_NESTED_RS,
            cli::REASON_FLAG,
            EXERCISE_NESTED_BRANCHES_IN_A_FIXTURE,
        ],
    );
    assert!(exemption.status.success(), "{exemption:?}");
    assert!(first.run_nesting_check(&[]).status.success());
    first.revise(SRC_NESTED_RS, FN_RUN);

    // Opening a second fixture must never import the first repository’s lock.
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
    let fixture =
        Fixture::from_project(CASE_SCOPED_EXEMPTIONS_PRIORITIZE_FILE_AND_NEAREST_DIRECTORY);
    let directory = fixture.path().to_path_buf();
    // Exercise each scope with its own path so a swapped selector cannot pass.
    for cli::Exemption { flag, path, reason } in [
        cli::Exemption {
            flag: cli::DIRECTORY_FLAG,
            path: cli::SOURCE_DIR,
            reason: GENERATED_SOURCES,
        },
        cli::Exemption {
            flag: cli::DIRECTORY_FLAG,
            path: SRC_DEEP,
            reason: IMPORTED_SOURCE,
        },
        cli::Exemption {
            flag: cli::FILE_FLAG,
            path: SRC_FILE_RS,
            reason: SPECIFIC_API_ADAPTER,
        },
    ] {
        // Record each scope separately so the ordering cannot hide an overwritten parent.
        let output = fixture.run(cli::EXEMPT, &[RULE_6, flag, path, cli::REASON_FLAG, reason]);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
    }
    let from_nested = command()
        .current_dir(directory.join(SRC_DEEP))
        .args([
            cli::CHECK,
            cli::RULE_FLAG,
            RULE_6,
            cli::FORMAT_FLAG,
            cli::JSON,
        ])
        .output()
        .unwrap();
    assert_eq!(from_nested.status.code(), Some(1), "{from_nested:?}");
    let findings: Vec<Value> = serde_json::from_slice(&from_nested.stdout).unwrap();
    // Verify that unrelated paths inherit no decision.
    for &Resolution { path, reason } in RESOLUTIONS {
        // Look up by path because specificity must be independent of report order.
        let item = findings
            .iter()
            .find(|finding| finding[cli::PATH_KEY] == path)
            .unwrap();
        assert_eq!(item["rule_number"], 6);
        assert_eq!(item["exemption_reason"].as_str(), reason);
    }
    fixture.run(
        cli::EXEMPT,
        &[
            RULE_6,
            cli::REPOSITORY_FLAG,
            cli::REASON_FLAG,
            REPOSITORY_EXCEPTION,
        ],
    );
    assert!(fixture.run("check-nesting", &[]).status.success());
    fs::remove_file(directory.join(cli::LOCK_FILE)).unwrap();
    assert_eq!(fixture.run_nesting_check(&[]).status.code(), Some(1));
    drop(fixture);
    assert!(!directory.exists());
}

#[test]
fn fingerprints_bind_scope_and_repository_rules_reject_file_exemptions() {
    let fixture = Fixture::from_project(CASE_FINGERPRINT_INVALIDATES_BROADENED_EXEMPTION);
    let invalid = fixture.run(
        cli::EXEMPT,
        &[
            cli::EXPLAIN,
            RULE_1,
            cli::FILE_FLAG,
            A_RS,
            cli::FORMAT_FLAG,
            cli::JSON,
        ],
    );
    assert!(invalid.status.success(), "{invalid:?}");
    let row: Value = serde_json::from_slice(&invalid.stdout).unwrap();
    assert_eq!(row[cli::CAN_EXEMPT], false);
    assert!(row[cli::FINGERPRINT_KEY].is_null());
    let digest = fixture.fingerprint(cli::NESTING_NUMBER, &[cli::FILE_FLAG, A_RS]);
    let fingerprint = digest.as_str();
    const INVALID: &[&[&str]] = &[
        &["1", "--file", "a.rs", "--reason", "Reviewer"],
        &["6", "--file", "../a.rs", "--reason", "Outside scope"],
        &["6", "--file", "./a.rs", "--reason", "Unnormalized scope"],
        &["6", "--reason", "Unspecified scope"],
    ];
    const BROAD_REASON: &str = "Too broad";
    let widened = [
        RULE_6,
        cli::REPOSITORY_FLAG,
        cli::REASON_FLAG,
        BROAD_REASON,
        cli::FINGERPRINT_FLAG,
        fingerprint,
    ];

    // A valid fingerprint cannot authorize a broader scope or an invalid path.
    for args in INVALID
        .iter()
        .copied()
        .chain(std::iter::once(widened.as_slice()))
    {
        // Every rejection must leave the repository without a lock.
        assert_eq!(
            fixture.run("exempt", args).status.code(),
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
    let saved = fs::read(fixture.path().join(cli::LOCK_FILE)).unwrap();
    {
        // Change only the scope, retaining the file fingerprint to isolate the mismatch.
        let mut records: Vec<Value> = serde_json::from_slice(&saved).unwrap();
        assert_eq!(records[0]["fingerprint"], fingerprint);
        records.first_mut().unwrap()[SCOPE_KEY] = serde_json::json!({"kind": "repository"});
        fixture.revise(cli::LOCK_FILE, serde_json::to_vec(&records).unwrap());
    } // boring:reason[51] The tampered record is needed only until its modified scope is serialized.
    let result = fixture.run_nesting_check(cli::JSON_OUTPUT);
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
    let fixture = Fixture::empty(CASE_REPOSITORY_REMINDER_REJECTS_AND_IGNORES_TAMPERED_FILE_SCOPE);
    let args = [
        RULE_1,
        cli::REPOSITORY_FLAG,
        cli::REASON_FLAG,
        REVIEW_REQUIREMENTS_DOCUMENTED,
    ];
    assert!(fixture.run("exempt", &args).status.success());
    let saved = fs::read(fixture.path().join(cli::LOCK_FILE)).unwrap();
    {
        // Simulate a manually narrowed repository decision without recalculating its digest.
        let mut records: Vec<Value> = serde_json::from_slice(&saved).unwrap();
        records.first_mut().unwrap()[SCOPE_KEY] =
            serde_json::json!({"kind": "file", "path": "a.rs"});
        fixture.revise(cli::LOCK_FILE, serde_json::to_vec(&records).unwrap());
    } // boring:reason[51] The tampered record is needed only until its modified scope is serialized.

    // A file-scoped record cannot authorize the repository reminder.
    let warning = fixture.run(cli::CHECK_REVIEW_WORKFLOW, cli::JSON_OUTPUT);
    assert_eq!(warning.status.code(), Some(1), "{warning:?}");
    let findings: Vec<Value> = serde_json::from_slice(&warning.stdout).unwrap();
    assert!(findings[0]["exemption_reason"].is_null());

    // Reapply the valid repository decision and verify that the old file entry cannot shadow it.
    assert!(fixture.run("exempt", &args).status.success());
    let repaired = fixture.run(cli::CHECK_REVIEW_WORKFLOW, cli::JSON_OUTPUT);
    assert!(repaired.status.success(), "{repaired:?}");
    let findings: Vec<Value> = serde_json::from_slice(&repaired.stdout).unwrap();
    assert_eq!(
        findings[0]["exemption_reason"],
        "Review requirements documented"
    );
}

#[test]
fn staged_check_uses_the_index_version_of_the_exemption() {
    let fixture =
        Fixture::from_project(CASE_STAGE_LOCK_WITH_SOURCE_AND_IGNORE_UNSTAGED_LOCK_CHANGES);
    let git_add = |path| {
        // Stage one path at a time to vary the lock and source snapshots independently.
        assert!(
            std::process::Command::new("git")
                .current_dir(fixture.path())
                .args(["add", path])
                .status()
                .unwrap()
                .success()
        );
    };
    git_add(SRC_RS);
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
    git_add(cli::LOCK_FILE);
    fixture.revise(cli::LOCK_FILE, INVALID_WORKTREE_LOCK);
    let staged = fixture.run_nesting_check(&[cli::STAGED_FLAG, cli::FORMAT_FLAG, cli::JSON]);
    assert!(staged.status.success(), "{staged:?}");
    let findings: Vec<Value> = serde_json::from_slice(&staged.stdout).unwrap();
    assert_eq!(findings[0]["exemption_reason"], "Staged adapter");
    assert_eq!(fixture.run_nesting_check(&[]).status.code(), Some(2));

    // A directory pathspec can return one descendant, but it is not the lock blob.
    let lock = fixture.path().join(cli::LOCK_FILE);
    let valid_lock = std::process::Command::new(cli::GIT)
        .current_dir(fixture.path())
        .args([SHOW, INDEX_LOCK])
        .output()
        .unwrap();
    assert!(valid_lock.status.success());
    fs::remove_file(&lock).unwrap();
    fs::create_dir(&lock).unwrap();
    std::io::Write::write_all(
        &mut fs::File::create_new(lock.join(NESTED)).unwrap(),
        &valid_lock.stdout,
    )
    .unwrap();
    git_add(cli::LOCK_FILE);
    let staged = fixture.run_nesting_check(&[cli::STAGED_FLAG, cli::FORMAT_FLAG, cli::JSON]);
    assert_eq!(staged.status.code(), Some(2), "{staged:?}");
    assert!(staged.stdout.is_empty());
}

#[test]
fn staged_lock_distinguishes_intent_to_add_from_an_empty_blob() {
    let fixture = Fixture::from_project(CASE_INTENT_ONLY_LOCK_IN_AN_ALTERNATE_INDEX);
    let git = |args: &[&str]| {
        // Route every Git operation through the same alternate index as the check.
        let result = std::process::Command::new(cli::GIT)
            .current_dir(fixture.path())
            .env(cli::INDEX_ENV, cli::ALTERNATE_INDEX)
            .args([
                GIT_CONFIG_OPTION,
                USER_NAME_FIXTURE,
                GIT_CONFIG_OPTION,
                USER_EMAIL_FIXTURE_EXAMPLE_TEST,
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(result.status.success(), "{result:?}");
    };
    let check = || {
        // Capture the exact index bytes to detect incidental updates by a read-only check.
        let index = fixture.path().join(cli::ALTERNATE_INDEX);
        let before = fs::read(&index).unwrap();
        let result = command()
            .current_dir(fixture.path().join(cli::SOURCE_DIR))
            .env(cli::INDEX_ENV, cli::ALTERNATE_INDEX)
            .args([
                cli::CHECK,
                cli::RULE_FLAG,
                RULE_6,
                cli::STAGED_FLAG,
                cli::FORMAT_FLAG,
                cli::JSON,
            ])
            .output()
            .unwrap();
        assert_eq!(fs::read(index).unwrap(), before);
        result
    };
    let reason = REASON_THE_ADAPTER_MIRRORS_THE_UPSTREAM_DISPATCH_GATES;
    let exempt = fixture.run(
        cli::EXEMPT,
        &[
            RULE_6,
            cli::FILE_FLAG,
            SRC_ADAPTER_RS,
            cli::REASON_FLAG,
            reason,
        ],
    );
    assert!(exempt.status.success(), "{exempt:?}");
    git(&[CONFIG, DIFF_RELATIVE, TRUE_TEXT]);
    git(&[cli::GIT_ADD, SRC_ADAPTER_RS]);
    git(&[cli::GIT_ADD, INTENT_TO_ADD, cli::LOCK_FILE]);
    let intent = check();
    assert_eq!(intent.status.code(), Some(1), "{intent:?}");
    let findings: Vec<Value> = serde_json::from_slice(&intent.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["path"], "src/adapter.rs");
    assert_eq!(findings[0]["rule_number"], 6);
    assert_eq!(findings[0]["line"], 4);
    assert_eq!(findings[0]["severity"], "review");
    assert!(findings[0]["exemption_reason"].is_null());

    // Stage an empty blob while keeping a valid working copy to test index precedence.
    let valid = fixture.read(cli::LOCK_FILE);
    fixture.revise(cli::LOCK_FILE, EMPTY);
    git(&[cli::GIT_ADD, cli::LOCK_FILE]);
    fixture.revise(cli::LOCK_FILE, valid);
    let empty = check();
    assert_eq!(empty.status.code(), Some(2), "{empty:?}");
    assert!(empty.stdout.is_empty());

    // The lock still applies after it stops appearing in the staged diff.
    git(&[cli::GIT_ADD, cli::LOCK_FILE]);
    git(&[
        COMMIT,
        cli::NO_GPG_SIGN_FLAG,
        QUIET_COMMIT_MESSAGE,
        RECORD_ADAPTER_EXEMPTION,
    ]);
    fixture.revise(cli::LOCK_FILE, INVALID_WORKTREE_LOCK);
    let source = fixture.read(SRC_ADAPTER_RS);
    fixture.revise(
        SRC_ADAPTER_RS,
        format!("// Dispatch a pending request.\n{source}"),
    );
    git(&[cli::GIT_ADD, SRC_ADAPTER_RS]);
    let committed = check();
    assert!(committed.status.success(), "{committed:?}");
    let findings: Vec<Value> = serde_json::from_slice(&committed.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["severity"], "exempt");
    assert_eq!(findings[0]["exemption_reason"], reason);
}

const LOCK_REASON: &str = "reason";

const CLI_ERROR: i32 = 2;

#[test]
fn the_catalog_has_no_location_or_pins_and_scoped_queries_do_not_write() {
    let project = Fixture::from_project(CASE_FINGERPRINT_INVALIDATES_BROADENED_EXEMPTION);
    // Removed catalog selectors and accidental writes on read commands fail during parsing.
    for args in [
        &[cli::FILE_FLAG, A_RS][..],
        &[cli::REPOSITORY_FLAG],
        &[cli::DIRECTORY_FLAG, SRC_RS],
    ] {
        // All three scope selectors now belong to exempt.
        assert_eq!(
            project.run(cli::LIST_RULES, args).status.code(),
            Some(CLI_ERROR)
        );
    }
    let old = project.run(
        cli::EXEMPT,
        &[
            cli::LIST_EXEMPTIONS,
            cli::FILE_FLAG,
            A_RS,
            cli::REASON_FLAG,
            REPOSITORY_EXCEPTION,
        ],
    );
    assert_eq!(old.status.code(), Some(CLI_ERROR));
    let catalog = project.run(cli::LIST_RULES, cli::JSON_OUTPUT);
    let all: Vec<Value> = serde_json::from_slice(&catalog.stdout).unwrap();
    assert!(
        all.iter()
            .all(|row| row.get(cli::FINGERPRINT_KEY).is_none())
    );
    let result = project.run(
        cli::EXEMPT,
        &[
            cli::LIST_EXEMPTIONS,
            cli::FILE_FLAG,
            A_RS,
            cli::FORMAT_FLAG,
            cli::JSON,
        ],
    );
    assert!(result.status.success(), "{result:?}");
    assert_eq!(result.stdout, b"[]\n");
    let info = project.run(
        cli::EXEMPT,
        &[
            cli::EXPLAIN,
            RULE_6,
            cli::FILE_FLAG,
            A_RS,
            cli::FORMAT_FLAG,
            cli::JSON,
        ],
    );
    assert!(info.status.success(), "{info:?}");
    let row: Value = serde_json::from_slice(&info.stdout).unwrap();
    assert!(row[cli::FINGERPRINT_KEY].is_string());
    assert!(row[cli::EFFECTIVE].is_null());
    assert!(!project.path().join(cli::LOCK_FILE).exists());
}

#[test]
fn list_and_explain_report_the_same_winning_scope_as_check() {
    let project =
        Fixture::from_project(CASE_SCOPED_EXEMPTIONS_PRIORITIZE_FILE_AND_NEAREST_DIRECTORY);
    assert!(
        project
            .run(
                cli::EXEMPT,
                &[
                    RULE_6,
                    cli::REPOSITORY_FLAG,
                    cli::REASON_FLAG,
                    REPOSITORY_EXCEPTION
                ]
            )
            .status
            .success()
    );
    assert!(
        project
            .run(
                cli::EXEMPT,
                &[
                    RULE_6,
                    cli::DIRECTORY_FLAG,
                    "src",
                    cli::REASON_FLAG,
                    IMPORTED_SOURCE
                ]
            )
            .status
            .success()
    );
    let same = project.read(cli::LOCK_FILE);
    let list = project.run(
        cli::EXEMPT,
        &[
            cli::LIST_EXEMPTIONS,
            cli::FILE_FLAG,
            SRC_FILE_RS,
            cli::FORMAT_FLAG,
            cli::JSON,
        ],
    );
    assert!(list.status.success(), "{list:?}");
    let rows: Vec<Value> = serde_json::from_slice(&list.stdout).unwrap();
    assert_eq!(rows.len(), 1);
    let info = project.run(
        cli::EXEMPT,
        &[
            cli::EXPLAIN,
            RULE_6,
            cli::FILE_FLAG,
            SRC_FILE_RS,
            cli::FORMAT_FLAG,
            cli::JSON,
        ],
    );
    assert!(info.status.success(), "{info:?}");
    let row: Value = serde_json::from_slice(&info.stdout).unwrap();
    assert_eq!(row[cli::EFFECTIVE], rows[0]);
    assert_eq!(row[cli::EFFECTIVE][LOCK_REASON], IMPORTED_SOURCE);
    assert_ne!(rows[0][cli::FINGERPRINT_KEY], row[cli::FINGERPRINT_KEY]);
    assert_eq!(same, project.read(cli::LOCK_FILE));
}
