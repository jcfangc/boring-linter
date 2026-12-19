pub fn query() -> &'static str {
    "SELECT id FROM apples WHERE id = $1"
}
