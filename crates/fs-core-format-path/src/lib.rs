//! The path format: how the names of members in a folder tree are checked and compared.
//!
//! One name is one line of free text (a file or folder name). [`check_name`] is the one check for it: it refuses what a
//! person cannot see, what a terminal would act on, and what a path would take for structure. [`key`] gives the text two
//! names are compared by, and [`PathFormat`] says which key a root uses. The Unicode data comes from maintained crates; the
//! data that runs is named by [`data_stamp`]: a host that stores keys keeps it next to them, compares it at start and re-keys when it changes.
//!
//! `check_name` is format-independent. The Portable format adds: the characters `: * ? " < > |` and the Windows device
//! names (`CON`, `PRN`, `AUX`, `NUL`, `COM1`-`COM9`, `LPT1`-`LPT9`, also with an extension) are refused by
//! `PathFormat::check` and `PathFormat::compare_key`, never by `check_name` or `key`. Whole-path length is the host's
//! bound, not the name's.
//!
//! Limits, stated on purpose: U+200C, U+200D and U+FE0F are refused in member names (they are default ignorable), so
//! emoji variation sequences cannot be member names in the Portable format. The three data sets (normalization, case fold, properties) come from one
//! ICU4X family but ICU4X exposes no Unicode version constant, so [`data_stamp`] (a full sweep of every code point) is the only record of the data in use. Compatibility forms
//! (fullwidth letters) are not folded.
//!
//! Pattern: Specification - `check_name` is one predicate over a name; Strategy - `PathFormat` picks the compare key.

mod fingerprint;
mod format;
mod key;
mod name;

pub use fingerprint::{DATA_STAMP_VERSION, data_stamp};
pub use format::PathFormat;
pub use key::{KEY_MAX_BYTES, KeyProblem, KeyWord, key};
pub use name::{NAME_MAX_BYTES, NameProblem, check_name};
