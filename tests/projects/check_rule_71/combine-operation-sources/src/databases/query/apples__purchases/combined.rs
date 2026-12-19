fn find() {
    let _ = sqlx::query!("SELECT id FROM apples");
}
