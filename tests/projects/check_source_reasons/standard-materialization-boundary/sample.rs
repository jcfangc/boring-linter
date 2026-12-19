fn prepare(items: impl Iterator<Item = u32>) {
    let plain = Vec::new();
    let set = std::collections::HashSet::with_capacity(10);
    let third_party = ahash::AHashSet::new();
    let explicit_custom = custom::Vec::new();
    let external = AHashMap::new();
    let custom_macro = custom::vec![1, 2];
    let standard_macro = std::vec![1, 2];
    let materialized = Iterator::collect::<Vec<_>>(items);
    let custom_collect = project::Iterator::collect(items);
}
