fn normalize(rows: &[String]) {
    rows.iter().for_each(|row| {
        let mut text = row.trim().to_owned();
        text.make_ascii_lowercase();
        drop(text);
    }); // boring:reason[51] Normalize after trimming and immediately consume each row.
    rows.iter().for_each(|row| {
        let mut text = row.trim().to_owned();
        text.make_ascii_lowercase();
        drop(text);
    });
}
