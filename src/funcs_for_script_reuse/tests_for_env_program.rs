use super::*;
#[test]
fn missing_unset_operand_cannot_be_a_program() {
    assert!(env_program(&mut ["-u"].into_iter()).is_none());
}
proptest::proptest! {
    #[test]
    fn attached_chdir_survives_assignments(dir in "[a-z]+"){
        let change=format!("--chdir={dir}");
        let mut words=[change.as_str(),"LANG=C","python","a.py"].into_iter();
        let parsed=env_program(&mut words).unwrap();
        assert!(parsed.changes_directory);
        assert_eq!(parsed.program,"python");
        assert_eq!(words.next(),Some("a.py"));
    }
}
