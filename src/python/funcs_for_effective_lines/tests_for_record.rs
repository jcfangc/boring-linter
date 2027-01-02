use super::*;
const OWNER: &str = "parser.py";
const DOC: &str = "('one' 'two')\n";
const BYTES: &str = "b'not docs'";
#[test]
fn an_initial_byte_string_does_not_document_a_module() {
    let mut docs = Docs::default();
    docs.record(&ast::Suite::parse(BYTES, OWNER).unwrap());
    assert!(docs.spans.is_empty());
    // boring:reason[51] The byte string candidate has to be inspected before its span can be rejected.
}
proptest::proptest! {
    #[test]
    fn doc_ranges_are_statement_ranges(indent in 0..20usize){
        let text=format!("{}{DOC}","\n".repeat(indent));
        let mut docs=Docs::default();
        docs.record(&ast::Suite::parse(&text,OWNER).unwrap());
        assert_eq!(docs.spans.get(&indent),Some(&(text.trim_end().len())));
    }
}
