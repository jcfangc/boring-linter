//! Binary overrides are scoped to their named Cargo target.
use super::{CargoTarget, harness};
const BINARY: &str = r#"{"name":"a","kind":["bin"],"test":true,"src_path":"a.rs"}"#;
const OVERRIDE: &str = "[[bin]]\nname='b'\nharness=false";
#[test]
fn an_unrelated_override_has_no_effect() {
    let target: CargoTarget = serde_json::from_str(BINARY).unwrap();
    assert!(harness(&toml::from_str(OVERRIDE).unwrap(), &target));
}
proptest::proptest! {
    #[test]
    fn all_default_test_requirements_must_hold(bin in proptest::bool::ANY,enabled in proptest::bool::ANY,builtin in proptest::bool::ANY,feature in proptest::bool::ANY) {
        let kind=if bin {"bin"} else {"lib"};
        let header=if bin {"[[bin]]"} else {"[lib]"};
        let doc=toml::from_str(&format!("{header}\nname='a'\nharness={builtin}")).unwrap();
        let target=CargoTarget{name:"a".into(),kind:vec![kind.into()],src_path:"a.rs".into(),test:enabled,required_features:feature.then(||"unstable".into()).into_iter().collect()};
        assert_eq!(harness(&doc,&target),enabled && builtin && !feature);
    }
}
