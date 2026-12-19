struct Owner;
#[cfg(test)]
mod tests_for_save;
#[cfg(test)]
mod tests_for_restore;
#[cfg(test)]
mod tests_for_inline {}
#[cfg(test)]
#[path = "external.rs"]
mod tests_for_external;
#[cfg(all(test, feature = "db"))]
mod tests_for_optional;
