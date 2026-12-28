pub mod cli;

use cli::Fixture;
use serde_json::Value;

const CASE_STATIC_AND_FILE_PAIRING: &str = "static-and-file-pairing";
const FN_FIND: &str = "fn find() {}\n";
const REASON_COMPATIBILITY_FIXTURE_MUST_PRESERVE_BOTH_SQL_FORMS: &str =
    "Compatibility fixture must preserve both SQL forms.";
const RULE_73: &str = "73";
const SRC_DATABASES_QUERY_APPLES_BAD_RS: &str = "src/databases/query/apples/bad.rs";

fn check(project: &Fixture, args: &[&str], status: i32) -> Vec<Value> {
    let output = project.run(
        cli::CHECK,
        &[
            args,
            &[cli::RULE_FLAG, RULE_73, cli::FORMAT_FLAG, cli::JSON],
        ]
        .concat(),
    );
    assert_eq!(output.status.code(), Some(status), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn static_queries_require_actual_same_stem_companions() {
    let project = Fixture::from_project(CASE_STATIC_AND_FILE_PAIRING);
    let rows = check(&project, &[], cli::FINDINGS);
    const PATH_SEPARATOR: char = '/';
    // boring:reason[24] Keep duplicate file locations in the assertion diff when one source has multiple unmatched queries.
    let sites: Vec<_> = rows
        .iter()
        .map(|row| {
            // Compare the basename because the operation directory is shared by all these inputs.
            cli::location(
                row[cli::PATH_KEY]
                    .as_str()
                    .unwrap()
                    .rsplit(PATH_SEPARATOR)
                    .next()
                    .unwrap(),
                row[cli::LINE_KEY].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        sites,
        [
            cli::location("bad.rs", 2),
            cli::location("bad.rs", 3),
            cli::location("missing.rs", 2),
            cli::location("orphan.sql", 1)
        ],
        "{rows:?}"
    );
    let rows = check(
        &project,
        &[SRC_DATABASES_QUERY_APPLES_BAD_RS],
        cli::FINDINGS,
    );
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["line"], 3);
    let output = project.run(
        cli::EXEMPT,
        &[
            RULE_73,
            cli::FILE_FLAG,
            SRC_DATABASES_QUERY_APPLES_BAD_RS,
            cli::REASON_FLAG,
            REASON_COMPATIBILITY_FIXTURE_MUST_PRESERVE_BOTH_SQL_FORMS,
        ],
    );
    assert!(output.status.success(), "{output:?}");
    let rows = check(&project, &[], cli::FINDINGS);
    assert_eq!(
        rows.iter()
            .filter(|row| row["severity"] == "exempt")
            .count(),
        2
    );
}

#[test]
fn staged_inline_sql_uses_the_index_and_local_reason() {
    let project = Fixture::from_project(CASE_STATIC_AND_FILE_PAIRING);
    let path = SRC_DATABASES_QUERY_APPLES_BAD_RS;
    let staged = std::process::Command::new(cli::GIT)
        .current_dir(project.path())
        .args([cli::GIT_ADD, path])
        .output()
        .unwrap();
    assert!(staged.status.success(), "{staged:?}");
    project.revise(path, FN_FIND);
    let rows = check(&project, &[cli::STAGED_FLAG], cli::FINDINGS);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0]["path"], path);
    assert_eq!(rows[0]["line"], 3);
}
