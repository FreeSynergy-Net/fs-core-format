//! Reading a program file from its text.
//!
//! Pattern: Interpreter - the TOML tables are walked once; every check names its key path.

use std::collections::HashSet;

use fs_core_contract::command::{Command, FrontendName};
use fs_core_types::names::{CheckedName, ModuleName, ProgramName};
use semver::{Version, VersionReq};
use toml::Table;

use crate::table::Section;
use crate::{
    DescriptionPath, FORMAT_KEY, Fault, Frontend, IconName, MAX_TEXT, ModuleNeed, ProgramFile,
    ProgramFileError, TextKey,
};

fn checked<T>(
    result: Result<T, impl Sized>,
    fault: Fault,
    place: String,
) -> Result<T, ProgramFileError> {
    result.map_err(|_| ProgramFileError::new(fault, place))
}

fn named<T>(result: Result<T, Fault>, place: String) -> Result<T, ProgramFileError> {
    result.map_err(|fault| ProgramFileError::new(fault, place))
}

/// Read `text` as a program file.
///
/// # Errors
/// A [`ProgramFileError`] naming the fault and the key path.
pub fn parse(text: &str) -> Result<ProgramFile, ProgramFileError> {
    if text.len() > MAX_TEXT {
        return Err(ProgramFileError::new(Fault::TooLong, ""));
    }
    let table: Table = checked(text.parse(), Fault::NotToml, String::new())?;
    if table.keys().next().map(String::as_str) != Some("format") {
        return Err(ProgramFileError::new(Fault::FormatNotFirst, "format"));
    }
    let mut root = Section::new(table, "");
    if root.text("format")? != FORMAT_KEY {
        return Err(ProgramFileError::new(Fault::WrongFormat, "format"));
    }
    let mut program = root.section("program")?;
    let file = ProgramFile {
        name: checked(
            ProgramName::parse(&program.text("name")?),
            Fault::BadName,
            program.place("name"),
        )?,
        version: checked(
            Version::parse(&program.text("version")?),
            Fault::BadVersion,
            program.place("version"),
        )?,
        title: named(
            TextKey::parse(&program.text("title")?),
            program.place("title"),
        )?,
        icon: named(
            IconName::parse(&program.text("icon")?),
            program.place("icon"),
        )?,
        modules: root
            .sections("module")?
            .into_iter()
            .map(module)
            .collect::<Result<_, _>>()?,
        frontends: root
            .sections("frontend")?
            .into_iter()
            .map(frontend)
            .collect::<Result<_, _>>()?,
    };
    program.finish()?;
    root.finish()?;
    check_frontends(&file)?;
    check_modules(&file)?;
    Ok(file)
}

fn module(mut section: Section) -> Result<ModuleNeed, ProgramFileError> {
    let need = ModuleNeed {
        name: checked(
            ModuleName::parse(&section.text("name")?),
            Fault::BadName,
            section.place("name"),
        )?,
        requires: checked(
            VersionReq::parse(&section.text("requires")?),
            Fault::BadRequirement,
            section.place("requires"),
        )?,
    };
    section.finish()?;
    Ok(need)
}

fn frontend(mut section: Section) -> Result<Frontend, ProgramFileError> {
    let entry = Frontend {
        name: checked(
            FrontendName::parse(&section.text("name")?),
            Fault::BadName,
            section.place("name"),
        )?,
        description: named(
            DescriptionPath::parse(&section.text("description")?),
            section.place("description"),
        )?,
        start: section.flag("start")?,
    };
    section.finish()?;
    Ok(entry)
}

fn check_frontends(file: &ProgramFile) -> Result<(), ProgramFileError> {
    let mut seen = HashSet::new();
    if file.frontends.iter().any(|f| !seen.insert(&f.name)) {
        return Err(ProgramFileError::new(Fault::Duplicate, "frontend"));
    }
    match file.frontends.iter().filter(|f| f.start).count() {
        0 => Err(ProgramFileError::new(Fault::NoStart, "frontend")),
        1 => Ok(()),
        _ => Err(ProgramFileError::new(Fault::SeveralStart, "frontend")),
    }
}

fn check_modules(file: &ProgramFile) -> Result<(), ProgramFileError> {
    let mut seen = HashSet::new();
    if file.modules.iter().any(|m| !seen.insert(&m.name)) {
        return Err(ProgramFileError::new(Fault::Duplicate, "module"));
    }
    Ok(())
}

/// The command of the program file text: `Render` of the program, no frontend (the opener resolves the start one).
///
/// # Errors
/// As [`parse`].
pub fn parse_command(text: &str) -> Result<Command, ProgramFileError> {
    parse(text).map(|file| file.command())
}
