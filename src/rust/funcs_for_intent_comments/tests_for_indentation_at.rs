//! Mixed tabs and spaces must be measured on the current physical line.
use super::{IntentScan, test_support_for_check_intent_comments::boundaries};
const INPUT: &str = "let previous = 3;\n\t    ";
#[test]
fn previous_line_is_excluded() {
    let options = boundaries(&[]);
    let scan = IntentScan {
        source: INPUT,
        boundaries: &options,
        types_only: true,
        depth: None,
        function_inner_attrs_end: None,
        missing: Default::default(),
    };
    assert_eq!(scan.indentation_at(INPUT.len()), Some(2));
    assert_eq!(scan.indentation_at(INPUT.len() + 1), None);
}
proptest::proptest! {
    #[test]
    fn tabs_and_complete_space_groups_add(tabs in 0..8usize,spaces in 0..16usize){
        let source="\t".repeat(tabs)+&" ".repeat(spaces);
        let options=boundaries(&[]);
        let scan=IntentScan{source:&source,boundaries:&options,types_only:true,depth:None,function_inner_attrs_end:None,missing:Default::default()};
        proptest::prop_assert_eq!(scan.indentation_at(source.len()),Some(tabs+spaces/4));
    }
}
