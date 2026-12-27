//! The refusal of a text: a plain reason and nothing of the text.
//!
//! Pattern: Value Object - one reason word, compared by value; it carries no value of the refused text.

/// The text was refused. The reason is for the audit and the log; it carries no value of the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TomlRefused {
    /// What is wrong, in plain words.
    pub reason: &'static str,
}

/// The reason of a text whose first key is not its expected `format`.
pub const FIRST_KEY_REASON: &str =
    "the first key of the file is not `format` with the expected value";

/// The reason of a text that does not fit the struct of the caller (an unknown field, a missing field, a wrong type, a duplicate key).
pub const FIT_REASON: &str = "the file does not fit its format";
