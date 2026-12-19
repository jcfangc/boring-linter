fn find() {
    let _ = sqlx::query_file!("src/databases/query/apples/find.sql");
    let _ = sqlx::query!("SELECT id FROM apples");
    // boring:reason[73] This fixture checks the explicit reason.
    let _ = sqlx::query!("SELECT id FROM apples");
    let _ = sqlx::query(dynamic_sql);
}
