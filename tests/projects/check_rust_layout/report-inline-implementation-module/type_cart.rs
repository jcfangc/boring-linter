struct Cart;
mod impls_for_items;
mod impls_for_totals;
mod impls_for_checkout {}
#[path = "elsewhere.rs"]
mod impls_for_import;
#[cfg(feature = "serde")]
mod impls_for_serialization;
mod conventional_helper;
