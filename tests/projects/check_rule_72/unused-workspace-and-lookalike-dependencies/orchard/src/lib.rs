pub fn query() {
    let _ = sqlx::query!("SELECT id FROM apples");
}
