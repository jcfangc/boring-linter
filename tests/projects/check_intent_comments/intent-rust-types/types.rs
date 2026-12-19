//! The module comment applies to the module.
struct Record;

/// Represents a committed or pending transaction.
enum State { Pending, Committed }

mod nested {
    pub trait Load {}
}

fn local() {
    let _ordinary = 1;
    struct Local;
}
/// Public API needed for adapters.
pub struct PublicApi;
