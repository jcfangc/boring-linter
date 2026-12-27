#[cfg_attr(not(test), cfg(test))]
fn helper_only() {}

#[cfg_attr(not(test), cfg_attr(all(), cfg(any())))]
fn nested_helper_only() {}

#[cfg(test,)]
fn trailing_comma_helper() {}

#[cfg_attr(test, cfg(any()))]
pub fn production_only() {}

#[cfg_attr(feature = "optional", cfg(test))]
pub fn possible_production() {}
