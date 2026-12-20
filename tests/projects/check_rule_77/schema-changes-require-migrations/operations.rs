fn create() {
    let _ = sqlx::query!("CREATE TABLE apples(id bigint)");
    // boring:reason[77] Isolated test fixture creates a disposable table.
    let _ = sqlx::query("CREATE TABLE scratch(id bigint)");
    let _ = sqlx::query!("SELECT id FROM apples");
}
