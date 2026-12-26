//! The JSCalendar reader: the foreign parser behind our values.
//!
//! Pattern: Adapter (calcard's JSCalendar tree to `Event`, `Task` and `CalendarGroup`); no calcard type leaves this file and no
//! calcard text is shown. Depth, number of nodes and bytes are bounded by a pre-pass before the parser sees the text.

use std::borrow::Cow;

use calcard::jscalendar::{JSCalendar, JSCalendarProperty, JSCalendarValue};
use fs_core_format::{LeftOut, label_to_show};
use jmap_tools::{Element, Value};

use crate::caps::{OBJECTS_MAX, precheck_js};
use crate::error::{CalendarError, Problem};
use crate::value::{
    CalendarGroup, CalendarObject, Event, EventStatus, Priority, Reading, Task, TaskStatus,
    bounded, bounded_words,
};

type Node<'x> = Value<'x, JSCalendarProperty<String>, JSCalendarValue<String, String>>;

/// Reads a JSCalendar (RFC 8984) text into neutral values: one `Event`, `Task` or `Group` object, or an array of them.
///
/// # Errors
/// A fixed refusal ([`CalendarError::code`]) when a bound is broken, when the text is not JSON or not a JSCalendar object of
/// this reader, or when an object has no `uid`. The refusal holds nothing of the input.
pub fn read_js(text: &str) -> Result<Reading, CalendarError> {
    precheck_js(text)?;
    let parsed = JSCalendar::<String, String>::parse(text)
        .map_err(|_| CalendarError::new(Problem::Syntax))?;
    let mut reading = Reading::default();
    let mut count = 0usize;
    let single = std::slice::from_ref(&parsed.0);
    for item in parsed.0.as_array().unwrap_or(single) {
        let object = object_of(item, true, &mut count, &mut reading.left_out)?;
        reading.objects.push(object);
    }
    Ok(reading)
}

fn object_of(
    node: &Node<'_>,
    group_ok: bool,
    count: &mut usize,
    left_out: &mut Vec<LeftOut>,
) -> Result<CalendarObject, CalendarError> {
    *count += 1;
    if *count > OBJECTS_MAX {
        return Err(CalendarError::new(Problem::TooManyObjects));
    }
    if !node.is_object() {
        return Err(CalendarError::new(Problem::Syntax));
    }
    let kind = word(node, "@type").ok_or(CalendarError::new(Problem::Syntax))?;
    let uid = match word(node, "uid") {
        Some(uid) if !uid.is_empty() => bounded(&uid)?,
        _ => return Err(CalendarError::new(Problem::Syntax)),
    };
    let title = word(node, "title")
        .map(|title| bounded(&title))
        .transpose()?;
    match kind.as_str() {
        "Event" => {
            let mut event = Event::new(&uid);
            event.title = title;
            event.description = word(node, "description")
                .map(|text| bounded(&text))
                .transpose()?;
            event.status = word(node, "status").and_then(|word| event_status(&word));
            event.priority = priority(node);
            event.keywords = keywords(node)?;
            note(
                node,
                &kind,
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
            task.description = word(node, "description")
                .map(|text| bounded(&text))
                .transpose()?;
            task.status = word(node, "progress").and_then(|word| task_status(&word));
            task.priority = priority(node);
            task.keywords = keywords(node)?;
            note(
                node,
                &kind,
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
            let mut entries = Vec::new();
            for item in member(node, "entries")
                .and_then(Node::as_array)
                .unwrap_or_default()
            {
                entries.push(object_of(item, false, count, left_out)?);
            }
            note(node, &kind, &["@type", "uid", "title", "entries"], left_out);
            Ok(CalendarObject::Group(CalendarGroup {
                uid,
                title,
                entries,
            }))
        }
        _ => Err(CalendarError::new(Problem::Syntax)),
    }
}

/// The member of an object by its JSON name.
fn member<'a>(node: &'a Node<'_>, name: &str) -> Option<&'a Node<'a>> {
    node.iter_object()
        .and_then(|mut members| members.find(|(key, _)| key.to_string() == name))
        .map(|(_, value)| value)
}

/// The text of a member: a string, or the word of a typed value (calcard reads `@type`, `status` and `progress` as typed words).
fn word(node: &Node<'_>, name: &str) -> Option<String> {
    let value = member(node, name)?;
    value
        .as_str()
        .map(Cow::into_owned)
        .or_else(|| value.as_element().map(|typed| typed.to_cow().into_owned()))
}

fn priority(node: &Node<'_>) -> Option<Priority> {
    let number = member(node, "priority")?.as_u64()?;
    u8::try_from(number).ok().and_then(Priority::new)
}

fn keywords(node: &Node<'_>) -> Result<Vec<String>, CalendarError> {
    // JSCalendar `keywords` is a set: an object whose keys are the words and whose values are `true`.
    let words = member(node, "keywords")
        .and_then(Node::iter_object)
        .map(|set| {
            set.filter(|(_, on)| on.as_bool() == Some(true))
                .map(|(key, _)| key.to_string().into_owned())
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
fn note(node: &Node<'_>, kind: &str, carried: &[&str], left_out: &mut Vec<LeftOut>) {
    let Some(members) = node.iter_object() else {
        return;
    };
    for (key, _) in members {
        let name: &str = &key.to_string();
        if carried.contains(&name) {
            continue;
        }
        let what = label_to_show(&format!("{kind} {name}"));
        if left_out.iter().any(|item| item.what == what) {
            continue;
        }
        let reason = if matches!(
            name,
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
