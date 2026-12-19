fn lookup() {
    let _ = sqlx::query!("SELECT id FROM apples");
}
