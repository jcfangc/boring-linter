//! Cargo integration targets must belong to the checked root.
use super::{CargoTarget, Evidence, Module};
use std::path::Path;
const EXTERNAL: &str =
    r#"{"name":"suite","src_path":"other/tests/main.rs","kind":["test"],"test":true}"#;
const ROOT: &str = "project";
#[test]
fn cannot_enter_another_repository() {
    let target: CargoTarget = serde_json::from_str(EXTERNAL).unwrap();
    assert!(Module::entry(Path::new(ROOT), &target).is_none());
}
proptest::proptest! {
    #[test]
    fn required_features_weaken_the_entry_route(features in proptest::collection::vec("[a-z]+",0..4)) {
        let target=CargoTarget{name:"suite".into(),src_path:"project/tests/main.rs".into(),kind:vec!["test".into()],test:true,required_features:features.clone()};
        let entry=Module::entry(Path::new(ROOT),&target).unwrap();
        assert_eq!(entry.directory,Path::new("tests"));
        assert_eq!(entry.file,Path::new("tests/main.rs"));
        assert_eq!(entry.wiring==Evidence::Direct,features.is_empty());
    }
}
