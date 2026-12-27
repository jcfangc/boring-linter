use super::test_support_for_review_source::count;
use super::*;
#[test]
fn inline_reasons_cannot_approve_the_next_line() {
    assert_eq!(
        count(
            "fn f(){g(); // boring:reason[24] Retain batch\nvec![1];}",
            MATERIALIZATION
        ),
        1
    );
}
proptest::proptest! {
    #[test]
    fn reasons_are_bound_to_matching_indent(indent in 0..8usize, extra in 0..3usize){
        let text=format!("fn f(){{\n{}// boring:reason[24] Retain one batch\n{}vec![1];\n}}"," ".repeat(indent)," ".repeat(indent+extra));
        assert_eq!(count(&text,MATERIALIZATION),usize::from(extra!=0));
    }
}
