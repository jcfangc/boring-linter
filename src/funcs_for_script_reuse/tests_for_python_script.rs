use super::*;
#[test]
fn skip_option_operands_and_allow_dash_filename() {
    assert_eq!(
        python_script(["-X", "utf8", "--", "-a.py"].into_iter()),
        Some("-a.py")
    );
    assert_eq!(python_script(["-W"].into_iter()), None);
}
proptest::proptest! {
    #[test]
    fn non_file_modes_do_not_resolve(name in "[a-z]+"){
        assert!(python_script(["-m",&name,"test.py"].into_iter()).is_none());
        assert!(python_script(["-c",&name,"test.py"].into_iter()).is_none());
    }
}
