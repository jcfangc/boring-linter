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

#[test]
fn nul_before_an_embedded_drive_stays_a_path_byte() {
    assert_eq!(file_uri(Path::new("\u{0}/a:/")), "file://%00/a:/");
}

#[cfg(windows)]
#[test]
fn a_rooted_drive_suffix_loses_its_prefix_after_another_component() {
    assert_eq!(file_uri(Path::new("a:\\")), "file:///a:/");
    assert_eq!(file_uri(Path::new("\u{0}/a:\\")), "file://%00/a:/");
}

proptest::proptest! {
    #[test]
    fn encodes_each_component_independently(left in "[^/]{1,12}", right in "[^/]{1,12}") {
        // A drive acquires a root on the left or loses prefix status on the right.
        #[cfg(windows)]
        proptest::prop_assume!([&left,&right].into_iter().all(|part|
            !matches!(Path::new(part).components().next(),Some(std::path::Component::Prefix(_)))
        ));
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
