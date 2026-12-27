//! The input schema of the ONE tool that starts a workflow.
//!
//! Pattern: Builder - the host hands the declared input names of the workflows; this writes the JSON schema of the tool
//! arguments the reader [`crate::read_workflow_start`] accepts, so the two never drift: `workflow`, `module`, `word`, `subject`
//! as text, and `inputs` as ONE object with one text property per declared input and no other property.

use fs_core_command::ParamName;
use serde_json::{Map, Value, json};

use crate::error::{McpError, Problem};

/// The JSON input schema of the start tool for the declared input names (plain names, without the `input-` prefix).
///
/// # Errors
/// An [`McpError`] (`ParamName`) naming the first input that is no parameter name; a name given twice is written once.
pub fn workflow_start_schema(declared_inputs: &[&str]) -> Result<String, McpError> {
    let mut properties = Map::new();
    for name in declared_inputs {
        ParamName::input(name).map_err(|_| McpError::in_param(Problem::ParamName, name))?;
        properties.insert((*name).to_owned(), json!({ "type": "string" }));
    }
    let text = json!({ "type": "string" });
    let schema = json!({
        "type": "object",
        "properties": {
            "workflow": text,
            "module": text,
            "word": text,
            "subject": { "type": "string", "description": "an object id" },
            "inputs": { "type": "object", "properties": Value::Object(properties), "additionalProperties": false }
        },
        "additionalProperties": false
    });
    Ok(schema.to_string())
}
