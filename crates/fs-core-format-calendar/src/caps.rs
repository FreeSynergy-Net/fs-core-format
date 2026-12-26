//! The bounds of one reading and the checks that run BEFORE the foreign parser.
//!
//! Pattern: Specification (each bound is one named number; the pre-check is a single pass over the bytes).

use crate::error::{CalendarError, Problem};

/// The most bytes of one calendar text.
pub const TEXT_MAX: usize = 1 << 20;
/// The most bytes of one physical line (before unfolding).
pub const LINE_MAX: usize = 4096;
/// The most bytes of one unfolded line (a line with its continuation lines).
pub const UNFOLDED_LINE_MAX: usize = 32 * 1024;
/// The most nested components (`BEGIN:` without its `END:` yet) of an iCalendar text.
pub const DEPTH_MAX: usize = 8;
/// The most nested JSON levels (objects and arrays) of a JSCalendar text; the legal shapes (a group of events with their
/// participants and recurrence overrides) stay well below it.
pub const JSON_DEPTH_MAX: usize = 16;
/// The most JSON objects and arrays in one JSCalendar text, all levels together.
pub const JSON_NODES_MAX: usize = 20_000;
/// The most calendar objects (events, tasks, groups) in one text, nested ones counted too.
pub const OBJECTS_MAX: usize = 1000;
/// The most bytes of one text member (title, description) that is carried.
pub const STRING_MAX: usize = 16 * 1024;
/// The most words (keywords, categories) of one object.
pub const WORDS_MAX: usize = 64;

/// The checks of an iCalendar text that need no parser: bytes, line length, unfolded length, nesting depth, component count.
///
/// RFC 5545 folds a line anywhere (also inside `BEGIN`), so the nesting and the count are read on the UNFOLDED logical line,
/// the way the parser reads it; only the first bytes of each logical line are kept for that.
pub(crate) fn precheck_ical(text: &str) -> Result<(), CalendarError> {
    if text.len() > TEXT_MAX {
        return Err(CalendarError::new(Problem::TextTooLong));
    }
    // A carriage return that is not the first half of CRLF is no line end for this check, and a parser that reads it as one would
    // see lines this check does not: refused before the parser.
    if text
        .as_bytes()
        .windows(2)
        .any(|pair| pair[0] == b'\r' && pair[1] != b'\n')
        || text.as_bytes().last() == Some(&b'\r')
    {
        return Err(CalendarError::new(Problem::Syntax));
    }
    let mut nesting = Nesting::default();
    let mut head: Vec<u8> = Vec::with_capacity(HEAD);
    let mut unfolded = 0usize;
    for line in text.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if line.len() > LINE_MAX {
            return Err(CalendarError::new(Problem::LineTooLong));
        }
        let bytes = line.as_bytes();
        if matches!(bytes.first(), Some(b' ' | b'\t')) {
            // A continuation line belongs to the logical line before it; its first character is the fold.
            unfolded += bytes.len() - 1;
            let room = HEAD.saturating_sub(head.len());
            head.extend_from_slice(&bytes[1..bytes.len().min(1 + room)]);
        } else {
            nesting.line(&head)?;
            head.clear();
            head.extend_from_slice(&bytes[..bytes.len().min(HEAD)]);
            unfolded = bytes.len();
        }
        if unfolded > UNFOLDED_LINE_MAX {
            return Err(CalendarError::new(Problem::LineTooLong));
        }
    }
    nesting.line(&head)
}

/// The bytes of a logical line that tell `BEGIN:` from `END:`.
const HEAD: usize = 6;

/// The nesting of components and their count, read line by line.
#[derive(Default)]
struct Nesting {
    depth: usize,
    begins: usize,
}

impl Nesting {
    fn line(&mut self, head: &[u8]) -> Result<(), CalendarError> {
        if head.len() >= 6 && head[..6].eq_ignore_ascii_case(b"BEGIN:") {
            self.depth += 1;
            self.begins += 1;
            if self.depth > DEPTH_MAX {
                return Err(CalendarError::new(Problem::TooDeep));
            }
            if self.begins > OBJECTS_MAX * 4 {
                return Err(CalendarError::new(Problem::TooManyObjects));
            }
        } else if head.len() >= 4 && head[..4].eq_ignore_ascii_case(b"END:") {
            self.depth = self.depth.saturating_sub(1);
        }
        Ok(())
    }
}

/// The checks of a JSCalendar text that need no parser: bytes, nesting depth, number of objects and arrays. One pass over the
/// bytes that knows only strings, escapes and brackets; it does not judge the JSON, the parser does.
pub(crate) fn precheck_js(text: &str) -> Result<(), CalendarError> {
    if text.len() > TEXT_MAX {
        return Err(CalendarError::new(Problem::TextTooLong));
    }
    let (mut depth, mut nodes) = (0usize, 0usize);
    let (mut in_string, mut escaped) = (false, false);
    for byte in text.bytes() {
        if in_string {
            match (escaped, byte) {
                (true, _) => escaped = false,
                (false, b'\\') => escaped = true,
                (false, b'"') => in_string = false,
                _ => {}
            }
            continue;
        }
        match byte {
            b'"' => in_string = true,
            b'{' | b'[' => {
                depth += 1;
                nodes += 1;
                if depth > JSON_DEPTH_MAX {
                    return Err(CalendarError::new(Problem::TooDeep));
                }
                if nodes > JSON_NODES_MAX {
                    return Err(CalendarError::new(Problem::TooManyObjects));
                }
            }
            b'}' | b']' => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    Ok(())
}
