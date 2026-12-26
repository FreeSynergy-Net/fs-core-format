//! What is found out about one thing: the evidence of each answer, the candidates and the plain `Finding`.
//!
//! Pattern: Value Object (the `Finding`) made by one pure function. The caller reads the head (at most `HEAD_MAX` bytes) and
//! hands in the declarations it trusts; this crate never reads a file, holds no list of formats and never ranks equal answers.

mod evidence;
mod find;
mod finding;
mod source;

pub use evidence::{Candidate, Evidence, Presence, RuleRef, Trust};
pub use find::{CANDIDATES_MAX, HEAD_MAX, NAME_MAX, find};
pub use finding::Finding;
pub use source::Source;
