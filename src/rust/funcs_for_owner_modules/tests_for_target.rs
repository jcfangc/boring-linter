//! Selection excludes external sources and test-only targets before loading them.
use super::test_support_for_crate_modules::*;
use super::*;
const SIBLING: &str = "sibling.rs";
const SHARED: &[u16] = &[46];

fn inspect(root: &Path, path: &Path, kind: &str, ownership: bool) -> io::Result<()> {
    let review = Review {
        root,
        selected: &[],
        check_ownership: ownership,
        shared_rules: SHARED,
    };
    let target: CargoTarget = serde_json::from_value(
        serde_json::json!({"name":"example","src_path":path,"kind":[kind],"test":true}),
    )
    .unwrap();
    // boring:reason[24] Supply the report sink required by one Cargo target review. Missing inputs must produce no findings.
    review.target(&target, None, &[], &mut analyzer([]), &mut Vec::new())
}

#[test]
fn ignores_an_external_library() {
    let temp = tempfile::tempdir().unwrap();
    assert!(inspect(temp.path(), Path::new(SIBLING), "lib", true).is_ok());
}

proptest::proptest! {
    #[test]
    fn test_targets_load_only_for_ownership(
        name in "sample[a-z]{1,12}",
        ownership in proptest::bool::ANY,
    ) {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join(name).join("absent.rs");
        assert_eq!(
            inspect(temp.path(), &path, "test", ownership).is_err(),
            ownership
        );
    }
}
