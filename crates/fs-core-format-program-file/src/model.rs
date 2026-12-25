//! The program file as a value, and the command it gives.
//!
//! Pattern: Value Object - plain checked data; `command` builds the one command of the contract crate from it.

use fs_core_contract::command::{Command, FrontendName, Mode, Target};
use fs_core_types::names::{ModuleName, ProgramName};
use semver::{Version, VersionReq};

use crate::{DescriptionPath, IconName, TextKey};

/// A module the program needs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleNeed {
    /// The module.
    pub name: ModuleName,
    /// The versions of it the program works with.
    pub requires: VersionReq,
}

/// A frontend the program can open in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frontend {
    /// The frontend.
    pub name: FrontendName,
    /// The description of its forms, a path inside the package.
    pub description: DescriptionPath,
    /// Whether it is the one the program opens in without a choice.
    pub start: bool,
}

/// One program file, read and checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProgramFile {
    pub(crate) name: ProgramName,
    pub(crate) version: Version,
    pub(crate) title: TextKey,
    pub(crate) icon: IconName,
    pub(crate) modules: Vec<ModuleNeed>,
    pub(crate) frontends: Vec<Frontend>,
}

impl ProgramFile {
    /// The program.
    #[must_use]
    pub const fn name(&self) -> &ProgramName {
        &self.name
    }

    /// The version of the package.
    #[must_use]
    pub const fn version(&self) -> &Version {
        &self.version
    }

    /// The key of the program's title text.
    #[must_use]
    pub const fn title(&self) -> &TextKey {
        &self.title
    }

    /// The name of the program's icon.
    #[must_use]
    pub const fn icon(&self) -> &IconName {
        &self.icon
    }

    /// The modules the program needs, in file order.
    #[must_use]
    pub fn modules(&self) -> &[ModuleNeed] {
        &self.modules
    }

    /// The frontends, in file order.
    #[must_use]
    pub fn frontends(&self) -> &[Frontend] {
        &self.frontends
    }

    /// The frontend with `start = true`; the reader guarantees there is exactly one.
    #[must_use]
    pub fn start_frontend(&self) -> Option<&Frontend> {
        self.frontends.iter().find(|frontend| frontend.start)
    }

    /// The command "render this program": `Render`, the program, its start frontend, no params.
    ///
    /// # Panics
    /// Never: a read file has one start frontend and a program command has no params, so no bound is breached.
    #[must_use]
    pub fn command(&self) -> Command {
        let frontend = self.start_frontend().map(|start| start.name.clone());
        let target = Target::Program {
            name: self.name.clone(),
            frontend,
        };
        Command::new(Mode::Render, target, Vec::new()).expect("a program command holds every bound")
    }
}
