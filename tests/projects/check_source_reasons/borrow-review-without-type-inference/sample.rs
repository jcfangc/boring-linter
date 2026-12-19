#[derive(Clone, Copy)]
struct Wrapper<T>(T);
fn inspect<T: Copy>(value: T, wrapped: Wrapper<T>) {}
fn transfer(owned: String, borrowed: &str) {}
