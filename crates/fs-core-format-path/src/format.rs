//! The path format of a root: which compare key its names use.
//!
//! Pattern: Strategy - the root names its format; the host asks the format, never the operating system.

use crate::key::{KeyProblem, KeyWord, key};

/// The path format of a root.
///
/// `Portable` is the only entry today. Formats per operating system family (Windows, macOS, Linux) are LATER entries of
/// this same enum. A host always asks the root's `PathFormat`, never the operating system part. The portable format
/// refuses more than any one filesystem, never less.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PathFormat {
    /// Names equal under the full case fold are the same name.
    Portable,
}

impl PathFormat {
    /// The compare key of a name in this format.
    ///
    /// # Errors
    /// See [`key`].
    pub fn compare_key(self, text: &str) -> Result<String, KeyProblem> {
        match self {
            Self::Portable => key(KeyWord::Case, text),
        }
    }
}
