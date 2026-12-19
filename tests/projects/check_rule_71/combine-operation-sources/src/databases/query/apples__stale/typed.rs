fn find() {
    let _ = sqlx::query_file_as!(Row, "src/databases/query/apples__stale/typed.sql");
}
