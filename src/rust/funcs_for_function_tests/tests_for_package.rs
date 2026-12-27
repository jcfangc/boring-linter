//! Cargo target filtering is independent of source layout.
use super::{CargoTarget, Review, Worktree, test_support_for_review::tree};
const EXTERNAL: &str =
    r#"{"name":"external","src_path":"outside/lib.rs","kind":["lib"],"test":true}"#;
const ROOT: &str = "project";
const EMPTY: &str = "";
#[test]
fn external_target_is_not_followed() {
    let target: CargoTarget = serde_json::from_str(EXTERNAL).unwrap();
    let snapshot = Worktree {
        root: ROOT.into(),
        ..tree()
    };
    let mut review = Review::fixture(&snapshot);
    review
        .package(&toml::from_str(EMPTY).unwrap(), &[target])
        .unwrap();
    assert!(review.seen.is_empty());
    // boring:reason[51] The final visited set must exclude the external target.
}
proptest::proptest! {
    #[test]
    fn executable_and_library_sources_create_obligations(kind in "lib|bin|rlib|test|bench|example|custom-build") {
        let root=tempfile::tempdir().unwrap();
        let src_path=root.path().join("source.rs");
        std::fs::write(&src_path,"fn f() {}").unwrap();
        let snapshot=Worktree{root:root.path().into(),sources:["source.rs".into()].into()};
        let target=CargoTarget{name:"t".into(),src_path,kind:vec![kind.clone()],test:true,required_features:vec![]};
        let mut review=Review::fixture(&snapshot);
        review.package(&toml::from_str(EMPTY).unwrap(),&[target]).unwrap();
        assert_eq!(review.findings.len(),if matches!(kind.as_str(),"lib"|"bin"|"rlib"){2}else{0});
    }
}
