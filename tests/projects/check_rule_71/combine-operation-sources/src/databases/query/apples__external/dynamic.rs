fn find(sql: &str) {
    let _ = sqlx::query!("SELECT id FROM apples");
    let _ = sqlx::query(sql);
}
