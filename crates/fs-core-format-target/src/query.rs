//! The query of a target text: `name=value` parts joined by `&`.
//!
//! Pattern: Interpreter - one pass over the parts, each checked on its own, the bounds held as it goes.

use std::collections::HashSet;

use fs_core_contract::command::{MAX_PARAMS, MAX_VALUE, ParamName};

use super::{Fault, TargetError, percent};

/// The params of a query, in the order written.
pub(crate) fn parse(query: &str) -> Result<Vec<(ParamName, String)>, TargetError> {
    if query.is_empty() {
        return Err(TargetError::new(Fault::EmptyQuery));
    }
    let mut seen = HashSet::new();
    let mut params = Vec::new();
    for part in query.split('&') {
        let (name_text, value_text) = part
            .split_once('=')
            .filter(|(name, _)| !name.is_empty())
            .ok_or_else(|| TargetError::in_param(Fault::QueryPart, part))?;
        if params.len() == MAX_PARAMS {
            return Err(TargetError::new(Fault::TooManyParams));
        }
        let name = ParamName::parse(name_text)
            .map_err(|_| TargetError::in_param(Fault::ParamName, name_text))?;
        if !seen.insert(name.clone()) {
            return Err(TargetError::in_param(Fault::DuplicateParam, name_text));
        }
        let value = percent::decode(value_text).map_err(|f| TargetError::in_param(f, name_text))?;
        if value.len() > MAX_VALUE {
            return Err(TargetError::in_param(Fault::ValueTooLong, name_text));
        }
        params.push((name, value));
    }
    Ok(params)
}
