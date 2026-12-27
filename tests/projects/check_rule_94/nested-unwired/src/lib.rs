#[cfg(not(test))]
pub fn outer() {
    fn hidden() {}
    hidden();
}

#[cfg(test)]
mod tests_for_hidden {
    #[test]
    fn unrelated() {}
}

pub fn visible() {}

#[cfg(test)]
mod tests_for_visible {
    #[test]
    fn works() { super::visible(); }
}
