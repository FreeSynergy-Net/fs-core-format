//! One text on one line, reversibly: the escape that keeps attacker bytes from a terminal, a log and an AI reader.
//!
//! Pattern: Codec - one plain function; the text a module or a reader gives is unchecked, so what a terminal would act on
//! or a reader cannot see is written as an escape and never raw. The escape is canonical: the set below cannot change later.

use std::fmt::Write;

/// Whether `c` is written as `\u{..}`: C0 controls (but not tab, line feed and carriage return), DEL, C1 controls, the line
/// and paragraph separators, the bidirectional controls, the zero-width space, the byte order mark, the word joiner, the
/// soft hyphen (U+00AD), the Mongolian vowel separator (U+180E), the invisible operators (U+2061 to U+2064), the
/// interlinear annotation characters (U+FFF9 to U+FFFB), the tag characters (U+E0000 to U+E007F), the variation selectors
/// supplement (U+E0100 to U+E01EF), the combining grapheme joiner (U+034F), the Hangul fillers (U+115F, U+1160, U+3164,
/// U+FFA0) and the Khmer inherent vowels (U+17B4, U+17B5).
///
/// These last groups draw nothing and can hide text from a person or carry it to an AI reader, so they are escaped like
/// the zero-width space. Not escaped on purpose: U+FE00 to U+FE0F (emoji and CJK variation selectors, the same reason as
/// U+200C and U+200D) and U+180B to U+180D (Mongolian free variation selectors, needed by Mongolian text).
///
/// U+200C and U+200D (zero-width non-joiner and joiner) stay raw on purpose, because emoji sequences and Persian and Indic
/// text need them.
#[must_use]
pub fn is_hidden(c: char) -> bool {
    matches!(c, '\u{0}'..='\u{8}' | '\u{B}' | '\u{C}' | '\u{E}'..='\u{1F}' | '\u{7F}'..='\u{9F}')
        || matches!(
            c,
            '\u{61C}' | '\u{200E}' | '\u{200F}' | '\u{2028}' | '\u{2029}'
        )
        || matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
        || matches!(
            c,
            '\u{200B}' | '\u{FEFF}' | '\u{2060}' | '\u{AD}' | '\u{180E}'
        )
        || matches!(c, '\u{2061}'..='\u{2064}' | '\u{FFF9}'..='\u{FFFB}')
        || matches!(c, '\u{E0000}'..='\u{E007F}' | '\u{E0100}'..='\u{E01EF}')
        || matches!(
            c,
            '\u{34F}' | '\u{115F}' | '\u{1160}' | '\u{17B4}' | '\u{17B5}' | '\u{3164}' | '\u{FFA0}'
        )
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
            c if is_hidden(c) => {
                let _ = write!(out, "\\u{{{:X}}}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out
}

/// The most bytes of a label to show: a label is untrusted display text and a reader must not hand on an unbounded one.
pub const LABEL_MAX: usize = 256;

/// A label to show: [`one_line`] of it, cut so the result is at most [`LABEL_MAX`] bytes. The cut is at a character
/// boundary and never inside an escape (a character whose escape does not fit is left out with everything after it).
#[must_use]
pub fn label_to_show(label: &str) -> String {
    let mut out = String::new();
    let mut one = [0_u8; 4];
    for c in label.chars() {
        let piece = one_line(c.encode_utf8(&mut one));
        if out.len() + piece.len() > LABEL_MAX {
            break;
        }
        out.push_str(&piece);
    }
    out
}
