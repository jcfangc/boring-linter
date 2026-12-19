fn find() {
    let _ = sqlx::query_file!("unrelated.sql");
}
