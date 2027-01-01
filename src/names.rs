//! Writing names as gram text and as Cypher text (ADR-002 section 2.6,
//! ADR-006 section 2.5, ADR-008 section 2.4; research R6).

use gram_value::Value;

fn is_symbol(text: &str) -> bool {
    let mut chars = text.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-' | '@'))
}

/// `-?(0|[1-9][0-9]*)`
fn is_integer(text: &str) -> bool {
    let digits = text.strip_prefix('-').unwrap_or(text);
    match digits.as_bytes() {
        [] => false,
        [b'0'] => true,
        [b'1'..=b'9', rest @ ..] => rest.iter().all(u8::is_ascii_digit),
        _ => false,
    }
}

/// Write `text` with the escapes of a quoted gram text.
///
/// With `escape_slashes`, for a name, a `/` in the leading run of blanks and slashes is
/// escaped as `\/`. In tree-sitter-gram 0.6.1 a comment token (`//...` or `/**...*/`) can
/// start where a quoted text starts (SPIKE-003). A value is written as it is (ADR-013
/// section 2.5).
fn escape_into(out: &mut String, text: &str, specials: &[(char, &str)], escape_slashes: bool) {
    let mut leading = escape_slashes;
    for c in text.chars() {
        if leading && c == '/' {
            out.push_str("\\/");
            continue;
        }
        if !c.is_whitespace() {
            leading = false;
        }
        match specials.iter().find(|(s, _)| *s == c) {
            Some((_, escape)) => out.push_str(escape),
            None => out.push(c),
        }
    }
}

fn backticked(text: &str, escape_slashes: bool) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('`');
    escape_into(
        &mut out,
        text,
        &[
            ('`', "\\`"),
            ('\\', "\\\\"),
            ('\n', "\\n"),
            ('\r', "\\r"),
            ('\t', "\\t"),
            ('\u{8}', "\\b"),
            ('\u{c}', "\\f"),
        ],
        escape_slashes,
    );
    out.push('`');
    out
}

/// A string value as gram text: double quoted (ADR-025 sections 2.2 and 2.7).
pub fn string_literal(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    escape_into(
        &mut out,
        text,
        &[
            ('"', "\\\""),
            ('\\', "\\\\"),
            ('\n', "\\n"),
            ('\r', "\\r"),
            ('\t', "\\t"),
            ('\u{8}', "\\b"),
            ('\u{c}', "\\f"),
        ],
        false,
    );
    out.push('"');
    out
}

/// A property value as gram text: every plain string double quoted, a tagged string inline, and
/// anything else as gram-value writes it. The reason, when the value has no gram text.
pub fn value_text(value: &Value) -> Result<String, String> {
    Ok(match value {
        Value::String(s) => string_literal(s),
        Value::Tagged(t) => {
            let quoted = backticked(t.content(), false);
            format!("{}{quoted}", t.tag())
        }
        Value::Array(items) => {
            let mut parts = Vec::with_capacity(items.len());
            for item in items.iter() {
                if matches!(item, Value::Array(_) | Value::Map(_)) {
                    return Err("an array holds only scalars".to_string());
                }
                parts.push(value_text(item)?);
            }
            format!("[{}]", parts.join(", "))
        }
        other => other.to_text().map_err(|ds| {
            ds.into_iter()
                .map(|d| d.message)
                .collect::<Vec<_>>()
                .join("; ")
        })?,
    })
}

/// `value` with its text tags left off, in an array too: what it means (ADR-025 section 2.3).
pub(crate) fn without_text_tag(value: &Value) -> Value {
    match value {
        Value::Tagged(t) if crate::typed::TEXT_TAGS.contains(&t.tag()) => {
            Value::string(t.content().to_string())
        }
        Value::Array(items) => Value::array(items.iter().map(without_text_tag)),
        other => other.clone(),
    }
}

/// The text of the one value that the texts `earlier` and `later` stand for, or `None` when they
/// differ in more than text tags. A tag is kept, and of two the later one.
pub(crate) fn same_value(earlier: &str, later: &str) -> Option<String> {
    if earlier == later {
        return Some(later.to_string());
    }
    // Only a tag can make two texts of one value differ, and a tag is written with a backtick.
    if !earlier.contains('`') && !later.contains('`') {
        return None;
    }
    let (a, b) = (read_value(earlier)?, read_value(later)?);
    if without_text_tag(&a) != without_text_tag(&b) {
        return None;
    }
    let pick = |a: &Value, b: &Value| match (a, b) {
        (Value::Tagged(_), Value::String(_)) => a.clone(),
        _ => b.clone(),
    };
    let united = match (&a, &b) {
        (Value::Array(x), Value::Array(y)) => {
            Value::array(x.iter().zip(y.iter()).map(|(x, y)| pick(x, y)))
        }
        _ => pick(&a, &b),
    };
    value_text(&united).ok()
}

/// The value a text written by [`value_text`] stands for.
fn read_value(text: &str) -> Option<Value> {
    let low = gram_frame::lower(&format!("(x {{v: {text}}})"));
    let found = low
        .frame
        .rows()
        .iter()
        .find_map(|r| r.props.get("v").cloned());
    found
}

/// An element identifier as gram text: a bare integer or symbol when it
/// can be one, otherwise a backtick-quoted name. Text that starts with `@`
/// and the words `true` and `false` are quoted (ADR-002 section 2.6).
pub fn identifier(text: &str) -> String {
    if is_integer(text) || (is_symbol(text) && text != "true" && text != "false") {
        text.to_string()
    } else {
        backticked(text, true)
    }
}

/// A label, relationship type or property key as gram text.
pub fn name(text: &str) -> String {
    if is_symbol(text) {
        text.to_string()
    } else {
        backticked(text, true)
    }
}

/// A label or relationship type as a backtick-quoted Cypher name, with a
/// backtick doubled. Fails on a NUL, which Cypher text cannot carry.
pub fn cypher_name(text: &str) -> Result<String, NulInName> {
    if text.contains('\0') {
        return Err(NulInName);
    }
    Ok(format!("`{}`", text.replace('`', "``")))
}

/// A name contained a NUL character.
#[derive(Debug, PartialEq, Eq)]
pub struct NulInName;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifier_bare_integer() {
        assert_eq!(identifier("42"), "42");
        assert_eq!(identifier("0"), "0");
        assert_eq!(identifier("-7"), "-7");
    }

    #[test]
    fn identifier_leading_zero_is_not_an_integer() {
        assert_eq!(identifier("007"), "`007`");
        assert_eq!(identifier("-0"), "-0");
        assert_eq!(identifier("-00"), "`-00`");
    }

    #[test]
    fn identifier_bare_symbol() {
        assert_eq!(identifier("a"), "a");
        assert_eq!(identifier("_x.y-z@w"), "_x.y-z@w");
        assert_eq!(identifier("n0"), "n0");
    }

    #[test]
    fn identifier_quotes_what_a_symbol_cannot_hold() {
        assert_eq!(identifier("my id"), "`my id`");
        assert_eq!(identifier("@x"), "`@x`");
        assert_eq!(identifier("true"), "`true`");
        assert_eq!(identifier("false"), "`false`");
        assert_eq!(identifier(""), "``");
        assert_eq!(identifier("1a"), "`1a`");
    }

    #[test]
    fn identifier_escapes() {
        assert_eq!(identifier("a`b"), "`a\\`b`");
        assert_eq!(identifier("a\\b"), "`a\\\\b`");
        assert_eq!(identifier("a\nb\rc\td"), "`a\\nb\\rc\\td`");
        // other control characters are written raw (ADR-002 2.6)
        assert_eq!(identifier("a\u{1}b"), "`a\u{1}b`");
    }

    #[test]
    fn name_is_a_symbol_or_backticked() {
        assert_eq!(name("Person"), "Person");
        assert_eq!(name("KNOWS"), "KNOWS");
        assert_eq!(name("my type"), "`my type`");
        assert_eq!(name("@k"), "`@k`");
        assert_eq!(name("1x"), "`1x`");
        assert_eq!(name("a`b"), "`a\\`b`");
        assert_eq!(name("true"), "true");
    }

    #[test]
    fn cypher_name_doubles_backticks() {
        assert_eq!(cypher_name("Person").unwrap(), "`Person`");
        assert_eq!(cypher_name("a`b").unwrap(), "`a``b`");
        assert_eq!(cypher_name("my type").unwrap(), "`my type`");
        assert_eq!(cypher_name("").unwrap(), "``");
    }

    #[test]
    fn cypher_name_rejects_nul() {
        assert!(cypher_name("a\0b").is_err());
    }
}
