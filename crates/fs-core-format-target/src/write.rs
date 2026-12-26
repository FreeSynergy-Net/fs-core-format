//! Writing a target and its params as target text: the inverse of reading.
//!
//! Pattern: Interpreter - the same grammar, run backwards; the text of the target is the command crate's own.

use std::collections::HashSet;

use fs_core_command::{LIMITS, ParamName, Target};

use super::read::FRONTEND_PARAM;
use super::{Fault, TargetError, percent};

/// The target text of `target` and `params`, in the order given; a program's frontend comes first.
///
/// Reading the result gives `target` and `params` back.
///
/// # Errors
/// A [`TargetError`] for what could not be read back: a bound, a name twice, or a param called `frontend` on a program.
pub fn render(target: &Target, params: &[(ParamName, String)]) -> Result<String, TargetError> {
    let mut text = target.text();
    let mut separator = if text.contains('?') { '&' } else { '?' };
    let mut seen = HashSet::new();
    if params.len() + usize::from(separator == '&') > LIMITS.params {
        return Err(TargetError::new(Fault::TooManyParams));
    }
    for (name, value) in params {
        let place = name.as_str();
        if matches!(target, Target::Program { .. }) && place == FRONTEND_PARAM {
            return Err(TargetError::in_param(Fault::ReservedParam, place));
        }
        if !seen.insert(name) {
            return Err(TargetError::in_param(Fault::DuplicateParam, place));
        }
        if value.len() > LIMITS.text_bytes {
            return Err(TargetError::in_param(Fault::ValueTooLong, place));
        }
        text.push(separator);
        text.push_str(place);
        text.push('=');
        text.push_str(&percent::encode(value));
        separator = '&';
    }
    if text.len() > LIMITS.target_text_bytes {
        return Err(TargetError::new(Fault::TooLong));
    }
    Ok(text)
}
