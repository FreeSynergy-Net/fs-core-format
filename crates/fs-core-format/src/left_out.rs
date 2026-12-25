//! What a reading or a write left out.
//!
//! Pattern: Value Object - one thing that was not carried, with the reason; nothing is dropped silently.

/// Something of the file (or of the tree) that was left out, with the reason. The person sees the list before anything is
/// sent, and after an export.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct LeftOut {
    /// What it was, as far as it could be named (a part of the file, a field); empty when it had no name.
    pub what: String,
    /// Why it was left out, one line.
    pub reason: String,
}

impl LeftOut {
    /// One thing that was left out.
    #[must_use]
    pub fn new(what: &str, reason: &str) -> Self {
        Self {
            what: what.into(),
            reason: reason.into(),
        }
    }
}
