//! Reading one `[[kinds]]` entry: its fields and parts, `sees`, `sets`, `ai_access` and its word policies.
//!
//! Pattern: Interpreter - one table walked once; `sees` maps onto the closed shapes, every other rule onto `Native`.
//!
//! `sees` is an array of tables. No key or an empty array is `Owner`. One entry `{ <flag> = true }` is `Flag` and must
//! name a `flag` field of the kind. One entry `{ via = <reference field> }` or `{ by = "memberships" | "self", ... }` is a
//! rule the host cannot evaluate, `Native`; so is more than one entry (owner only on the generic words, never wider).

use std::collections::HashSet;

use toml::Value;

use crate::read::{checked_optional, checked_text, checked_texts};
use crate::read_command::expect_revision;
use crate::read_field::{ReadField, field};
use crate::table::Section;
use crate::{
    AiAccess, Fault, FieldType, KIND_VERSION, KindSource, MAX_ENTRIES, MAX_FIELDS, Policy,
    PolicyRule, Sees, SheetError, WordSet, names,
};

/// The keys of a membership rule (`by`), all names.
const BY_KEYS: [&str; 8] = ["by", "of", "who", "on", "at", "from", "until", "unless"];

pub(crate) fn kind(mut section: Section) -> Result<(KindSource, Vec<Policy>), SheetError> {
    let key = checked_text(&mut section, "kind", names::kebab)?;
    let object = checked_text(&mut section, "object", names::object_name)?;
    let label = checked_optional(&mut section, "label", names::text_key)?;
    let ai_access = match section.optional_text("ai_access")? {
        None => AiAccess::No,
        Some(word) => AiAccess::from_word(&word)
            .ok_or_else(|| section.error(Fault::WordUnknown, "ai_access"))?,
    };
    let title = checked_text(&mut section, "names", names::field_name)?;
    let read = section
        .sections("field", MAX_FIELDS)?
        .into_iter()
        .map(field)
        .collect::<Result<Vec<_>, _>>()?;
    let mut seen = HashSet::new();
    if let Some(at) = read.iter().position(|f| !seen.insert(f.name().to_owned())) {
        let place = format!("{}[{at}].name", section.place("field"));
        return Err(SheetError::new(Fault::FieldNameTwice, place));
    }
    let mut source = KindSource {
        kind: object,
        key: key.clone(),
        version: KIND_VERSION,
        title,
        label,
        fields: Vec::new(),
        parts: Vec::new(),
        refs: Vec::new(),
        read_only: Vec::new(),
        sees: Sees::Owner,
        sets: sets(&mut section)?,
        ai_access,
        extends: checked_texts(
            &mut section,
            "extends",
            names::object_name,
            Fault::KindTwice,
        )?,
        forms: checked_texts(
            &mut section,
            "forms",
            names::form_reference,
            Fault::KindTwice,
        )?,
    };
    for item in read {
        match item {
            ReadField::Part(part) => source.parts.push(part),
            ReadField::Plain {
                data,
                read_only,
                target,
            } => {
                if read_only {
                    source.read_only.push(data.name.clone());
                }
                if let Some(target) = target {
                    source.refs.push((data.name.clone(), target));
                }
                source.fields.push(data);
            }
        }
    }
    if !source.fields.iter().any(|f| f.name == source.title) {
        return Err(section.error(Fault::SheetEntryUnknown, "names"));
    }
    source.sees = sees(&mut section, &source)?;
    let policies = policies(&mut section, &key)?;
    section.finish()?;
    Ok((source, policies))
}

fn sets(section: &mut Section) -> Result<Vec<WordSet>, SheetError> {
    let mut out = Vec::new();
    for mut entry in section.sections("sets", MAX_ENTRIES)? {
        let word = entry.text("set")?;
        let set = WordSet::from_word(&word).ok_or_else(|| entry.error(Fault::SetUnknown, "set"))?;
        if entry.number("version", 0, i64::MAX)? != Some(1) {
            return Err(entry.error(Fault::SetVersionUnknown, "version"));
        }
        if out.contains(&set) {
            return Err(entry.error(Fault::SetTwice, "set"));
        }
        entry.finish()?;
        out.push(set);
    }
    Ok(out)
}

fn sees(section: &mut Section, kind: &KindSource) -> Result<Sees, SheetError> {
    // A table form (`sees = { via = "author" }`) is `type-wrong` here: the grammar has the array only.
    let entries = section.sections("sees", MAX_ENTRIES)?;
    let count = entries.len();
    let mut shape = Sees::Owner;
    for entry in entries {
        shape = sees_entry(entry, kind)?;
    }
    Ok(if count > 1 { Sees::Native } else { shape })
}

fn sees_entry(mut entry: Section, kind: &KindSource) -> Result<Sees, SheetError> {
    if entry.has("by") {
        match entry.text("by")?.as_str() {
            "memberships" | "self" => {}
            _ => return Err(entry.error(Fault::SeesUnknown, "by")),
        }
        for key in &BY_KEYS[1..] {
            checked_optional(&mut entry, key, names::field_name)?;
        }
        entry.finish()?;
        return Ok(Sees::Native);
    }
    if entry.has("via") {
        let via = checked_text(&mut entry, "via", names::field_name)?;
        if !kind.refs.iter().any(|(name, _)| *name == via) {
            return Err(entry.error(Fault::SheetEntryUnknown, "via"));
        }
        entry.finish()?;
        return Ok(Sees::Native);
    }
    let (pairs, place) = entry.into_entries();
    let [(key, Value::Boolean(true))] = pairs.as_slice() else {
        return Err(SheetError::new(Fault::SeesUnknown, place));
    };
    let place = format!("{place}.{key}");
    let name = names::field_name(key).map_err(|fault| SheetError::new(fault, place.clone()))?;
    match kind.fields.iter().find(|f| f.name == name) {
        None => Err(SheetError::new(Fault::SheetEntryUnknown, place)),
        Some(f) if f.field_type != FieldType::Bool => {
            Err(SheetError::new(Fault::SeesFlagNotFlag, place))
        }
        Some(_) => Ok(Sees::Flag(name)),
    }
}

fn policies(section: &mut Section, kind: &str) -> Result<Vec<Policy>, SheetError> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for mut entry in section.sections("words", MAX_ENTRIES)? {
        let word = checked_text(&mut entry, "word", names::kebab)?;
        if !seen.insert(word.clone()) {
            return Err(entry.error(Fault::WordTwice, "word"));
        }
        let human_only = entry.flag("human_only")?;
        let expect_revision = expect_revision(&mut entry)?;
        let ask = checked_optional(&mut entry, "ask", names::text_key)?;
        entry.finish()?;
        let rule = PolicyRule::Word {
            word,
            human_only,
            expect_revision,
            ask,
        };
        out.push(Policy {
            kind: kind.to_owned(),
            rule,
        });
    }
    for mut entry in section.sections("absent", MAX_ENTRIES)? {
        let word = checked_text(&mut entry, "function", names::kebab)?;
        if !seen.insert(word.clone()) {
            return Err(entry.error(Fault::WordTwice, "function"));
        }
        let reason = checked_text(&mut entry, "reason", names::text_key)?;
        entry.finish()?;
        let rule = PolicyRule::Absent { word, reason };
        out.push(Policy {
            kind: kind.to_owned(),
            rule,
        });
    }
    Ok(out)
}
