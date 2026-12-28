//! The input schema of the ONE tool that starts a workflow.
//!
//! Pattern: Builder - the host hands the declared inputs of the workflows; this writes the JSON schema of the tool arguments the
//! reader [`crate::read_workflow_start`] accepts, so a client sees the reader's rules: `subject` as text, `inputs` as ONE object
//! with one text property per declared input and no other property (the declared required ones listed as `required`), and the
//! target either the free pair (`workflow` XOR `module` with `word`) or, for the tool of one workflow, `workflow` pinned as a constant.

use fs_core_command::ParamName;
use serde_json::{Map, Value, json};

use crate::error::{McpError, Problem};

/// One declared input of a workflow: its plain name (no `input-` prefix) and whether a start must give it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SchemaInput<'a> {
    /// The plain name of the input.
    pub name: &'a str,
    /// A start without it is refused by the host.
    pub required: bool,
}

/// What the tool may start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SchemaTarget<'a> {
    /// Any workflow: `workflow` XOR `module` with `word`, as the reader takes it.
    Any,
    /// The tool of ONE workflow: `workflow` is this constant, `module` and `word` are not offered.
    Workflow(&'a str),
}

/// The JSON input schema of the start tool.
///
/// # Errors
/// An [`McpError`]: `ParamName` for an input name that is no parameter name, `DuplicateParam` for an input declared twice (never
/// folded), `StartTarget` for a pinned workflow that is no workflow name.
pub fn workflow_start_schema(
    target: SchemaTarget<'_>,
    inputs: &[SchemaInput<'_>],
) -> Result<String, McpError> {
    let mut properties = Map::new();
    let mut required = Vec::new();
    for input in inputs {
        ParamName::input(input.name)
            .map_err(|_| McpError::in_param(Problem::ParamName, input.name))?;
        if properties
            .insert(input.name.to_owned(), json!({ "type": "string" }))
            .is_some()
        {
            return Err(McpError::in_param(Problem::DuplicateParam, input.name));
        }
        if input.required {
            required.push(Value::String(input.name.to_owned()));
        }
    }
    let mut inputs_schema =
        json!({ "type": "object", "properties": properties, "additionalProperties": false });
    let some_required = !required.is_empty();
    if some_required {
        inputs_schema["required"] = Value::Array(required);
    }
    let text = json!({ "type": "string" });
    let mut schema = json!({
        "type": "object",
        "properties": { "subject": { "type": "string", "description": "an object id" }, "inputs": inputs_schema },
        "additionalProperties": false
    });
    let mut must = Vec::new();
    match target {
        SchemaTarget::Any => {
            schema["properties"]["workflow"] = text.clone();
            schema["properties"]["module"] = text.clone();
            schema["properties"]["word"] = text;
            schema["oneOf"] = json!([
                { "required": ["workflow"], "not": { "anyOf": [{ "required": ["module"] }, { "required": ["word"] }] } },
                { "required": ["module", "word"], "not": { "required": ["workflow"] } }
            ]);
        }
        SchemaTarget::Workflow(name) => {
            fs_core_command::WorkflowName::parse(name)
                .map_err(|_| McpError::in_param(Problem::StartTarget, "workflow"))?;
            schema["properties"]["workflow"] = json!({ "const": name });
            must.push("workflow");
        }
    }
    if some_required {
        must.push("inputs");
    }
    if !must.is_empty() {
        schema["required"] = json!(must);
    }
    Ok(schema.to_string())
}
