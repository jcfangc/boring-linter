mod test_support_for_cli;

use serde_json::Value;
use test_support_for_cli::{Fixture, cli};

fn review_lines(fixture: &Fixture, rule: &str) -> Vec<u64> {
    let result = fixture.run("check", &["--rule", rule, "--format", "json"]);
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    findings
        .iter()
        .map(|row| {
            assert_eq!(row["rule_number"].to_string(), rule);
            row["line"].as_u64().unwrap()
        })
        .collect()
}

#[test]
fn anonymous_constants_do_not_name_rust_literals() {
    let project = Fixture::new("rust-anonymous-constant-literal");
    project.write(
        "lib.rs",
        r#"const LABEL: &str = "ready";
const _: &str = "ready";
const _: () = {
    fn budget() -> usize { 128 }
};
"#,
    );
    assert_eq!(review_lines(&project, "22"), [2, 4]);
}

#[test]
fn python_pattern_and_exception_bindings_replace_imports() {
    let project = Fixture::new("python-imports-shadowed-by-pattern-and-exception");
    project.write(
        "states.py",
        r#"from enum import Enum
class State(Enum):
    ready = "ready"
class Parent: pass
match Parent:
    case Enum:
        class Config(Enum):
            mode = "external"
from typing import Final
def handle():
    try:
        raise RuntimeError
    except RuntimeError as Final:
        retries: Final = 14
        return retries
handle()
"#,
    );
    assert_eq!(review_lines(&project, "23"), [8, 14]);
}

#[test]
fn standard_constructors_survive_qualification_and_expression_wrappers() {
    let project = Fixture::new("rust-standard-materialization-through-wrappers");
    project.write(
        "lib.rs",
        r#"use std::collections::{HashSet, hash_map::RandomState};
mod custom {
    pub struct Vec;
    impl Vec { pub fn new() -> Self { Self } }
}
fn build() {
    let _ = <Vec<u8>>::new();
    let _ = (Vec::<u8>::new)();
    let _ = HashSet::<u8>::with_hasher(RandomState::new());
    let _ = HashSet::<u8>::with_capacity_and_hasher(8, RandomState::new());
    let _ = r#Vec::<u8>::r#new();
    let _ = (0..4).r#collect::<Vec<_>>();
    vec![0u8];
    let _ = <[u8]>::to_vec(&[0]);
    let _ = <Vec<_> as From<_>>::from([0u8]);
    let _: Vec<_> = std::iter::FromIterator::from_iter([1u8]);
    let _: Vec<_> = FromIterator::from_iter([1u8]);
    let _ = <custom::Vec>::new();
    let _ = (custom::Vec::new)();
}
"#,
    );
    assert_eq!(
        review_lines(&project, "24"),
        [7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17]
    );
}

#[test]
fn loop_let_else_is_a_branch_but_a_local_function_has_its_own_scope() {
    let project = Fixture::new("rust-loop-with-let-else");
    project.write(
        "lib.rs",
        r#"fn process(rows: &[Option<u32>]) {
    for row in rows {
        let Some(value) = row else { continue };
        fn evaluate(row: Option<u32>) {
            let Some(value) = row else { return };
            drop(value);
        }
        evaluate(Some(*value));
    }
}
"#,
    );
    assert_eq!(review_lines(&project, "25"), [3]);
}

#[test]
fn python_explicit_builtin_paths_keep_their_constructor_checks() {
    let project = Fixture::new("python-direct-tuple-constructor");
    project.write(
        "build.py",
        r#"import builtins
import collections
def build(items, custom):
    empty = tuple()
    materialized = builtins.list(items)
    ordered = builtins.sorted(materialized)
    queue = collections.deque(ordered)
    custom.list(items)
    custom.tuple(items)
    return builtins.tuple(queue)
"#,
    );
    assert_eq!(review_lines(&project, "24"), [4, 5, 6, 7, 10]);
    assert_eq!(review_lines(&project, "26"), [4, 10]);
}

#[test]
fn nested_functions_in_trait_implementations_own_their_signature() {
    let project = Fixture::new("rust-local-function-inside-trait-method");
    project.write(
        "lib.rs",
        r#"trait Sink { fn send(&self, value: String); }
struct Log;
impl Sink for Log {
    fn send(&self, value: String) {
        fn write(value: String) { drop(value); }
        write(value);
    }
}
fn count(_: std::primitive::usize, _: core::primitive::i32) {}
"#,
    );
    assert_eq!(review_lines(&project, "50"), [1, 5]);
}

#[test]
fn mutable_closure_scope_accepts_a_reason_after_call_delimiters() {
    let project = Fixture::new("rust-mutable-scope-in-closure-argument");
    project.write(
        "lib.rs",
        r#"fn normalize(rows: &[String]) {
    rows.iter().for_each(|row| {
        let mut text = row.trim().to_owned();
        text.make_ascii_lowercase();
        drop(text);
    }); // boring:reason[51] Normalize after trimming and immediately consume each row.
    rows.iter().for_each(|row| {
        let mut text = row.trim().to_owned();
        text.make_ascii_lowercase();
        drop(text);
    });
}
"#,
    );
    assert_eq!(review_lines(&project, "51"), [11]);
}

#[test]
#[ignore = "requires rust-analyzer and rust-src"]
fn aliases_and_parenthesized_impl_targets_retain_their_resolved_owner() {
    let project = Fixture::new("rust-aliased-error-and-parenthesized-owner");
    project.write(
        "Cargo.toml",
        "[package]\nname = \"semantic-edges\"\nversion = \"0.0.0\"\nedition = \"2024\"\n",
    );
    std::fs::create_dir(project.0.join("src")).unwrap();
    project.write(
        "src/lib.rs",
        r#"pub mod model {
    pub struct Invoice;
    use std::error::Error as Failure;
    #[derive(Debug)]
    pub struct Rejected;
    impl std::fmt::Display for Rejected {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("failure") }
    }
    impl Failure for Rejected {}
    pub const VALUE: usize = 1;
    pub const LOCAL: usize = 2;
}
mod misplaced {
    impl (crate::model::Invoice) { pub fn process() {} }
}
mod published {
    pub use crate::model::{VALUE as Amount, LOCAL as SingleUse};
}
pub mod left;
pub mod right;
"#,
    );
    project.write(
        "src/left.rs",
        "pub fn send(_: crate::model::Rejected) -> usize { crate::published::Amount + crate::published::SingleUse }",
    );
    project.write(
        "src/right.rs",
        "pub fn receive(_: crate::model::Rejected) -> usize { crate::published::Amount }",
    );
    let result = cli()
        .current_dir(&project.0)
        .env("CARGO_NET_OFFLINE", "true")
        .args(["check", "--rule", "27,46,47,48", "--format", "json"])
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    let sites: Vec<_> = findings
        .iter()
        .map(|row| {
            (
                row["line"].as_u64().unwrap(),
                row["rule_number"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        sites,
        [(5, 47), (5, 48), (10, 46), (14, 27)],
        "{findings:?}"
    );
}
