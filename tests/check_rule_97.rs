mod test_support_for_cli;

use std::fs;
use test_support_for_cli::Fixture;

const CONFIG: &str = ".cargo/config.toml";
const SCRIPT: &str = "scripts/cargo_runner.py";
const CHECK: &[&str] = &["--rule", "97"];

fn init(project: &Fixture, args: &[&str], status: i32) {
    let output = project.run("init", args);
    assert_eq!(output.status.code(), Some(status), "{output:?}");
}

#[test]
fn check_is_read_only_and_initialization_is_idempotent() {
    let project = Fixture::from_project("store");
    let rows = project.check_json(CHECK, 1);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["path"], ".");
    assert!(rows[0]["remedy"].as_str().unwrap().contains("boring init"));
    assert!(!project.path().join(CONFIG).exists());
    assert!(!project.path().join(SCRIPT).exists());
    init(&project, &[], 0);
    assert!(project.check_json(CHECK, 0).is_empty());
    let script = project.read(SCRIPT);
    let config = project.read(CONFIG);
    let repeated = project.run("init", CHECK);
    assert!(repeated.status.success());
    assert!(String::from_utf8_lossy(&repeated.stdout).contains("Files created: 0"));
    assert_eq!(project.read(SCRIPT), script);
    assert_eq!(project.read(CONFIG), config);
    project.write(CONFIG, format!("{config}\n[build]\njobs = 2\n"));
    fs::remove_file(project.path().join(SCRIPT)).unwrap();
    init(&project, CHECK, 0);
    assert_eq!(project.read(SCRIPT), script);
    assert!(project.read(CONFIG).contains("jobs = 2"));
    assert!(project.check_json(CHECK, 0).is_empty());
}

#[test]
fn unrelated_repositories_and_unsupported_rules_do_not_create_files() {
    let project = Fixture::empty("no-sqlx");
    init(&project, &[], 0);
    assert!(project.check_json(CHECK, 0).is_empty());
    let project = Fixture::from_project("store");
    init(&project, &["--rule", "72"], 2);
    assert_eq!(
        project
            .run("check", &["--rule", "97", "--staged"])
            .status
            .code(),
        Some(2)
    );
    assert!(!project.path().join(CONFIG).exists());
    project.write(
        "db/Cargo.toml",
        "[package]\nname='store'\nversion='0.1.0'\n",
    );
    init(&project, CHECK, 0);
    assert!(!project.path().join(SCRIPT).exists());
}

#[test]
fn conflicts_preserve_both_files_and_custom_runners_can_be_exempted() {
    // A conflict on either side prevents installation of the other artifact.
    for (path, other) in [
        (CONFIG, SCRIPT),
        (".cargo/config", SCRIPT),
        (SCRIPT, CONFIG),
    ] {
        let project = Fixture::from_project("store");
        fs::create_dir(project.path().join(path).parent().unwrap()).unwrap();
        let custom = "[target.'cfg(unix)']\nrunner = 'my-runner'\n";
        project.write(path, custom);
        init(&project, &[], 1);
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
        init(&project, &[], 0);
        assert!(!project.path().join(other).exists());
    }
}

#[test]
fn runner_drift_and_target_overrides_are_visible_without_repairs() {
    let project = Fixture::from_project("store");
    init(&project, CHECK, 0);
    let original = project.read(SCRIPT);
    project.write(SCRIPT, format!("{original}# edited\n"));
    assert_eq!(project.check_json(CHECK, 1).len(), 1);
    init(&project, CHECK, 1);
    assert!(project.read(SCRIPT).ends_with("# edited\n"));
    project.write(SCRIPT, original);
    project.write(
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
    let project = Fixture::from_project("store");
    let outside = tempfile::tempdir().unwrap();
    symlink(outside.path(), project.path().join("scripts")).unwrap();
    init(&project, CHECK, 1);
    assert!(!outside.path().join("cargo_runner.py").exists());
    fs::remove_file(project.path().join("scripts")).unwrap();
    init(&project, CHECK, 0);
    fs::set_permissions(
        project.path().join(SCRIPT),
        fs::Permissions::from_mode(0o644),
    )
    .unwrap();
    assert_eq!(project.check_json(CHECK, 1).len(), 1);
    init(&project, CHECK, 1);
    fs::remove_file(project.path().join(SCRIPT)).unwrap();
    symlink(outside.path().join("missing"), project.path().join(SCRIPT)).unwrap();
    init(&project, CHECK, 1);
    assert!(!outside.path().join("missing").exists());
}

#[cfg(unix)]
fn run_workspace(project: &Fixture, extra: &[(&str, &str)], ok: bool) -> String {
    use std::process::Command;
    let root = project.path();
    let log = root.join("podman.log");
    fs::write(&log, "").unwrap();
    let path = std::env::join_paths(
        std::iter::once(root.join("tools"))
            .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
    )
    .unwrap();
    let output = Command::new("cargo")
        .args(["test", "--offline", "--workspace"])
        .current_dir(root)
        .env("PATH", path)
        .env("PODMAN_LOG", &log)
        .env_remove("BORING_TEST_DATABASE_URL")
        .env_remove("CARGO_TARGET_DIR")
        .env("DATABASE_URL", "unchanged")
        .envs(extra.iter().copied())
        .output()
        .unwrap();
    assert_eq!(output.status.success(), ok, "{output:?}");
    fs::read_to_string(log).unwrap()
}

#[cfg(unix)]
#[test]
fn workspace_runs_only_provision_for_database_targets_and_release_on_errors() {
    let project = Fixture::from_project("store");
    init(&project, &[], 0);
    let lifecycle = "run\nexec\nport\nrm\n";
    assert_eq!(run_workspace(&project, &[], true), lifecycle);
    assert_eq!(
        run_workspace(&project, &[("FORCE_FAILURE", "1")], false),
        lifecycle
    );
    assert_eq!(
        run_workspace(&project, &[("INVALID_ADDRESS", "1")], false),
        lifecycle
    );
    assert_eq!(
        run_workspace(&project, &[("CLEANUP_STATUS", "1")], false),
        lifecycle
    );
    assert_eq!(
        run_workspace(
            &project,
            &[("BORING_TEST_DATABASE_URL", "isolated-ci")],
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
    let project = Fixture::from_project("store");
    init(&project, CHECK, 0);
    let root = project.path();
    fs::create_dir(root.join("deps")).unwrap();
    project.write("deps/job.d", "db/tests/migrations/main.rs:\n");
    project.write(
        "deps/job",
        "#!/bin/sh\n[ \"$1\" = 'test name' ] || exit 12\nexit 37\n",
    );
    fs::set_permissions(root.join("deps/job"), fs::Permissions::from_mode(0o755)).unwrap();
    let path = std::env::join_paths(
        std::iter::once(root.join("tools"))
            .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
    )
    .unwrap();
    let output = Command::new(root.join(SCRIPT))
        .args(["deps/job", "test name"])
        .current_dir(root)
        .env("PATH", path)
        .env_remove("BORING_TEST_DATABASE_URL")
        .env("PODMAN_LOG", root.join("podman.log"))
        .env("CLEANUP_STATUS", "9")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(37), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("cleanup failed"));
}
