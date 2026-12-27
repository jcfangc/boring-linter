//! Do not consume an extensionless binary or lose its script's first code line.
use super::*;
#[test]
fn reject_non_script_after_prefix() {
    const DATA: &[u8] = b"\x7fELFmore";
    let mut bytes = DATA;
    assert_eq!(read_interpreter(&mut bytes).unwrap(), None);
    assert_eq!(bytes, b"LFmore");
    // boring:reason[51] Inspect the unread tail immediately after the parser advances this cursor.
}
proptest::proptest! {
    #[test]
    fn body_survives_tiny_buffers(width in 1..16usize,body in "[a-z]{1,64}"){
        let source=format!("#!/usr/bin/env -S python3 -B\r\n{body}");
        let mut reader=BufReader::with_capacity(width,source.as_bytes());
        assert_eq!(read_interpreter(&mut reader).unwrap(),Some(Language::Python));
        let mut tail=String::new();
        reader.read_line(&mut tail).unwrap();
        assert_eq!(tail,body);
    }
}
