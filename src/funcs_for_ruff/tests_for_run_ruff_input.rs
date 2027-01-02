use super::*;
const ABSENT: &str = "./missing-ruff-executable";
const INPUT: &str = "build.py";
const SCRIPT: &str = "run(cmd, _heck=False)";
#[test]
fn a_failed_probe_preserves_the_original_input() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join(INPUT);
    const ORIGINAL: &str = "run(cmd, check=False)";
    std::io::Write::write_all(
        &mut std::fs::File::create_new(&path).unwrap(),
        ORIGINAL.as_bytes(),
    )
    .unwrap();
    assert!(run_ruff_input(Path::new(ABSENT), &[], &path, SCRIPT).is_err());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), ORIGINAL);
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(12))]
    #[test]
    fn a_failed_launch_never_materializes_the_logical_filename(name in "[a-z]{1,15}", comment in "[a-z ]{0,100}") {
        let root=tempfile::tempdir().unwrap();
        let path=root.path().join(format!("{name}.py"));
        let input=format!("# {comment}\n{SCRIPT}");
        assert!(run_ruff_input(Path::new(ABSENT),&[],&path,&input).is_err());
        assert!(!path.exists());
    }
}
