mod lab_for_cli;

use lab_for_cli::Fixture;
use serde_json::Value;

#[test]
fn explicit_database_operations_check_layout_and_test_mirror() {
    let fixture = Fixture::new("database-operations");
    for root in [
        "src/databases/mutation/accounts__audit__entries",
        "src/databases/query/z__a",
        "tests/databases/mutation/accounts__audit__entries",
    ] {
        std::fs::create_dir_all(fixture.0.join(root)).unwrap();
    }
    fixture.write(
        "src/databases/mutation/accounts__audit__entries/save.rs",
        "fn save() {}\n",
    );
    fixture.write(
        "src/databases/mutation/accounts__audit__entries/helper.rs",
        "fn helper() {}\n",
    );
    fixture.write("src/databases/query/z__a/read.rs", "fn read() {}\n");
    fixture.write("db.json", r#"{
        "operations":[
            {"path":"src/databases/mutation/accounts__audit__entries/save.rs","kind":"mutation","relations":["audit__entries","accounts","accounts"]},
            {"path":"src/databases/query/z__a/read.rs","kind":"query","relations":["z","a"]}
        ]
    }"#);

    let result = fixture.run("check-db", &["db.json", "--format", "json"]);
    assert_eq!(result.status.code(), Some(1));
    let data: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(data.len(), 2);
    assert_eq!(data[0]["rule"], "DB_TEST");
    assert_eq!(data[1]["rule"], "DB_PATH");
    let expected: std::path::PathBuf = ["src", "databases", "query", "a__z", "read.rs"]
        .iter()
        .collect();
    assert!(
        data[1]["cause"]
            .as_str()
            .unwrap()
            .contains(&format!("{expected:?}"))
    );
}

#[test]
fn database_manifest_supports_crate_relative_roots_and_lexical_aliases() {
    let fixture = Fixture::new("database-crate");
    for dir in [
        "crates/backend/src/databases/query/accounts",
        "crates/backend/tests/databases/query/accounts",
    ] {
        std::fs::create_dir_all(fixture.0.join(dir)).unwrap();
        fixture.write(&format!("{dir}/read.rs"), "fn read() {}\n");
    }
    fixture.write("db.json", r#"{
        "source_root":"./crates/backend/src",
        "test_root":"./crates/backend/tests",
        "operations":[{"path":"./crates/backend/src/databases/query/accounts/read.rs","kind":"query","relations":["accounts"]}]
    }"#);
    let result = fixture.run("check-db", &["db.json", "--format", "json"]);
    assert_eq!(result.status.code(), Some(0), "{:?}", result.stderr);
    assert_eq!(result.stdout, b"[]\n");
}

#[test]
fn database_manifest_rejects_duplicate_aliases_conflicting_roots_and_traversal() {
    let fixture = Fixture::new("database-invalid");
    let operation = serde_json::json!({
        "path":"src/databases/query/accounts/read.rs",
        "kind":"query",
        "relations":["accounts"]
    });
    let mut alias = operation.clone();
    alias["path"] = serde_json::json!("./src/databases/query/accounts/read.rs");
    let mut invalid_relation = operation.clone();
    invalid_relation["relations"] = serde_json::json!(["other/accounts"]);
    for manifest in [
        serde_json::json!({"source_root":"src","test_root":"./src","operations":[operation]}),
        serde_json::json!({"operations":[operation,alias]}),
        serde_json::json!({"operations":[invalid_relation]}),
    ] {
        fixture.write("db.json", serde_json::to_vec(&manifest).unwrap());
        let result = fixture.run("check-db", &["db.json", "--format", "json"]);
        assert_eq!(result.status.code(), Some(2));
        assert!(result.stdout.is_empty());
        assert!(!result.stderr.is_empty());
    }
}

#[test]
fn database_static_sql_pair_checks_location_and_existence_only_when_declared() {
    let fixture = Fixture::new("static-sql-pair");
    let operation_dir = "src/databases/query/accounts";
    let mirror_dir = "tests/databases/query/accounts";
    std::fs::create_dir_all(fixture.0.join(operation_dir)).unwrap();
    std::fs::create_dir_all(fixture.0.join(mirror_dir)).unwrap();
    fixture.write(&format!("{operation_dir}/read.rs"), "fn read() {}\n");
    fixture.write(&format!("{mirror_dir}/read.rs"), "fn test() {}\n");
    let mut operation = serde_json::json!({
        "path": format!("{operation_dir}/read.rs"),
        "kind": "query", "relations": ["accounts"]
    });
    for (sql, should_report) in [
        (None, false),
        (Some("queries/read.sql"), true),
        (Some("src/databases/query/accounts/read.sql"), true),
        (Some("src/databases/query/accounts/read.sql"), false),
    ] {
        if let Some(sql) = sql {
            operation["static_sql"] = serde_json::json!(sql);
            if !should_report {
                fixture.write(sql, "select * from accounts;");
            }
        }
        fixture.write(
            "db.json",
            serde_json::to_vec(&serde_json::json!({"operations":[operation]})).unwrap(),
        );
        let result = fixture.run("check-db", &["db.json", "--format", "json"]);
        assert_eq!(result.status.code(), Some(i32::from(should_report)));
        let diagnostics: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
        assert_eq!(diagnostics.len(), usize::from(should_report));
        if should_report {
            assert_eq!(diagnostics[0]["rule"], "DB_SQL");
        }
    }
}

#[cfg(unix)]
#[test]
fn wrong_operation_layout_does_not_access_an_unreadable_mirror() {
    use std::os::unix::fs::PermissionsExt;
    let fixture = Fixture::new("db-unreadable-mirror");
    for dir in ["src/databases/query/z__a", "tests/databases/query/a__z"] {
        std::fs::create_dir_all(fixture.0.join(dir)).unwrap();
        fixture.write(&format!("{dir}/read.rs"), "fn read() {}\n");
    }
    fixture.write("db.json", r#"{"operations":[{"path":"src/databases/query/z__a/read.rs","kind":"query","relations":["a","z"]}]}"#);
    let tests = fixture.0.join("tests");
    std::fs::set_permissions(&tests, std::fs::Permissions::from_mode(0o000)).unwrap();
    let result = fixture.run("check-db", &["db.json", "--format", "json"]);
    std::fs::set_permissions(&tests, std::fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(result.status.code(), Some(1), "{:?}", result.stderr);
    let diagnostics: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0]["rule"], "DB_PATH");
}
