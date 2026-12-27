//! Content-Length measures the serialized payload in bytes.
use super::test_support_for_analyzer::{exchange, sent};
use super::*;
use std::io::{Read, Seek};

#[test]
fn utf8_length_excludes_framing() {
    let mut peer = exchange([]);
    peer.client.send(&json!("中")).unwrap();
    peer.wire.rewind().unwrap();
    let mut frame = String::new();
    peer.wire.read_to_string(&mut frame).unwrap();
    assert_eq!(frame, "Content-Length: 5\r\n\r\n\"中\"");
    // boring:reason[51] Compare the captured frame after sequential write, rewind and read operations.
}

proptest::proptest! {
    #[test]
    fn escaped_strings_round_trip(text in ".{0,64}") {
        let mut peer = exchange([]);
        peer.client.send(&json!({"value":text})).unwrap();
        assert_eq!(sent(&mut peer.wire)["value"], text);
    }
}
