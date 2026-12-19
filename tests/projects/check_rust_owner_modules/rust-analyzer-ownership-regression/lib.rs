
pub mod orders {
    pub struct Account;
    pub mod parse {
        mod tests_for_parse;
        mod test_support_for_validate {}
        mod funcs_for_normalization { #![doc = "theme: parsing"] }
    }
    pub mod validate {}
    mod funcs_for_normalization;
    mod tests_for_unknown {}
    mod impls_for_account {
        use super::Account as Renamed;
        impl Renamed { pub fn value() {} }
    }
}
mod misplaced {
    use crate::orders::Account as Renamed;
    impl Renamed { pub fn misplaced() {} }
}
mod type_not_a_type {
    fn not_a_type() {}
}
mod second { mod parse {} }
mod third { mod parse { mod funcs_for_parse { #![doc = "Keep parsing helpers together."] } } }
mod tests_for_parse {}
mod test_support_for_parse__validate {}
mod tests {}
mod group {
    pub struct First;
    pub struct Second;
    mod impls_for_first {
        impl super::Second { pub fn different_owner() {} }
    }
}
mod funcs_for_empty { #![doc = "theme: empty\nTODO"] }
mod funcs_for_parse__validate {}
mod funcs_for_scope { #![doc = "theme: scope\nscope: crate\nExplanation."] }
mod themed {
    pub struct Account;
    mod impls_for_validation {
        //! theme: validation
        //! Check the account invariants before storing it.
        impl super::Account { pub fn validate() {} }
    }
    mod impls_for_storage {
        //! theme: storage
        //! TODO
        impl super::Account { pub fn store() {} }
    }
    mod impls_for_remote {
        //! theme: remote
        //! Implement remote checks alongside one another.
        impl crate::orders::Account { pub fn remote() {} }
    }
}
