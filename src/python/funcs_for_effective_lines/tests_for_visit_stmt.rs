use super::*;
const FILE: &str = "nested.py";
const FIRST_STMT: usize = 0;
const EXAMPLE: &str =
    "class C:\n    'docs'\n    async def f(self):\n        'docs'\n        'ordinary'\n";
#[test]
fn nested_owners_exclude_one_string_each() {
    let mut docs = Docs::default();
    docs.visit_stmt(ast::Suite::parse(EXAMPLE, FILE).unwrap().remove(FIRST_STMT));
    assert_eq!(docs.spans.len(), 2);
    // boring:reason[51] The nested owner completes the range set before counting both docs.
}
proptest::proptest! {
    #[test]
    fn arbitrary_initial_branch_strings_are_not_documentation(name in "[a-z]{1,8}"){
        let mut docs=Docs::default();
        docs.visit_stmt(ast::Suite::parse(&format!("if ready:\n    '{name}'"),FILE).unwrap().remove(FIRST_STMT));
        assert!(docs.spans.is_empty());
    // boring:reason[51] The byte string candidate has to be inspected before its span can be rejected.
    }
}
