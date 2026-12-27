//! theme: relation_key
//! Preserve PostgreSQL identifier boundaries for adjacent and cross-operation writes.
use sqlparser::ast::ObjectName;
const QUOTE: char = '"';
const ESCAPED: &str = "\"\"";
const DOT: char = '.';

pub(super) fn relation_key(name: &ObjectName) -> Option<String> {
    // Quote each parsed component separately, escaping literal quotes once.
    let mut result = String::new();
    // Unquoted identifiers have already been folded by the SQL lexer.
    for part in &name.0 {
        // Dynamic parts cannot establish a definite relation identity.
        let id = part.as_ident()?;
        // boring:reason[25] Separate components without changing dots within quoted identifiers.
        if !result.is_empty() {
            // Only component boundaries receive an unquoted dot.
            result.push(DOT);
        }
        result.push(QUOTE);
        // Avoid a second string allocation for escaping.
        for ch in id.value.chars() {
            // boring:reason[25] Embedded quotes are doubled in SQL identifiers.
            if ch == QUOTE {
                // Preserve the quote as identifier data.
                result.push_str(ESCAPED);
            } else {
                // Preserve all other characters, including non-ASCII names.
                result.push(ch);
            }
        }
        result.push(QUOTE);
    }
    (!result.is_empty()).then_some(result)
    // boring:reason[51] The canonical key is complete only after the final quoted component.
}
#[cfg(test)]
mod tests_for_relation_key;
