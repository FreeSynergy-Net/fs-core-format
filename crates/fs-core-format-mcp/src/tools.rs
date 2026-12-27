//! The words the host lists as tools, and the one reading of a tool name.
//!
//! Pattern: Value Object - the host's data (which words are tools); the format holds no word of its own.

use fs_core_command::Target;
use fs_core_value::{CheckedName, CommandWord, ModuleName};

/// The words a host lists as MCP tools.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tools {
    words: Vec<(ModuleName, CommandWord)>,
}

impl Tools {
    /// The listed words, as module and word.
    #[must_use]
    pub const fn new(words: Vec<(ModuleName, CommandWord)>) -> Self {
        Self { words }
    }

    /// The tool name of a word: module and word joined by a dash (`workflow-run-status`).
    #[must_use]
    pub fn tool_name(module: &ModuleName, word: &CommandWord) -> String {
        format!("{}-{}", module.as_str(), word.as_str())
    }

    /// The listed words a tool name spells: none (unknown), one (the target) or several (ambiguous: the dash is also inside
    /// names, so `a-b-c` may be `a-b.c` or `a.b-c`).
    pub(crate) fn spelled(&self, tool: &str) -> Vec<Target> {
        self.words
            .iter()
            .filter(|(module, word)| Self::tool_name(module, word) == tool)
            .map(|(module, word)| Target::Word {
                module: module.clone(),
                word: word.clone(),
            })
            .collect()
    }
}
