//! A directory descendant must never impersonate a policy file.
use super::{
    Path, StagedFiles,
    test_support_for_staged_files::{git, repository},
};
const LOCK: &str = "boring.lock";
const ADD: &[&str] = &["add", "."];
const CHILD: &str = "other";
#[test]
fn directory_containing_one_file_is_rejected() {
    let temp = repository();
    let root = temp.path();
    let directory = root.join(LOCK);
    std::fs::create_dir(&directory).unwrap();
    std::fs::File::create_new(directory.join(CHILD)).unwrap();
    git(root, ADD);
    let reader = StagedFiles {
        working_directory: root.into(),
        sources: Default::default(),
    };
    assert!(reader.read_regular_file(root, Path::new(LOCK)).is_err());
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(5))]
    #[test]
    fn untracked_files_are_not_staged(name in "file[a-z]{1,8}"){
        let temp=repository();
        let root=temp.path();
        std::fs::write(root.join(&name),"[]").unwrap();
        let reader=StagedFiles{working_directory:root.into(),sources:Default::default()};
        proptest::prop_assert_eq!(reader.read_regular_file(root,Path::new(&name)).unwrap(),None);
    }
}
