// #[path = "ignored.rs"] mod unused;
#[cfg_attr(test, doc = "path = is documentation here")]
pub mod query;

pub const EXAMPLE: &str = r#"#[path = "ignored.rs"] mod sample;"#;
