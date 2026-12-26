//! The path format: how the names of members in a folder tree are checked and compared.
//!
//! One name is one line of free text (a file or folder name). [`check_name`] is the one check for it: it refuses what a
//! person cannot see, what a terminal would act on, and what a path would take for structure. [`key`] gives the text two
//! names are compared by, and [`PathFormat`] says which key a root uses. The Unicode data comes from maintained crates; the
//! release in use is named by [`ICU4X_RELEASE`], so a change of version is a visible change.
//!
//! `check_name` is format-independent. The Portable format adds: the characters `: * ? " < > |` and the Windows device
//! names (`CON`, `PRN`, `AUX`, `NUL`, `COM1`-`COM9`, `LPT1`-`LPT9`, also with an extension) are refused by
//! `PathFormat::check` and `PathFormat::compare_key`, never by `check_name` or `key`. Whole-path length is the host's
//! bound, not the name's.
//!
//! Limits, stated on purpose: U+200C, U+200D and U+FE0F are refused in member names (they are default ignorable), so
//! emoji variation sequences cannot be member names in the Portable format. [`ICU4X_RELEASE`] names the one release that the
//! normalization, the case fold and the property data all come from (ICU4X exposes no Unicode version constant). Compatibility forms
//! (fullwidth letters) are not folded.
//!
//! Pattern: Specification - `check_name` is one predicate over a name; Strategy - `PathFormat` picks the compare key.

mod format;
mod key;
mod name;

pub use format::PathFormat;
pub use key::{ICU4X_RELEASE, KEY_MAX_BYTES, KeyProblem, KeyWord, key};
pub use name::{NAME_MAX_BYTES, NameProblem, check_name};
