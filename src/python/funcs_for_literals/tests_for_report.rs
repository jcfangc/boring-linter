//! Unicode prefix preserves the physical line.
use super::test_support_for_review_literals::check;

#[test]
fn unicode_prefix_preserves_the_physical_line() {
    const SOURCE: &str = "变量 = fn(2, 3)";
    const EXPECTED: &[usize] = &[1, 1];
    check(SOURCE, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn leading_blank_lines_shift_every_hit(n in 0..40usize) {
        let code = "\n".repeat(n) + "x = y(1, 2)";
        check(&code, &[n+1, n+1]);
    }
}
