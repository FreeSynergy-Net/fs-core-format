//! The tolerant duration reader.
//!
//! Pattern: Adapter (foreign spellings of a duration to the one `Span` of `fs-core-time`, which reads one canonical spelling
//! only). A spelling the span cannot hold exactly (a fraction of a second) is read lossy and reported as such.

use fs_core_time::{SPAN_LIMITS, Span};

/// A span read from a foreign spelling, and whether something was dropped on the way.
pub(crate) struct ReadSpan {
    pub(crate) span: Span,
    /// A fraction of a second was cut off.
    pub(crate) lossy: bool,
}

/// Reads `[P][nW][nD][T[nH][nM][nS]]` in any order of presence, `PT90S`, `P1W`, `PT1H0M` and `PT1.5S` included. A sign, an
/// unknown unit, a number over the limits of [`Span`] or any other shape is `None`.
pub(crate) fn read_span(text: &str) -> Option<ReadSpan> {
    let mut rest = text.strip_prefix('P')?;
    let (mut days, mut seconds) = (0_u64, 0_u64);
    let (mut in_time, mut lossy, mut any) = (false, false, false);
    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix('T') {
            if in_time {
                return None;
            }
            in_time = true;
            rest = after;
            continue;
        }
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        if digits == 0 || digits > 10 {
            return None;
        }
        let number: u64 = rest[..digits].parse().ok()?;
        rest = &rest[digits..];
        let mut fraction = false;
        if let Some(after) = rest.strip_prefix(['.', ',']) {
            let count = after.bytes().take_while(u8::is_ascii_digit).count();
            if count == 0 || count > 9 {
                return None;
            }
            fraction = true;
            rest = &after[count..];
        }
        let unit = rest.bytes().next()?;
        // The unit is one ASCII letter; a multi-byte character is no unit, and slicing inside it would panic.
        if !unit.is_ascii() {
            return None;
        }
        rest = &rest[1..];
        if fraction && !(in_time && unit == b'S') {
            return None;
        }
        lossy |= fraction;
        any = true;
        let (day_part, second_part) = match (in_time, unit) {
            (false, b'W') => (number.checked_mul(7)?, 0),
            (false, b'D') => (number, 0),
            (true, b'H') => (0, number.checked_mul(3600)?),
            (true, b'M') => (0, number.checked_mul(60)?),
            (true, b'S') => (0, number),
            _ => return None,
        };
        days = days.checked_add(day_part)?;
        seconds = seconds.checked_add(second_part)?;
    }
    if !any {
        return None;
    }
    // The foreign parser clamps a huge number of seconds to exactly the limit of a span; that value is not trusted.
    if seconds >= SPAN_LIMITS.seconds {
        return None;
    }
    let span = Span::new(u32::try_from(days).ok()?, seconds).ok()?;
    Some(ReadSpan { span, lossy })
}
