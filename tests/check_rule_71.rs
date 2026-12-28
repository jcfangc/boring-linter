pub mod cli;

use std::process::Command;

use cli::Fixture;
use serde_json::Value;

const CASE_COMBINE_OPERATION_SOURCES: &str = "combine-operation-sources";
const CASE_READ_RELATIONS_WITH_CTE_SCOPES: &str = "read-relations-with-cte-scopes";
const CASE_STAGED_USES_POSITIVE_RELATION_EVIDENCE: &str = "staged-uses-positive-relation-evidence";
const CASE_WRITE_TARGETS_IGNORE_INTERNAL_READS: &str = "write-targets-ignore-internal-reads";
const REASON_THIS_COMPATIBILITY_QUERY_READS_THE_VERSIONED_PURCHASE_RELATION: &str =
    "This compatibility query reads the versioned purchase relation.";
const RULE_71: &str = "71";
const SELECT_ID_FROM_APPLES: &str = "SELECT id FROM apples;\n";
const SRC_DATABASES_QUERY_APPLES_MISSING_SQL: &str = "src/databases/query/apples/missing.sql";
const SRC_DATABASES_QUERY_APPLES_PURCHASES_COMBINED_RS: &str =
    "src/databases/query/apples__purchases/combined.rs";
const SRC_DATABASES_QUERY_APPLES_PURCHASES_SELECTED_RS: &str =
    "src/databases/query/apples__purchases/selected.rs";

fn check(project: &Fixture, args: &[&str], status: i32) -> Vec<Value> {
    let result = project.run(
        cli::CHECK,
        &[
            args,
            &[cli::RULE_FLAG, RULE_71, cli::FORMAT_FLAG, cli::JSON],
        ]
        .concat(),
    );
    assert_eq!(result.status.code(), Some(status), "{result:?}");
    let rows: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert!(rows.iter().all(|row| row["rule_number"] == 71), "{rows:?}");
    rows
}

fn filenames(rows: &[Value]) -> Vec<&str> {
    // boring:reason[24] Retain the ordered paths for full signature mismatch diffs, including repeated files.
    rows.iter()
        .map(|row| row[cli::PATH_KEY].as_str().unwrap())
        .collect()
}

fn cause<'a>(rows: &'a [Value], suffix: &str) -> &'a str {
    rows.iter()
        .find(|row| row[cli::PATH_KEY].as_str().unwrap().ends_with(suffix))
        .unwrap_or_else(|| panic!("Missing {suffix}: {rows:?}"))[cli::CAUSE_KEY]
        .as_str()
        .unwrap()
}

#[test]
fn read_signatures_resolve_ctes_and_real_qualified_relation_names() {
    let project = Fixture::from_project(CASE_READ_RELATIONS_WITH_CTE_SCOPES);
    let rows = check(&project, &[], cli::FINDINGS);
    assert_eq!(
        filenames(&rows),
        [
            "src/databases/query/apples/absent.sql",
            "src/databases/query/apples/table_missing.sql",
            "src/databases/query/apples__apples/duplicate.sql",
            "src/databases/query/purchases__apples/order.sql",
            "src/databases/query/unknown/ambiguous.sql",
            "src/databases/query/unknown/dot.sql",
        ],
        "{rows:#?}"
    );
    assert!(cause(&rows, "/absent.sql").contains("apples__purchases"));
    assert!(cause(&rows, "/table_missing.sql").contains("public.apples__purchases"));
    assert!(cause(&rows, "/duplicate.sql").contains("signature \"apples\""));
    assert!(cause(&rows, "/order.sql").contains("signature \"apples__purchases\""));
    assert!(cause(&rows, "/ambiguous.sql").contains("cannot be represented"));
    assert!(cause(&rows, "/dot.sql").contains("cannot be represented"));
}

#[test]
fn write_signatures_count_only_explicit_targets() {
    let project = Fixture::from_project(CASE_WRITE_TARGETS_IGNORE_INTERNAL_READS);
    let rows = check(&project, &[], cli::FINDINGS);
    assert_eq!(
        filenames(&rows),
        [
            "src/databases/mutation/apples/missing.sql",
            "src/databases/mutation/apples__purchases/extra_read.sql",
        ],
        "{rows:#?}"
    );
    assert!(cause(&rows, "/missing.sql").contains("apples__history"));
    assert!(cause(&rows, "/extra_read.sql").contains("signature \"apples\""));
}

#[test]
fn complete_operations_merge_same_stem_files_and_limit_opaque_sql_claims() {
    let project = Fixture::from_project(CASE_COMBINE_OPERATION_SOURCES);
    let rows = check(&project, &[], cli::FINDINGS);
    assert_eq!(
        filenames(&rows),
        [
            "src/databases/query/apples__external/opaque_missing.rs",
            "src/databases/query/apples__stale/file.sql",
            "src/databases/query/apples__stale/include.sql",
            "src/databases/query/apples__stale/typed.sql",
        ],
        "{rows:#?}"
    );
    assert!(
        cause(&rows, "/opaque_missing.rs").contains("omits visible read relation(s) purchases")
    );
    assert!(cause(&rows, "/file.sql").contains("signature \"apples\""));
    let selected = check(
        &project,
        &[SRC_DATABASES_QUERY_APPLES_PURCHASES_COMBINED_RS],
        cli::SUCCESS,
    );
    assert!(selected.is_empty());
    assert!(check(&project, &["src/databases/query/a___b/underscore.rs"], 0).is_empty());
}

fn stage(project: &Fixture, paths: &[&str]) {
    let output = Command::new(cli::GIT)
        .current_dir(project.path())
        .arg(cli::GIT_ADD)
        .args(paths)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn staged_checker_does_not_infer_unseen_relations_or_read_worktree_fixes() {
    let project = Fixture::from_project(CASE_STAGED_USES_POSITIVE_RELATION_EVIDENCE);
    let query = SRC_DATABASES_QUERY_APPLES_MISSING_SQL;
    let partial = SRC_DATABASES_QUERY_APPLES_PURCHASES_SELECTED_RS;
    stage(&project, &[query, partial]);
    project.revise(query, SELECT_ID_FROM_APPLES);
    let rows = check(&project, &[cli::STAGED_FLAG], cli::FINDINGS);
    assert_eq!(filenames(&rows), [query], "{rows:#?}");
    assert!(cause(&rows, "/missing.sql").contains("purchases"));
    assert!(check(&project, &[], 0).is_empty());
    let saved = project.run(
        cli::EXEMPT,
        &[
            RULE_71,
            cli::FILE_FLAG,
            query,
            cli::REASON_FLAG,
            REASON_THIS_COMPATIBILITY_QUERY_READS_THE_VERSIONED_PURCHASE_RELATION,
        ],
    );
    assert!(saved.status.success(), "{saved:?}");
    assert_eq!(check(&project, &["--staged"], 1)[0]["severity"], "review");
    stage(&project, &[cli::LOCK_FILE]);
    let rows = check(&project, &[cli::STAGED_FLAG], cli::SUCCESS);
    assert_eq!(rows[0]["severity"], "exempt");
}

const LOCAL_REASONS: &str = "local-reasons-stop-at-the-statement";
const ALL_FILES: &[&str] = &["."];
const STAGED: &[&str] = &["--staged"];
const FULL: &[&str] = &[];
#[test]
fn a_reason_cannot_cover_a_later_statement_in_the_same_operation() {
    let project = Fixture::from_project(LOCAL_REASONS);
    project.stage(ALL_FILES);
    // Both snapshots must agree on positive missing evidence.
    for args in [FULL, STAGED] {
        // A separate reason is required even when both statements read the same table.
        let rows = check(&project, args, cli::FINDINGS);
        assert_eq!(
            filenames(&rows),
            [
                "src/databases/query/apples/ambiguous.sql",
                "src/databases/query/apples/ambiguous_repeated.sql",
                "src/databases/query/apples/different.sql",
                "src/databases/query/apples/repeated.sql"
            ]
        );
        assert!(rows.iter().all(|row| row["line"] == 3));
    }
}
