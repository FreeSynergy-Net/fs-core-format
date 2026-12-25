//! The program file, format `fs-program/1` (`program.toml`): one program's name, version, title key, icon name, modules
//! and frontends, read from TEXT.
//!
//! The format reads no file: the host reads `<package root>/program.toml` through the OS facts of the connector and hands
//! the text here (at most 64 KiB). Unknown keys, missing keys, a wrong type, more than 16 modules or frontends, not
//! exactly one frontend with `start = true`, and a description path that is not relative inside the package are refused
//! with `program-file-syntax`. Packaging, summary and catalog data are not in this file.
//!
//! The command it gives is `Render` of the program with no frontend and no params: the part that opens the window picks
//! the start frontend (`ProgramFile::start_frontend`).
//!
//! Pattern: Interpreter - a small TOML document read into one value; Value Object - the result is plain, checked data.

mod error;
mod model;
mod names;
mod read;
mod table;

pub use error::{Fault, ProgramFileError};
pub use model::{Frontend, ModuleNeed, ProgramFile};
pub use names::{DescriptionPath, IconName, TextKey};
pub use read::{parse, parse_command};

/// The registered format and its major, the first key of every program file.
pub const FORMAT_KEY: &str = "fs-program/1";

/// The format name in refusal codes: `program-file-syntax`.
pub const FORMAT_NAME: &str = "program-file";

/// The longest program file, in bytes.
pub const MAX_TEXT: usize = 64 * 1024;

/// The most modules, and the most frontends, a program file names.
pub const MAX_ENTRIES: usize = 16;
