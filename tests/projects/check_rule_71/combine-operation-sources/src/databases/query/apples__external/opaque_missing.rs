fn find(sql: &str) {
    let _ = sqlx::query!("SELECT id FROM purchases");
    let _ = sqlx::query(sql);
}
