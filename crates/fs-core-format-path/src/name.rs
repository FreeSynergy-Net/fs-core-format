//! The name check: one free-text member name, refused when it is empty, long, invisible, a control or a path part.
//!
//! Pattern: Specification - one predicate over the text; the refusal is a closed enum that never echoes the text.

use std::fmt;

use icu_properties::CodePointSetData;
use icu_properties::props::DefaultIgnorableCodePoint;

/// The longest member name in bytes (UTF-8), checked on the raw text before anything is copied.
pub const NAME_MAX_BYTES: usize = 255;

/// Why a member name is refused. The offending character is never part of the text of a refusal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NameProblem {
    /// The name is empty.
    Empty,
    /// The name is longer than [`NAME_MAX_BYTES`].
    TooLong,
    /// A control character (category Cc) or a line or paragraph separator: a name is one line.
    Control,
    /// A bidirectional direction control.
    Bidirectional,
    /// A character that is a Unicode `Default_Ignorable_Code_Point` (draws nothing).
    Invisible,
    /// A `/` or a `\`: a name holds no path separator.
    Separator,
    /// The name is `.` or `..`.
    Dots,
    /// A leading or trailing space, or a trailing dot.
    Edge,
    /// One of `: * ? " < > |`, which the Portable format refuses (`PathFormat::check` gives it; `check_name` never does).
    Reserved,
    /// A device name (`CON`, `NUL`, ...) that the Portable format refuses (`PathFormat::check` gives it; `check_name` never does).
    DeviceName,
}

impl NameProblem {
    /// The fixed kebab code of the refusal.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Empty => "name-empty",
            Self::TooLong => "name-too-long",
            Self::Control => "name-control",
            Self::Bidirectional => "name-bidirectional",
            Self::Invisible => "name-invisible",
            Self::Separator => "name-separator",
            Self::Dots => "name-dots",
            Self::Edge => "name-edge",
            Self::Reserved => "name-reserved",
            Self::DeviceName => "name-device",
        }
    }
}

impl fmt::Display for NameProblem {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let words = match self {
            Self::Empty => "the name is empty",
            Self::TooLong => "the name is too long",
            Self::Control => "the name holds a control character",
            Self::Bidirectional => "the name holds a direction control",
            Self::Invisible => "the name holds an invisible character",
            Self::Separator => "the name holds a path separator",
            Self::Dots => "the name is a dot name",
            Self::Edge => "the name starts or ends with a space or ends with a dot",
            Self::Reserved => "the name holds a character the portable format refuses",
            Self::DeviceName => "the name is a device name the portable format refuses",
        };
        out.write_str(words)
    }
}

impl std::error::Error for NameProblem {}

/// Checks one member name.
///
/// # Errors
/// The first [`NameProblem`] found: length first (on the raw text), then each character in order, then the whole-name rules.
pub fn check_name(text: &str) -> Result<(), NameProblem> {
    if text.is_empty() {
        return Err(NameProblem::Empty);
    }
    if text.len() > NAME_MAX_BYTES {
        return Err(NameProblem::TooLong);
    }
    let ignorable = CodePointSetData::new::<DefaultIgnorableCodePoint>();
    for c in text.chars() {
        if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}') {
            return Err(NameProblem::Control);
        }
        if matches!(c, '\u{61C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
        {
            return Err(NameProblem::Bidirectional);
        }
        if ignorable.contains(c) {
            return Err(NameProblem::Invisible);
        }
        if c == '/' || c == '\\' {
            return Err(NameProblem::Separator);
        }
    }
    if text == "." || text == ".." {
        return Err(NameProblem::Dots);
    }
    if text.starts_with(' ') || text.ends_with(' ') || text.ends_with('.') {
        return Err(NameProblem::Edge);
    }
    Ok(())
}
