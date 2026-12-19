fn search(sql: &str) {
    // boring:reason[66] The selected columns depend on the report format.
    let _ = sqlx::query(sql);
}
