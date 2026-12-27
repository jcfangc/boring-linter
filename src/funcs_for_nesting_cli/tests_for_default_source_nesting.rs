//! The catalog default permits two control-flow levels for both languages.
use super::{Path, default_source_nesting};
const FILE: &str = "code.py";
const DEEP: &str = "if a:\n    if b:\n        if c:\n            pass";
#[test]
fn third_level_is_reported_at_the_statement() {
    let rows = default_source_nesting(Path::new(FILE), DEEP).unwrap();
    assert_eq!(rows[0].line, 3);
}
proptest::proptest! {
    #[test]
    fn indentation_width_does_not_change_python_depth(depth in 1..7usize,width in 1..6usize){
        let mut input=(0..depth).map(|i|format!("{}if active:\n"," ".repeat(i*width))).collect::<String>();
        input.push_str(&format!("{}pass"," ".repeat(depth*width)));
        assert_eq!(!default_source_nesting(Path::new(FILE),&input).unwrap().is_empty(),depth>2);
    }
}
