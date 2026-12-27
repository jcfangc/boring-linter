use std::collections::BTreeSet;
use std::fs;
use std::io::{BufWriter, Write};
use std::path::PathBuf;

mod fingerprints {
    include!("build_support/funcs_for_rule_fingerprints.rs");
}
include!("build_support/rule_catalog.rs");

const ROOT_ENV: &str = "CARGO_MANIFEST_DIR";
const OUTPUT_ENV: &str = "OUT_DIR";
const RULES_DIR: &str = "src/rules";
const RULE_PREFIX: &str = "rule_";
const RUST_SUFFIX: &str = ".rs";
const DIGEST_FILE: &str = "rule_digests.rs";
const REQUIREMENT_FILE: &str = "rule_requirements.rs";
const INPUT_ERROR: &str = "compute rule fingerprints";

const DIGEST_HEADER: &str =
    "const fn definition_digest(number: u16) -> &'static str {\n    match number {\n";
const REQUIREMENT_HEADER: &str =
    "pub(crate) const fn requirements(number: u16) -> &'static str {\n    match number {\n";
const REQUIRED_END: &str = "        _ => panic!(\"unknown rule\"),\n    }\n}\n";
const INPUT_HEADER: &str =
    "pub(crate) fn inputs(number:u16)-> &'static [RuleInput] { match number {\n";
const INPUT_END: &str = "_ => &[], }}\n";
const FIRST_PAIR: &str = "";
const SEPARATOR: &str = ", ";

fn main() -> std::io::Result<()> {
    // Cargo notices new or deleted declaration files as well as dependency edits.
    println!("cargo:rerun-if-changed={RULES_DIR}");
    let root = PathBuf::from(std::env::var_os(ROOT_ENV).unwrap());
    let output = PathBuf::from(std::env::var_os(OUTPUT_ENV).unwrap());
    // boring:reason[24] Directory order is unspecified. Compare the full set of numbered declarations with the catalog.
    let files: BTreeSet<_> = fs::read_dir(root.join(RULES_DIR))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with(RULE_PREFIX) && name.ends_with(RUST_SUFFIX))
        .collect();
    // boring:reason[24] Keep both filename sets for a symmetric assertion diff of missing and unregistered rules.
    let expected: BTreeSet<_> = catalog::RULES
        .iter()
        .map(|rule| format!("rule_{:02}.rs", rule.number))
        .collect();
    assert_eq!(
        files, expected,
        "register each numbered rule declaration exactly once"
    );
    let digests = fingerprints::inputs(catalog::RULES, |path| {
        // Track exactly the files read by the fingerprint builder.
        println!("cargo:rerun-if-changed={path}");
        fs::read(root.join(path)).map_err(|error| std::io::Error::other(format!("{path}: {error}")))
    })
    .expect(INPUT_ERROR);

    // Emit both digest lookups from the same ordered dependency map.
    {
        // Write incrementally so only the output buffer and current inputs remain live.
        let mut generated = BufWriter::new(fs::File::create(output.join(DIGEST_FILE))?);
        generated.write_all(DIGEST_HEADER.as_bytes())?;
        // Numeric order keeps output independent of file discovery order.
        for number in digests.keys() {
            // Hash the same evidence that will be available for stale-lock diagnostics.
            let digest = fingerprints::digest(&digests[number]);
            writeln!(generated, "        {number} => {digest:?},")?;
        }
        generated.write_all(REQUIRED_END.as_bytes())?;
        generated.write_all(INPUT_HEADER.as_bytes())?;
        // Include each rule's evidence without building an intermediate vector of pairs.
        for number in digests.keys() {
            // Emit the exact Rust slice syntax expected by the runtime catalog.
            let inputs = &digests[number];
            write!(generated, "{number} => &[")?;
            write_pairs(&mut generated, inputs)?;
            writeln!(generated, "],")?;
        }
        generated.write_all(INPUT_END.as_bytes())?;
        generated.flush()?;
    } // boring:reason[51] The writer must remain open through both lookups and the checked final flush.

    // Requirements are included separately by the rule listing command.
    {
        // Surface a failed flush before Cargo attempts to compile the generated module.
        let mut generated = BufWriter::new(fs::File::create(output.join(REQUIREMENT_FILE))?);
        generated.write_all(REQUIREMENT_HEADER.as_bytes())?;
        // Use the same declarations that supply the fingerprinted requirements.
        for rule in catalog::RULES {
            // Preserve whitespace and escapes in every literal requirement.
            writeln!(
                generated,
                "        {} => {:?},",
                rule.number, rule.requirements
            )?;
        }
        generated.write_all(REQUIRED_END.as_bytes())?;
        generated.flush()
    } // boring:reason[51] Keep the output handle mutable only through the final requirements write and flush.
}

fn write_pairs(generated: &mut impl Write, inputs: &fingerprints::Inputs) -> std::io::Result<()> {
    let mut separator = FIRST_PAIR;
    // The map's key order makes the generated slice reproducible.
    for path in inputs.keys() {
        // Debug formatting escapes quoted paths and string contents as Rust literals.
        write!(
            generated,
            "{separator}RuleInput {{ name: {path:?}, value: {:?} }}",
            inputs[path]
        )?;
        separator = SEPARATOR;
    }
    Ok(())
} // boring:reason[51] Each input slice starts without a separator and retains its delimiter until the last pair.
