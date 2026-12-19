mod test_support_for_cli;

use serde_json::Value;
use test_support_for_cli::Fixture;

fn check(project: &Fixture, args: &[&str], status: i32) -> Vec<Value> {
    let output = project.run(
        "check",
        &[args, &["--rule", "73", "--format", "json"]].concat(),
    );
    assert_eq!(output.status.code(), Some(status), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn static_queries_require_actual_same_stem_companions() {
    let project = Fixture::from_project("static-and-file-pairing");
    let rows = check(&project, &[], 1);
    let sites: Vec<_> = rows
        .iter()
        .map(|row| {
            (
                row["path"].as_str().unwrap().rsplit('/').next().unwrap(),
                row["line"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        sites,
        [
            ("bad.rs", 2),
            ("bad.rs", 3),
            ("missing.rs", 2),
            ("orphan.sql", 1)
        ],
        "{rows:?}"
    );
    let rows = check(&project, &["src/databases/query/apples/bad.rs"], 1);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["line"], 3);
    let output = project.run(
        "exempt",
        &[
            "73",
            "--file",
            "src/databases/query/apples/bad.rs",
            "--reason",
            "Compatibility fixture must preserve both SQL forms.",
        ],
    );
    assert!(output.status.success(), "{output:?}");
    let rows = check(&project, &[], 1);
    assert_eq!(
        rows.iter()
            .filter(|row| row["severity"] == "exempt")
            .count(),
        2
    );
}

#[test]
fn staged_inline_sql_uses_the_index_and_local_reason() {
    let project = Fixture::from_project("static-and-file-pairing");
    let path = "src/databases/query/apples/bad.rs";
    let staged = std::process::Command::new("git")
        .current_dir(project.path())
        .args(["add", path])
        .output()
        .unwrap();
    assert!(staged.status.success(), "{staged:?}");
    project.write(path, "fn find() {}\n");
    let rows = check(&project, &["--staged"], 1);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0]["path"], path);
    assert_eq!(rows[0]["line"], 3);
}
