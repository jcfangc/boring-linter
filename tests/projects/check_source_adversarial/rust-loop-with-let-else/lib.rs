fn process(rows: &[Option<u32>]) {
    for row in rows {
        let Some(value) = row else { continue };
        fn evaluate(row: Option<u32>) {
            let Some(value) = row else { return };
            drop(value);
        }
        evaluate(Some(*value));
    }
}
