fn find() {
    let _ = sqlx::query(include_str!("missing.sql"));
}
