use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::fs;
use std::io::Write;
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
const DIGEST_FILE: &str = "BORING_RULE_DIGESTS";
const REQUIREMENT_FILE: &str = "BORING_RULE_REQUIREMENTS";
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
        // boring:reason[24] Hash the complete generated module and compare exact bytes on a cache hit. Only one module is buffered at a time.
        let mut generated = Vec::new();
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
        publish_generated(&output, DIGEST_FILE, &generated)?;
    } // boring:reason[51] Both tables contribute to a single digest module before publication.

    // Requirements are included separately by the rule listing command.
    {
        // boring:reason[24] The content address covers the complete requirements module, bounded by the compiled catalog.
        let mut generated = Vec::new();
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
        publish_generated(&output, REQUIREMENT_FILE, &generated)
    } // boring:reason[51] The module is complete after the final match arm and closing braces.
}

// Publish an immutable module only after the complete content is available.
fn publish_generated(root: &std::path::Path, key: &str, bytes: &[u8]) -> std::io::Result<()> {
    let digest = Sha256::digest(bytes);
    let name = format!("{key}-{digest:x}.rs");
    let path = root.join(&name);
    // Exclusive creation preserves all previous compilations, even after an interrupted write.
    match fs::File::create_new(&path) {
        // A fresh destination belongs to this build invocation.
        Ok(mut file) => file.write_all(bytes)?,
        // Repeated builds can share a complete byte-identical module.
        // Never accept a different payload just because its filename matches.
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            // Reject links and special files before attempting a cache read.
            let metadata = fs::symlink_metadata(&path)?;
            // A truncated or altered cache entry needs explicit intervention.
            if !metadata.is_file()
                || metadata.len() != bytes.len() as u64
                || fs::read(&path)? != bytes
            {
                // Do not overwrite an entry with uncertain provenance.
                return Err(std::io::Error::other(format!(
                    "conflicting generated module: {}",
                    path.display()
                )));
            }
        }
        // Permission failures and disk errors are fatal.
        Err(error) => return Err(error),
    }
    println!("cargo:rustc-env={key}={name}");
    Ok(())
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
