use std::collections::BTreeSet;
use std::fmt::Write;
use std::fs;
use std::path::PathBuf;

mod fingerprints {
    include!("build_support/funcs_for_rule_fingerprints.rs");
}
include!("build_support/rule_catalog.rs");

fn main() {
    // Cargo notices new or deleted declaration files as well as dependency edits.
    println!("cargo:rerun-if-changed=src/rules");
    let root = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let output = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    let files: BTreeSet<_> = fs::read_dir(root.join("src/rules"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with("rule_") && name.ends_with(".rs"))
        .collect();
    let expected: BTreeSet<_> = catalog::RULES
        .iter()
        .map(|rule| format!("rule_{:02}.rs", rule.number))
        .collect();
    assert_eq!(
        files, expected,
        "register each numbered rule declaration exactly once"
    );
    let digests = fingerprints::compute(catalog::RULES, |path| {
        println!("cargo:rerun-if-changed={path}");
        fs::read(root.join(path)).map_err(|error| std::io::Error::other(format!("{path}: {error}")))
    })
    .expect("compute rule fingerprints");
    let mut generated = String::from(
        "const fn definition_digest(number: u16) -> &'static str {\n    match number {\n",
    );
    for (number, digest) in digests {
        writeln!(&mut generated, "        {number} => {digest:?},").unwrap();
    }
    generated.push_str("        _ => panic!(\"unknown rule\"),\n    }\n}\n");
    fs::write(output.join("rule_digests.rs"), generated).unwrap();

    let mut generated = String::from(
        "pub(crate) const fn requirements(number: u16) -> &'static str {\n    match number {\n",
    );
    for rule in catalog::RULES {
        writeln!(
            &mut generated,
            "        {} => {:?},",
            rule.number, rule.requirements
        )
        .unwrap();
    }
    generated.push_str("        _ => panic!(\"unknown rule\"),\n    }\n}\n");
    fs::write(output.join("rule_requirements.rs"), generated).unwrap();
}
