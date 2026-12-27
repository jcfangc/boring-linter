//! Compare streaming classification with independently split physical lines.
use super::*;
#[test]
fn skip_blank_and_commented_lines_including_crlf() {
    assert_eq!(
        code_lines(&mut &b" \r\n # comment\r\n x # trailing\n\t\xff"[..]).unwrap(),
        2
    );
}
proptest::proptest! {
    #[test]
    fn independent_of_chunk_size(bytes in proptest::collection::vec(proptest::num::u8::ANY,0..1000),width in 1..32usize){
        let expected=bytes.split(|b|*b==b'\n').filter(|line|{
            line.iter().find(|b|!b.is_ascii_whitespace()).is_some_and(|b|*b!=b'#')
        }).count() as u64;
        assert_eq!(code_lines(&mut BufReader::with_capacity(width,bytes.as_slice())).unwrap(),expected);
    }
}
