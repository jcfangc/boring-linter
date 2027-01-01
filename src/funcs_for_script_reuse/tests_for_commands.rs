use super::*;
const DATA: &str = r#"echo 'one;two' "a && b" \; # ; false"#;
#[test]
fn quoted_escaped_and_commented_separators_are_data() {
    assert!(commands(DATA).eq([DATA]));
}
proptest::proptest! {
    #[test]
    fn same_line_tasks_keep_each_invocation(name in "[a-z]{1,8}", separator in ";|&&|\\|\\|"){
        let source=format!("python {name}.py{separator}python {name}.py");
        assert_eq!(commands(&source).filter(|command|!command.is_empty()).count(),2);
    }
}
