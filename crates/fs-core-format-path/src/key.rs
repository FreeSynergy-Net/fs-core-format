//! The compare key of a name: the NFC form, optionally case folded, bounded after the fold.
//!
//! Pattern: Specification - a key is defined by the word and the text only; Value Object - the key is a plain `String`.

use std::fmt;

use icu_casemap::CaseMapper;
use icu_normalizer::ComposingNormalizerBorrowed;

use crate::name::{NameProblem, check_name};

/// The longest compare key in bytes. It is checked after the fold, because the fold can make a name longer.
pub const KEY_MAX_BYTES: usize = 1020;

/// The release of the ICU4X family that the normalization, the case fold and the character properties all come from.
///
/// The three crates (`icu_normalizer`, `icu_casemap`, `icu_properties`) are held at this one version by the committed
/// lock (the manifest requires `2.4.0`, no `=` pin in a library), so their compiled Unicode data is one release. ICU4X
/// exposes no constant for the Unicode version of its data, so this release number is the record: a key stored by one release is only stable under the same release, and a
/// change of this value is a visible, reviewable change that needs a re-check of every stored key. A test probes that the
/// data is at least as new as Unicode 16 for all three crates.
pub const ICU4X_RELEASE: (u8, u8, u8) = (2, 4, 0);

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
    let nfc = ComposingNormalizerBorrowed::new_nfc();
    let composed = nfc.normalize(text).into_owned();
    let result = match word {
        KeyWord::Exact => composed,
        KeyWord::Case => nfc
            .normalize(&CaseMapper::new().fold_string(&composed))
            .into_owned(),
    };
    if result.len() > KEY_MAX_BYTES {
        return Err(KeyProblem::TooLong);
    }
    Ok(result)
}
