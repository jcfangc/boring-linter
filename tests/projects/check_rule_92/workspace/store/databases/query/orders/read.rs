fn read() {
    sqlx::query(
        "UPDATE orders SET seen = true WHERE id = $1 RETURNING *",
    );
}
