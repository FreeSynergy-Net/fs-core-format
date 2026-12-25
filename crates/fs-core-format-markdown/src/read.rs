//! Reading the commands out of a markdown text.
//!
//! Pattern: Adapter (the events of a `CommonMark` reader; links and images only).

use fs_core_contract::command::{Command, Mode};
use fs_core_format_target::parse as parse_target;
use pulldown_cmark::{Event, Parser, Tag, TagEnd};

use crate::error::{MarkdownError, Problem};

/// The longest text read, in bytes (a code ceiling).
pub const DOCUMENT_MAX: usize = 1 << 20;
/// The most `fs:` links read from one text (a code ceiling).
pub const FOUND_MAX: usize = 1024;

/// The scheme of a command; lower case only, so `FS:` stays an ordinary link.
const SCHEME: &str = "fs:";

/// One `fs:` link of a text: its label and what it asks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// The label (the link text or the alt text); never part of the command.
    pub label: String,
    /// The command, or the refusal of its syntax.
    pub command: Result<Command, MarkdownError>,
}

/// The command a link destination gives for the mode of its link (`Act` for a link, `Render` for an image).
///
/// `Ok(None)` is an ordinary link (any other scheme).
///
/// # Errors
/// The syntax of the `fs:` target, or a bound of the command.
pub fn destination_command(
    destination: &str,
    mode: Mode,
) -> Result<Option<Command>, MarkdownError> {
    if !destination.starts_with(SCHEME) {
        return Ok(None);
    }
    let (target, params) =
        parse_target(destination).map_err(|e| MarkdownError::new(Problem::Target(e)))?;
    Command::new(mode, target, params)
        .map(Some)
        .map_err(|e| MarkdownError::new(Problem::Command(e)))
}

/// Every `fs:` link and image of a text, in reading order. Other links are skipped. A bad `fs:` target is a
/// refused item, not a failure of the whole text, so the rest of the text still renders.
///
/// # Errors
/// The text is longer than [`DOCUMENT_MAX`] or holds more than [`FOUND_MAX`] `fs:` links.
pub fn commands(text: &str) -> Result<Vec<Found>, MarkdownError> {
    if text.len() > DOCUMENT_MAX {
        return Err(MarkdownError::new(Problem::DocumentTooLong));
    }
    let mut found: Vec<Found> = Vec::new();
    // The open link or image: its mode, its destination and the label read so far.
    let mut open: Option<(Mode, String, String)> = None;
    for event in Parser::new(text) {
        match event {
            Event::Start(Tag::Link { dest_url, .. }) => {
                open = Some((Mode::Act, dest_url.to_string(), String::new()));
            }
            Event::Start(Tag::Image { dest_url, .. }) => {
                open = Some((Mode::Render, dest_url.to_string(), String::new()));
            }
            Event::Text(part) | Event::Code(part) => {
                if let Some((_, _, label)) = open.as_mut() {
                    label.push_str(&part);
                }
            }
            Event::End(TagEnd::Link | TagEnd::Image) => {
                let Some((mode, destination, label)) = open.take() else {
                    continue;
                };
                let command = match destination_command(&destination, mode) {
                    Ok(None) => continue,
                    Ok(Some(command)) => Ok(command),
                    Err(error) => Err(error),
                };
                if found.len() == FOUND_MAX {
                    return Err(MarkdownError::new(Problem::TooManyLinks));
                }
                found.push(Found { label, command });
            }
            _ => {}
        }
    }
    Ok(found)
}
