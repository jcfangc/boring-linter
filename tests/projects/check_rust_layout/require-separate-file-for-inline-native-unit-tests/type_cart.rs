struct Cart;
#[cfg(test)] mod tests { #[test] fn saves() {} }
#[cfg(test)] mod fixtures { fn cart() {} }
#[cfg(test)] mod custom { #[other::test] fn runs() {} }
#[cfg(all(test, feature = "db"))] mod optional { #[test] fn saves() {} }
