//! The path format of a root: which names it accepts and which compare key its names use.
//!
//! Pattern: Strategy - the root names its format; the host asks the format, never the operating system.

use crate::key::{KeyProblem, KeyWord, key};
use crate::name::{NameProblem, check_name};

/// The path format of a root.
///
/// `Portable` and `Linux` are the entries today. Formats of the other operating system families (Windows, macOS) are LATER
/// entries of this same enum. A host always asks the root's `PathFormat`, never the operating system part.
///
/// The portable format refuses more than any one filesystem, never less. Beyond [`check_name`] it refuses:
/// the characters `: * ? " < > |` ([`NameProblem::Reserved`]) and the Windows device names `CON`, `PRN`, `AUX`, `NUL`,
/// `CONIN$`, `CONOUT$`, `COM1` to `COM9` and `LPT1` to `LPT9` (also with the superscript digits 1 to 3), compared without
/// regard to case on the part before the FIRST dot, with trailing spaces of that part ignored, so `nul`, `Nul.tar.gz` and
/// `nul .txt` are refused while `console`, `com10` and `nullable` are accepted ([`NameProblem::DeviceName`]).
///
/// It does not bound a whole path (that is the host's limit, not the name's). A name made only of dots is already refused
/// by [`check_name`]. [`check_name`] and [`key`] stay format-independent building blocks.
///
/// `Linux` is the format of a root on a Linux disk: it adds no rule to [`check_name`] (a colon, a star or `nul` is a name
/// there) and its names are compared exactly: two names that differ only in case are two names (`Report` and `report` can
/// both exist). The compare key is the NFC form without a case fold ([`KeyWord::Exact`]): the tree compares canonical
/// forms, never raw bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PathFormat {
    /// Names equal under the full case fold are the same name.
    Portable,
    /// Names are the same when their NFC forms are equal: case counts, no case fold.
    Linux,
}

impl PathFormat {
    /// Checks one member name under this format: [`check_name`] first, then the rules of the format.
    ///
    /// # Errors
    /// The [`NameProblem`] found.
    pub fn check(self, text: &str) -> Result<(), NameProblem> {
        check_name(text)?;
        match self {
            Self::Portable => check_portable(text),
            Self::Linux => Ok(()),
        }
    }

    /// The compare key of a name in this format; the name is checked by [`PathFormat::check`] first.
    ///
    /// # Errors
    /// [`KeyProblem::Name`] when the format refuses the name; otherwise see [`key`].
    pub fn compare_key(self, text: &str) -> Result<String, KeyProblem> {
        self.check(text)?;
        match self {
            Self::Portable => key(KeyWord::Case, text),
            Self::Linux => key(KeyWord::Exact, text),
        }
    }
}

fn check_portable(text: &str) -> Result<(), NameProblem> {
    if text.contains([':', '*', '?', '"', '<', '>', '|']) {
        return Err(NameProblem::Reserved);
    }
    let stem = text.split('.').next().unwrap_or(text).trim_end_matches(' ');
    if is_device_name(stem) {
        return Err(NameProblem::DeviceName);
    }
    Ok(())
}

fn is_device_name(stem: &str) -> bool {
    let upper = stem.to_uppercase();
    if matches!(
        upper.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) {
        return true;
    }
    let mut chars = upper.chars();
    let family: String = chars.by_ref().take(3).collect();
    if family != "COM" && family != "LPT" {
        return false;
    }
    let rest: Vec<char> = chars.collect();
    matches!(rest.as_slice(), [digit] if matches!(digit, '1'..='9' | '\u{B9}' | '\u{B2}' | '\u{B3}'))
}
