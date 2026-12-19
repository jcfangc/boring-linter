fn load() -> r#std::r#result::r#Result<(u8, u8), ()> {
    let _ = r#sqlx::r#query("SELECT 1");
    Ok((1, 2))
}
fn named() -> r#Result<u8, (u8, u8)> { Ok(0) }
