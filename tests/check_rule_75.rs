mod test_support_for_cli;

use serde_json::Value;
use sha2::Digest;
use std::process::Command;
use test_support_for_cli::Fixture;

fn check(project: &Fixture, status: i32) -> Vec<Value> {
    let output = project.run("check", &["--rule", "75", "--format", "json"]);
    assert_eq!(output.status.code(), Some(status), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

fn git(project: &Fixture, args: &[&str]) {
    let result = Command::new("git")
        .current_dir(project.path())
        .args(args)
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
}

fn lines(rows: &[Value]) -> Vec<u64> {
    rows.iter()
        .map(|row| row["line"].as_u64().unwrap())
        .collect()
}

#[test]
fn exact_query_hashes_require_current_tracked_metadata() {
    let project = Fixture::from_project("tracked-exact-query-metadata");
    assert_eq!(lines(&check(&project, 1)), [2, 3, 6, 7]);
    let output = project.run("check", &["--format", "json"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let rows: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    let findings = rows
        .into_iter()
        .filter(|row| row["rule_number"] == 75)
        .collect::<Vec<_>>();
    assert_eq!(lines(&findings), [2, 3, 6, 7]);
    assert_eq!(
        project
            .run("check", &["--rule", "75", "--staged"])
            .status
            .code(),
        Some(2)
    );
    git(&project, &["add", ".sqlx"]);
    assert_eq!(lines(&check(&project, 1)), [6]);
    project.write(
        "orchard/src/lib.rs",
        project
            .read("orchard/src/lib.rs")
            .replace("src/missing.sql", "src/find.sql"),
    );
    assert!(check(&project, 0).is_empty());
    let sql = project.read("orchard/src/find.sql");
    project.write("orchard/src/find.sql", format!("{sql} "));
    assert_eq!(lines(&check(&project, 1)), [2, 6]);
    project.write("orchard/src/find.sql", sql);
    let digest = format!("{:x}", sha2::Sha256::digest(b"SELECT 1"));
    let metadata = format!(".sqlx/query-{digest}.json");
    let original = project.read(&metadata);
    project.write(&metadata, original.replace("SELECT 1", "SELECT 2"));
    assert_eq!(lines(&check(&project, 1)), [3, 7]);
    project.write(&metadata, [0xff]);
    assert_eq!(lines(&check(&project, 1)), [3, 7]);
    project.write(&metadata, original);
    git(&project, &["rm", "--cached", &metadata]);
    assert_eq!(lines(&check(&project, 1)), [3, 7]);
}
