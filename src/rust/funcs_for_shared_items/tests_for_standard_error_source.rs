//! Resolution is anchored at a standard library source suffix.
use super::*;

#[test]
fn does_not_match_backup_files() {
    assert!(!standard_error_source(&Definition {
        uri: "file:///library/core/src/error.rs.bak".into(),
        position: Position {
            line: 0,
            character: 0
        }
    }));
}

proptest::proptest! {
    #[test]
    fn toolchain_prefix_is_irrelevant(
        prefix in "[a-z0-9/-]{1,32}",
        library in proptest::sample::select(&["std", "core", "user"]),
    ) {
        let uri = format!("file:///{prefix}/library/{library}/src/error.rs");
        assert_eq!(
            standard_error_source(&Definition {
                uri,
                position: Position {
                    line: 1,
                    character: 1
                }
            }),
            library != "user"
        );
    }
}
