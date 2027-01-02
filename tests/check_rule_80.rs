pub mod cli;

use cli::{Fixture, command};
use serde_json::Value;
use std::process::{Command, Output};

const STAGE_ALL: &str = "-A";
const BRANCH: &str = "branch";
const CASE_FROZEN_MIGRATIONS_AND_FIXTURES: &str = "frozen-migrations-and-fixtures";
const CHANGED_FROZEN_FILES: &str = "Changed frozen files";
const CHANGED_LOCAL_MAIN: &str = "Changed local main";
const COMMIT: &str = "commit";
const CRATES_ORCHARD_MIGRATIONS: &str = "crates/orchard/migrations";
const CRATES_ORCHARD_MIGRATIONS_0001_RENAMED_SQL: &str =
    "crates/orchard/migrations/0001_renamed.sql";
const CRATES_ORCHARD_MIGRATIONS_20261223143000_NEW_SQL: &str =
    "crates/orchard/migrations/20261223143000_new.sql";
const CREATE_TABLE_APPLES_ID_BIGINT: &str = "CREATE TABLE apples(id bigint);\n";
const CREATE_TABLE_PURCHASES_ID_BIGINT: &str = "CREATE TABLE purchases(id bigint);\n";
const DELETE_BRANCH: &str = "-D";
const DOCS_MIGRATIONS_EXAMPLE_SQL: &str = "docs/migrations/example.sql";
const FEATURE: &str = "feature";
const FIRST_MIGRATIONS: &str = "First migrations";
const FREEZE_INITIAL_MIGRATIONS: &str = "Freeze initial migrations";
const GIT_CONFIG_OPTION: &str = "-c";
const GIT_INDEX: &str = ".git/index";
const HEAD: &str = "HEAD";
const INTENT_TO_ADD: &str = "-N";
const RENAME_BRANCH: &str = "-M";
const MAIN: &str = "main";
const MESSAGE_FLAG: &str = "-m";
const MIGRATIONS: &str = "migrations";
const MIGRATIONS_20261223143000_NEW_SQL: &str = "migrations/20261223143000_new.sql";
const MIGRATIONS_README_MD: &str = "migrations/README.md";
const ORIGINAL_QUERY: &str = "SELECT 1;\n";
const REMOVE_RECURSIVELY: &str = "-r";
const REASON_AN_INTENTIONAL_MIGRATION_HISTORY_TRANSITION_IS_HANDLED: &str =
    "An intentional migration history transition is handled by the project.";
const REFS_REMOTES_ORIGIN_MAIN: &str = "refs/remotes/origin/main";
const REVISED_QUERY: &str = "SELECT 2;\n";
const REV_PARSE: &str = "rev-parse";
const RULE_80: &str = "80";
const SRC_DATABASES_MUTATION_MIGRATIONS_CREATE_SQL: &str =
    "src/databases/mutation/migrations/create.sql";
const SWITCH: &str = "switch";
const TESTS_PROJECTS_FIXTURE_MIGRATIONS_0001_CREATE_SQL: &str =
    "tests/projects/fixture/migrations/0001_create.sql";
const TRUNK: &str = "trunk";
const UPDATED_DOCUMENTATION: &str = "Updated documentation.\n";
const UPDATE_REF: &str = "update-ref";
const USER_EMAIL_FIXTURE_EXAMPLE_INVALID: &str = "user.email=fixture@example.invalid";
const USER_NAME_FIXTURE: &str = "user.name=Fixture";

const INITIAL: &str = "migrations/0001_create.sql";
const UP: &str = "migrations/0002_weight.up.sql";
const NESTED: &str = "crates/orchard/migrations/0001_create.sql";

fn git(project: &Fixture, args: &[&str]) -> String {
    let result = Command::new(cli::GIT)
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
            GIT_CONFIG_OPTION,
            USER_NAME_FIXTURE,
            GIT_CONFIG_OPTION,
            USER_EMAIL_FIXTURE_EXAMPLE_INVALID,
            COMMIT,
            MESSAGE_FLAG,
            message,
        ],
    );
    git(project, &[REV_PARSE, HEAD])
}

fn fixture() -> Fixture {
    Fixture::from_project(CASE_FROZEN_MIGRATIONS_AND_FIXTURES)
}

fn freeze(project: &Fixture) -> String {
    git(project, &[cli::GIT_ADD, cli::ROOT]);
    let base = commit(project, FREEZE_INITIAL_MIGRATIONS);
    git(project, &[BRANCH, RENAME_BRANCH, MAIN]);
    base
}

fn rows(output: &Output, status: i32) -> Vec<Value> {
    assert_eq!(output.status.code(), Some(status), "{output:?}");
    let rows: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert!(rows.iter().all(|row| row["rule_number"] == 80), "{rows:?}");
    rows
}

fn check(project: &Fixture, args: &[&str], status: i32) -> Vec<Value> {
    rows(
        &project.run(
            cli::CHECK,
            &[
                args,
                &[cli::RULE_FLAG, RULE_80, cli::FORMAT_FLAG, cli::JSON],
            ]
            .concat(),
        ),
        status,
    )
}

fn paths(rows: &[Value]) -> Vec<&str> {
    // boring:reason[24] Keep the entire ordered list for comparing removed, renamed and changed migrations.
    rows.iter()
        .map(|row| row[cli::PATH_KEY].as_str().unwrap())
        .collect()
}

const CHECKED_RULE: u64 = 80;

#[test]
fn frozen_migrations_are_immutable_and_new_ones_can_be_appended() {
    let project = fixture();
    assert!(check(&project, &[], 0).is_empty());
    let base = freeze(&project);
    git(&project, &[SWITCH, GIT_CONFIG_OPTION, FEATURE]);
    assert!(check(&project, &[], 0).is_empty());

    // Appending migrations or editing documentation must preserve frozen history.
    project.create(
        MIGRATIONS_20261223143000_NEW_SQL,
        CREATE_TABLE_PURCHASES_ID_BIGINT,
    );
    project.create(
        CRATES_ORCHARD_MIGRATIONS_20261223143000_NEW_SQL,
        ORIGINAL_QUERY,
    );
    project.revise(MIGRATIONS_README_MD, UPDATED_DOCUMENTATION);
    project.revise(
        TESTS_PROJECTS_FIXTURE_MIGRATIONS_0001_CREATE_SQL,
        REVISED_QUERY,
    );
    project.revise(DOCS_MIGRATIONS_EXAMPLE_SQL, REVISED_QUERY);
    project.revise(SRC_DATABASES_MUTATION_MIGRATIONS_CREATE_SQL, REVISED_QUERY);
    assert!(check(&project, &[], 0).is_empty());

    // Change bytes, delete a file and rename another to distinguish all three violations.
    project.revise(
        INITIAL,
        format!("{}-- Changed comment\n", project.read(INITIAL)),
    );
    std::fs::remove_file(project.path().join(UP)).unwrap();
    project
        .move_new(NESTED, CRATES_ORCHARD_MIGRATIONS_0001_RENAMED_SQL)
        .unwrap();
    let expected = [NESTED, INITIAL, UP];
    let found = check(&project, &[], cli::FINDINGS);
    assert_eq!(paths(&found), expected, "{found:?}");
    git(&project, &[cli::GIT_ADD, STAGE_ALL]);
    assert_eq!(paths(&check(&project, &["--staged"], 1)), expected);
    commit(&project, CHANGED_FROZEN_FILES);
    // The entire index is compared with the base, including committed branch changes.
    assert_eq!(paths(&check(&project, &["--staged"], 1)), expected);
    let default = project.run(cli::CHECK, &[cli::STAGED_FLAG, cli::FORMAT_FLAG, cli::JSON]);
    assert_eq!(paths(&rows(&default, 1)), expected);
    assert_eq!(
        paths(&check(&project, &["--migration-base", &base], 1)),
        expected
    );
    assert!(check(&project, &["--migration-base", "HEAD"], 0).is_empty());

    // Authorize only the removed migration so the remaining edits still need review.
    let saved = project.run(
        cli::EXEMPT,
        &[
            RULE_80,
            cli::FILE_FLAG,
            UP,
            cli::REASON_FLAG,
            REASON_AN_INTENTIONAL_MIGRATION_HISTORY_TRANSITION_IS_HANDLED,
        ],
    );
    assert!(saved.status.success(), "{saved:?}");
    assert!(
        check(&project, &["--staged"], 1)
            .iter()
            .all(|row| row["severity"] == "review")
    );
    git(&project, &[cli::GIT_ADD, cli::LOCK_FILE]);
    let findings = check(&project, &[cli::STAGED_FLAG], cli::FINDINGS);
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
    git(&project, &[cli::GIT_ADD, cli::ROOT]);
    let base = commit(&project, FIRST_MIGRATIONS);
    git(&project, &[BRANCH, RENAME_BRANCH, TRUNK]);
    let found = check(&project, &[], cli::FINDINGS);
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

    // Advance local main while the remote reference still identifies the original baseline.
    git(&project, &[BRANCH, RENAME_BRANCH, MAIN]);
    git(&project, &[UPDATE_REF, REFS_REMOTES_ORIGIN_MAIN, &base]);
    project.revise(INITIAL, REVISED_QUERY);
    git(&project, &[cli::GIT_ADD, INITIAL]);
    commit(&project, CHANGED_LOCAL_MAIN);
    assert_eq!(paths(&check(&project, &[], 1)), [INITIAL]);
    assert!(check(&project, &["--migration-base", "refs/heads/main"], 0).is_empty());
}

#[test]
fn missing_baseline_does_not_hide_removal_of_the_entire_migration_set() {
    let project = fixture();
    freeze(&project);
    git(&project, &[SWITCH, GIT_CONFIG_OPTION, FEATURE]);
    git(&project, &[BRANCH, DELETE_BRANCH, MAIN]);
    git(
        &project,
        &[
            cli::GIT_REMOVE,
            REMOVE_RECURSIVELY,
            MIGRATIONS,
            CRATES_ORCHARD_MIGRATIONS,
        ],
    );

    // Even a staged deletion of the entire migration set needs a baseline.
    let output = project.run(cli::CHECK, &[cli::STAGED_FLAG, cli::FORMAT_FLAG, cli::JSON]);
    assert_eq!(paths(&rows(&output, 1)), ["."]);

    // The default worktree check must also report missing history at the repository root.
    let output = project.run(cli::CHECK, cli::JSON_OUTPUT);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    let history = findings
        .iter()
        .filter(|row| row[cli::RULE_NUMBER_KEY] == CHECKED_RULE);
    assert!(
        history
            .map(|row| row[cli::PATH_KEY].as_str().unwrap())
            .eq(["."]),
        "{findings:?}"
    );
}

#[test]
fn raw_worktree_bytes_and_alternate_index_are_independent() {
    let project = fixture();
    freeze(&project);
    git(&project, &[SWITCH, GIT_CONFIG_OPTION, FEATURE]);
    project.use_crlf(INITIAL);
    assert_eq!(paths(&check(&project, &[], 1)), [INITIAL]);
    assert!(check(&project, &["--staged"], 0).is_empty());
    git(&project, &[cli::GIT_ADD, INITIAL]);
    assert!(check(&project, &["--staged"], 0).is_empty());
    assert_eq!(paths(&check(&project, &[], 1)), [INITIAL]);

    // Preserve native Git's relative alternate index behavior from a subdirectory.
    std::io::copy(
        &mut std::fs::File::open(project.path().join(GIT_INDEX)).unwrap(),
        &mut std::fs::File::create_new(project.path().join(cli::ALTERNATE_INDEX)).unwrap(),
    )
    .unwrap();
    project.revise(INITIAL, REVISED_QUERY);
    let result = Command::new(cli::GIT)
        .current_dir(project.path())
        .env(cli::INDEX_ENV, cli::ALTERNATE_INDEX)
        .args([cli::GIT_ADD, INITIAL])
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    let output = command()
        .current_dir(project.path().join(MIGRATIONS))
        .env(cli::INDEX_ENV, cli::ALTERNATE_INDEX)
        .args([
            cli::CHECK,
            cli::STAGED_FLAG,
            cli::RULE_FLAG,
            RULE_80,
            cli::FORMAT_FLAG,
            cli::JSON,
        ])
        .output()
        .unwrap();
    assert_eq!(paths(&rows(&output, 1)), [INITIAL]);
    assert!(check(&project, &["--staged"], 0).is_empty());

    // Removing the index entry and adding it only with -N cannot preserve history.
    project.revise(INITIAL, CREATE_TABLE_APPLES_ID_BIGINT);
    git(&project, &[cli::GIT_REMOVE, cli::CACHED_FLAG, INITIAL]);
    git(&project, &[cli::GIT_ADD, INTENT_TO_ADD, INITIAL]);
    assert_eq!(paths(&check(&project, &[], 1)), [INITIAL]);
    assert_eq!(paths(&check(&project, &["--staged"], 1)), [INITIAL]);
}

#[test]
fn local_replacement_refs_cannot_redefine_a_frozen_commit() {
    const REPLACE: &str = "replace";
    let project = fixture();
    let base = freeze(&project);
    git(&project, &[SWITCH, GIT_CONFIG_OPTION, FEATURE]);
    project.revise(INITIAL, REVISED_QUERY);
    git(&project, &[cli::GIT_ADD, INITIAL]);
    let revision = commit(&project, CHANGED_FROZEN_FILES);
    git(&project, &[REPLACE, &base, &revision]);
    assert_eq!(paths(&check(&project, &[], 1)), [INITIAL]);
    assert_eq!(paths(&check(&project, &[cli::STAGED_FLAG], 1)), [INITIAL]);
}

#[test]
fn edits_across_hash_batches_and_a_deletion_keep_path_order() {
    const COUNT: usize = 60;
    const PADDING: usize = 160;
    const FILL: &str = "x";
    const FIRST: usize = 0;
    const MIDDLE: usize = COUNT / 2;
    const LAST: usize = COUNT - 1;
    let project = fixture();
    let suffix = FILL.repeat(PADDING);
    let path = |number: usize| format!("migrations/{number:04}_{suffix}.sql");
    // Exceed the hash command budget using filenames alone, independently of the temporary root length.
    (FIRST..COUNT).for_each(|number| project.create(&path(number), ORIGINAL_QUERY));
    freeze(&project);
    let first = path(FIRST);
    let middle = path(MIDDLE);
    let last = path(LAST);
    project.revise(&first, REVISED_QUERY);
    project.revise(&last, REVISED_QUERY);
    std::fs::remove_file(project.path().join(&middle)).unwrap();
    let findings = check(&project, &[], cli::FINDINGS);
    assert_eq!(paths(&findings), [first, middle, last]);
}

const TESTS_MEMBER: &str = "tests-member";
#[test]
fn member_named_tests_keeps_its_production_layout() {
    let project = Fixture::from_project(TESTS_MEMBER);
    project.stage(&[cli::ROOT]);
    const FROZEN_MEMBER: &str = "crates/tests/migrations/0001_create.sql";
    let base = freeze(&project);
    const ROOT_MANIFEST: &str = "Cargo.toml";
    const DROP_MEMBERS: &str = "[workspace]\nmembers = []\n";
    project.revise(ROOT_MANIFEST, DROP_MEMBERS);
    project.stage(&[ROOT_MANIFEST]);
    project.revise(FROZEN_MEMBER, REVISED_QUERY);
    const BASE_FLAG: &str = "--migration-base";
    assert_eq!(
        paths(&check(&project, &[BASE_FLAG, &base], cli::FINDINGS)),
        [FROZEN_MEMBER]
    );
    project.stage(&[FROZEN_MEMBER]);
    project.revise(FROZEN_MEMBER, CREATE_TABLE_APPLES_ID_BIGINT);
    assert_eq!(
        paths(&check(
            &project,
            &[BASE_FLAG, &base, cli::STAGED_FLAG],
            cli::FINDINGS
        )),
        [FROZEN_MEMBER]
    );
}
