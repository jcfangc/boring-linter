pub fn adjust() {
    sqlx::query!("UPDATE stock SET quantity = $1 WHERE id = $2");
}
