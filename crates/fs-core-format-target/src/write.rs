//! Writing a target and its params as target text: the inverse of reading.
//!
//! Pattern: Interpreter - the same grammar, run backwards; the text of the target is the contract crate's own.

use std::collections::HashSet;

use fs_core_contract::command::{MAX_PARAMS, MAX_TARGET_TEXT, MAX_VALUE, ParamName, Target};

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
    if params.len() + usize::from(separator == '&') > MAX_PARAMS {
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
        if value.len() > MAX_VALUE {
            return Err(TargetError::in_param(Fault::ValueTooLong, place));
        }
        text.push(separator);
        text.push_str(place);
        text.push('=');
        text.push_str(&percent::encode(value));
        separator = '&';
    }
    if text.len() > MAX_TARGET_TEXT {
        return Err(TargetError::new(Fault::TooLong));
    }
    Ok(text)
}
