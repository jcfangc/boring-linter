mod test_support_for_cli;

use std::process::Command;

use serde_json::Value;
use test_support_for_cli::Fixture;

fn check(project: &Fixture, args: &[&str], status: i32) -> Vec<Value> {
    let result = project.run(
        "check",
        &[args, &["--rule", "71", "--format", "json"]].concat(),
    );
    assert_eq!(result.status.code(), Some(status), "{result:?}");
    let rows: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert!(rows.iter().all(|row| row["rule_number"] == 71), "{rows:?}");
    rows
}

fn filenames(rows: &[Value]) -> Vec<&str> {
    rows.iter()
        .map(|row| row["path"].as_str().unwrap())
        .collect()
}

fn cause<'a>(rows: &'a [Value], suffix: &str) -> &'a str {
    rows.iter()
        .find(|row| row["path"].as_str().unwrap().ends_with(suffix))
        .unwrap_or_else(|| panic!("Missing {suffix}: {rows:?}"))["cause"]
        .as_str()
        .unwrap()
}

#[test]
fn read_signatures_resolve_ctes_and_real_qualified_relation_names() {
    let project = Fixture::from_project("read-relations-with-cte-scopes");
    let rows = check(&project, &[], 1);
    assert_eq!(
        filenames(&rows),
        [
            "src/databases/query/apples/absent.sql",
            "src/databases/query/apples__apples/duplicate.sql",
            "src/databases/query/purchases__apples/order.sql",
            "src/databases/query/unknown/ambiguous.sql",
            "src/databases/query/unknown/dot.sql",
        ],
        "{rows:#?}"
    );
    assert!(cause(&rows, "/absent.sql").contains("apples__purchases"));
    assert!(cause(&rows, "/duplicate.sql").contains("signature \"apples\""));
    assert!(cause(&rows, "/order.sql").contains("signature \"apples__purchases\""));
    assert!(cause(&rows, "/ambiguous.sql").contains("cannot be represented"));
    assert!(cause(&rows, "/dot.sql").contains("cannot be represented"));
}

#[test]
fn write_signatures_count_only_explicit_targets() {
    let project = Fixture::from_project("write-targets-ignore-internal-reads");
    let rows = check(&project, &[], 1);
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
    let project = Fixture::from_project("combine-operation-sources");
    let rows = check(&project, &[], 1);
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
        &["src/databases/query/apples__purchases/combined.rs"],
        0,
    );
    assert!(selected.is_empty());
    assert!(check(&project, &["src/databases/query/a___b/underscore.rs"], 0).is_empty());
}

fn stage(project: &Fixture, paths: &[&str]) {
    let output = Command::new("git")
        .current_dir(project.path())
        .arg("add")
        .args(paths)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn staged_checker_does_not_infer_unseen_relations_or_read_worktree_fixes() {
    let project = Fixture::from_project("staged-uses-positive-relation-evidence");
    let query = "src/databases/query/apples/missing.sql";
    let partial = "src/databases/query/apples__purchases/selected.rs";
    stage(&project, &[query, partial]);
    project.write(query, "SELECT id FROM apples;\n");
    let rows = check(&project, &["--staged"], 1);
    assert_eq!(filenames(&rows), [query], "{rows:#?}");
    assert!(cause(&rows, "/missing.sql").contains("purchases"));
    assert!(check(&project, &[], 0).is_empty());
    let saved = project.run(
        "exempt",
        &[
            "71",
            "--file",
            query,
            "--reason",
            "This compatibility query reads the versioned purchase relation.",
        ],
    );
    assert!(saved.status.success(), "{saved:?}");
    assert_eq!(check(&project, &["--staged"], 1)[0]["severity"], "review");
    stage(&project, &["boring.lock"]);
    let rows = check(&project, &["--staged"], 0);
    assert_eq!(rows[0]["severity"], "exempt");
}
