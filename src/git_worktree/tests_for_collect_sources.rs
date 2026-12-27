use super::{test_support_for_worktree::*, *};
const INPUT: &str = "notes.md";
#[test]
fn non_source_files_stay_out() {
    let temp = repo();
    write(temp.path(), INPUT);
    // boring:reason[24] Capture the result set for this one-file selection and assert it remains empty.
    let mut sources = BTreeSet::default();
    collect_sources(temp.path(), &[], &mut sources, &[]).unwrap();
    assert!(sources.is_empty());
    // boring:reason[51] Inspect the collection filled by the discovery call before dropping it.
}

proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(6))]
    #[test]
    fn exact_membership_excludes_directory_descendants(name in "[a-z]{1,9}") {
        let temp = repo();
        let folder = format!("{name}.rs");
        write(temp.path(),&format!("{folder}/a.rs"));
        // boring:reason[24] Capture the result set for this one-file selection and assert it remains empty.
        let mut sources = BTreeSet::default();
        collect_sources(temp.path(),&[Path::new(&folder)],&mut sources,&[]).unwrap();
        assert!(sources.is_empty());
    }
}
