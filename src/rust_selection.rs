//! Rules which need a Cargo project, including declarations outside the selected files.
const OWNER: u16 = 27;
const ROLES: u16 = 45;
const SHARED: std::ops::RangeInclusive<u16> = 46..=48;
const FUNCTION_TESTS: [u16; 2] = [94, 95];

// Keep the requested checks separate so only consumers that need Cargo start it.
pub(crate) struct Selection {
    pub(crate) check_ownership: bool,
    pub(crate) check_roles: bool,
    pub(crate) shared_rules: Vec<u16>,
    pub(crate) function_tests: Vec<u16>,
}
pub(crate) fn select(rules: &[u16], rust_project: bool, restrict: bool) -> Selection {
    let check_ownership = rules.contains(&OWNER) || rules.is_empty() && rust_project;
    let check_roles = rules.contains(&ROLES) || rules.is_empty() && rust_project;
    // boring:reason[24] The analyzer receives one slice of at most three shared checks.
    let shared_rules: Vec<_> = SHARED
        .filter(|number| rules.contains(number) || rules.is_empty() && rust_project)
        .collect();
    // boring:reason[24] The test graph consumes both obligations together, then reports their IDs.
    let function_tests: Vec<_> = FUNCTION_TESTS
        .into_iter()
        .filter(|number| rules.contains(number) || rules.is_empty() && !restrict && rust_project)
        .collect();
    Selection {
        check_ownership,
        check_roles,
        shared_rules,
        function_tests,
    }
}

#[cfg(test)]
mod tests_for_select;
