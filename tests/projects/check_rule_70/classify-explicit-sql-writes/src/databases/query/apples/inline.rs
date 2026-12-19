fn invalid() {
    let _ = sqlx::query!("UPDATE apples SET ripe = true");
    // boring:reason[70] The compatibility endpoint acknowledges the delivered apple.
    let _ = sqlx::query!("DELETE FROM apples WHERE id = 1");
    let _ = sqlx::query!("WITH gone AS (DELETE FROM apples RETURNING id) SELECT id FROM gone");
}
