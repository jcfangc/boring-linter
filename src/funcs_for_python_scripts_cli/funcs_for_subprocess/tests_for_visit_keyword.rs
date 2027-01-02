use super::*;
#[test]
fn the_literals_in_strings_are_never_rewritten() {
    assert!(
        mask_unchecked("run('check=False', check=True)", Path::new("script.py"))
            .unwrap()
            .is_none()
    );
}
proptest::proptest! {
    #[test]
    fn only_literal_true_can_stand_alone(value in "True|False|None|1|flag") {
        let source=format!("run('中文', check={value})");
        assert_eq!(mask_unchecked(&source, Path::new("script.py")).unwrap().is_none(),value=="True");
    }
}
