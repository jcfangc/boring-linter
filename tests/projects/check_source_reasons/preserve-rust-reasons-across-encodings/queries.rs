// boring:reason[66] The database console accepts a query supplied at runtime.
fn run(sql: &str) { let _ = sqlx::query(sql); }
fn pending(sql: &str) { let _ = sqlx::query(sql); }
