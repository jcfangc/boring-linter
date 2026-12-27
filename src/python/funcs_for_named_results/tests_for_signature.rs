use super::test_support_for_check_result_tuples::*;
const SOURCE: &str = "@public\ndef run(\n    a: int\n) -> tuple[int,str]: ...";
const NAME: &str = "run";
const LINE: usize = 4;
const ARITY: usize = 2;

#[test]
fn anchor_on_return_not_decorator() {
    verify(SOURCE, NAME, LINE, ARITY);
}
proptest::proptest! {
    #[test]
    fn quoted_annotation_stays_opaque(name in "item_[a-z]{1,7}") {
        let source = format!("def {name}() -> 'tuple[int, str]': ...");
        clean(&source);
    }
}
