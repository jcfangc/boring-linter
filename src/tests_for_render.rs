//! Legacy unnumbered commands emit no summary and propagate output errors.
use super::*;
#[test]
fn empty_json_is_a_complete_array() {
    // boring:reason[24] Retain the exact response bytes including the trailing newline.
    let mut output = Vec::new();
    render(&mut output, Format::Json, &[]).unwrap();
    assert_eq!(output, b"[]\n");
    // boring:reason[51] The writer is borrowed only until its trailing newline is written.
}
proptest::proptest! {
    #[test]
    fn short_writes_fail_without_claiming_success(size in 0..3usize){
        let mut storage=[0;3];
        assert!(render(&mut storage[..size],Format::Json,&[]).is_err());
        assert!(render(&mut storage[..size],Format::Human,&[]).is_err());
    }
}
