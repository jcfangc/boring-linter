fn reserve() {
    sqlx::query(concat!("UPDATE stock SET qty = qty - $2 ", "WHERE id = $1"));
    sqlx::query!(
        // boring:reason[89] Reservations may overdraw inventory.
        "UPDATE stock SET qty = qty - $2 WHERE id = $1", 1, 2
    );
    sqlx::query(
        // boring:reason[88] A different check.
        "UPDATE stock SET qty = qty - $2 WHERE id = $1",
    );
}
