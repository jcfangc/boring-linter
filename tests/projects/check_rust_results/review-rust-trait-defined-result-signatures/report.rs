trait Protocol {
    fn steps() -> (u8, bool);
    fn fetch() -> Result<(u8, bool), ()> { todo!() }
    fn fails() -> Result<u8, (u8, bool)> { todo!() }
}
struct Adapter;
impl Protocol for Adapter { fn steps() -> (u8, bool) { (0, true) } }
