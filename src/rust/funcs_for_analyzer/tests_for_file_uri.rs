//! URI encoding preserves path boundaries and escapes literal percent signs.
use super::*;

#[test]
fn reserved_and_unicode_bytes_are_escaped() {
    assert_eq!(
        file_uri(Path::new("/a b/%#?中")),
        "file:///a%20b/%25%23%3F%E4%B8%AD"
    );
}

#[cfg(windows)]
#[test]
fn drive_root_is_absolute_only_after_the_separator() {
    assert_eq!(file_uri(Path::new("a:")), "file://a:");
    assert_eq!(file_uri(Path::new("a:/ ")), "file:///a:/%20");
}

proptest::proptest! {
    #[test]
    fn encodes_each_component_independently(left in "[^/]{1,12}", right in "[^/]{1,12}") {
        // A drive prefix acquires a root when joined, so the independent-component law does not apply.
        #[cfg(windows)]
        proptest::prop_assume!(!matches!(Path::new(&left).components().next(),Some(std::path::Component::Prefix(_))));
        let a = file_uri(Path::new(&left));
        let b = file_uri(Path::new(&right));
        assert_eq!(
            file_uri(Path::new(&format!("{left}/{right}"))),
            format!("{a}/{}", b.strip_prefix("file://").unwrap())
        );
        assert!(a.is_ascii() && b.is_ascii());
        assert!(!a.contains([' ', '#', '?']));
    }
}
