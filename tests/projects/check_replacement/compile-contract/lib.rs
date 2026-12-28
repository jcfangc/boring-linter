use std::path::Path;
struct Fixture;
impl Fixture {
    fn path(&self) -> &Path { unreachable!() }
}
mod replacement;
use replacement::{ReplaceIntent::ReviseFixture, Permit, Version, replace_checked};

fn missing(p: Permit, v: Version) {
    replace_checked(p, v, b"bad").unwrap();
}
fn swapped(p: Permit, v: Version) {
    replace_checked(ReviseFixture, v, p, b"bad").unwrap();
}
fn reused(p: Permit, first: Version, next: Version) {
    replace_checked(ReviseFixture, p, first, b"ok").unwrap();
    replace_checked(ReviseFixture, p, next, b"bad").unwrap();
}
