//! Why a program file is refused, and where.
//!
//! Pattern: Value Object - a closed list of faults with the key path they happened at.

use std::fmt;

use fs_core_command::{FormatName, Refusal, RefusalCode};
use fs_core_format::one_line;

use crate::FORMAT_NAME;

/// The longest key path kept in an error, in bytes; a longer one is cut at a character boundary.
const PLACE_MAX: usize = 256;

/// What is wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Fault {
    /// The text is longer than 64 KiB.
    TooLong,
    /// The text is not TOML.
    NotToml,
    /// `format` is not the first key.
    FormatNotFirst,
    /// `format` is not `fs-program/1`.
    WrongFormat,
    /// A key the format does not know.
    UnknownKey,
    /// A required key is missing.
    MissingKey,
    /// A value has the wrong type.
    WrongType,
    /// A name is not a checked name.
    BadName,
    /// The version is not a semantic version.
    BadVersion,
    /// A module requirement is not a version requirement.
    BadRequirement,
    /// A description path is not relative inside the package.
    BadPath,
    /// A name is given twice among the modules or among the frontends.
    Duplicate,
    /// More modules or frontends than allowed.
    TooMany,
    /// No frontend has `start = true`.
    NoStart,
    /// More than one frontend has `start = true`.
    SeveralStart,
}

impl Fault {
    /// The fault in words.
    #[must_use]
    pub const fn words(self) -> &'static str {
        match self {
            Self::TooLong => "program file too long",
            Self::NotToml => "not TOML",
            Self::FormatNotFirst => "format is not the first key",
            Self::WrongFormat => "format is not fs-program/1",
            Self::UnknownKey => "unknown key",
            Self::MissingKey => "missing key",
            Self::WrongType => "wrong type of value",
            Self::BadName => "not a checked name",
            Self::BadVersion => "not a semantic version",
            Self::BadRequirement => "not a version requirement",
            Self::BadPath => "not a relative path inside the package",
            Self::Duplicate => "name given twice",
            Self::TooMany => "too many entries",
            Self::NoStart => "no frontend with start = true",
            Self::SeveralStart => "more than one frontend with start = true",
        }
    }
}

/// A refused program file: the fault and the key path it happened at (`program.name`, `frontend[1].description`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProgramFileError {
    fault: Fault,
    place: String,
}

impl ProgramFileError {
    pub(crate) fn new(fault: Fault, place: impl Into<String>) -> Self {
        let mut place = place.into();
        place.truncate(place.floor_char_boundary(PLACE_MAX));
        Self { fault, place }
    }

    /// The fault.
    #[must_use]
    pub const fn fault(&self) -> Fault {
        self.fault
    }

    /// The key path (at most 256 bytes, raw: escape it with `one_line` before showing it); empty when the fault is about the whole text.
    #[must_use]
    pub fn place(&self) -> &str {
        &self.place
    }

    /// The refusal `program-file-syntax` with the fault and its place as the detail.
    ///
    /// # Panics
    /// Never: the format name is a checked kebab word.
    #[must_use]
    pub fn refusal(&self) -> Refusal {
        let format = FormatName::parse(FORMAT_NAME).expect("a kebab format name");
        let mut detail = self.to_string();
        detail.truncate(detail.floor_char_boundary(1024));
        Refusal {
            code: RefusalCode::FormatSyntax(format),
            detail: Some(detail),
        }
    }
}

impl fmt::Display for ProgramFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.fault.words())?;
        if self.place.is_empty() {
            Ok(())
        } else {
            write!(f, " ({})", one_line(&self.place))
        }
    }
}

impl std::error::Error for ProgramFileError {}
