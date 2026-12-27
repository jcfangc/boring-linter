//! A staged snapshot never silently falls back to a working copy.
use super::{Format, Path, render_staged};
const ROOT: &str = ".";
#[test]
fn index_read_failure_is_propagated() {
    let result = render_staged(
        Format::Json,
        Default::default(),
        Path::new(ROOT),
        |path| {
            // The requested file belongs to the root of the selected index.
            assert_eq!(path, Path::new("boring.lock"));
            Err(std::io::ErrorKind::PermissionDenied.into())
        },
        &[],
    );
    assert_eq!(
        result.unwrap_err().kind(),
        std::io::ErrorKind::PermissionDenied
    );
}
proptest::proptest! {
    #[test]
    fn whitespace_only_staged_lock_is_invalid(text in "[ \\n\\t]{0,20}"){
        let result=render_staged(Format::Json,Default::default(),Path::new(ROOT), |_|Ok(Some(text.into_bytes())),&[]);
        proptest::prop_assert!(result.is_err());
    }
}
