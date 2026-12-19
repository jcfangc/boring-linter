struct Adapter;
impl Iterator for Adapter {
    type Item = u8;
    fn next(&mut self) -> Option<u8> {
        fn decode() -> (u8, bool) { (0, true) }
        trait Local { fn payload() -> (u8, bool); }
        let _ = decode();
        None
    }
}
