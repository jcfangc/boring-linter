fn direct() -> (u8, bool) { (1, true) }
fn fallible() -> Result<(u8, bool), ()> { Ok(direct()) }
fn scalar() -> Result<u8, (u8, bool)> { Ok(1) }
struct Named { count: u8, ready: bool }
fn named() -> std::result::Result<Named, ()> { todo!() }
struct Source;
impl Source { fn payload() -> core::result::Result<(u8, bool), ()> { todo!() } }
