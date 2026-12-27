use super::test_support_for_review_variable_annotations::verify;
const SOURCE: &str = "def f(*args,**kwargs):\n args=()\n kwargs={}";
const EXPECTED: &[usize] = &[];
#[test]
fn variadic_names_are_bound() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn positional_and_keyword_only_names(name in "item_[a-z]{1,8}") {
        let source = format!("def f({name},/,*,flag):\n {name}=1\n flag=False");
        verify(&source, &[]);
    }
}
