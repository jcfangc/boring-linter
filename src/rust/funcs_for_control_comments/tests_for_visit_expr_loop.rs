use super::test_support_for_check_control_comments::verify;
const SOURCE: &str = "fn f(){\n// Poll until cancelled.\n'outer:\nloop {}}";
const EXPECTED: &[usize] = &[];
#[test]
fn loop_label_belongs_to_loop() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn labels_do_not_hide_loops(name in "item_[a-z]{1,8}") {
        let source = format!("fn f(){{\n'{name}: loop {{}}}}");
        verify(&source, &[2]);
    }
}
