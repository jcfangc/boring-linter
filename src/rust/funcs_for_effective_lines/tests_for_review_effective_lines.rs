use super::*;
const FILE: &str = "lines.rs";
const STATEMENT: &str = "const _: usize = 1;\n";
const RAW: &str = "const _: &str = r#\"a\n// part of the value\n/* text */\n\"#;";
#[test]
fn raw_string_content_is_code_even_when_it_looks_like_a_comment() {
    let source = format!("{}{RAW}", STATEMENT.repeat(397));
    let rows = review_effective_lines(Path::new(FILE), &source).unwrap();
    assert_eq!(rows.len(), 1);
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(12))]
    #[test]
    fn nested_comments_and_documentation_do_not_change_the_boundary(n in 0..100usize){
        let source=format!("{}{}","/// doc\n/* outer /* inner */ */\n".repeat(n),STATEMENT.repeat(400));
        assert!(review_effective_lines(Path::new(FILE),&source).unwrap().is_empty());
    }
}
