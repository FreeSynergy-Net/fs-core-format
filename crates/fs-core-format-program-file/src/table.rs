//! A TOML table read key by key, so that every key left over is an unknown key.
//!
//! Pattern: Iterator-free cursor - each `take` removes a key; `finish` refuses what remains.

use toml::{Table, Value};

use crate::{Fault, ProgramFileError};

/// A table with its path, for the places of refusals.
pub(crate) struct Section {
    table: Table,
    path: String,
}

impl Section {
    pub(crate) fn new(table: Table, path: impl Into<String>) -> Self {
        Self {
            table,
            path: path.into(),
        }
    }

    pub(crate) fn place(&self, key: &str) -> String {
        if self.path.is_empty() {
            key.to_owned()
        } else {
            format!("{}.{key}", self.path)
        }
    }

    pub(crate) fn take(&mut self, key: &str) -> Result<Value, ProgramFileError> {
        self.table
            .remove(key)
            .ok_or_else(|| ProgramFileError::new(Fault::MissingKey, self.place(key)))
    }

    pub(crate) fn text(&mut self, key: &str) -> Result<String, ProgramFileError> {
        match self.take(key)? {
            Value::String(text) => Ok(text),
            _ => Err(ProgramFileError::new(Fault::WrongType, self.place(key))),
        }
    }

    pub(crate) fn section(&mut self, key: &str) -> Result<Self, ProgramFileError> {
        match self.take(key)? {
            Value::Table(table) => Ok(Self::new(table, self.place(key))),
            _ => Err(ProgramFileError::new(Fault::WrongType, self.place(key))),
        }
    }

    /// The array of tables under `key`; a missing key is an empty list.
    pub(crate) fn sections(&mut self, key: &str) -> Result<Vec<Self>, ProgramFileError> {
        let Some(value) = self.table.remove(key) else {
            return Ok(Vec::new());
        };
        let wrong = || ProgramFileError::new(Fault::WrongType, self.place(key));
        let Value::Array(items) = value else {
            return Err(wrong());
        };
        if items.len() > crate::MAX_ENTRIES {
            return Err(ProgramFileError::new(Fault::TooMany, self.place(key)));
        }
        items
            .into_iter()
            .enumerate()
            .map(|(at, item)| match item {
                Value::Table(table) => Ok(Self::new(table, format!("{}[{at}]", self.place(key)))),
                _ => Err(wrong()),
            })
            .collect()
    }

    /// An optional boolean; missing is `false`.
    pub(crate) fn flag(&mut self, key: &str) -> Result<bool, ProgramFileError> {
        match self.table.remove(key) {
            None => Ok(false),
            Some(Value::Boolean(flag)) => Ok(flag),
            Some(_) => Err(ProgramFileError::new(Fault::WrongType, self.place(key))),
        }
    }

    /// Refuse the first key nobody took.
    pub(crate) fn finish(self) -> Result<(), ProgramFileError> {
        match self.table.keys().next() {
            None => Ok(()),
            Some(key) => Err(ProgramFileError::new(Fault::UnknownKey, self.place(key))),
        }
    }
}
