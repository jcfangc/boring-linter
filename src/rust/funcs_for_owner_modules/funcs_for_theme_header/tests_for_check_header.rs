//! Check the rule's syntax boundary without requiring a language server.
use super::*;
const THEMED: &str = "//! theme: routing\n//! Route validated requests by destination.\n";
const REASON: &str = "// boring:reason[110] Keep the dispatch table in wire order.\n";
const SOURCE: &str = "pub fn dispatch() {}\n";
const UNTHEMED: &str = "// boring:reason[110] Keep the table intact.\n//! Describe dispatch.\nconst _: &str = r#\"//! theme: fake\"#;\n";
const OUTER: &str = "/// theme: routing\nfn example() {}";
const ORDINARY: &str = "// theme: routing\nfn example() {}";
const BLOCK: &str = "/* //! theme: routing */\nfn run() {}";
const EMPTY: &str = "";
const LF: &str = "\n";
const CRLF: &str = "\r\n";
const DOC_LINE: &str = "//! Follow the wire order.\n";
const FAKE_APPROVAL: &str =
    "const _: &str = r#\"\n// boring:reason[110] demonstration only\n\"#;\n";
const FIRST: usize = 1;
const SECOND: usize = 2;
const THIRD: usize = 3;
const FOURTH: usize = 4;
const FIFTH: usize = 5;
const INLINE: &str = "mod requests {\n    //! theme: requests\n    //! Route requests by the protocol.\n    pub fn process() {}\n}";
const BAD_INLINE: &str = "mod requests {\n    // Header before theme.\n    //! theme: requests\n    //! Route requests by the protocol.\n}";
const WAITING: &str = "//! theme: routing\n\n//! Route requests by destination.\n";
const DUPLICATE_THEME: &str =
    "//! theme: routing\n//! Route requests by destination.\n//! theme: routing\n";
const UNDECLARED: &str = "// ordinary\n//! Describe a normal module.\n";

#[test]
fn only_real_inner_fields_opt_in() {
    // No synthetic ownership facts may come from code examples or unrelated comments.
    for text in [UNTHEMED, OUTER, ORDINARY, BLOCK, UNDECLARED] {
        // Parse actual Rust so string literals cannot act as comment tokens.
        let file = syn::parse_file(text).unwrap();
        let body = Body {
            source: text,
            items: &file.items,
            attrs: &file.attrs,
        };
        assert!(check_header(&body, None).is_none(), "{text}");
    }
}
#[test]
fn wrong_paragraphs_are_reported_at_the_offending_line() {
    let site = |source: &str| {
        // The Rust parser associates the inner docs with the correct owner before ordering.
        let file = syn::parse_file(source).unwrap();
        let body = Body {
            source,
            items: &file.items,
            attrs: &file.attrs,
        };
        check_header(&body, None).unwrap().line
    };
    assert_eq!(site(&format!("{REASON}{THEMED}{SOURCE}")), FIRST);
    assert_eq!(site(&format!("{DOC_LINE}{THEMED}")), FIRST);
    assert_eq!(site(WAITING), SECOND);
    assert_eq!(site(DUPLICATE_THEME), THIRD);
    assert_eq!(site(&format!("{THEMED}{REASON}{SOURCE}")), THIRD);
    assert_eq!(site(&format!("{THEMED}{LF}{DOC_LINE}{SOURCE}")), FOURTH);
    assert_eq!(site(&format!("{THEMED}{LF}{LF}{REASON}{SOURCE}")), FIFTH);
    assert_eq!(site(&format!("{THEMED}{LF}{SOURCE}{REASON}")), FIFTH);
    assert_eq!(
        site(&format!("{THEMED}{LF}{REASON}{REASON}{SOURCE}")),
        FIFTH
    );
}

#[test]
fn inline_headers_start_inside_their_own_braces() {
    // Include the same indentation on the inner docs in both fixture forms.
    for text in [INLINE, BAD_INLINE] {
        // Parse only this module's inner attributes from an otherwise unthemed source.
        let file = syn::parse_file(text).unwrap();
        // boring:reason[25] Reject any fixture without exactly one inline module.
        let [syn::Item::Mod(module)] = file.items.as_slice() else {
            // A broken fixture must not silently downgrade to a crate-level case.
            panic!();
        };
        // boring:reason[26] syn binds a module's brace span and its item slice together.
        let (braces, items) = module.content.as_ref().unwrap();
        let body = Body {
            source: text,
            attrs: &module.attrs,
            items,
        };
        let issue = check_header(&body, Some(braces.span.join()));
        assert_eq!(
            issue.map(|issue| issue.line),
            (text == BAD_INLINE).then_some(SECOND)
        );
    }
}
proptest::proptest! {
    #[test]
    fn additional_docs_and_optional_reason_survive_line_endings(count in 0..13usize, allow in proptest::bool::ANY, windows in proptest::bool::ANY){
        let approval=if allow{format!("{LF}{REASON}")}else{EMPTY.to_owned()};
        let lines=format!("{THEMED}{}{approval}{FAKE_APPROVAL}", DOC_LINE.repeat(count));
        let source=lines.replace(LF,if windows{CRLF}else{LF});
        let file=syn::parse_file(&source).unwrap();
        let body=Body{source:&source,attrs:&file.attrs,items:&file.items};
        assert!(check_header(&body,None).is_none());
    }
    #[test]
    fn arbitrary_preceding_comments_do_not_trigger_an_unthemed_module(text in "[a-z ]{1,20}") {
        let source=format!("// {text}\n//! Module operations.\n{SOURCE}");
        let file=syn::parse_file(&source).unwrap();
        let body=Body{source:&source,attrs:&file.attrs,items:&file.items};
        assert!(check_header(&body,None).is_none());
    }
}
