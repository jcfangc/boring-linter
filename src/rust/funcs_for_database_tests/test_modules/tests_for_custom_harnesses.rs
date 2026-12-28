//! Only explicit opt-outs disable the built-in harness.
use super::custom_harnesses;
const MANIFEST: &str = "Cargo.toml";
const DEFAULT: &str = "[[test]]\nname='ordinary'";
#[test]
fn an_omitted_setting_uses_the_standard_runner() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join(MANIFEST);
    std::io::Write::write_all(
        &mut std::fs::File::create_new(&path).unwrap(),
        DEFAULT.as_bytes(),
    )
    .unwrap();
    assert!(custom_harnesses(&path).unwrap().is_empty());
}
proptest::proptest! {
    #[test]
    fn harness_overrides_do_not_affect_siblings(flags in proptest::collection::vec(proptest::bool::ANY,0..8)) {
        let root=tempfile::tempdir().unwrap();
        let path=root.path().join(MANIFEST);
        let source=flags.iter().enumerate().map(|(i,f)|format!("[[test]]\nname='suite{i}'\nharness={f}\n")).collect::<String>();
        std::fs::write(&path,source).unwrap();
        let custom=custom_harnesses(&path).unwrap();
        for (i,flag) in flags.iter().enumerate() {
            assert_eq!(custom.contains(&format!("suite{i}")),!*flag);
        }
    }
}
