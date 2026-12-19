pub fn list() {
    let _ = sqlx::query_file!("list.sql");
}
