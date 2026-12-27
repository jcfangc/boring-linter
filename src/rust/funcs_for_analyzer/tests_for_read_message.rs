//! A frame reader must not read ahead into an adjacent message.
use super::*;

const BROKEN: &[&[u8]] = &[
    b"",
    b"\r\n",
    b"Content-Length: 16777217\r\n\r\n",
    b"Content-Length: 4\r\n\r\n{}",
    b"Content-Length: n\r\n\r\n{}",
];

#[test]
fn rejects_bad_lengths_and_truncation() {
    // Include both clean EOF and a pipe closed partway through a frame.
    for bytes in BROKEN {
        // Each cursor starts at the first byte of a separate protocol violation.
        assert!(read_message(&mut io::Cursor::new(bytes)).is_err());
    }
    assert_eq!(
        read_message(&mut io::Cursor::new(BROKEN[2]))
            .unwrap_err()
            .to_string(),
        "invalid rust-analyzer message length"
    );
}

proptest::proptest! {
    #[test]
    fn only_consumes_the_current_frame(text in ".{0,48}") {
        let payload = serde_json::to_string(&text).unwrap();
        let stream = format!(
            "Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{payload}Content-Length: 4\r\n\r\nnull",
            payload.len()
        );
        let mut cursor = io::Cursor::new(stream);
        assert_eq!(read_message(&mut cursor).unwrap(), text);
        assert_eq!(read_message(&mut cursor).unwrap(), Value::Null);
    }
}
