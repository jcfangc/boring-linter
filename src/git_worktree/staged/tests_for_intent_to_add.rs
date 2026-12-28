//! An intentional empty blob has the same ID as an intent-only entry.
use super::{
    intent_to_add,
    test_support_for_staged_files::{git, repository},
};
const FILE: &str = "query.sql";
const ADD: &[&str] = &["add", FILE];
#[test]
fn a_real_empty_blob_remains_visible() {
    let temp = repository();
    let root = temp.path();
    std::fs::File::create_new(root.join(FILE)).unwrap();
    git(root, ADD);
    assert!(!intent_to_add(root, &root.join(FILE)).unwrap());
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(6))]
    #[test]
    fn intent_only_does_not_depend_on_worktree_length(length in 0..50usize){
        let temp=repository();
        let root=temp.path();
        std::fs::write(root.join(FILE),"a".repeat(length)).unwrap();
        git(root,&["add","-N",FILE]);
        proptest::prop_assert!(intent_to_add(root,&root.join(FILE)).unwrap());
    }
}
