//! The one target text of FreeSynergy commands, read and written; syntax only.
//!
//! One grammar serves the command line, markdown and html (they each decide for themselves what is not an `fs:` text):
//!
//! 1. `fs:<module>.<word>[?params]` is a word of a module.
//! 2. `fs:object/<kind>/<id>[?params]` is an object (the id is the lower-case hyphenated UUIDv7 text).
//! 3. `fs:program/<name>[?frontend=<name>[&params]]` is a program, optionally in one frontend.
//! 4. `fs:workflow/<name>[?params]` is a workflow.
//!
//! Params are `name=value` joined by `&`; a name is a checked kebab name and appears at most once; a value is UTF-8,
//! percent-encoded (only `A-Z a-z 0-9 - . _ ~` stand raw). Bounds are those of the command crate: 2 KiB of text, 32
//! params, 1 KiB per value. The word of case 1 is the canonical command word: a standard's name from the synonym catalog
//! (`createItem`, any case) is read as the word it stands for. The format does not know whether a word exists or is allowed.
//!
//! Pattern: Interpreter - a small grammar read into the one value of the command crate, and written back (its inverse).

mod error;
mod percent;
mod query;
mod read;
mod word;
mod write;

pub use error::{Fault, TargetError};
pub use read::{Parsed, parse};
pub use write::render;

/// The scheme every command text starts with, including the colon.
pub const SCHEME: &str = "fs:";
