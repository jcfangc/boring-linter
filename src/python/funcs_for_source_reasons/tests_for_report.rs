use super::*;
const FILE: &str = "sample.py";
const TEXT: &str = "\n\nvalues=[]";
#[test]
fn use_physical_line_not_byte_offset() {
    let findings = review_source(Path::new(FILE), TEXT, SourceReview::Loops).unwrap();
    assert_eq!(findings[0].line, 3);
}
proptest::proptest! {
    #[test]
    fn multibyte_prefix_does_not_shift_line_numbers(n in 1..20usize){
        let src="# 测试\n".repeat(n)+"values=[]";
        let findings=review_source(Path::new(FILE),&src,SourceReview::Loops).unwrap();
        assert_eq!(findings[0].line,n+1);
        assert_eq!(findings[0].rule,MATERIALIZATION);
    }
}
