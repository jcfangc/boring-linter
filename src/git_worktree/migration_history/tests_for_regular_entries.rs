//! Parse NUL-delimited Git records independently of filename whitespace.
use super::{Path, regular_entries};
#[test]
fn truncated_path_is_an_error() {
    assert!(
        regular_entries(
            b"100644 blob 0123456789012345678901234567890123456789\tmigrations/a.sql",
            false
        )
        .is_err()
    );
}
proptest::proptest! {
    #[test]
    fn names_preserve_embedded_tabs_and_newlines(name in "[abc \\t\\n]{1,18}",staged in proptest::bool::ANY){
        let id="e".repeat(40);
        let meta=if staged{format!("{id} 0")}else{format!("blob {id}")};
        let path=format!("migrations/{name}.sql");
        let data=format!("100644 {meta}\t{path}\0");
        let entries=regular_entries(data.as_bytes(),staged).unwrap();
        proptest::prop_assert_eq!(entries.get(Path::new(&path)),Some(&id));
    }
}
