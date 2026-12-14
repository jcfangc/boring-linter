use std::process::Command;

mod test_support_for_cli;

use serde_json::Value;
use test_support_for_cli::{Fixture, cli};

#[test]
fn git_worktree_scope_filters_before_decoding() {
    let fixture = Fixture::new("git-source-scope");
    let git = |args: &[&str]| {
        let result = Command::new("git")
            .current_dir(&fixture.0)
            .args(args)
            .output()
            .unwrap();
        assert!(result.status.success(), "{:?}", result.stderr);
    };
    fixture.write(".gitignore", "ignored.rs\ntracked.py\n");
    fixture.write("tracked.py", "# short\n");
    git(&["add", "-f", "tracked.py"]);
    fixture.write("fresh.rs", "// short\n");
    fixture.write("ignored.rs", [0xff]);
    let mut script = vec![0xff, 0xfe];
    script.extend(
        "# comment\r\n"
            .repeat(300)
            .encode_utf16()
            .flat_map(u16::to_le_bytes),
    );
    fixture.write("script.ps1", script);
    fixture.write(".git/private.py", [0xff]);

    let result = fixture.run_nesting_check(&["--format", "json"]);
    assert_eq!(result.status.code(), Some(0));
    assert_eq!(result.stdout, b"[]\n");
    let excluded = fixture.run_nesting_check(&[
        "script.ps1",
        "ignored.rs",
        ".git/private.py",
        "--format",
        "json",
    ]);
    assert_eq!(excluded.status.code(), Some(0));
    assert_eq!(excluded.stdout, b"[]\n");

    fixture.write(
        "tracked.py",
        "if a:\n    if b:\n        if c:\n            pass\n",
    );
    fixture.write("fresh.rs", "fn run() { if a { if b { if c {} } } }\n");
    let result = fixture.run_nesting_check(&["--format", "json"]);
    assert_eq!(result.status.code(), Some(1));
    let data: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(
        data.iter()
            .map(|item| item["path"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["fresh.rs", "tracked.py"]
    );
    assert!(data.iter().all(|item| item["rule"] == "NESTING_DEPTH"));

    fixture.write("zz-invalid.py", [0xff]);
    let result = fixture.run_nesting_check(&["--format", "json"]);
    assert_eq!(result.status.code(), Some(2));
    assert!(result.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(stderr.contains("zz-invalid.py") && stderr.contains("UTF-8"));
}

#[test]
fn absent_tracked_source_below_a_replaced_directory_is_out_of_scope() {
    let fixture = Fixture::new("replaced-dir");
    std::fs::create_dir(fixture.0.join("src")).unwrap();
    fixture.write("src/gone.rs", "// original\n");
    assert!(
        Command::new("git")
            .current_dir(&fixture.0)
            .args(["add", "src/gone.rs"])
            .status()
            .unwrap()
            .success()
    );
    std::fs::remove_file(fixture.0.join("src/gone.rs")).unwrap();
    std::fs::remove_dir(fixture.0.join("src")).unwrap();
    fixture.write("src", "ordinary replacement\n");
    let result = fixture.run_nesting_check(&["--format", "json"]);
    assert_eq!(result.status.code(), Some(0));
    assert_eq!(result.stdout, b"[]\n");
}

#[cfg(unix)]
#[test]
fn incomplete_git_scan_fails_without_blocking_an_explicit_selection() {
    use std::os::unix::fs::PermissionsExt;
    let fixture = Fixture::new("incomplete-scan");
    fixture.write("selected.rs", "// short\n");
    for directory in ["tracked", "untracked"] {
        std::fs::create_dir(fixture.0.join(directory)).unwrap();
        fixture.write(
            &format!("{directory}/hidden.rs"),
            "fn run() { if a { if b { if c {} } } }\n",
        );
    }
    assert!(
        Command::new("git")
            .current_dir(&fixture.0)
            .args(["add", "tracked"])
            .status()
            .unwrap()
            .success()
    );
    let lock = |directory: &str| {
        std::fs::set_permissions(
            fixture.0.join(directory),
            std::fs::Permissions::from_mode(0o000),
        )
        .unwrap();
    };
    lock("untracked");
    let cannot_read = std::fs::read_dir(fixture.0.join("untracked")).is_err();
    let default = fixture.run_nesting_check(&["--format", "json"]);
    lock("tracked");
    let selected = fixture.run_nesting_check(&["selected.rs", "--format", "json"]);
    for directory in ["tracked", "untracked"] {
        std::fs::set_permissions(
            fixture.0.join(directory),
            std::fs::Permissions::from_mode(0o700),
        )
        .unwrap();
    }
    if cannot_read {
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
    let fixture = Fixture::new("replaced-symlink");
    std::fs::create_dir(fixture.0.join("src")).unwrap();
    fixture.write("src/gone.rs", "// original\n");
    assert!(
        Command::new("git")
            .current_dir(&fixture.0)
            .args(["add", "src/gone.rs"])
            .status()
            .unwrap()
            .success()
    );
    std::fs::remove_file(fixture.0.join("src/gone.rs")).unwrap();
    std::fs::remove_dir(fixture.0.join("src")).unwrap();

    fixture.write(".gitignore", "private/\n");
    std::fs::create_dir(fixture.0.join("private")).unwrap();
    fixture.write("private/gone.rs", [0xff]);
    symlink("private", fixture.0.join("src")).unwrap();
    std::fs::set_permissions(
        fixture.0.join("private"),
        std::fs::Permissions::from_mode(0o000),
    )
    .unwrap();
    let result = fixture.run_nesting_check(&["--format", "json"]);
    std::fs::set_permissions(
        fixture.0.join("private"),
        std::fs::Permissions::from_mode(0o700),
    )
    .unwrap();
    assert_eq!(result.status.code(), Some(0));
    assert_eq!(result.stdout, b"[]\n");
}

#[test]
fn long_config_unions_batches_and_ignores_internal_git_tracing() {
    let fixture = Fixture::new("batch-config");
    let files: Vec<String> = (0..180)
        .map(|index| format!("{index:04}-{}.rs", "a".repeat(170)))
        .collect();
    for path in &files {
        fixture.write(path, "// short\n");
    }
    fixture.write(&files[0], "fn run() { if a { if b { if c {} } } }\n");
    fixture.write(
        files.last().unwrap(),
        "fn run() { if a { if b { if c {} } } }\n",
    );
    fixture.write("outside.rs", [0xff]);
    fixture.write(
        "check.json",
        serde_json::to_vec(&serde_json::json!({"files": files})).unwrap(),
    );

    let result = cli()
        .current_dir(&fixture.0)
        .env("GIT_TRACE", "1")
        .args([
            "check",
            "--rule",
            "6",
            "--config",
            "check.json",
            "--format",
            "json",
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
    let fixture = Fixture::new("ignore-explicit-link-to-ordinary-source");
    fixture.write("real.rs", "fn run() { if a { if b { if c {} } } }\n");
    fixture.write(".gitignore", "alias.rs\n");
    std::os::unix::fs::symlink("real.rs", fixture.0.join("alias.rs")).unwrap();

    let linked = fixture.run_nesting_check(&["alias.rs", "--format", "json"]);
    assert_eq!(linked.status.code(), Some(0), "{:?}", linked);
    assert_eq!(linked.stdout, b"[]\n");

    let ordinary = fixture.run_nesting_check(&["./real.rs", "--format", "json"]);
    assert_eq!(ordinary.status.code(), Some(1), "{:?}", ordinary);
    let findings: Vec<Value> = serde_json::from_slice(&ordinary.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["path"], "real.rs");
}

#[cfg(unix)]
#[test]
fn configured_link_ancestor_does_not_read_invalid_utf8_target() {
    let fixture = Fixture::new("ignore-configured-source-beneath-link-ancestor");
    std::fs::create_dir(fixture.0.join("real")).unwrap();
    fixture.write("real/invalid.rs", [0xff]);
    std::os::unix::fs::symlink("real", fixture.0.join("linked")).unwrap();
    fixture.write("config.json", r#"{"files":["linked/./invalid.rs"]}"#);

    let result = fixture.run_nesting_check(&["--config", "config.json", "--format", "json"]);
    assert_eq!(result.status.code(), Some(0), "{:?}", result);
    assert_eq!(result.stdout, b"[]\n");
}
