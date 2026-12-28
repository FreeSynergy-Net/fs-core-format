//! A reference to the context of a run: `${ $context.<step>.<field> }`, the whole text.
//!
//! Pattern: Value Object - the ONE scanner of a context reference; the run resolves it, in one place, when the command is made.

use crate::error::{Problem, WorkflowError};

/// The longest step or field name, in bytes.
const PART_MAX: usize = 64;

/// A reference to a field of an earlier step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContextRef {
    step: String,
    field: String,
}

fn part_ok(part: &str) -> bool {
    !part.is_empty()
        && part.len() <= PART_MAX
        && part
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
}

impl ContextRef {
    /// The reference when `text` IS one, whole; `Ok(None)` for any other text.
    ///
    /// # Errors
    /// [`Problem::ContextForm`] for a text that starts like a reference (`${`) and ends like one (`}`) but is not well formed.
    pub fn scan(text: &str) -> Result<Option<Self>, WorkflowError> {
        let Some(inner) = text.strip_prefix("${").and_then(|t| t.strip_suffix('}')) else {
            return Ok(None);
        };
        let form = || WorkflowError::new(Problem::ContextForm);
        let rest = inner.trim().strip_prefix("$context.").ok_or_else(form)?;
        let (step, field) = rest.rsplit_once('.').ok_or_else(form)?;
        if !part_ok(step) || !part_ok(field) {
            return Err(form());
        }
        Ok(Some(Self {
            step: step.to_owned(),
            field: field.to_owned(),
        }))
    }

    /// The step it reads.
    #[must_use]
    pub fn step(&self) -> &str {
        &self.step
    }

    /// The field it reads.
    #[must_use]
    pub fn field(&self) -> &str {
        &self.field
    }
}
