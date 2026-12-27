//! Filtering the report to an owner must not remove its other consumers.
use super::test_support_for_check_shared_items::*;
use super::*;
use serde_json::json;

const PROJECT: &str = "tests/projects/check_rule_46/unselected-consumers";
const LIB: &str = "src/lib.rs";
const LEFT: &str = "src/left.rs";
const RIGHT: &str = "src/right.rs";
const OWNER_COUNT: usize = 1;
const FIRST: u64 = 0;
const COLUMN: u64 = 33;
const RULES: &[u16] = &[46];

fn check(left: bool, right: bool) -> Vec<OwnerModuleFinding> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(PROJECT);
    let entry = root.join(LIB);
    let paths = [entry.clone(), root.join(LEFT), root.join(RIGHT)];
    // boring:reason[24] A single LSP array represents zero to two selected reference locations.
    let replies: Vec<_> = paths
        .iter()
        .skip(OWNER_COUNT)
        .zip([left, right])
        .filter(|entry| entry.1)
        .map(|entry| target(&file_uri(entry.0), FIRST, COLUMN))
        .collect();
    let modules = paths
        .iter()
        .enumerate()
        .map(|entry| range(entry.1, entry.0));
    check_shared_items(
        &root,
        &entry,
        modules,
        &[],
        &[Path::new(LIB)],
        &mut scripted([json!(replies)]),
        RULES,
    )
    .unwrap()
}

#[test]
fn reports_the_original_library_declaration() {
    let findings = check(true, true);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].rule, "RUST_SHARED_CONST_LOCATION");
    assert_eq!(findings[0].line, 1);
    assert_eq!(findings[0].path, Path::new(LIB));
}

proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(12))]
    #[test]
    fn requires_both_consumers(left in proptest::bool::ANY, right in proptest::bool::ANY) {
        assert_eq!(!check(left, right).is_empty(), left && right);
    }
}
