fn process(input: impl Iterator<Item = u32>) {
    // boring:reason[24] Ordering needs all rows; the input is capped at 500.
    let rows: Vec<_> = input.collect();
    for row in rows {
        if ready(row) {}
    }
    let other = Vec::new();
}
