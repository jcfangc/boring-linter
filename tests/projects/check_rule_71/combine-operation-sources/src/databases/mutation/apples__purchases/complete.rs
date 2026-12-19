fn buy() {
    let _ = sqlx::query!("UPDATE apples SET ripe = true");
}
