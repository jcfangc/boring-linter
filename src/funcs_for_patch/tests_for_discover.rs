use super::*;
#[test]
fn invalid_checkout_is_an_error() {
    assert!(discover(Path::new("missing-fixture-root"), true).is_err());
}
proptest::proptest! {
 #![proptest_config(proptest::test_runner::Config::with_cases(5))]
 #[test]
 fn staged_additions_cover_entire_file(count in 1usize..40){
 let repo=tempfile::tempdir().unwrap();
 assert!(Command::new("git").current_dir(repo.path()).arg("init").status().unwrap().success());
 let name="sample.py";
 std::fs::File::create_new(repo.path().join(name)).and_then(|mut file| std::io::Write::write_all(&mut file,"pass\n".repeat(count).as_bytes())).unwrap();
 assert!(Command::new("git").current_dir(repo.path()).args(["add",name]).status().unwrap().success());
 assert_eq!(discover(repo.path(),true).unwrap()[Path::new(name)], [1..=count+1]);
 }
}
