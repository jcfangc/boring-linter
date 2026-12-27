use super::test_support_for_check_result_tuples::*;
const SOURCE: &str = "def run() -> tuple[tuple[int,...],str]: ...";
const NAME: &str = "run";
const LINE: usize = 1;
const ARITY: usize = 2;

#[test]
fn inner_ellipsis_preserves_outer_arity() {
    verify(SOURCE, NAME, LINE, ARITY);
}
proptest::proptest! {
    #[test]
    fn variadic_position_is_not_fixed(slot in proptest::sample::select(vec!["...", "Unpack[Ts]", "typing.Unpack[Ts]", "*Ts"])) {
        let source = format!("def run() -> tuple[int, {slot}]: ...");
        clean(&source);
    }
}
