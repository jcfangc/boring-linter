use super::test_support_for_review_string_matches::verify;
const SOURCE: &str =
    "match x:\n    case 'a' | 'b' if flag:\n        match y:\n            case 'x' | 'y': pass";
const LIMIT: usize = 2;
const EXPECTED: &[usize] = &[3];

#[test]
fn guarded_body_still_contains_match() {
    verify(SOURCE, LIMIT, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn nested_sets_are_independent(name in "[a-z]{1,8}") {
        let source = format!("match x:\n    case '{name}':\n        match y:\n            case 'other_{name}': pass");
        verify(&source, 2, &[]);
        verify(&source, 1, &[1, 3]);
    }
}
