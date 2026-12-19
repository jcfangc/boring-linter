use std::collections::{HashSet, hash_map::RandomState};
mod custom {
    pub struct Vec;
    impl Vec { pub fn new() -> Self { Self } }
}
fn build() {
    let _ = <Vec<u8>>::new();
    let _ = (Vec::<u8>::new)();
    let _ = HashSet::<u8>::with_hasher(RandomState::new());
    let _ = HashSet::<u8>::with_capacity_and_hasher(8, RandomState::new());
    let _ = r#Vec::<u8>::r#new();
    let _ = (0..4).r#collect::<Vec<_>>();
    vec![0u8];
    let _ = <[u8]>::to_vec(&[0]);
    let _ = <Vec<_> as From<_>>::from([0u8]);
    let _: Vec<_> = std::iter::FromIterator::from_iter([1u8]);
    let _: Vec<_> = FromIterator::from_iter([1u8]);
    let _ = <custom::Vec>::new();
    let _ = (custom::Vec::new)();
}
