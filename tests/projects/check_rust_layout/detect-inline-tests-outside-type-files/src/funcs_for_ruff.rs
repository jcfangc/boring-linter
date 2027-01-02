#[cfg(test)]
mod tests_for_run_ruff_input {
    use super::*;
    const MISSING: &str = "./missing-ruff-executable";
}
#[cfg(test)]
mod probes {
    #[test]
    fn existing_test() {}
}
#[cfg(test)]
mod tests_for_verify_output;
mod impls_for_other {}
const SAMPLE: &str = "#[cfg(test)] mod tests_for_literal {}";
mod inner {
    #[cfg(test)]
    mod tests_for_nested {}
}
