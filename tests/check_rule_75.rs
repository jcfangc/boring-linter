pub mod cli;

use cli::Fixture;
use serde_json::Value;
use sha2::Digest;
use std::process::Command;

const CASE_TRACKED_EXACT_QUERY_METADATA: &str = "tracked-exact-query-metadata";
const ORCHARD_SRC_FIND_SQL: &str = "orchard/src/find.sql";
const ORCHARD_SRC_LIB_RS: &str = "orchard/src/lib.rs";
const ORIGINAL_QUERY: &str = "SELECT 1";
const REVISED_QUERY: &str = "SELECT 2";
const RULE_75: &str = "75";
const SQLX: &str = ".sqlx";
const SRC_FIND_SQL: &str = "src/find.sql";
const SRC_MISSING_SQL: &str = "src/missing.sql";

fn check(project: &Fixture, status: i32) -> Vec<Value> {
    let output = project.run(
        cli::CHECK,
        &[cli::RULE_FLAG, RULE_75, cli::FORMAT_FLAG, cli::JSON],
    );
    assert_eq!(output.status.code(), Some(status), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

fn git(project: &Fixture, args: &[&str]) {
    let result = Command::new(cli::GIT)
        .current_dir(project.path())
        .args(args)
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
}

const CHECKED_RULE: u64 = 75;

const MISSING_METADATA: &[u64] = &[2, 3, 6, 7];
const MISSING_QUERY_FILE: &[u64] = &[6];
const EDITED_SQL: &[u64] = &[2, 6];
const STALE_METADATA: &[u64] = &[3, 7];
#[test]
fn exact_query_hashes_require_current_tracked_metadata() {
    let project = Fixture::from_project(CASE_TRACKED_EXACT_QUERY_METADATA);
    let selected = check(&project, cli::FINDINGS);
    cli::assert_lines(&selected, MISSING_METADATA);
    project.assert_default_findings(&[], CHECKED_RULE, &selected);
    assert_eq!(
        project
            .run("check", &["--rule", "75", "--staged"])
            .status
            .code(),
        Some(2)
    );
    const INTENT: &str = "--intent-to-add";
    git(&project, &[cli::GIT_ADD, INTENT, SQLX]);
    cli::assert_lines(&check(&project, cli::FINDINGS), MISSING_METADATA);
    git(&project, &[cli::GIT_ADD, SQLX]);
    cli::assert_lines(&check(&project, cli::FINDINGS), MISSING_QUERY_FILE);
    project.revise(
        ORCHARD_SRC_LIB_RS,
        project
            .read(ORCHARD_SRC_LIB_RS)
            .replace(SRC_MISSING_SQL, SRC_FIND_SQL),
    );
    assert!(check(&project, 0).is_empty());
    let sql = project.read(ORCHARD_SRC_FIND_SQL);
    project.revise(ORCHARD_SRC_FIND_SQL, format!("{sql} "));
    cli::assert_lines(&check(&project, cli::FINDINGS), EDITED_SQL);
    project.revise(ORCHARD_SRC_FIND_SQL, sql);
    let digest = format!("{:x}", sha2::Sha256::digest(b"SELECT 1"));
    let metadata = format!(".sqlx/query-{digest}.json");
    let original = project.read(&metadata);
    project.revise(&metadata, original.replace(ORIGINAL_QUERY, REVISED_QUERY));
    cli::assert_lines(&check(&project, cli::FINDINGS), STALE_METADATA);
    project.revise(&metadata, [cli::INVALID_UTF8]);
    cli::assert_lines(&check(&project, cli::FINDINGS), STALE_METADATA);
    project.revise(&metadata, original);
    git(&project, &[cli::GIT_REMOVE, cli::CACHED_FLAG, &metadata]);
    cli::assert_lines(&check(&project, cli::FINDINGS), STALE_METADATA);
}
