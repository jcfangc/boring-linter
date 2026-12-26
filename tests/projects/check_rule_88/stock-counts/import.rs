fn import(dynamic: &str) {
    sqlx::query!(
        "UPDATE stock SET qty = $2 " + "WHERE id = $1", 1, 2
    );
    sqlx::query(
        // boring:reason[88] A signed count is authoritative.
        "UPDATE stock SET qty = $2 WHERE id = $1",
    );
    sqlx::raw_sql(r#"
        -- boring:reason[88] Inside a literal.
        UPDATE stock SET qty = $2;
        UPDATE stock SET qty = $3;
    "#);
    sqlx::query(dynamic);
    let _ = "UPDATE stock SET qty = $2";
}
