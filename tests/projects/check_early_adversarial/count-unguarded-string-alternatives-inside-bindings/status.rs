fn length(s: &str) -> usize {
    match s {
        label @ ("draft" | "open" | "closed") => label.len(),
        _ => 0,
    }
}
fn active(s: &&str) -> bool {
    match s {
        &("draft" | "open" | "queued") => true,
        _ => false,
    }
}
fn guarded(s: &str, ready: bool) -> bool {
    match s {
        label @ ("draft" | "open" | "closed") if ready => !label.is_empty(),
        _ => false,
    }
}
