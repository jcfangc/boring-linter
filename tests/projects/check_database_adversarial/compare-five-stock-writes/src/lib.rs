//! Contrast five SQL operations on one product without connecting to a database.

pub const REPLACE: &str = include_str!("databases/mutation/stock/a_replace.sql");
pub const RESERVE: &str = include_str!("databases/mutation/stock/b_reserve.sql");
pub const COMPARE: &str = include_str!("databases/mutation/stock/c_compare.sql");
pub const LOCK: &str = include_str!("databases/mutation/stock/d_lock.sql");
pub const APPEND: &str = include_str!("databases/mutation/events/e_append.sql");
