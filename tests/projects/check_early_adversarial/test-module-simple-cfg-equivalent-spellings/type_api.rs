pub struct Api;
#[cfg(test,)]
mod tests_for_ping {}
#[r#cfg(r#test)]
mod tests_for_echo {}
#[cfg(all(test, unix))]
mod tests_for_unix {}
