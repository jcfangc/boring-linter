//! Local decisions override wider approvals only on an actual path match.
use super::*;

const SOURCE: &str = "src";

#[test]
fn directory_requires_a_strict_descendant() {
    let directory = ExemptionScope::Directory(PathBuf::from(SOURCE));
    assert_eq!(directory.rank(Path::new("src")), None);
    assert_eq!(directory.rank(Path::new("src-old/lib.rs")), None);
    assert_eq!(
        directory.rank(Path::new("src/lib.rs")),
        Some(Specificity::Directory(1))
    );
}

proptest::proptest! {
    #[test]
    fn closest_matching_owner_wins(parent in "[a-z]{1,16}", child in "[a-z]{1,16}") {
        let inner = Path::new(&parent).join(&child);
        let path = inner.join("lib.rs");
        let outer = ExemptionScope::Directory(parent.into()).rank(&path).unwrap();
        let nested = ExemptionScope::Directory(inner).rank(&path).unwrap();
        let exact = ExemptionScope::File(path.clone());
        assert!(ExemptionScope::Repository.rank(&path).unwrap() < outer);
        assert!(outer < nested);
        assert!(nested < exact.rank(&path).unwrap());
        assert!(exact.rank(&path.with_extension("txt")).is_none());
    }
}
