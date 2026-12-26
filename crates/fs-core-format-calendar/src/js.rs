//! The JSCalendar reader.
//!
//! Pattern: Adapter (a JSON tree to our values; the JSON never becomes the storage). The depth of the tree is bounded by the
//! JSON reader before it is built.

use fs_core_format::{LeftOut, label_to_show};
use serde_json::{Map, Value};

use crate::caps::{OBJECTS_MAX, TEXT_MAX};
use crate::error::{CalendarError, Problem};
use crate::value::{
    CalendarGroup, CalendarObject, Event, EventStatus, Priority, Reading, Task, TaskStatus,
    bounded, bounded_words,
};

/// Reads a JSCalendar (RFC 8984) text into neutral values: one `Event`, `Task` or `Group` object, or an array of them.
///
/// # Errors
/// A fixed refusal ([`CalendarError::code`]) when a bound is broken, when the text is not JSON or not a JSCalendar object of
/// this reader, or when an object has no `uid`. The refusal holds nothing of the input.
pub fn read_js(text: &str) -> Result<Reading, CalendarError> {
    if text.len() > TEXT_MAX {
        return Err(CalendarError::new(Problem::TextTooLong));
    }
    // The JSON reader refuses a tree deeper than its own recursion bound (128) with an error, never a stack overflow.
    let tree: Value =
        serde_json::from_str(text).map_err(|_| CalendarError::new(Problem::Syntax))?;
    let mut reading = Reading::default();
    match tree {
        Value::Array(items) => {
            if items.len() > OBJECTS_MAX {
                return Err(CalendarError::new(Problem::TooManyObjects));
            }
            for item in &items {
                let object = object_of(item, true, &mut reading.left_out)?;
                reading.objects.push(object);
            }
        }
        other => {
            let object = object_of(&other, true, &mut reading.left_out)?;
            reading.objects.push(object);
        }
    }
    Ok(reading)
}

fn object_of(
    value: &Value,
    group_ok: bool,
    left_out: &mut Vec<LeftOut>,
) -> Result<CalendarObject, CalendarError> {
    let map = value
        .as_object()
        .ok_or(CalendarError::new(Problem::Syntax))?;
    let kind = map
        .get("@type")
        .and_then(Value::as_str)
        .ok_or(CalendarError::new(Problem::Syntax))?;
    let uid = match map.get("uid").and_then(Value::as_str) {
        Some(uid) if !uid.is_empty() => bounded(uid)?,
        _ => return Err(CalendarError::new(Problem::Syntax)),
    };
    let title = member_text(map, "title")?;
    match kind {
        "Event" => {
            let mut event = Event::new(&uid);
            event.title = title;
            event.description = member_text(map, "description")?;
            event.status = member_str(map, "status").and_then(event_status);
            event.priority = priority(map);
            event.keywords = keywords(map)?;
            note(
                map,
                kind,
                &[
                    "@type",
                    "uid",
                    "title",
                    "description",
                    "status",
                    "priority",
                    "keywords",
                ],
                left_out,
            );
            Ok(CalendarObject::Event(event))
        }
        "Task" => {
            let mut task = Task::new(&uid);
            task.title = title;
            task.description = member_text(map, "description")?;
            task.status = member_str(map, "progress").and_then(task_status);
            task.priority = priority(map);
            task.keywords = keywords(map)?;
            note(
                map,
                kind,
                &[
                    "@type",
                    "uid",
                    "title",
                    "description",
                    "progress",
                    "priority",
                    "keywords",
                ],
                left_out,
            );
            Ok(CalendarObject::Task(task))
        }
        "Group" if group_ok => {
            let items = map
                .get("entries")
                .and_then(Value::as_array)
                .map_or(&[][..], Vec::as_slice);
            if items.len() > OBJECTS_MAX {
                return Err(CalendarError::new(Problem::TooManyObjects));
            }
            let mut entries = Vec::with_capacity(items.len());
            for item in items {
                entries.push(object_of(item, false, left_out)?);
            }
            note(map, kind, &["@type", "uid", "title", "entries"], left_out);
            Ok(CalendarObject::Group(CalendarGroup {
                uid,
                title,
                entries,
            }))
        }
        _ => Err(CalendarError::new(Problem::Syntax)),
    }
}

fn member_str<'a>(map: &'a Map<String, Value>, name: &str) -> Option<&'a str> {
    map.get(name).and_then(Value::as_str)
}

fn member_text(map: &Map<String, Value>, name: &str) -> Result<Option<String>, CalendarError> {
    member_str(map, name).map(bounded).transpose()
}

fn priority(map: &Map<String, Value>) -> Option<Priority> {
    let number = map.get("priority").and_then(Value::as_u64)?;
    u8::try_from(number).ok().and_then(Priority::new)
}

fn keywords(map: &Map<String, Value>) -> Result<Vec<String>, CalendarError> {
    // JSCalendar `keywords` is a set: an object whose keys are the words and whose values are `true`.
    let words = map
        .get("keywords")
        .and_then(Value::as_object)
        .map(|set| {
            set.iter()
                .filter(|(_, on)| on.as_bool() == Some(true))
                .map(|(word, _)| word.clone())
                .collect()
        })
        .unwrap_or_default();
    bounded_words(words)
}

fn event_status(word: &str) -> Option<EventStatus> {
    match word {
        "confirmed" => Some(EventStatus::Confirmed),
        "tentative" => Some(EventStatus::Tentative),
        "cancelled" => Some(EventStatus::Cancelled),
        _ => None,
    }
}

fn task_status(word: &str) -> Option<TaskStatus> {
    match word {
        "needs-action" => Some(TaskStatus::NeedsAction),
        "in-process" => Some(TaskStatus::InProcess),
        "completed" => Some(TaskStatus::Completed),
        "cancelled" => Some(TaskStatus::Cancelled),
        _ => None,
    }
}

/// Names every member this slice does not carry, once per kind and name; the time-typed ones wait for `fs-core-time` 0.3.
fn note(map: &Map<String, Value>, kind: &str, carried: &[&str], left_out: &mut Vec<LeftOut>) {
    for name in map.keys().filter(|name| !carried.contains(&name.as_str())) {
        let what = label_to_show(&format!("{kind} {name}"));
        if left_out.iter().any(|item| item.what == what) {
            continue;
        }
        let reason = if matches!(
            name.as_str(),
            "start"
                | "duration"
                | "timeZone"
                | "recurrenceRules"
                | "recurrenceOverrides"
                | "excludedRecurrenceRules"
                | "due"
                | "estimatedDuration"
                | "created"
                | "updated"
                | "showWithoutTime"
        ) {
            "time values are not carried yet"
        } else {
            "this member is not carried"
        };
        left_out.push(LeftOut::new(&what, reason));
    }
}
