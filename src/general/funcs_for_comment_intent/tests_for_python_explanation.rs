use super::*;
#[test]
fn cookie_is_metadata_only_in_file_header() {
    assert!(!python_explanation("#!/usr/bin/python", 2, "coding: utf-8"));
    assert!(python_explanation("start()", 2, "coding: utf-8"));
    assert!(python_explanation("", 3, "coding: utf-8"));
}
proptest::proptest! {
    #[test]
    fn suppression_codes_never_explain_a_decision(code in "[A-Z]{1,4}[0-9]{2,4}") {
        assert!(!python_explanation("",3,&format!("noqa: {code}")));
        assert!(!python_explanation("",3,&format!("type: ignore[{code}]")));
        assert!(python_explanation("",3,&format!("Handle {code} before retrying")));
    }
}
