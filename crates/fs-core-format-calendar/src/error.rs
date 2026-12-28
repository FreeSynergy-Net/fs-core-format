//! What can be wrong with a calendar text.
//!
//! Pattern: Value Object (a closed list of faults; the code and the text are fixed, never made from the foreign parser's text
//! or from the input bytes).

use std::fmt;

/// One fault of a calendar text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Problem {
    /// The text is longer than [`crate::TEXT_MAX`].
    TextTooLong,
    /// A line, or a line with its continuation lines, is longer than its bound.
    LineTooLong,
    /// Components or JSON levels are nested deeper than [`crate::DEPTH_MAX`].
    TooDeep,
    /// More than [`crate::OBJECTS_MAX`] objects (or a number of components far beyond it).
    TooManyObjects,
    /// A text member is longer than [`crate::STRING_MAX`], or an object has more than [`crate::WORDS_MAX`] words.
    MemberTooLong,
    /// The stamp given to a writer is outside the years 0 to 9999: the clock of the host is wrong, and a text without `DTSTAMP` would
    /// be refused by strict readers, so nothing is written.
    StampOutOfRange,
    /// The text is not an iCalendar or JSCalendar text of this reader (syntax, an unknown object kind, a missing `uid`).
    Syntax,
}

impl Problem {
    /// The fixed code of this fault, a kebab word: `calendar-` and the fault.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::TextTooLong => "calendar-text-too-long",
            Self::LineTooLong => "calendar-line-too-long",
            Self::TooDeep => "calendar-too-deep",
            Self::TooManyObjects => "calendar-too-many-objects",
            Self::MemberTooLong => "calendar-member-too-long",
            Self::StampOutOfRange => "calendar-stamp-out-of-range",
            Self::Syntax => "calendar-syntax",
        }
    }
}

/// A refused calendar text. It carries the fault and nothing of the input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CalendarError {
    problem: Problem,
}

impl CalendarError {
    pub(crate) const fn new(problem: Problem) -> Self {
        Self { problem }
    }

    /// The fault.
    #[must_use]
    pub const fn problem(&self) -> Problem {
        self.problem
    }

    /// The fixed code of the fault.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        self.problem.code()
    }
}

impl fmt::Display for CalendarError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.problem.code())
    }
}

impl std::error::Error for CalendarError {}
