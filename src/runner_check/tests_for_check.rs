//! Report conflicts and missing companion files in one read-only finding.
use super::*;
#[test]
fn missing_pair_names_both_destinations() {
    let root = tempfile::tempdir().unwrap();
    let finding = check(root.path()).unwrap().unwrap();
    assert!(finding.cause.contains("Missing scripts/cargo_runner.py"));
    assert!(finding.cause.contains("Missing .cargo/config.toml"));
}
proptest::proptest! {
    #[test]
    fn modified_script_is_never_overwritten(bytes in proptest::collection::vec(proptest::num::u8::ANY,0..64)){
        let root=tempfile::tempdir().unwrap();
        fs::create_dir(root.path().join("scripts")).unwrap();
        let script=root.path().join("scripts/cargo_runner.py");
        fs::write(&script,&bytes).unwrap();
        let finding=check(root.path()).unwrap().unwrap();
        assert!(finding.cause.contains("Nonstandard or inactive"));
        assert!(finding.cause.contains("Missing .cargo/config.toml"));
        assert_eq!(fs::read(script).unwrap(),bytes);
    }
}
