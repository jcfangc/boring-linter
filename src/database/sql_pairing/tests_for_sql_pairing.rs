use crate::database::test_support_for_scan::verify;
const RULE: u16 = 73;
const FILE: &str = "src/read.rs";
const INLINE: &str = "fn f(){\nsqlx::query(\"SELECT 1\");}";
const EXPECTED: &[usize] = &[2];
#[test]
fn inline_location_is_known_even_in_partial_scan() {
    verify(FILE, INLINE, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn reason_covers_only_its_literal(number in 0u16..9000) {
        let host = format!("fn f(){{\n// boring:reason[73] Constant health probe.\nsqlx::query(\"SELECT {number}\");\nsqlx::query(\"SELECT 2\");}}");
        verify(FILE,&host,RULE,&[4]);
    }
}
