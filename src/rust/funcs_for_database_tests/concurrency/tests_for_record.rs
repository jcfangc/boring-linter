//! A shared mirror produces a separate issue for each distinct owner.
use super::{Pair, TestProblem, record};
use std::path::Path;
const TEST: &str = "concurrency_tests_for_set.rs";
const OWNER: &str = "set.sql";
#[test]
fn uncertain_wiring_reports_the_expected_path() {
    let pair = Pair {
        owners: [OWNER.into()].into(),
        present: true,
    };
    let mut failures = Default::default();
    record(
        &mut failures,
        Path::new(TEST),
        pair,
        Some(&TestProblem::UnverifiedWiring),
    );
    assert!(failures[Path::new(OWNER)].contains(TEST));
    assert!(failures[Path::new(OWNER)].contains("conditional"));
    // boring:reason[51] Reporting fills the map whose per-owner message is asserted immediately afterwards.
}
proptest::proptest! {
    #[test]
    fn every_claimant_receives_the_verdict(count in 1..10usize, failed in proptest::bool::ANY) {
        let pair=Pair {owners:(0..count).map(|i|format!("{i}/set.rs").into()).collect(),present:true};
        let mut failures=Default::default();
        let issue=failed.then_some(TestProblem::Required("collision"));
        record(&mut failures,Path::new(TEST),pair,issue.as_ref());
        assert_eq!(failures.len(),if failed {count} else {0});
        for i in 0..count {
            assert_eq!(failures.contains_key(Path::new(&format!("{i}/set.rs"))),failed);
        }
    }
}
