use super::python::scan;
use std::path::Path;
const FILE: &str = "case.py";
const INPUT: &str = "# boring:reason[99] This cannot grant a right to delete.\nshutil.rmtree(path)";
#[test]
fn deletion_cannot_be_explained_away() {
    let rows = scan(Path::new(FILE), INPUT).unwrap();
    assert_eq!(rows.len(), 1);
    assert!(matches!(rows[0].severity, crate::Severity::Error));
}
proptest::proptest! {
    #[test]
    fn race_reason_cannot_cover_overwrite(name in "input_[a-z]{1,9}") {
        let source = format!("if {name}.exists():\n # boring:reason[105] A separate owner serializes access.\n {name}.write_text(data)");
        let rows = scan(Path::new(FILE), &source).unwrap();
        assert_eq!(rows.len(),2);
        assert_eq!(rows[0].rule,crate::consts::MIXED_CREATE.code);
        assert_eq!(rows[1].rule,crate::consts::OVERWRITE.code);
    }
}
