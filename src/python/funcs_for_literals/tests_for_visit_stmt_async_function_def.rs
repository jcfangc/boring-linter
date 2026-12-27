//! Async definitions shadow outer names.
use super::test_support_for_review_literals::check;

#[test]
fn async_definitions_shadow_outer_names() {
    const SOURCE: &str = "from typing import Final\nasync def Final(): pass\nx: Final = 2";
    const EXPECTED: &[usize] = &[3];
    check(SOURCE, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn await_arguments_remain_visible(n in 0..10000u16) {
        check(&format!("async def run():\n    await request({n})"), &[2]);
    }
}
