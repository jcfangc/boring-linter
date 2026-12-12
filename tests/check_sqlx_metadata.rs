mod lab_for_cli;

use lab_for_cli::Fixture;
use serde_json::Value;
use std::process::Command;

#[test]
fn metadata_is_checked_at_the_cargo_workspace_root_and_must_be_tracked() {
    let fixture = Fixture::new("require-tracked-sqlx-metadata-at-workspace-root");
    for dir in [
        "project/member/src",
        "project/member/.sqlx",
        "project/.sqlx",
    ] {
        std::fs::create_dir_all(fixture.0.join(dir)).unwrap();
    }
    fixture.write(
        "project/Cargo.toml",
        "[workspace]\nmembers = ['member']\nresolver = '2'\n",
    );
    fixture.write(
        "project/member/Cargo.toml",
        "[package]\nname = 'member'\nversion = '0.1.0'\n",
    );
    fixture.write("project/member/src/lib.rs", "");
    fixture.write("project/member/.sqlx/query-wrong-location.json", "{}");
    fixture.write(".gitignore", "project/.sqlx/query-extra.json\n");
    fixture.write("project/.sqlx/query-a.json", "{}");
    fixture.write("project/.sqlx/query-extra.json", "{}");

    let add = |file: &str| {
        assert!(
            Command::new("git")
                .current_dir(&fixture.0)
                .args(["add", "-f", "--", file])
                .status()
                .unwrap()
                .success()
        );
    };
    let check = || {
        fixture.run(
            "check-sqlx-metadata",
            &["project/member/Cargo.toml", "--format", "json"],
        )
    };
    add("project/.sqlx/query-a.json");
    let result = check();
    assert_eq!(result.status.code(), Some(1), "{:?}", result.stderr);
    let data: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(data.len(), 1);
    assert_eq!(data[0]["rule"], "SQLX_OFFLINE_METADATA");
    assert_eq!(
        std::path::Path::new(data[0]["path"].as_str().unwrap()),
        std::path::Path::new("project/.sqlx/query-extra.json")
    );
    add("project/.sqlx/query-extra.json");
    let clean = check();
    assert_eq!(clean.status.code(), Some(0));
    assert_eq!(clean.stdout, b"[]\n");
}

#[test]
fn a_placeholder_is_not_query_metadata() {
    let fixture = Fixture::new("reject-sqlx-directory-with-only-placeholder");
    for dir in ["src", ".sqlx"] {
        std::fs::create_dir(fixture.0.join(dir)).unwrap();
    }
    fixture.write(
        "Cargo.toml",
        "[package]\nname = 'queries'\nversion = '0.1.0'\n",
    );
    fixture.write("src/lib.rs", "");
    fixture.write(".sqlx/.gitkeep", "");
    let result = fixture.run("check-sqlx-metadata", &["--format", "json"]);
    assert_eq!(result.status.code(), Some(1));
    let data: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(data[0]["path"], ".sqlx");
}

#[cfg(unix)]
fn project_for_native_sqlx_check(name: &str) -> Fixture {
    use std::os::unix::fs::PermissionsExt;
    let fixture = Fixture::new(name);
    for dir in ["src", ".sqlx", "bin"] {
        std::fs::create_dir(fixture.0.join(dir)).unwrap();
    }
    fixture.write(
        "Cargo.toml",
        "[package]\nname = 'queries'\nversion = '0.1.0'\n",
    );
    fixture.write("src/lib.rs", "");
    fixture.write(".sqlx/query-a.json", "{}");
    fixture.write(
        "bin/cargo",
        r#"#!/bin/sh
set -eu
case "$1" in
    locate-project)
        printf '{"root":"%s/Cargo.toml"}\n' "$PWD"
        ;;
    check)
        [ "${DATABASE_URL+x}" != x ]
        [ "$SQLX_OFFLINE" = true ]
        [ "$SQLX_OFFLINE_DIR" = "$PWD/.sqlx" ]
        [ "$2 $3 $4 $5" = '--locked --workspace --all-targets --target-dir' ]
        [ -d "$6" ]
        printf '%s\n' "$6" > offline-target
        [ "$7 $8" = '--features queries' ]
        exit "${TEST_SQLX_EXIT:-0}"
        ;;
    sqlx)
        [ "$DATABASE_URL" = 'test-only://temporary' ]
        [ "$SQLX_OFFLINE" = false ]
        printf '%s\n' "$@" > prepare-arguments
        printf 'unstructured output\n'
        printf '%s\n' "$DATABASE_URL" >&2
        exit "${TEST_SQLX_EXIT:-0}"
        ;;
    *)
        exit 127
        ;;
esac
"#,
    );
    let script = fixture.0.join("bin/cargo");
    std::fs::set_permissions(script, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert!(
        Command::new("git")
            .current_dir(&fixture.0)
            .args(["add", "--", ".sqlx"])
            .status()
            .unwrap()
            .success()
    );
    fixture
}

#[cfg(unix)]
fn run_native_prepare(
    fixture: &Fixture,
    test_database: bool,
    status: &str,
) -> std::process::Output {
    let current_path = std::env::var_os("PATH").unwrap();
    let paths = std::iter::once(fixture.0.join("bin")).chain(std::env::split_paths(&current_path));
    let mut command = lab_for_cli::cli();
    command
        .current_dir(&fixture.0)
        .args([
            "check-sqlx-metadata",
            "--prepare-check",
            "--features",
            "queries",
            "--no-default-features",
            "--format",
            "json",
        ])
        .env("PATH", std::env::join_paths(paths).unwrap())
        .env("DATABASE_URL", "not-the-explicit-test-database")
        .env("SQLX_OFFLINE", "true")
        .env("TEST_SQLX_EXIT", status);
    if test_database {
        command.env(
            "BORING_LINTER_SQLX_TEST_DATABASE_URL",
            "test-only://temporary",
        );
    } else {
        command.env_remove("BORING_LINTER_SQLX_TEST_DATABASE_URL");
    }
    command.output().unwrap()
}

#[cfg(unix)]
#[test]
fn native_prepare_uses_explicit_test_database_and_preserves_json_stdout() {
    let fixture = project_for_native_sqlx_check("run-prepare-check-with-selected-features");
    let output = run_native_prepare(&fixture, true, "0");
    assert_eq!(output.status.code(), Some(0), "{:?}", output.stderr);
    assert_eq!(output.stdout, b"[]\n");
    assert!(output.stderr.is_empty());
    assert_eq!(
        std::fs::read_to_string(fixture.0.join("prepare-arguments")).unwrap(),
        "sqlx\nprepare\n--check\n--workspace\n--no-dotenv\n--\n--all-targets\n--features\nqueries\n--no-default-features\n"
    );
}

#[cfg(unix)]
#[test]
fn native_prepare_does_not_use_an_ambient_database_url() {
    let fixture =
        project_for_native_sqlx_check("reject-prepare-check-without-explicit-test-database");
    let output = run_native_prepare(&fixture, false, "0");
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("BORING_LINTER_SQLX_TEST_DATABASE_URL")
    );
    assert!(!fixture.0.join("prepare-arguments").exists());
}

#[cfg(unix)]
#[test]
fn native_prepare_failure_does_not_leak_unstructured_output() {
    let fixture =
        project_for_native_sqlx_check("fail-prepare-check-without-leaking-connection-output");
    let output = run_native_prepare(&fixture, true, "1");
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("cargo sqlx prepare --check failed"));
    assert!(!stderr.contains("test-only://temporary"));
}

#[cfg(unix)]
fn run_native_offline(fixture: &Fixture, status: &str) -> std::process::Output {
    let current_path = std::env::var_os("PATH").unwrap();
    let paths = std::iter::once(fixture.0.join("bin")).chain(std::env::split_paths(&current_path));
    lab_for_cli::cli()
        .current_dir(&fixture.0)
        .args([
            "check-sqlx-metadata",
            "--offline-check",
            "--features",
            "queries",
            "--format",
            "json",
        ])
        .env("PATH", std::env::join_paths(paths).unwrap())
        .env("DATABASE_URL", "not-the-offline-database")
        .env("SQLX_OFFLINE", "false")
        .env("SQLX_OFFLINE_DIR", "not-the-workspace-metadata")
        .env("TEST_SQLX_EXIT", status)
        .output()
        .unwrap()
}

#[cfg(unix)]
#[test]
fn native_offline_check_uses_a_fresh_target_directory() {
    let fixture = project_for_native_sqlx_check("run-sqlx-offline-check-with-fresh-target");
    let output = run_native_offline(&fixture, "0");
    assert_eq!(output.status.code(), Some(0), "{:?}", output.stderr);
    assert_eq!(output.stdout, b"[]\n");
    let directory = std::fs::read_to_string(fixture.0.join("offline-target")).unwrap();
    assert!(!std::path::Path::new(directory.trim_end()).exists());
}

#[cfg(unix)]
#[test]
fn native_offline_check_cleans_target_after_cargo_failure() {
    let fixture = project_for_native_sqlx_check("remove-sqlx-offline-target-after-cargo-failure");
    let output = run_native_offline(&fixture, "1");
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("Cargo check in SQLx offline mode failed")
    );
    let directory = std::fs::read_to_string(fixture.0.join("offline-target")).unwrap();
    assert!(!std::path::Path::new(directory.trim_end()).exists());
}
