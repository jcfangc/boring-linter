mod test_support_for_cli;

use serde_json::Value;
use std::process::{Command, Output};
use test_support_for_cli::{Fixture, cli};

const INITIAL: &str = "migrations/0001_create.sql";
const UP: &str = "migrations/0002_weight.up.sql";
const NESTED: &str = "crates/orchard/migrations/0001_create.sql";

fn git(project: &Fixture, args: &[&str]) -> String {
    let result = Command::new("git")
        .current_dir(project.path())
        .args(args)
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    String::from_utf8(result.stdout).unwrap().trim().to_owned()
}

fn commit(project: &Fixture, message: &str) -> String {
    git(
        project,
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "-m",
            message,
        ],
    );
    git(project, &["rev-parse", "HEAD"])
}

fn fixture() -> Fixture {
    Fixture::from_project("frozen-migrations-and-fixtures")
}

fn freeze(project: &Fixture) -> String {
    git(project, &["add", "."]);
    let base = commit(project, "Freeze initial migrations");
    git(project, &["branch", "-M", "main"]);
    base
}

fn rows(output: Output, status: i32) -> Vec<Value> {
    assert_eq!(output.status.code(), Some(status), "{output:?}");
    let rows: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert!(rows.iter().all(|row| row["rule_number"] == 80), "{rows:?}");
    rows
}

fn check(project: &Fixture, args: &[&str], status: i32) -> Vec<Value> {
    rows(
        project.run(
            "check",
            &[args, &["--rule", "80", "--format", "json"]].concat(),
        ),
        status,
    )
}

fn paths(rows: &[Value]) -> Vec<&str> {
    rows.iter()
        .map(|row| row["path"].as_str().unwrap())
        .collect()
}

#[test]
fn frozen_migrations_are_immutable_and_new_ones_can_be_appended() {
    let project = fixture();
    assert!(check(&project, &[], 0).is_empty());
    let base = freeze(&project);
    git(&project, &["switch", "-c", "feature"]);
    assert!(check(&project, &[], 0).is_empty());

    project.write(
        "migrations/20261223143000_new.sql",
        "CREATE TABLE purchases(id bigint);\n",
    );
    project.write(
        "crates/orchard/migrations/20261223143000_new.sql",
        "SELECT 1;\n",
    );
    project.write("migrations/README.md", "Updated documentation.\n");
    project.write(
        "tests/projects/fixture/migrations/0001_create.sql",
        "SELECT 2;\n",
    );
    project.write("docs/migrations/example.sql", "SELECT 2;\n");
    project.write(
        "src/databases/mutation/migrations/create.sql",
        "SELECT 2;\n",
    );
    assert!(check(&project, &[], 0).is_empty());

    project.write(
        INITIAL,
        format!("{}-- Changed comment\n", project.read(INITIAL)),
    );
    std::fs::remove_file(project.path().join(UP)).unwrap();
    std::fs::rename(
        project.path().join(NESTED),
        project
            .path()
            .join("crates/orchard/migrations/0001_renamed.sql"),
    )
    .unwrap();
    let expected = [NESTED, INITIAL, UP];
    let found = check(&project, &[], 1);
    assert_eq!(paths(&found), expected, "{found:?}");
    git(&project, &["add", "-A"]);
    assert_eq!(paths(&check(&project, &["--staged"], 1)), expected);
    commit(&project, "Changed frozen files");
    // The entire index is compared with the base, including committed branch changes.
    assert_eq!(paths(&check(&project, &["--staged"], 1)), expected);
    let default = project.run("check", &["--staged", "--format", "json"]);
    assert_eq!(paths(&rows(default, 1)), expected);
    assert_eq!(
        paths(&check(&project, &["--migration-base", &base], 1)),
        expected
    );
    assert!(check(&project, &["--migration-base", "HEAD"], 0).is_empty());

    let saved = project.run(
        "exempt",
        &[
            "80",
            "--file",
            UP,
            "--reason",
            "An intentional migration history transition is handled by the project.",
        ],
    );
    assert!(saved.status.success(), "{saved:?}");
    assert!(
        check(&project, &["--staged"], 1)
            .iter()
            .all(|row| row["severity"] == "review")
    );
    git(&project, &["add", "boring.lock"]);
    let findings = check(&project, &["--staged"], 1);
    assert_eq!(
        findings
            .iter()
            .filter(|row| row["severity"] == "exempt")
            .count(),
        1
    );
}

#[test]
fn baseline_selection_requires_real_git_evidence() {
    let project = fixture();
    git(&project, &["add", "."]);
    let base = commit(&project, "First migrations");
    git(&project, &["branch", "-M", "trunk"]);
    let found = check(&project, &[], 1);
    assert_eq!(paths(&found), ["."]);
    assert!(check(&project, &["--migration-base", &base], 0).is_empty());
    assert_eq!(
        project
            .run("check", &["--rule", "80", "--migration-base", "missing"])
            .status
            .code(),
        Some(2)
    );
    assert_eq!(
        project
            .run("check", &["--rule", "80", INITIAL])
            .status
            .code(),
        Some(2)
    );

    git(&project, &["branch", "-M", "main"]);
    git(&project, &["update-ref", "refs/remotes/origin/main", &base]);
    project.write(INITIAL, "SELECT 2;\n");
    git(&project, &["add", INITIAL]);
    commit(&project, "Changed local main");
    assert_eq!(paths(&check(&project, &[], 1)), [INITIAL]);
    assert!(check(&project, &["--migration-base", "refs/heads/main"], 0).is_empty());
}

#[test]
fn missing_baseline_does_not_hide_removal_of_the_entire_migration_set() {
    let project = fixture();
    freeze(&project);
    git(&project, &["switch", "-c", "feature"]);
    git(&project, &["branch", "-D", "main"]);
    git(
        &project,
        &["rm", "-r", "migrations", "crates/orchard/migrations"],
    );

    let output = project.run("check", &["--staged", "--format", "json"]);
    assert_eq!(paths(&rows(output, 1)), ["."]);

    let output = project.run("check", &["--format", "json"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    let history: Vec<_> = findings
        .into_iter()
        .filter(|row| row["rule_number"] == 80)
        .collect();
    assert_eq!(paths(&history), ["."]);
}

#[test]
fn raw_worktree_bytes_and_alternate_index_are_independent() {
    let project = fixture();
    freeze(&project);
    git(&project, &["switch", "-c", "feature"]);
    project.use_crlf(INITIAL);
    assert_eq!(paths(&check(&project, &[], 1)), [INITIAL]);
    assert!(check(&project, &["--staged"], 0).is_empty());
    git(&project, &["add", INITIAL]);
    assert!(check(&project, &["--staged"], 0).is_empty());
    assert_eq!(paths(&check(&project, &[], 1)), [INITIAL]);

    // Preserve native Git's relative alternate index behavior from a subdirectory.
    std::fs::copy(
        project.path().join(".git/index"),
        project.path().join("alternate-index"),
    )
    .unwrap();
    project.write(INITIAL, "SELECT 2;\n");
    let result = Command::new("git")
        .current_dir(project.path())
        .env("GIT_INDEX_FILE", "alternate-index")
        .args(["add", INITIAL])
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    let output = cli()
        .current_dir(project.path().join("migrations"))
        .env("GIT_INDEX_FILE", "alternate-index")
        .args(["check", "--staged", "--rule", "80", "--format", "json"])
        .output()
        .unwrap();
    assert_eq!(paths(&rows(output, 1)), [INITIAL]);
    assert!(check(&project, &["--staged"], 0).is_empty());

    // Removing the index entry and adding it only with -N cannot preserve history.
    project.write(INITIAL, "CREATE TABLE apples(id bigint);\n");
    git(&project, &["rm", "--cached", INITIAL]);
    git(&project, &["add", "-N", INITIAL]);
    assert_eq!(paths(&check(&project, &[], 1)), [INITIAL]);
    assert_eq!(paths(&check(&project, &["--staged"], 1)), [INITIAL]);
}
