//! Verify the published byte encoding independently of the build script.
use super::*;

#[test]
fn utf8_lengths_and_empty_fields_match_known_vector() {
    assert_eq!(
        fingerprint(["a", "", "中"]),
        "497fa81dffc38b6d444c496f9172342b858b28745718a82eb681ac98b3e7ca58"
    );
}

proptest::proptest! {
    #[test]
    fn streamed_encoding_agrees_with_buffered_format(parts in proptest::collection::vec(".{0,20}", 0..8)) {
        let mut bytes = Vec::new();
        for part in &parts {
            bytes.extend_from_slice(&(part.len() as u64).to_be_bytes());
            bytes.extend_from_slice(part.as_bytes());
        }
        assert_eq!(fingerprint(parts.iter().map(String::as_str)), format!("{:x}", Sha256::digest(bytes)));
    }
}
