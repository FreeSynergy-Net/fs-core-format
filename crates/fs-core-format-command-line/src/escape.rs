//! One text on one line, reversibly: the escape of a line and its inverse.
//!
//! Pattern: Codec - two plain functions, the inverse of each other; the text a module gives is unchecked, so what a
//! terminal would act on is written as an escape and never raw.

use std::fmt::Write;

use crate::Problem;

/// Whether `c` is written as `\u{..}`: C0 controls (but not tab, line feed and carriage return), DEL, C1 controls, the line
/// and paragraph separators and the bidirectional controls.
fn hidden(c: char) -> bool {
    matches!(c, '\u{0}'..='\u{8}' | '\u{B}' | '\u{C}' | '\u{E}'..='\u{1F}' | '\u{7F}'..='\u{9F}')
        || matches!(
            c,
            '\u{61C}' | '\u{200E}' | '\u{200F}' | '\u{2028}' | '\u{2029}'
        )
        || matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

/// `text` on one line: a backslash is `\\`; line feed, carriage return and tab are `\n`, `\r`, `\t` (two characters);
/// every other control, separator and bidirectional control is `\u{XXXX}` with upper-case hexadecimal; the rest stays.
#[must_use]
pub fn one_line(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if hidden(c) => {
                let _ = write!(out, "\\u{{{:X}}}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out
}

/// The text of a line written by [`one_line`]. It accepts exactly the lines `one_line` writes, so the two are inverse to each
/// other on both sides: `unescape_line(one_line(x)) == x` for every text, and `one_line(unescape_line(l)) == l` for every
/// line it accepts.
///
/// # Errors
/// [`Problem::BadEscape`] for a lone backslash at the end, an escape other than `\\`, `\n`, `\r`, `\t` and `\u{..}`, and a
/// `\u{..}` that is not one to six hexadecimal digits of a character; [`Problem::NotCanonical`] for a well-formed line that
/// [`one_line`] would not write (lower-case hex, leading zeros, an escape of a character that stays raw, `\u{9}` for a
/// tab): one text has exactly one line. The canonical width is the shortest upper-case hexadecimal (`\u{1B}`, `\u{61C}`).
pub fn unescape_line(line: &str) -> Result<String, Problem> {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('\\') => out.push('\\'),
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some('t') => out.push('\t'),
            Some('u') => out.push(unicode(&mut chars)?),
            _ => return Err(Problem::BadEscape),
        }
    }
    if one_line(&out) == line {
        Ok(out)
    } else {
        Err(Problem::NotCanonical)
    }
}

/// The `{XXXX}` after `\u`.
fn unicode(chars: &mut std::str::Chars<'_>) -> Result<char, Problem> {
    if chars.next() != Some('{') {
        return Err(Problem::BadEscape);
    }
    let mut digits = String::new();
    loop {
        match chars.next() {
            Some('}') => break,
            Some(c) if c.is_ascii_hexdigit() && digits.len() < 6 => digits.push(c),
            _ => return Err(Problem::BadEscape),
        }
    }
    u32::from_str_radix(&digits, 16)
        .ok()
        .and_then(char::from_u32)
        .ok_or(Problem::BadEscape)
}
