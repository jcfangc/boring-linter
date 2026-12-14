mod test_support_for_cli;

use serde_json::Value;
use test_support_for_cli::Fixture;

#[test]
fn reviews_string_literals_in_sqlx_runtime_query_functions() {
    let fixture = Fixture::new("review-literal-sql-in-sqlx-runtime-functions");
    fixture.write(
        "queries.rs",
        r##"fn load() {
    let _ = sqlx::query("SELECT id FROM items");
    let _ = ::sqlx::query_as::<_, Item>(r#"SELECT id FROM items"#);
    let _ = sqlx::query_scalar::<_, i32>(
        ("SELECT count(*) FROM items")
    );
}
"##,
    );
    let result = fixture.run("check-sqlx-queries", &["--format", "json"]);
    assert_eq!(result.status.code(), Some(1), "{:?}", result);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(findings.len(), 3);
    for (finding, line) in findings.iter().zip([2, 3, 5]) {
        assert_eq!(finding["rule"], "SQLX_STATIC_RUNTIME_QUERY");
        assert_eq!(finding["line"], line);
        assert_eq!(finding["severity"], "review");
    }
}

#[test]
fn accepts_macros_and_leaves_dynamic_queries_for_review() {
    let fixture = Fixture::new("accept-checked-macros-and-avoid-classifying-dynamic-sql");
    fixture.write(
        "queries.rs",
        r#"fn load(sql: &str) {
    let _ = sqlx::query!( "SELECT id FROM items" );
    let _ = sqlx::query_file_as!(Item, "all.sql");
    let _ = sqlx::query(sql);
    let _ = custom::query("uses an unrelated function");
}
"#,
    );
    let result = fixture.run("check-sqlx-queries", &["--format", "json"]);
    assert_eq!(result.status.code(), Some(0), "{:?}", result);
    assert_eq!(result.stdout, b"[]\n");
}
