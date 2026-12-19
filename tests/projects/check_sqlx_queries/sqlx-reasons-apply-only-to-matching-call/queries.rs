fn load(sql: &str, args: Arguments) {
    // boring:reason[16] The import creates a scratch table on the destination connection.
    let _ = sqlx::query(
        "CREATE TABLE scratch (id bigint)",
    );
    // boring:reason[65] The deployment supplies a custom type unavailable to the build.
    let _ = sqlx::query_as_unchecked!(Item, "SELECT id FROM items FOR UPDATE");
    // boring:reason[66] The query uses a runtime list of requested columns.
    let _ = sqlx::query_with(sql, args);

    // boring:reason[16]
    let _ = sqlx::query("SELECT 1");
    // boring:reason[16] This reason belongs to another rule.
    let _ = sqlx::query_unchecked!("SELECT 2");
        // boring:reason[66] Nested comment cannot explain this call.
    let _ = sqlx::QueryBuilder::<Postgres>::new(sql);
    let _ = r#"
    // boring:reason[66] This is string data."#;
    let _ = sqlx::raw_sql(sql);
    // boring:reason[65] A blank line ends the connection.

    let _ = sqlx::query_scalar_unchecked!("SELECT 3");
}
