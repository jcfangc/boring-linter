pub mod model {
    pub struct Invoice;
    use std::error::Error as Failure;
    #[derive(Debug)]
    pub struct Rejected;
    impl std::fmt::Display for Rejected {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("failure") }
    }
    impl Failure for Rejected {}
    pub const VALUE: usize = 1;
    pub const LOCAL: usize = 2;
}
mod misplaced {
    impl (crate::model::Invoice) { pub fn process() {} }
}
mod published {
    pub use crate::model::{VALUE as Amount, LOCAL as SingleUse};
}
pub mod left;
pub mod right;
