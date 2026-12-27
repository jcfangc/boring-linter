use super::test_support_for_review_source::count;
use super::*;
#[test]
fn crlf_reason_uses_the_normalized_line() {
    assert_eq!(
        count(
            "\u{feff}# boring:reason[24] retain window\r\na=[]\r\nb=[]",
            MATERIALIZATION
        ),
        1
    );
}
proptest::proptest! {
    #[test]
    fn a_blank_line_breaks_the_explanation(gaps in 0..8usize){
        let text=format!("# boring:reason[24] retain batch\r{}a=[]","\r".repeat(gaps));
        assert_eq!(count(&text,MATERIALIZATION),usize::from(gaps!=0));
    }
}
