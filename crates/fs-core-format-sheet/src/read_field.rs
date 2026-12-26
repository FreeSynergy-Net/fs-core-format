//! Reading one field of a kind: its kebab name, its type from `basic`, and whether it is a part (`multiple`).
//!
//! Pattern: Interpreter - one table walked once; the `basic` words map onto the closed field types and nothing else.
//!
//! `basic` maps: `text` to `Text`, `multilineText` to `FreeText`, `dateTime` to `Utc`, `flag` to `Bool`, `choice` to an enum of
//! its `choices`, `reference` to `Ref` (with its `target`). Every other word, `mediaType` among them, is `basic-unknown`.
//! The field's `label` is checked as a text key and not carried: the forms show it, the host builds no label.

use std::collections::HashSet;

use crate::read::{checked_optional, checked_text};
use crate::table::Section;
use crate::{Fault, FieldData, FieldType, MAX_PART_ROWS, PartSource, SheetError, names};

/// The names the host adds to every table itself.
const RESERVED: [&str; 2] = ["id", "object"];

/// One field as read: a plain field (with `read_only` and the reference target) or a part.
pub(crate) enum ReadField {
    /// A field of the kind's table.
    Plain {
        data: FieldData,
        read_only: bool,
        target: Option<String>,
    },
    /// A `multiple` field: an owned part with one field `value`.
    Part(PartSource),
}

impl ReadField {
    pub(crate) fn name(&self) -> &str {
        match self {
            Self::Plain { data, .. } => &data.name,
            Self::Part(part) => &part.name,
        }
    }
}

fn basic(section: &mut Section) -> Result<FieldType, SheetError> {
    let word = section.text("basic")?;
    let field_type = match word.as_str() {
        "text" => FieldType::Text,
        "multilineText" => FieldType::FreeText,
        "dateTime" => FieldType::Utc,
        "flag" => FieldType::Bool,
        "reference" => FieldType::Ref,
        "choice" => FieldType::Enum(Vec::new()),
        _ => return Err(section.error(Fault::BasicUnknown, "basic")),
    };
    if matches!(field_type, FieldType::Enum(_)) {
        return choices(section).map(FieldType::Enum);
    }
    if section.has("choices") {
        return Err(section.error(Fault::ChoicesMisplaced, "choices"));
    }
    Ok(field_type)
}

fn choices(section: &mut Section) -> Result<Vec<String>, SheetError> {
    let words = section.texts("choices")?;
    if words.is_empty() {
        return Err(section.error(Fault::ChoicesMissing, "choices"));
    }
    let mut seen = HashSet::new();
    for word in &words {
        names::choice(word).map_err(|fault| section.error(fault, "choices"))?;
        if !seen.insert(word.as_str()) {
            return Err(section.error(Fault::ChoiceTwice, "choices"));
        }
    }
    Ok(words)
}

pub(crate) fn field(mut section: Section) -> Result<ReadField, SheetError> {
    let name = checked_text(&mut section, "name", names::field_name)?;
    if RESERVED.contains(&name.as_str()) {
        return Err(section.error(Fault::FieldNameReserved, "name"));
    }
    let field_type = basic(&mut section)?;
    let is_reference = field_type == FieldType::Ref;
    let target = checked_optional(&mut section, "target", names::object_name)?;
    if target.is_some() != is_reference {
        return Err(section.error(Fault::SheetEntryUnknown, "target"));
    }
    let required = section.flag("required")?;
    let read_only = section.flag("read_only")?;
    let multiple = section.flag("multiple")?;
    let max = section.number("max", 1, i64::from(MAX_PART_ROWS))?;
    checked_optional(&mut section, "label", names::text_key)?;
    let read = if multiple {
        if is_reference || required || read_only {
            return Err(section.error(Fault::MultipleUnsupported, "multiple"));
        }
        let max = max
            .and_then(|n| u32::try_from(n).ok())
            .ok_or_else(|| section.error(Fault::MultipleWithoutMax, "max"))?;
        ReadField::Part(PartSource {
            name,
            max,
            fields: vec![FieldData::required("value", field_type)],
        })
    } else {
        if max.is_some() {
            return Err(section.error(Fault::MultipleUnsupported, "max"));
        }
        let data = FieldData {
            name,
            field_type,
            required,
        };
        ReadField::Plain {
            data,
            read_only,
            target,
        }
    };
    section.finish()?;
    Ok(read)
}
