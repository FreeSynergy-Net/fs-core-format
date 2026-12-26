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
/// The most nested components (`BEGIN:` without its `END:` yet) or JSON levels.
pub const DEPTH_MAX: usize = 8;
/// The most calendar objects (events, tasks, groups) in one text.
pub const OBJECTS_MAX: usize = 1000;
/// The most bytes of one text member (title, description) that is carried.
pub const STRING_MAX: usize = 16 * 1024;
/// The most words (keywords, categories) of one object.
pub const WORDS_MAX: usize = 64;

/// The checks of an iCalendar text that need no parser: bytes, line length, unfolded length, nesting depth, component count.
pub(crate) fn precheck_ical(text: &str) -> Result<(), CalendarError> {
    if text.len() > TEXT_MAX {
        return Err(CalendarError::new(Problem::TextTooLong));
    }
    let mut unfolded = 0usize;
    let (mut depth, mut begins) = (0usize, 0usize);
    for line in text.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if line.len() > LINE_MAX {
            return Err(CalendarError::new(Problem::LineTooLong));
        }
        // A continuation line starts with a space or a tab and belongs to the line before it.
        if line.starts_with([' ', '\t']) {
            unfolded += line.len();
        } else {
            unfolded = line.len();
            let upper = line.get(..6).map(str::to_ascii_uppercase);
            match upper.as_deref() {
                Some("BEGIN:") => {
                    depth += 1;
                    begins += 1;
                    if depth > DEPTH_MAX {
                        return Err(CalendarError::new(Problem::TooDeep));
                    }
                    if begins > OBJECTS_MAX * 4 {
                        return Err(CalendarError::new(Problem::TooManyObjects));
                    }
                }
                _ if line.len() >= 4 && line[..4].eq_ignore_ascii_case("END:") => {
                    depth = depth.saturating_sub(1);
                }
                _ => {}
            }
        }
        if unfolded > UNFOLDED_LINE_MAX {
            return Err(CalendarError::new(Problem::LineTooLong));
        }
    }
    Ok(())
}
