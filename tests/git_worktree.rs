use std::process::Command;

pub mod cli;

use cli::{Fixture, command};
use serde_json::Value;

const ALIAS_RS: &str = "alias.rs";
const ALTERNATE_REAL_RS: &str = "./real.rs";
const CASE_BATCH_CONFIG: &str = "batch-config";
const CASE_FILTER_GIT_SCOPE_BEFORE_DECODING: &str = "filter-git-scope-before-decoding";
const CASE_IGNORE_CONFIGURED_SOURCE_BENEATH_LINK_ANCESTOR: &str =
    "ignore-configured-source-beneath-link-ancestor";
const CASE_IGNORE_EXPLICIT_LINK_TO_ORDINARY_SOURCE: &str =
    "ignore-explicit-link-to-ordinary-source";
const CASE_TRACKED_DIRECTORY_REPLACED_BY_FILE: &str = "tracked-directory-replaced-by-file";
const CASE_TRACKED_DIRECTORY_REPLACED_BY_SYMLINK: &str = "tracked-directory-replaced-by-symlink";
const CASE_UNREADABLE_DIRECTORIES_AND_EXPLICIT_SELECTION: &str =
    "unreadable-directories-and-explicit-selection";
const CHECK_JSON: &str = "check.json";
const COMMENT: &str = "# comment\r\n";
const CONFIG_JSON: &str = "config.json";
const DEEP_RUST: &str = "fn run() { if a { if b { if c {} } } }\n";
const ENABLED: &str = "1";
const FORCE_FLAG: &str = "-f";
const FRESH_RS: &str = "fresh.rs";
const GIT_PRIVATE_PY: &str = ".git/private.py";
const GIT_TRACE: &str = "GIT_TRACE";
const IGNORED_RS: &str = "ignored.rs";
const IGNORED_RS_TRACKED_PY: &str = "ignored.rs\ntracked.py\n";
const LINKED: &str = "linked";
const NESTED_PYTHON: &str = "if a:\n    if b:\n        if c:\n            pass\n";
const ORDINARY_REPLACEMENT: &str = "ordinary replacement\n";
const OUTSIDE_RS: &str = "outside.rs";
const PRIVATE: &str = "private";
const PRIVATE_GONE_RS: &str = "private/gone.rs";
const REAL: &str = "real";
const REAL_INVALID_RS: &str = "real/invalid.rs";
const REAL_RS: &str = "real.rs";
const SCRIPT_PS1: &str = "script.ps1";
const SELECTED_RS: &str = "selected.rs";
const SHORT: &str = "// short\n";
const SRC_GONE_RS: &str = "src/gone.rs";
const TRACKED: &str = "tracked";
const TRACKED_PY: &str = "tracked.py";
const UNTRACKED: &str = "untracked";
const NESTING_RULE: &str = "6";
const ZZ_INVALID_PY: &str = "zz-invalid.py";

const INACCESSIBLE: u32 = 0o000;
const OWNER_ONLY: u32 = 0o700;
const LONG_PATH_BATCH: std::ops::Range<usize> = 0..180;

#[test]
fn git_worktree_scope_filters_before_decoding() {
    let fixture = Fixture::from_project(CASE_FILTER_GIT_SCOPE_BEFORE_DECODING);
    let git = |args: &[&str]| {
        // Keep all index mutations local to this disposable repository.
        let result = Command::new(cli::GIT)
            .current_dir(fixture.path())
            .args(args)
            .output()
            .unwrap();
        assert!(result.status.success(), "{:?}", result.stderr);
    };
    fixture.create(cli::GIT_IGNORE, IGNORED_RS_TRACKED_PY);
    git(&[cli::GIT_ADD, FORCE_FLAG, TRACKED_PY]);
    fixture.create(IGNORED_RS, [cli::INVALID_UTF8]);
    const BOM: u16 = 0xfeff;
    let payload = COMMENT.repeat(cli::UTF16_COMMENT_REPETITIONS);
    // boring:reason[24] Write one complete non-source file with a real UTF-16 BOM and repeated comment bytes.
    let script: Vec<_> = std::iter::once(BOM)
        .chain(payload.encode_utf16())
        .flat_map(u16::to_le_bytes)
        .collect();
    fixture.create(SCRIPT_PS1, script);

    // Git metadata must never be decoded as project source.
    fixture.create(GIT_PRIVATE_PY, [cli::INVALID_UTF8]);

    // Neither discovery nor explicit selection may decode excluded files.
    let result = fixture.run_nesting_check(cli::JSON_OUTPUT);
    assert_eq!(result.status.code(), Some(0));
    assert_eq!(result.stdout, b"[]\n");
    let excluded = fixture.run_nesting_check(&[
        SCRIPT_PS1,
        IGNORED_RS,
        GIT_PRIVATE_PY,
        cli::FORMAT_FLAG,
        cli::JSON,
    ]);
    assert_eq!(excluded.status.code(), Some(0));
    assert_eq!(excluded.stdout, b"[]\n");

    // Tracked files override ignore patterns and fresh untracked sources remain visible.
    fixture.revise(TRACKED_PY, NESTED_PYTHON);
    fixture.revise(FRESH_RS, DEEP_RUST);
    let result = fixture.run_nesting_check(cli::JSON_OUTPUT);
    assert_eq!(result.status.code(), Some(1));
    let data: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(
        data.iter()
            .map(|item| item["path"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["fresh.rs", "tracked.py"]
    );
    assert!(data.iter().all(|item| item["rule"] == "NESTING_DEPTH"));

    // A later invalid source must invalidate the whole report, including prior findings.
    fixture.create(ZZ_INVALID_PY, [cli::INVALID_UTF8]);
    let result = fixture.run_nesting_check(cli::JSON_OUTPUT);
    assert_eq!(result.status.code(), Some(2));
    assert!(result.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(stderr.contains("zz-invalid.py") && stderr.contains("UTF-8"));
}

#[test]
fn absent_tracked_source_below_a_replaced_directory_is_out_of_scope() {
    let fixture = Fixture::from_project(CASE_TRACKED_DIRECTORY_REPLACED_BY_FILE);
    assert!(
        Command::new("git")
            .current_dir(fixture.path())
            .args(["add", "src/gone.rs"])
            .status()
            .unwrap()
            .success()
    );
    std::fs::remove_file(fixture.path().join(SRC_GONE_RS)).unwrap();
    std::fs::remove_dir(fixture.path().join(cli::SOURCE_DIR)).unwrap();
    fixture.create(cli::SOURCE_DIR, ORDINARY_REPLACEMENT);
    let result = fixture.run_nesting_check(cli::JSON_OUTPUT);
    assert_eq!(result.status.code(), Some(0));
    assert_eq!(result.stdout, b"[]\n");
}

#[cfg(unix)]
#[test]
fn incomplete_git_scan_fails_without_blocking_an_explicit_selection() {
    use std::os::unix::fs::PermissionsExt;
    let fixture = Fixture::from_project(CASE_UNREADABLE_DIRECTORIES_AND_EXPLICIT_SELECTION);
    assert!(
        Command::new("git")
            .current_dir(fixture.path())
            .args(["add", "tracked"])
            .status()
            .unwrap()
            .success()
    );
    let lock = |directory: &str| {
        // Revoke directory access without changing which entries Git tracks.
        std::fs::set_permissions(
            fixture.path().join(directory),
            std::fs::Permissions::from_mode(INACCESSIBLE),
        )
        .unwrap();
    };
    lock(UNTRACKED);
    let cannot_read = std::fs::read_dir(fixture.path().join(UNTRACKED)).is_err();
    let default = fixture.run_nesting_check(cli::JSON_OUTPUT);
    lock(TRACKED);
    let selected = fixture.run_nesting_check(&[SELECTED_RS, cli::FORMAT_FLAG, cli::JSON]);
    // Restore access before assertions so the temporary repository can always be removed.
    for directory in [TRACKED, UNTRACKED] {
        // Restore traversal as well as read access for recursive cleanup.
        std::fs::set_permissions(
            fixture.path().join(directory),
            std::fs::Permissions::from_mode(OWNER_ONLY),
        )
        .unwrap();
    }
    // Privileged users can still read mode-zero directories on some hosts.
    if cannot_read {
        // Report a discovery error rather than presenting an incomplete clean result.
        assert_eq!(default.status.code(), Some(2));
        assert!(default.stdout.is_empty());
        assert!(!default.stderr.is_empty());
    }
    assert_eq!(selected.status.code(), Some(0));
    assert_eq!(selected.stdout, b"[]\n");
}

#[cfg(unix)]
#[test]
fn replaced_tracked_directory_does_not_follow_symlink() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let fixture = Fixture::from_project(CASE_TRACKED_DIRECTORY_REPLACED_BY_SYMLINK);
    assert!(
        Command::new("git")
            .current_dir(fixture.path())
            .args(["add", "src/gone.rs"])
            .status()
            .unwrap()
            .success()
    );
    std::fs::remove_file(fixture.path().join(SRC_GONE_RS)).unwrap();
    std::fs::remove_dir(fixture.path().join(cli::SOURCE_DIR)).unwrap();

    // An explicitly selected file should not require access to a sibling subtree.
    std::fs::create_dir(fixture.path().join(PRIVATE)).unwrap();
    fixture.create(PRIVATE_GONE_RS, [cli::INVALID_UTF8]);
    symlink(PRIVATE, fixture.path().join(cli::SOURCE_DIR)).unwrap();
    std::fs::set_permissions(
        fixture.path().join(PRIVATE),
        std::fs::Permissions::from_mode(INACCESSIBLE),
    )
    .unwrap();
    let result = fixture.run_nesting_check(cli::JSON_OUTPUT);
    std::fs::set_permissions(
        fixture.path().join(PRIVATE),
        std::fs::Permissions::from_mode(OWNER_ONLY),
    )
    .unwrap();
    assert_eq!(result.status.code(), Some(0));
    assert_eq!(result.stdout, b"[]\n");
}

#[test]
fn long_config_unions_batches_and_ignores_internal_git_tracing() {
    let fixture = Fixture::empty(CASE_BATCH_CONFIG);
    // boring:reason[24] Reuse the bounded long-path list to populate the checkout, edit both endpoints and serialize the selector.
    let files: Vec<String> = LONG_PATH_BATCH
        .map(|index| format!("{index:04}-{}.rs", "a".repeat(170)))
        .collect();
    // Ensure every long selector refers to a real source before crossing argument batch limits.
    for path in &files {
        // Start below the threshold so only the edited endpoints can produce findings.
        fixture.create(path, SHORT);
    }
    fixture.revise(files.first().unwrap(), DEEP_RUST);
    fixture.revise(files.last().unwrap(), DEEP_RUST);
    fixture.create(OUTSIDE_RS, [cli::INVALID_UTF8]);
    fixture.create(
        CHECK_JSON,
        serde_json::to_vec(&serde_json::json!({"files": files})).unwrap(),
    );

    // Internal Git tracing must not contaminate the JSON output across batches.
    let result = command()
        .current_dir(fixture.path())
        .env(GIT_TRACE, ENABLED)
        .args([
            cli::CHECK,
            cli::RULE_FLAG,
            NESTING_RULE,
            cli::CONFIG_FLAG,
            CHECK_JSON,
            cli::FORMAT_FLAG,
            cli::JSON,
        ])
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(1));
    assert!(result.stderr.is_empty());
    let diagnostics: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(diagnostics.len(), 2);
    assert_eq!(diagnostics[0]["path"], files[0]);
    assert_eq!(diagnostics[1]["path"], *files.last().unwrap());
}

#[cfg(unix)]
#[test]
fn explicit_file_link_does_not_substitute_its_target() {
    let fixture = Fixture::from_project(CASE_IGNORE_EXPLICIT_LINK_TO_ORDINARY_SOURCE);
    std::os::unix::fs::symlink(REAL_RS, fixture.path().join(ALIAS_RS)).unwrap();

    // A named symlink must not import findings from its target.
    let linked = fixture.run_nesting_check(&[ALIAS_RS, cli::FORMAT_FLAG, cli::JSON]);
    assert_eq!(linked.status.code(), Some(0), "{:?}", linked);
    assert_eq!(linked.stdout, b"[]\n");

    // Selecting the target directly must still report its canonical source path.
    let ordinary = fixture.run_nesting_check(&[ALTERNATE_REAL_RS, cli::FORMAT_FLAG, cli::JSON]);
    assert_eq!(ordinary.status.code(), Some(1), "{:?}", ordinary);
    let findings: Vec<Value> = serde_json::from_slice(&ordinary.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["path"], "real.rs");
}

#[cfg(unix)]
#[test]
fn configured_link_ancestor_does_not_read_invalid_utf8_target() {
    let fixture = Fixture::from_project(CASE_IGNORE_CONFIGURED_SOURCE_BENEATH_LINK_ANCESTOR);
    std::fs::create_dir(fixture.path().join(REAL)).unwrap();
    fixture.create(REAL_INVALID_RS, [cli::INVALID_UTF8]);
    std::os::unix::fs::symlink(REAL, fixture.path().join(LINKED)).unwrap();

    // Configuration must respect the same ancestor link boundary as CLI selection.
    let result =
        fixture.run_nesting_check(&[cli::CONFIG_FLAG, CONFIG_JSON, cli::FORMAT_FLAG, cli::JSON]);
    assert_eq!(result.status.code(), Some(0), "{:?}", result);
    assert_eq!(result.stdout, b"[]\n");
}

#[test]
fn inherited_pathspec_modes_cannot_change_literal_selection() {
    const MODES: &[&str] = &[
        "GIT_GLOB_PATHSPECS",
        "GIT_NOGLOB_PATHSPECS",
        "GIT_ICASE_PATHSPECS",
        "GIT_LITERAL_PATHSPECS",
    ];
    const LITERAL: &str = "[x].rs";
    const OTHER: &str = "x.rs";
    const BOTH: &[&str] = &[LITERAL, OTHER];
    let fixture = Fixture::from_project(CASE_FILTER_GIT_SCOPE_BEFORE_DECODING);
    fixture.create(LITERAL, DEEP_RUST);
    fixture.create(OTHER, SHORT);
    fixture.stage(BOTH);
    // Exercise both discovery and the staged configuration lookup.
    for mode in MODES {
        // Literal brackets must select the same source in both snapshots.
        for extra in [None, Some(cli::STAGED_FLAG)] {
            // Restrict the environment override to the subprocess.
            let result = command()
                .current_dir(fixture.path())
                .env(mode, ENABLED)
                .args([
                    cli::CHECK,
                    cli::RULE_FLAG,
                    NESTING_RULE,
                    cli::FORMAT_FLAG,
                    cli::JSON,
                ])
                .args(extra)
                .arg(LITERAL)
                .output()
                .unwrap();
            assert_eq!(result.status.code(), Some(1), "{mode}: {result:?}");
            let rows: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0]["path"], LITERAL);
        }
    }
}
