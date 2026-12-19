
mod consts;
mod errors;
mod misplaced {
    pub(crate) const SHARED: usize = 2;
    pub(crate) const ONE: usize = 1;
    #[derive(Debug)]
    pub(crate) struct ManualError;
    impl std::fmt::Display for ManualError {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("manual error") }
    }
    impl ::std::error::Error for ManualError {}
}
mod left {
    use crate::misplaced::{ONE, SHARED};
    fn task() -> usize { SHARED + ONE + ONE + crate::consts::READY }
    fn errors(_: crate::misplaced::ManualError, _: crate::errors::DerivedError, _: crate::offsite::DetachedError) {}
}
mod right {
    use crate::misplaced::{ONE as Unused, SHARED as Renamed};
    fn task() -> usize { Renamed + crate::consts::READY }
    fn errors(_: crate::misplaced::ManualError, _: crate::errors::DerivedError, _: crate::offsite::DetachedError) {}
}
mod offsite;
