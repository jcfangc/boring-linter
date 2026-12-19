fn find() {
    let _ = sqlx::query!("SELECT id FROM apples");
    let _ = sqlx::query_file!("unseen.sql");
}
