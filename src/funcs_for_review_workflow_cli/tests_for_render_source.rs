//! Source selectors cannot relocate the root lock to a subdirectory.
use super::{Format, render_source};
const LOCK: &str = "boring.lock";
const CHILD: &str = "src";
#[test]
fn bad_root_lock_blocks_even_without_source_hits() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    std::fs::File::create_new(root.join(LOCK)).unwrap();
    assert!(
        render_source(
            Format::Json,
            Default::default(),
            &root.join(CHILD),
            Some(root)
        )
        .is_err()
    );
}
proptest::proptest! {
    #[test]
    fn nested_clean_lock_does_not_mask_invalid_parent(child in "[a-z]{1,10}"){
        let temp=tempfile::tempdir().unwrap();
        let root=temp.path();
        let base=root.join(child);
        std::fs::create_dir(&base).unwrap();
        std::fs::write(base.join(LOCK),"[]").unwrap();
        std::fs::write(root.join(LOCK),"invalid").unwrap();
        proptest::prop_assert!(render_source(Format::Json,Default::default(),&base,Some(root)).is_err());
    }
}
