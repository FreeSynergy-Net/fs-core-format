//! Reading a module sheet from its text: the root keys, the requirements and the projections; kinds and commands have
//! their own readers.
//!
//! Pattern: Interpreter - the TOML tables are walked once; every check names its key path.

use std::collections::HashSet;

use fs_core_value::{CheckedName, ModuleName};
use semver::{Version, VersionReq};
use toml::{Table, Value};

use crate::read_command::command;
use crate::read_kind::kind;
use crate::table::Section;
use crate::{
    Fault, KindSource, MAX_COMMANDS, MAX_ENTRIES, MAX_KINDS, MAX_TEXT, ModuleSheet, Projection,
    ProjectionKind, Requirement, Rights, Scope, SheetError, member_check, names, shadow, via,
};

/// `result` with its fault placed at `place`.
pub(crate) fn at<T>(result: Result<T, Fault>, place: String) -> Result<T, SheetError> {
    result.map_err(|fault| SheetError::new(fault, place))
}

/// The text under `key`, checked by `check`.
pub(crate) fn checked_text(
    section: &mut Section,
    key: &str,
    check: fn(&str) -> Result<String, Fault>,
) -> Result<String, SheetError> {
    let text = section.text(key)?;
    at(check(&text), section.place(key))
}

/// The optional text under `key`, checked by `check`.
pub(crate) fn checked_optional(
    section: &mut Section,
    key: &str,
    check: fn(&str) -> Result<String, Fault>,
) -> Result<Option<String>, SheetError> {
    let Some(text) = section.optional_text(key)? else {
        return Ok(None);
    };
    at(check(&text), section.place(key)).map(Some)
}

/// The list of texts under `key`, each checked by `check`, none twice.
pub(crate) fn checked_texts(
    section: &mut Section,
    key: &str,
    check: fn(&str) -> Result<String, Fault>,
    twice: Fault,
) -> Result<Vec<String>, SheetError> {
    let place = section.place(key);
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for text in section.texts(key)? {
        let value = at(check(&text), place.clone())?;
        if !seen.insert(value.clone()) {
            return Err(SheetError::new(twice, place));
        }
        out.push(value);
    }
    Ok(out)
}

fn version(section: &mut Section, key: &str) -> Result<Version, SheetError> {
    let text = section.text(key)?;
    Version::parse(&text).map_err(|_| section.error(Fault::VersionInvalid, key))
}

/// Read `text` as a module sheet.
///
/// # Errors
/// A [`SheetError`] naming the fault and the key path.
pub fn parse(text: &str) -> Result<ModuleSheet, SheetError> {
    if text.len() > MAX_TEXT {
        return Err(SheetError::new(Fault::TooLong, ""));
    }
    let table: Table = text
        .parse()
        .map_err(|_| SheetError::new(Fault::NotToml, ""))?;
    let mut root = Section::new(table, "");
    let module = root.text("module")?;
    let module =
        ModuleName::parse(&module).map_err(|_| root.error(Fault::NameInvalid, "module"))?;
    let contract = checked_text(&mut root, "contract", names::kebab)?;
    let contract_version = version(&mut root, "contract_version")?;
    let scope = match root.text("scope")?.as_str() {
        "own-contract" => Scope::OwnContract,
        _ => return Err(root.error(Fault::WordUnknown, "scope")),
    };
    let level = root.number("form_source_level", 0, 16)?;
    let form_source_level = level
        .and_then(|n| u8::try_from(n).ok())
        .ok_or_else(|| root.error(Fault::KeyMissing, "form_source_level"))?;
    let provides = checked_texts(&mut root, "provides", names::kebab, Fault::KindTwice)?;
    let host = match root.optional_text("host")? {
        None => None,
        Some(text) => {
            Some(VersionReq::parse(&text).map_err(|_| root.error(Fault::VersionInvalid, "host"))?)
        }
    };
    let rights = match root.optional_text("rights")?.as_deref() {
        None | Some("owner-only") => Rights::OwnerOnly,
        Some(_) => return Err(root.error(Fault::WordUnknown, "rights")),
    };
    let requires = requirements(&mut root)?;
    let commands = root
        .sections("commands", MAX_COMMANDS)?
        .into_iter()
        .map(command)
        .collect::<Result<Vec<_>, _>>()?;
    check_commands(&commands)?;
    shadow::check(&commands)?;
    let mut kinds = Vec::new();
    let mut policies = Vec::new();
    for section in root.sections("kinds", MAX_KINDS)? {
        let (source, rules) = kind(section)?;
        kinds.push(source);
        policies.extend(rules);
    }
    check_kinds(&kinds)?;
    via::resolve(&mut kinds)?;
    member_check::check(&kinds)?;
    let projections = projections(&mut root, &kinds)?;
    root.finish()?;
    Ok(ModuleSheet {
        module,
        contract,
        contract_version,
        scope,
        form_source_level,
        provides,
        host,
        rights,
        requires,
        commands,
        kinds,
        policies,
        projections,
    })
}

fn requirements(root: &mut Section) -> Result<Vec<Requirement>, SheetError> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for mut section in root.sections("requires", MAX_ENTRIES)? {
        let name = section.text("module")?;
        let module =
            ModuleName::parse(&name).map_err(|_| section.error(Fault::NameInvalid, "module"))?;
        if !seen.insert(module.clone()) {
            return Err(section.error(Fault::ModuleTwice, "module"));
        }
        let required = section.flag("required")?;
        let at_least = version(&mut section, "at_least")?;
        section.finish()?;
        out.push(Requirement {
            module,
            required,
            at_least,
        });
    }
    Ok(out)
}

fn check_commands(commands: &[crate::CommandSource]) -> Result<(), SheetError> {
    let mut seen = HashSet::new();
    for (at, command) in commands.iter().enumerate() {
        if !seen.insert(command.capability.as_str()) {
            let place = format!("commands[{at}].capability");
            return Err(SheetError::new(Fault::CommandTwice, place));
        }
    }
    Ok(())
}

fn check_kinds(kinds: &[KindSource]) -> Result<(), SheetError> {
    let mut keys = HashSet::new();
    let mut objects = HashSet::new();
    for (at, kind) in kinds.iter().enumerate() {
        if !keys.insert(kind.key.as_str()) || !objects.insert(kind.kind.as_str()) {
            return Err(SheetError::new(Fault::KindTwice, format!("kinds[{at}]")));
        }
    }
    Ok(())
}

fn projections(root: &mut Section, kinds: &[KindSource]) -> Result<Vec<Projection>, SheetError> {
    let Some(value) = root.optional("projections") else {
        return Ok(Vec::new());
    };
    let Value::Table(table) = value else {
        return Err(root.error(Fault::TypeWrong, "projections"));
    };
    if table.len() > MAX_ENTRIES {
        return Err(root.error(Fault::TooMany, "projections"));
    }
    let mut out = Vec::new();
    for (name, value) in table {
        let place = format!("projections.{name}");
        let name = at(names::kebab(&name), place.clone())?;
        let Value::Table(table) = value else {
            return Err(SheetError::new(Fault::TypeWrong, place));
        };
        let mut section = Section::new(table, place);
        let words = checked_texts(
            &mut section,
            "words",
            names::capability,
            Fault::CommandTwice,
        )?;
        let mut parts = Vec::new();
        for mut entry in section.sections("kinds", MAX_ENTRIES)? {
            let key = checked_text(&mut entry, "kind", names::kebab)?;
            let Some(kind) = kinds.iter().find(|k| k.key == key) else {
                return Err(entry.error(Fault::SheetEntryUnknown, "kind"));
            };
            let fields = checked_texts(
                &mut entry,
                "fields",
                names::field_name,
                Fault::FieldNameTwice,
            )?;
            if !fields.iter().all(|f| has_field(kind, f)) {
                return Err(entry.error(Fault::SheetEntryUnknown, "fields"));
            }
            entry.finish()?;
            parts.push(ProjectionKind { kind: key, fields });
        }
        section.finish()?;
        out.push(Projection {
            name,
            words,
            kinds: parts,
        });
    }
    Ok(out)
}

/// Whether `kind` has a field or part named `name` (kebab).
pub(crate) fn has_field(kind: &KindSource, name: &str) -> bool {
    kind.fields.iter().any(|f| f.name == name) || kind.parts.iter().any(|p| p.name == name)
}
