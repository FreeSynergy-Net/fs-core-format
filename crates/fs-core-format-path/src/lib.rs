//! The path format: how the names of members in a folder tree are checked and compared.
//!
//! One name is one line of free text (a file or folder name). [`check_name`] is the one check for it: it refuses what a
//! person cannot see, what a terminal would act on, and what a path would take for structure. [`key`] gives the text two
//! names are compared by, and [`PathFormat`] says which key a root uses. The Unicode data comes from maintained crates; the
//! version in use is named by [`UNICODE_VERSION`], so a change of version is a visible change.
//!
//! Limits, stated on purpose: U+200C, U+200D and U+FE0F are refused in member names (they are default ignorable), so
//! emoji variation sequences cannot be member names in the Portable format. [`UNICODE_VERSION`] names only the
//! normalization data; the case fold and the property data are the versions of their own crates. Compatibility forms
//! (fullwidth letters) are not folded.
//!
//! Pattern: Specification - `check_name` is one predicate over a name; Strategy - `PathFormat` picks the compare key.

mod format;
mod key;
mod name;

pub use format::PathFormat;
pub use key::{KEY_MAX_BYTES, KeyProblem, KeyWord, UNICODE_VERSION, key};
pub use name::{NAME_MAX_BYTES, NameProblem, check_name};
