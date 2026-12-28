//! Validate all selected Python inputs before sending any batch to Ruff.
use super::{Format, Path, Worktree, run_python_types};
const RUFF: &str = "missing-ruff";
const FILE: &str = "broken.py";
#[test]
fn invalid_utf8_has_a_source_location_before_ruff_starts() {
    const INVALID: &[u8] = &[0xff];
    let root = tempfile::tempdir().unwrap();
    std::io::Write::write_all(
        &mut std::fs::File::create_new(root.path().join(FILE)).unwrap(),
        INVALID,
    )
    .unwrap();
    let tree = Worktree {
        root: root.path().into(),
        sources: [FILE.into()].into(),
    };
    assert!(
        run_python_types(&tree, Format::Json, Path::new(RUFF))
            .unwrap_err()
            .to_string()
            .starts_with(FILE)
    );
}
proptest::proptest! {
    #[test]
    fn late_missing_file_stops_the_whole_batch(count in 1..5usize){
        let root=tempfile::tempdir().unwrap();
        let mut sources=std::collections::BTreeSet::new();
        for i in 0..count {
            let name=format!("a{i}.py");
            std::fs::write(root.path().join(&name),"pass").unwrap();
            sources.insert(name.into());
        }
        sources.insert(FILE.into());
        let tree=Worktree{root:root.path().into(),sources};
        assert!(run_python_types(&tree,Format::Json,Path::new(RUFF)).unwrap_err().to_string().starts_with(FILE));
    }
}
