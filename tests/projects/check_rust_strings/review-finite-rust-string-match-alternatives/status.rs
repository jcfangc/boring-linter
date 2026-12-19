fn code(status: &str) -> u8 {
    match status {
        "ready" | r#"queued"# => 0,
        ("done") => 1,
        _ => 2,
    }
}
