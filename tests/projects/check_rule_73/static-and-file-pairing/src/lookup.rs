fn find() {
    let _ = sqlx::query_file_scalar!("src/lookup.sql");
    let _ = sqlx::query(include_str!("./lookup.sql"));
}
