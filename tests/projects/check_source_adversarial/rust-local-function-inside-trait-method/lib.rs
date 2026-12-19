trait Sink { fn send(&self, value: String); }
struct Log;
impl Sink for Log {
    fn send(&self, value: String) {
        fn write(value: String) { drop(value); }
        write(value);
    }
}
fn count(_: std::primitive::usize, _: core::primitive::i32) {}
