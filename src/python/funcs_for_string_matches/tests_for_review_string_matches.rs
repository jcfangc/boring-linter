use super::test_support_for_review_string_matches::verify;
const SOURCE: &str = "try: pass\nexcept* Error:\n    match value:\n        case 'a' | 'b': pass";
const LIMIT: usize = 2;
const EXPECTED: &[usize] = &[3];

#[test]
fn exception_group_body() {
    verify(SOURCE, LIMIT, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn inclusive_limit(count in 1usize..10) {
        let mut source = String::from("match x:\n");
        for index in 0..count {
            source.push_str(&format!("    case 's{index}': pass\n"));
        }
        verify(&source, count, &[1]);
        verify(&source, count + 1, &[]);
    }
}
