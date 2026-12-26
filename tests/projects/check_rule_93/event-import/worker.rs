fn replay(dynamic: &str) {
    sqlx::query!(
        "INSERT INTO inbox VALUES ($1, $2) " + "ON CONFLICT DO NOTHING",
        "mobile",
        42
    );
    sqlx::raw_sql(
        r#"
            -- boring:reason[93] SQL comments cannot exempt a Rust argument.
            INSERT INTO deliveries VALUES (1) ON CONFLICT DO NOTHING;
            INSERT INTO receipts VALUES (1) ON CONFLICT DO NOTHING;
        "#,
    );
    sqlx::query(
        // boring:reason[93] A receipt for either unique key completes the retry.
        "INSERT INTO receipts VALUES ($1) ON CONFLICT DO NOTHING",
    );
    sqlx::query("INSERT INTO events VALUES ($1) ON CONFLICT (event_id) DO NOTHING");
    sqlx::query_file!("ingest/replay.SQL");
    sqlx::query(dynamic);
    let _ = "INSERT INTO events VALUES (1) ON CONFLICT DO NOTHING";
}
