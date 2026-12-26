//! The bounded loss report.
//!
//! Pattern: Collecting Parameter (every reader adds what it left out; the list keeps each name once and stops at a bound, so a
//! hostile text with thousands of distinct names cannot make the report or its dedup grow without limit).

use std::collections::HashSet;

use fs_core_format::LeftOut;

/// The most entries of one loss report, the closing "more" entry not counted.
pub const LEFT_OUT_MAX: usize = 256;

/// The loss report while a reader works.
#[derive(Default)]
pub(crate) struct Loss {
    seen: HashSet<String>,
    items: Vec<LeftOut>,
    more: bool,
}

impl Loss {
    /// One thing left out; the same name twice is one entry, and past the bound only the closing entry grows.
    pub(crate) fn add(&mut self, what: &str, reason: &str) {
        if self.seen.contains(what) {
            return;
        }
        if self.items.len() >= LEFT_OUT_MAX {
            self.more = true;
            return;
        }
        self.seen.insert(what.to_owned());
        self.items.push(LeftOut::new(what, reason));
    }

    /// The list, with one closing entry when names were cut.
    pub(crate) fn finish(mut self) -> Vec<LeftOut> {
        if self.more {
            self.items
                .push(LeftOut::new("", "more was left out; the list is cut"));
        }
        self.items
    }
}
