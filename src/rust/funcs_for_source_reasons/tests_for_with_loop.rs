use super::*;
const FILE: &str = "input.rs";
#[test]
fn nested_scope_restores_the_enclosing_flag() {
    let mut scan = Scan {
        path: Path::new(FILE),
        mode: SourceReview::Loops,
        in_loop: true,
        findings: Default::default(),
    };
    scan.with_loop(false, |inner| assert!(!inner.in_loop));
    assert!(scan.in_loop);
    // boring:reason[51] The single callback temporarily mutates the flag before its restoration is asserted.
}
proptest::proptest! {
    #[test]
    fn nesting_preserves_both_flags(outer in proptest::bool::ANY, first in proptest::bool::ANY, second in proptest::bool::ANY){
        let mut scan=Scan{path: Path::new(FILE),mode:SourceReview::Loops,in_loop:outer,findings:vec![]};
        scan.with_loop(first,|inner|{
            inner.with_loop(second,|nested|assert_eq!(nested.in_loop,second));
            assert_eq!(inner.in_loop,first);
        });
        assert_eq!(scan.in_loop,outer);
    }
}
