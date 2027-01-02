use super::*;
const TEST: &str = "example.py";
const PASS: &str = "pass\n";
const DOC: &str = "def run():\n    (\"doc\"\n     \"string\")\n    pass\n";
#[test]
fn parenthesized_documentation_is_ignored() {
    let text = format!("{DOC}{}", PASS.repeat(398));
    assert!(
        review_effective_lines(Path::new(TEST), &text)
            .unwrap()
            .is_empty()
    );
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(10))]
    #[test]
    fn blank_lines_and_pure_comments_do_not_change_the_count(n in 0..60usize){
        let source=format!("{}{}","# note\n\n".repeat(n),PASS.repeat(401));
        let findings=review_effective_lines(Path::new(TEST),&source).unwrap();
        assert_eq!(findings[0].line,n*2+1);
    }
}
