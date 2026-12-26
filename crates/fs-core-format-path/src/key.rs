//! The compare key of a name: the NFC form, optionally case folded, bounded after the fold.
//!
//! Pattern: Specification - a key is defined by the word and the text only; Value Object - the key is a plain `String`.

use std::fmt;

use icu_casemap::CaseMapper;
use unicode_normalization::UnicodeNormalization;

use crate::name::{NameProblem, check_name};

/// The longest compare key in bytes. It is checked after the fold, because the fold can make a name longer.
pub const KEY_MAX_BYTES: usize = 1020;

/// The Unicode version of the normalization data, taken from the dependency. The case fold data (`caseless`) is the
/// version of `icu_casemap`; a change of either crate is a reviewable change and a test pins this value.
pub const UNICODE_VERSION: (u8, u8, u8) = unicode_normalization::UNICODE_VERSION;

/// How two names are compared.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KeyWord {
    /// The NFC form of the text: names are equal when their canonical forms are equal.
    Exact,
    /// NFC, then the Unicode full case fold, then NFC again. Compatibility forms (fullwidth letters) are not folded.
    Case,
}

/// Why a key cannot be made.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KeyProblem {
    /// The input is no valid name.
    Name(NameProblem),
    /// The key is longer than [`KEY_MAX_BYTES`] after the fold.
    TooLong,
}

impl KeyProblem {
    /// The fixed kebab code of the refusal.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Name(problem) => problem.code(),
            Self::TooLong => "key-too-long",
        }
    }
}

impl fmt::Display for KeyProblem {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Name(problem) => problem.fmt(out),
            Self::TooLong => out.write_str("the compare key is too long"),
        }
    }
}

impl std::error::Error for KeyProblem {}

impl From<NameProblem> for KeyProblem {
    fn from(problem: NameProblem) -> Self {
        Self::Name(problem)
    }
}

/// The compare key of a name.
///
/// # Errors
/// [`KeyProblem::Name`] when [`check_name`] refuses the text; [`KeyProblem::TooLong`] when the key is longer than
/// [`KEY_MAX_BYTES`].
pub fn key(word: KeyWord, text: &str) -> Result<String, KeyProblem> {
    check_name(text)?;
    let composed: String = text.nfc().collect();
    let result = match word {
        KeyWord::Exact => composed,
        KeyWord::Case => CaseMapper::new().fold_string(&composed).nfc().collect(),
    };
    if result.len() > KEY_MAX_BYTES {
        return Err(KeyProblem::TooLong);
    }
    Ok(result)
}
