use super::test_support_for_review_string_matches::verify;
const SOURCE: &str = "fn f(){match s {const {\nmatch \"a\" {\"a\"|\"b\"=>1,_=>0}}=>(),_=>()}}";
const LIMIT: usize = 2;
const EXPECTED: &[usize] = &[2];

#[test]
fn inline_constant_has_its_own_match() {
    verify(SOURCE, LIMIT, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn constant_cannot_supply_outer_alternatives(name in "[a-z]{1,9}") {
        let source = format!("fn f(){{match s {{const {{match \"{name}\" {{\"{name}\"=>\"x\",_=>\"y\"}}}}=>\"ok\",\"other_{name}\"=>\"\",_=>\"\"}}}}");
        verify(&source, 2, &[]);
    }
}
