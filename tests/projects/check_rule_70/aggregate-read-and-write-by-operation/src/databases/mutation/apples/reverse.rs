fn finish() {
    let _ = sqlx::query!("DELETE FROM apples");
}
