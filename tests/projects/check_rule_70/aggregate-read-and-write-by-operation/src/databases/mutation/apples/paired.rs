fn prepare() {
    let _ = sqlx::query!("SELECT id FROM apples");
}
