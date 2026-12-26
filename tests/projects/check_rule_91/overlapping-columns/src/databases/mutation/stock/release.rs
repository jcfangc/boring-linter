pub fn release() {
    sqlx::query!(
        "UPDATE \"stock\" SET \"quantity\" = quantity + $1 WHERE id = $2"
    );
}
