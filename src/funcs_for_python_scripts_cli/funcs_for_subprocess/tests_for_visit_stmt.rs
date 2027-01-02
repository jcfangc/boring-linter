use super::*;
#[test]
fn nested_arguments_stay_independent_of_the_outer_result() {
    const SOURCE: &str = "p = run(run(cmd, check=False), check=False)\np.check_returncode()";
    const FILE: &str = "nested.py";
    const EXPECTED: &str = "p = run(run(cmd, _heck=False), check=False)\np.check_returncode()";
    assert_eq!(
        mask_unchecked(SOURCE, Path::new(FILE)).unwrap().unwrap(),
        EXPECTED
    );
}
proptest::proptest! {
    #[test]
    fn no_other_statement_may_intervene(count in 0..5usize) {
        let source=format!("x=run(cmd,check=False)\n{}x.check_returncode()", "pass\n".repeat(count));
        let result=mask_unchecked(&source,Path::new("script.py")).unwrap();
        assert_eq!(result.is_none(),count==0);
    }
}
