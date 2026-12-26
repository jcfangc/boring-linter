fn reserve(dynamic: &str) {
    sqlx::query!(
        "SELECT id FROM jobs " + "FOR UPDATE SKIP LOCKED"
    );
    sqlx::query(concat!("SELECT id FROM jobs ", "WHERE $1 FOR SHARE"));
    sqlx::raw_sql(
        r#"
        -- boring:reason[90] Only Rust comments apply to this argument.
        SELECT id FROM queues FOR SHARE;
        SELECT id FROM jobs FOR UPDATE;
        "#,
    );
    sqlx::query(
        // boring:reason[90] Freeze the full queue for export.
        "SELECT id FROM jobs FOR UPDATE",
    );
    sqlx::query("SELECT id FROM jobs WHERE id = $1 FOR UPDATE");
    sqlx::query_file!("queries/targets.sql");
    sqlx::query(dynamic);
    let _ = "SELECT id FROM jobs FOR UPDATE";
}
