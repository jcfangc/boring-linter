#[path = "catalog.rs"]
pub mod records;

#[cfg_attr(
    all(),
    doc = "Conditional module location.",
    cfg_attr(all(), path = "prices.rs")
)]
pub mod totals;

pub mod nested {
    #[cfg(any())]
    #[r#path = "disabled.rs"]
    mod optional;
}
