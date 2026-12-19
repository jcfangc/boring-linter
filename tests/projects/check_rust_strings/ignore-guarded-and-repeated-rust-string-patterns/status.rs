fn code(status: &str, ready: bool) -> u8 {
    match status {
        "guarded" if ready => 0,
        "same" | "\x73ame" => 1,
        "other" => 2,
        _ => 3,
    }
}
