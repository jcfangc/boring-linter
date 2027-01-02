use super::*;
const REASON: &str = "// boring:reason[110] The protocol table must preserve field ordering.";
const TEXT: &str = "x";
const START: usize = 0;
#[test]
fn late_approvals_do_not_hide_prior_code() {
    let mut counter = Counter::default();
    counter.code(TEXT, START, TEXT.len());
    counter.header(REASON);
    assert!(!counter.approved);
    // boring:reason[51] The final header attempt verifies that scanning code closed the reason window.
}
proptest::proptest! {
    #[test]
    fn only_the_length_reason_applies(number in 1u16..200) {
        let mut counter=Counter::default();
        counter.header(&format!("# boring:reason[{number}] One owner."));
        assert_eq!(counter.approved,number==110);
    }
}
