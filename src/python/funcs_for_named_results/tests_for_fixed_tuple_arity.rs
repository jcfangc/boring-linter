use super::test_support_for_check_result_tuples::*;
const SOURCE: &str = "def run() -> other.Tuple[int,str]: ...";

#[test]
fn unrelated_tuple_type() {
    clean(SOURCE);
}
proptest::proptest! {
    #[test]
    fn count_outer_positions(count in 2usize..10) {
        let slots = "list[int],".repeat(count);
        let source = format!("def run() -> tuple[{slots}]: ...");
        verify(&source, "run", 1, count);
    }
}
