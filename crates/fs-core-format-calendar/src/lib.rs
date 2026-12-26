//! The calendar format: iCalendar and JSCalendar texts to neutral typed values.
//!
//! Pattern: Adapter (the foreign `calcard` parser and the JSON tree to our own values; nothing of either leaks into the public
//! API) + Value Object (every value is plain checked data). Import and export only: a module maps the values to its own typed
//! columns; the text is never the storage. What a value cannot hold goes to the loss report, never silently away.

mod caps;
mod error;
mod ical;
mod js;
mod loss;
mod span_text;
mod value;
mod write;

pub use caps::{
    DEPTH_MAX, JSON_DEPTH_MAX, JSON_NODES_MAX, LINE_MAX, OBJECTS_MAX, STRING_MAX, TEXT_MAX,
    UNFOLDED_LINE_MAX, WORDS_MAX,
};
pub use error::{CalendarError, Problem};
pub use ical::read_ical;
pub use js::read_js;
pub use loss::LEFT_OUT_MAX;
pub use value::{
    CalendarGroup, CalendarObject, Event, EventStatus, Moment, Priority, Reading, Task, TaskStatus,
};
pub use write::{Written, write_ical};

/// The name of this format in a refusal.
pub const FORMAT_NAME: &str = "calendar";
