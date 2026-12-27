use super::*;
const PATH: &str = "check.py";
const SOURCE: &str = "if x: run()";
const LINE: usize = 1;
const KIND: &str = "condition";
#[test]
fn diagnostic_keeps_site_and_path() {
    let mut scan = ControlComments::new(SOURCE, std::iter::empty());
    scan.inspect(LINE, KIND, None);
    let rows = scan.diagnostics(Path::new(PATH));
    assert_eq!(rows[0].path, Path::new(PATH));
    assert_eq!(rows[0].line, LINE);
    assert!(rows[0].cause.contains(KIND));
    // boring:reason[51] Emission consumes the scan after its only site has been inspected.
}
proptest::proptest! {
    #[test]
    fn shared_line_decisions_are_not_merged(count in 1usize..24) {
        let mut scan = ControlComments::new(SOURCE,std::iter::empty());
        for _ in 0..count {
            scan.inspect(LINE,KIND,None);
        }
        assert_eq!(scan.diagnostics(Path::new(PATH)).len(),count);
    }
}
