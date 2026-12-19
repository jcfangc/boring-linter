struct Adapter;
impl external::Protocol for Adapter { fn step() -> (u8, bool) { (0, true) } }
fn unit() -> () {}
fn one() -> (u8,) { (1,) }
