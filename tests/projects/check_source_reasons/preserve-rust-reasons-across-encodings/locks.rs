// boring:reason[58] Claim jobs before assigning workers in the same transaction.
fn claim() { let _ = sqlx::query!("SELECT id FROM jobs FOR UPDATE"); }
fn pending() { let _ = sqlx::query!("SELECT id FROM jobs FOR UPDATE"); }
