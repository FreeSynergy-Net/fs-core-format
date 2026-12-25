//! The export side: the answer of a command as text lines.
//!
//! Pattern: Adapter - the one answer object is written as plain `key: value` lines for a stream.

use fs_core_command::CommandAnswer;

/// A text on one line: a line break becomes a space, so a line stays one line.
fn one_line(text: &str) -> String {
    text.replace(['\n', '\r'], " ")
}

/// The lines of `answer`: `record: <id>`, `object: <id>`, `output: <kind>: <text>`, or `refused: <code>` with a
/// `detail: <text>` line when there is one.
#[must_use]
pub fn answer_lines(answer: &CommandAnswer) -> Vec<String> {
    match answer {
        CommandAnswer::Record(id) => vec![format!("record: {id}")],
        CommandAnswer::Object(id) => vec![format!("object: {id}")],
        CommandAnswer::Output(value) => {
            vec![format!(
                "output: {}: {}",
                value.kind().word(),
                one_line(value.text())
            )]
        }
        CommandAnswer::Refused(refusal) => {
            let mut lines = vec![format!("refused: {}", refusal.code.as_text())];
            if let Some(detail) = &refusal.detail {
                lines.push(format!("detail: {}", one_line(detail)));
            }
            lines
        }
        _ => vec!["answer: unknown".to_owned()],
    }
}
