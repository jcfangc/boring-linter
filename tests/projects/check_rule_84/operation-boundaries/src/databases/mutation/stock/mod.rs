fn helper() {
    sqlx::query!("UPDATE stock SET claimed = false");
}
