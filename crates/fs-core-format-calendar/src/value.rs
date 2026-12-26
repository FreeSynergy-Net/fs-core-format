//! The neutral values of a calendar text.
//!
//! Pattern: Value Object (plain public data, no sheet, no storage shape); a module maps these to its own typed columns.
//! The time-typed members are the values of `fs-core-time` 0.3 (`WallTime`, `Zone`, `Span`); recurrence is not here yet.

use fs_core_format::LeftOut;
use fs_core_time::{Span, WallTime, Zone};

use crate::caps::{STRING_MAX, WORDS_MAX};
use crate::error::{CalendarError, Problem};

/// The status of an event (RFC 8984 `status`, RFC 5545 `STATUS` of a VEVENT).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum EventStatus {
    /// `confirmed`.
    Confirmed,
    /// `tentative`.
    Tentative,
    /// `cancelled`.
    Cancelled,
}

/// The progress of a task (RFC 8984 `progress`, RFC 5545 `STATUS` of a VTODO).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TaskStatus {
    /// `needs-action`.
    NeedsAction,
    /// `in-process`.
    InProcess,
    /// `completed`.
    Completed,
    /// `cancelled`.
    Cancelled,
}

/// A priority: 0 (none) to 9, as in both notations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Priority(u8);

impl Priority {
    /// The priority, or `None` when the number is above 9.
    #[must_use]
    pub const fn new(number: u8) -> Option<Self> {
        if number <= 9 {
            Some(Self(number))
        } else {
            None
        }
    }

    /// The number, 0 to 9.
    #[must_use]
    pub const fn number(self) -> u8 {
        self.0
    }
}

/// A point in calendar time: a wall time with its zone, or floating (no zone: the same wall time wherever the person is). The
/// zone is a name only; resolving it to an instant needs the zone rules, which are a port of the host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Moment {
    /// The local date and time.
    pub time: WallTime,
    /// The zone, or `None` for a floating time.
    pub zone: Option<Zone>,
}

/// An event (JSCalendar `Event`, iCalendar `VEVENT`).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Event {
    /// The stable identity of the event (`uid`).
    pub uid: String,
    /// The title (`title`, `SUMMARY`).
    pub title: Option<String>,
    /// The description.
    pub description: Option<String>,
    /// The status.
    pub status: Option<EventStatus>,
    /// The priority.
    pub priority: Option<Priority>,
    /// The keywords (`keywords`, `CATEGORIES`).
    pub keywords: Vec<String>,
    /// The start (`start` with `timeZone`, `DTSTART`).
    pub start: Option<Moment>,
    /// The length (`duration`, `DURATION`).
    pub duration: Option<Span>,
}

/// A task (JSCalendar `Task`, iCalendar `VTODO`).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Task {
    /// The stable identity of the task (`uid`).
    pub uid: String,
    /// The title.
    pub title: Option<String>,
    /// The description.
    pub description: Option<String>,
    /// The progress.
    pub status: Option<TaskStatus>,
    /// The priority.
    pub priority: Option<Priority>,
    /// The keywords.
    pub keywords: Vec<String>,
    /// The start.
    pub start: Option<Moment>,
    /// The due time (`due`, `DUE`).
    pub due: Option<Moment>,
    /// The estimated effort (`estimatedDuration`).
    pub estimated: Option<Span>,
}

/// The JSCalendar Group object: a collection of events and tasks. It is NOT a group of people (that word is the core's).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct CalendarGroup {
    /// The stable identity of the collection.
    pub uid: String,
    /// The title.
    pub title: Option<String>,
    /// The events and tasks in it (never another group).
    pub entries: Vec<CalendarObject>,
}

/// One object of a calendar text.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CalendarObject {
    /// An event.
    Event(Event),
    /// A task.
    Task(Task),
    /// A collection of events and tasks.
    Group(CalendarGroup),
}

/// What one reading gave: the objects and the list of what was left out.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Reading {
    /// The objects, in text order.
    pub objects: Vec<CalendarObject>,
    /// What the values could not carry, with the reason; shown to the person before anything is written back.
    pub left_out: Vec<LeftOut>,
}

impl Event {
    /// An event with its identity and nothing else.
    #[must_use]
    pub fn new(uid: &str) -> Self {
        Self {
            uid: uid.into(),
            title: None,
            description: None,
            status: None,
            priority: None,
            keywords: Vec::new(),
            start: None,
            duration: None,
        }
    }
}

impl CalendarGroup {
    /// A group with its identity and nothing else.
    #[must_use]
    pub fn new(uid: &str) -> Self {
        Self {
            uid: uid.into(),
            title: None,
            entries: Vec::new(),
        }
    }
}

impl Task {
    /// A task with its identity and nothing else.
    #[must_use]
    pub fn new(uid: &str) -> Self {
        Self {
            uid: uid.into(),
            title: None,
            description: None,
            status: None,
            priority: None,
            keywords: Vec::new(),
            start: None,
            due: None,
            estimated: None,
        }
    }
}

/// A text member within its bound, or the fixed refusal.
pub(crate) fn bounded(text: &str) -> Result<String, CalendarError> {
    if text.len() > STRING_MAX {
        return Err(CalendarError::new(Problem::MemberTooLong));
    }
    Ok(text.to_owned())
}

/// A word list within its bound, or the fixed refusal.
pub(crate) fn bounded_words(words: Vec<String>) -> Result<Vec<String>, CalendarError> {
    if words.len() > WORDS_MAX || words.iter().any(|word| word.len() > STRING_MAX) {
        return Err(CalendarError::new(Problem::MemberTooLong));
    }
    Ok(words)
}
