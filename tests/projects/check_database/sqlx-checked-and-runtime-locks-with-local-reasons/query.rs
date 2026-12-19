fn query(sql: &str) {
    let _ = sqlx::query!(r#"SELECT id FROM jobs FOR UPDATE"#);
    let _ = sqlx::query_as!(Job, "SELECT id FROM jobs FOR SHARE");
    let _ = sqlx::query_scalar("SELECT id FROM jobs FOR UPDATE");
    // boring:reason[58] Claim one task before updating the lease in the same transaction.
    let _ = sqlx::query!("SELECT id FROM jobs FOR UPDATE SKIP LOCKED");
    let _ = other::query!("SELECT id FROM jobs FOR UPDATE");
    let _ = sqlx::query(sql);
    let _ = sqlx::query!("UPDATE jobs SET claimed=true WHERE id = $1 AND NOT claimed", id);
}
