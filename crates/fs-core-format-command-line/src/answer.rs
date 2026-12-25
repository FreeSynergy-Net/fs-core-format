//! The export side: the answer of a command as text lines.
//!
//! Pattern: Adapter - the one answer object is written as plain `key: value` lines for a stream.

use fs_core_contract::command::{CommandAnswer, WindowState};

const fn window(state: WindowState) -> &'static str {
    match state {
        WindowState::Opened => "opened",
        WindowState::Raised => "raised",
        WindowState::Closed => "closed",
        WindowState::Reused => "reused",
        _ => "unknown",
    }
}

/// The lines of `answer`: `record: <id>`, `object: <id>`, `window: <state>`, or `refused: <code>` with a
/// `detail: <text>` line when there is one (a line break in the detail becomes a space, so a line stays one line).
#[must_use]
pub fn answer_lines(answer: &CommandAnswer) -> Vec<String> {
    match answer {
        CommandAnswer::Record(id) => vec![format!("record: {id}")],
        CommandAnswer::Object(id) => vec![format!("object: {id}")],
        CommandAnswer::WindowState(state) => vec![format!("window: {}", window(*state))],
        CommandAnswer::Refused(refusal) => {
            let mut lines = vec![format!("refused: {}", refusal.code.as_text())];
            if let Some(detail) = &refusal.detail {
                lines.push(format!("detail: {}", detail.replace(['\n', '\r'], " ")));
            }
            lines
        }
        _ => vec!["answer: unknown".to_owned()],
    }
}
