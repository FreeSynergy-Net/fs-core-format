//! Why a module sheet is refused, and where.
//!
//! Pattern: Value Object - a [`Fault`] and the key path it happened at.

use std::fmt;

use fs_core_format::one_line;

use crate::Fault;

/// The longest key path kept in an error, in bytes; a longer one is cut at a character boundary.
const PLACE_MAX: usize = 256;

/// A refused sheet: the fault and the key path it happened at (`kinds[1].field[2].name`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SheetError {
    fault: Fault,
    place: String,
}

impl SheetError {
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

    /// The key path (at most 256 bytes, raw: show it only through the display, which escapes it); empty when the fault
    /// is about the whole text.
    #[must_use]
    pub fn place(&self) -> &str {
        &self.place
    }
}

impl fmt::Display for SheetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.fault.code(), self.fault.words())?;
        if self.place.is_empty() {
            Ok(())
        } else {
            write!(f, " ({})", one_line(&self.place))
        }
    }
}

impl std::error::Error for SheetError {}
