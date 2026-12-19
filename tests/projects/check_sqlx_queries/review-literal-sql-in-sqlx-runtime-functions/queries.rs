fn load() {
    let _ = sqlx::query("SELECT id FROM items");
    let _ = ::sqlx::query_as::<_, Item>(r#"SELECT id FROM items"#);
    let _ = sqlx::query_scalar::<_, i32>(
        ("SELECT count(*) FROM items")
    );
}
