//! Decode local analyzer URIs without accepting network authorities or incomplete escapes.
use super::*;

#[test]
fn rejects_invalid_file_locations() {
    assert!(uri_path("file://host/tmp/lib.rs").is_none());
    assert!(uri_path("file:///tmp/%a").is_none());
    assert!(uri_path("file:///tmp/%FF").is_none());
    assert!(uri_path("https://example.org/lib.rs").is_none());
}

#[cfg(windows)]
#[test]
fn windows_drive_prefix_round_trips() {
    const ABSOLUTE: &str = "C:/work/路径/lib.rs";
    const RELATIVE: &str = "a:";
    const ROOTED: &str = "/tmp";
    let drive = Path::new(ABSOLUTE);
    assert_eq!(uri_path(&file_uri(drive)).as_deref(), Some(drive));
    assert!(!Path::new(ROOTED).join(RELATIVE).has_root());
}

proptest::proptest! {
    #[test]
    fn absolute_unicode_paths_round_trip(component in "[^/\\x00]{1,24}") {
        // Windows treats a backslash as a separator inside an otherwise valid component.
        #[cfg(windows)]
        proptest::prop_assume!(!component.contains(std::path::MAIN_SEPARATOR));
        let path = Path::new("/tmp").join(component);
        // A drive-relative component such as a: replaces the root when joined on Windows.
        proptest::prop_assume!(path.has_root());
        assert_eq!(uri_path(&file_uri(&path)), Some(path));
    }
}
