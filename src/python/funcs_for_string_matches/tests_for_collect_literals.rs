use super::test_support_for_review_string_matches::verify;
const SOURCE: &str = "match x:\n    case ('a' | '\\x61') as tag: pass\n    case {'b': v}: pass";
const LIMIT: usize = 2;
const EXPECTED: &[usize] = &[];

#[test]
fn decoded_aliases_and_keys() {
    verify(SOURCE, LIMIT, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn distinct_alias_alternatives(name in "[a-z]{1,8}") {
        let source = format!("match x:\n    case ('{name}' | 'other_{name}') as tag: pass\n    case '{name}': pass");
        verify(&source, 2, &[1]);
        verify(&source, 3, &[]);
    }
}
