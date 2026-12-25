fn refresh(runtime: &str) {
    sqlx::query("UPDATE orders SET due = true");
    sqlx::query_as!(
        Order,
        "DELETE FROM orders " + "WHERE ((TRUE)) RETURNING id"
    );
    sqlx::raw_sql(r#"
        WITH removed AS (DELETE FROM logs RETURNING id)
        UPDATE reports SET ready = false
    "#);
    sqlx::query!(
        // boring:reason[83] Every cached report expires on schema upgrade.
        "DELETE FROM reports"
    );
    // boring:reason[16] Tests use a runtime query for compatibility.
    sqlx::query("DELETE FROM logs");
    sqlx::query!("UPDATE apples SET price = $1 WHERE id = $2", 1, 2);
    sqlx::query(runtime);
    let _ = "DELETE FROM orders";
}
