//! Dispatch to the correct parser with the requested threshold.
use super::{Path, SourceCommand};
const PATH: &str = "src.py";
const PYTHON: &str = "def f():\n    return 'embedded'\n";
#[test]
fn python_literals_are_not_parsed_as_rust() {
    let rows = SourceCommand::Literals
        .inspect(Path::new(PATH), PYTHON)
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].line, 2);
}
proptest::proptest! {
    #[test]
    fn rust_string_pattern_threshold_is_inclusive(n in 2..8usize,limit in 2..8usize){
        let arms=(0..n).map(|i|format!("\"{i}\"=>(),")).collect::<String>();
        let source=format!("fn f(s:&str) {{ match s {{ {arms} _=>() }} }}");
        let command=SourceCommand::RustStrings(limit.try_into().unwrap());
        let rows=command.inspect(Path::new("file.rs"),&source).unwrap();
        assert_eq!(!rows.is_empty(),n>=limit);
    }
}
