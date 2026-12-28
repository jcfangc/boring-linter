pub mod cli;

use cli::Fixture;
use std::fs;

const PODMAN_LOG_ENV: &str = "PODMAN_LOG";
const BORING_TEST_DATABASE_URL: &str = "BORING_TEST_DATABASE_URL";
const CARGO_CONFIG: &str = ".cargo/config";
const CASE_NO_SQLX: &str = "no-sqlx";
const CASE_STORE: &str = "store";
const CLEANUP_STATUS: &str = "CLEANUP_STATUS";
const CUSTOM_RUNNER_CONFIG: &str = "[target.'cfg(unix)']\nrunner = 'my-runner'\n";
const DATABASE_URL: &str = "DATABASE_URL";
const DB_CARGO_TOML: &str = "db/Cargo.toml";
const DB_TESTS_MIGRATIONS_MAIN_RS: &str = "db/tests/migrations/main.rs:\n";
const DEPS: &str = "deps";
const DEPS_JOB: &str = "deps/job";
const DEPS_JOB_D: &str = "deps/job.d";
const FILTER_WITH_SPACE: &str = "test name";
const INIT: &str = "init";
const MISSING: &str = "missing";
const PACKAGE_MANIFEST: &str = "[package]\nname='store'\nversion='0.1.0'\n";
const PODMAN_LOG: &str = "podman.log";
const PODMAN_SEQUENCE: &str = "run\nexec\nport\nrm\n";
const RULE_72: &str = "72";
const CLEANUP_FAILURE_STATUS: &str = "9";
const SCRIPTS: &str = "scripts";
const TEST: &str = "test";
const TEST_EXECUTABLE: &str = "#!/bin/sh\n[ \"$1\" = 'test name' ] || exit 12\nexit 37\n";
const TOOLS: &str = "tools";
const UNCHANGED: &str = "unchanged";

const CONFIG: &str = ".cargo/config.toml";
const SCRIPT: &str = "scripts/cargo_runner.py";
const CHECK: &[&str] = &["--rule", "97"];

fn init(project: &Fixture, args: &[&str], status: i32) {
    let output = project.run(INIT, args);
    assert_eq!(output.status.code(), Some(status), "{output:?}");
}

// An existing custom artifact must prevent installation of its companion.
struct Conflict {
    path: &'static str,
    other: &'static str,
}
const INSTALL_CONFLICTS: &[Conflict] = &[
    Conflict {
        path: CONFIG,
        other: SCRIPT,
    },
    Conflict {
        path: CARGO_CONFIG,
        other: SCRIPT,
    },
    Conflict {
        path: SCRIPT,
        other: CONFIG,
    },
];

#[test]
fn check_is_read_only_and_initialization_is_idempotent() {
    let project = Fixture::from_project(CASE_STORE);
    let rows = project.check_json(CHECK, cli::FINDINGS);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["path"], ".");
    assert!(rows[0]["remedy"].as_str().unwrap().contains("boring init"));
    assert!(!project.path().join(CONFIG).exists());
    assert!(!project.path().join(SCRIPT).exists());
    init(&project, &[], cli::SUCCESS);
    assert!(project.check_json(CHECK, 0).is_empty());
    let script = project.read(SCRIPT);
    let config = project.read(CONFIG);
    let repeated = project.run(INIT, CHECK);
    assert!(repeated.status.success());
    assert!(String::from_utf8_lossy(&repeated.stdout).contains("Files created: 0"));
    assert_eq!(project.read(SCRIPT), script);
    assert_eq!(project.read(CONFIG), config);
    project.revise(CONFIG, format!("{config}\n[build]\njobs = 2\n"));
    fs::remove_file(project.path().join(SCRIPT)).unwrap();
    init(&project, CHECK, cli::SUCCESS);
    assert_eq!(project.read(SCRIPT), script);
    assert!(project.read(CONFIG).contains("jobs = 2"));
    assert!(project.check_json(CHECK, 0).is_empty());
}

#[test]
fn unrelated_repositories_and_unsupported_rules_do_not_create_files() {
    let project = Fixture::empty(CASE_NO_SQLX);
    init(&project, &[], cli::SUCCESS);
    assert!(project.check_json(CHECK, 0).is_empty());
    let project = Fixture::from_project(CASE_STORE);
    init(&project, &[cli::RULE_FLAG, RULE_72], cli::EXECUTION_ERROR);
    assert_eq!(
        project
            .run("check", &["--rule", "97", "--staged"])
            .status
            .code(),
        Some(2)
    );
    assert!(!project.path().join(CONFIG).exists());
    project.revise(DB_CARGO_TOML, PACKAGE_MANIFEST);
    init(&project, CHECK, cli::SUCCESS);
    assert!(!project.path().join(SCRIPT).exists());
}

#[test]
fn conflicts_preserve_both_files_and_custom_runners_can_be_exempted() {
    // A conflict on either side prevents installation of the other artifact.
    for &Conflict { path, other } in INSTALL_CONFLICTS {
        // Each conflict needs a clean project with neither generated artifact present.
        let project = Fixture::from_project(CASE_STORE);
        fs::create_dir(project.path().join(path).parent().unwrap()).unwrap();
        let custom = CUSTOM_RUNNER_CONFIG;
        project.create(path, custom);
        init(&project, &[], cli::FINDINGS);
        assert!(!project.path().join(other).exists());
        assert_eq!(project.read(path), custom);
        assert_eq!(project.check_json(CHECK, 1).len(), 1);
        assert!(
            project
                .run(
                    "exempt",
                    &[
                        "97",
                        "--repository",
                        "--reason",
                        "CI provides one disposable server per target."
                    ]
                )
                .status
                .success()
        );
        assert_eq!(project.check_json(CHECK, 0)[0]["severity"], "exempt");
        init(&project, &[], cli::SUCCESS);
        assert!(!project.path().join(other).exists());
    }
}

#[test]
fn runner_drift_and_target_overrides_are_visible_without_repairs() {
    let project = Fixture::from_project(CASE_STORE);
    init(&project, CHECK, cli::SUCCESS);
    let original = project.read(SCRIPT);
    project.revise(SCRIPT, format!("{original}# edited\n"));
    assert_eq!(project.check_json(CHECK, 1).len(), 1);
    init(&project, CHECK, cli::FINDINGS);
    assert!(project.read(SCRIPT).ends_with("# edited\n"));
    project.revise(SCRIPT, original);
    project.revise(
        CONFIG,
        format!(
            "{}\n[target.x86_64-unknown-linux-gnu]\nrunner='custom'\n",
            project.read(CONFIG)
        ),
    );
    assert_eq!(project.check_json(CHECK, 1).len(), 1);
}

#[cfg(unix)]
#[test]
fn symlinked_destinations_and_non_executable_scripts_are_not_replaced() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let project = Fixture::from_project(CASE_STORE);
    let outside = tempfile::tempdir().unwrap();
    symlink(outside.path(), project.path().join(SCRIPTS)).unwrap();
    init(&project, CHECK, cli::FINDINGS);
    assert!(!outside.path().join("cargo_runner.py").exists());
    fs::remove_file(project.path().join(SCRIPTS)).unwrap();
    init(&project, CHECK, cli::SUCCESS);
    fs::set_permissions(
        project.path().join(SCRIPT),
        fs::Permissions::from_mode(NON_EXECUTABLE_MODE),
    )
    .unwrap();
    assert_eq!(project.check_json(CHECK, 1).len(), 1);
    init(&project, CHECK, cli::FINDINGS);
    fs::remove_file(project.path().join(SCRIPT)).unwrap();
    symlink(outside.path().join(MISSING), project.path().join(SCRIPT)).unwrap();
    init(&project, CHECK, cli::FINDINGS);
    assert!(!outside.path().join("missing").exists());
}

#[cfg(unix)]
const NON_EXECUTABLE_MODE: u32 = 0o644;

// One environment override selects a failure or an existing CI database.
struct Override<'a> {
    key: &'a str,
    value: &'a str,
}

fn run_workspace(project: &Fixture, extra: &Option<Override<'_>>, ok: bool) -> String {
    use std::process::Command;
    let root = project.path();
    // Each run owns a fresh log, including repeated runs of the same workspace.
    let log = tempfile::NamedTempFile::new_in(root).unwrap();
    let path = std::env::join_paths(std::iter::once(root.join(TOOLS)).chain(
        std::env::split_paths(&std::env::var_os(cli::PATH_ENV).unwrap()),
    ))
    .unwrap();
    let output = {
        // Build a fresh command so overrides from a preceding scenario cannot persist.
        let mut cargo = Command::new(cli::CARGO);
        cargo
            .args([TEST, cli::OFFLINE_FLAG, cli::WORKSPACE_FLAG])
            .current_dir(root)
            .env(cli::PATH_ENV, path)
            .env(PODMAN_LOG_ENV, log.path())
            .env_remove(BORING_TEST_DATABASE_URL)
            .env_remove(cli::CARGO_TARGET_ENV)
            .env(DATABASE_URL, UNCHANGED);
        // Only the selected failure or CI scenario may override the isolated runner environment.
        if let Some(setting) = extra {
            // Apply the scenario after removing inherited database settings.
            cargo.env(setting.key, setting.value);
        }
        cargo.output().unwrap()
    }; // boring:reason[51] The last environment override must be applied before spawning Cargo. Only the captured output escapes.
    assert_eq!(output.status.success(), ok, "{output:?}");
    fs::read_to_string(log.path()).unwrap()
}

#[cfg(unix)]
#[test]
fn workspace_runs_only_provision_for_database_targets_and_release_on_errors() {
    let project = Fixture::from_project(CASE_STORE);
    init(&project, &[], cli::SUCCESS);
    let lifecycle = PODMAN_SEQUENCE;
    assert_eq!(run_workspace(&project, &None, true), lifecycle);
    assert_eq!(
        run_workspace(
            &project,
            &Some(Override {
                key: "FORCE_FAILURE",
                value: "1"
            }),
            false
        ),
        lifecycle
    );
    assert_eq!(
        run_workspace(
            &project,
            &Some(Override {
                key: "INVALID_ADDRESS",
                value: "1"
            }),
            false
        ),
        lifecycle
    );
    assert_eq!(
        run_workspace(
            &project,
            &Some(Override {
                key: "CLEANUP_STATUS",
                value: "1"
            }),
            false
        ),
        lifecycle
    );
    assert_eq!(
        run_workspace(
            &project,
            &Some(Override {
                key: "BORING_TEST_DATABASE_URL",
                value: "isolated-ci"
            }),
            true
        ),
        ""
    );
}

#[cfg(unix)]
#[test]
fn failed_cleanup_never_replaces_the_test_exit_status() {
    use std::os::unix::fs::PermissionsExt;
    use std::process::Command;
    let project = Fixture::from_project(CASE_STORE);
    init(&project, CHECK, cli::SUCCESS);
    let root = project.path();
    fs::create_dir(root.join(DEPS)).unwrap();
    project.create(DEPS_JOB_D, DB_TESTS_MIGRATIONS_MAIN_RS);
    project.create(DEPS_JOB, TEST_EXECUTABLE);
    fs::set_permissions(
        root.join(DEPS_JOB),
        fs::Permissions::from_mode(cli::EXECUTABLE_MODE),
    )
    .unwrap();
    let path = std::env::join_paths(std::iter::once(root.join(TOOLS)).chain(
        std::env::split_paths(&std::env::var_os(cli::PATH_ENV).unwrap()),
    ))
    .unwrap();
    let output = Command::new(root.join(SCRIPT))
        .args([DEPS_JOB, FILTER_WITH_SPACE])
        .current_dir(root)
        .env(cli::PATH_ENV, path)
        .env_remove(BORING_TEST_DATABASE_URL)
        .env(PODMAN_LOG_ENV, root.join(PODMAN_LOG))
        .env(CLEANUP_STATUS, CLEANUP_FAILURE_STATUS)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(37), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("cleanup failed"));
}
