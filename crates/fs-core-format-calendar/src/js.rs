//! The JSCalendar reader: the foreign parser behind our values.
//!
//! Pattern: Adapter (calcard's JSCalendar tree to `Event`, `Task` and `CalendarGroup`); no calcard type leaves this file and no
//! calcard text is shown. Depth, number of nodes and bytes are bounded by a pre-pass before the parser sees the text.

use std::borrow::Cow;

use calcard::jscalendar::{JSCalendar, JSCalendarProperty, JSCalendarValue};
use fs_core_format::label_to_show;
use fs_core_time::{Span, WallTime, Zone};
use jmap_tools::{Element, Value};

use crate::caps::{OBJECTS_MAX, WORDS_MAX, precheck_js};
use crate::error::{CalendarError, Problem};
use crate::loss::Loss;
use crate::span_text::read_span;
use crate::value::{
    CalendarGroup, CalendarObject, Event, EventStatus, Moment, Priority, Reading, Task, TaskStatus,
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
    let mut loss = Loss::default();
    let mut count = 0usize;
    let single = std::slice::from_ref(&parsed.0);
    for item in parsed.0.as_array().unwrap_or(single) {
        let object = object_of(item, true, &mut count, &mut loss)?;
        reading.objects.push(object);
    }
    reading.left_out = loss.finish();
    Ok(reading)
}

/// The members of one object, read ONCE: the key text of each member is made once, not once per lookup.
struct Members<'a> {
    list: Vec<(Cow<'a, str>, &'a Node<'a>)>,
}

impl<'a> Members<'a> {
    fn of(node: &'a Node<'a>) -> Option<Self> {
        let list = node
            .iter_object()?
            .map(|(key, value)| (key.to_string(), value))
            .collect();
        Some(Self { list })
    }

    fn get(&self, name: &str) -> Option<&'a Node<'a>> {
        self.list
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| *value)
    }

    /// The text of a member: a string, or the word of a typed value (calcard reads `@type`, `status` and `progress` as typed
    /// words).
    fn word(&self, name: &str) -> Option<String> {
        let value = self.get(name)?;
        value
            .as_str()
            .map(Cow::into_owned)
            .or_else(|| value.as_element().map(|typed| typed.to_cow().into_owned()))
    }

    fn text(&self, name: &str) -> Result<Option<String>, CalendarError> {
        self.word(name).map(|text| bounded(&text)).transpose()
    }

    fn priority(&self) -> Option<Priority> {
        let number = self.get("priority")?.as_u64()?;
        u8::try_from(number).ok().and_then(Priority::new)
    }

    /// `keywords` is a set: an object whose keys are the words and whose values are `true`. Bounded while collecting.
    fn keywords(&self) -> Result<Vec<String>, CalendarError> {
        let mut words = Vec::new();
        let Some(set) = self.get("keywords").and_then(Node::iter_object) else {
            return Ok(words);
        };
        for (key, on) in set {
            if on.as_bool() != Some(true) {
                continue;
            }
            if words.len() >= WORDS_MAX {
                return Err(CalendarError::new(Problem::MemberTooLong));
            }
            words.push(key.to_string().into_owned());
        }
        bounded_words(words)
    }

    /// A local date-time member with the object's `timeZone` (absent or null: floating). Not readable: reported, not carried.
    fn moment(&self, name: &str, kind: &str, loss: &mut Loss) -> Option<Moment> {
        let text = self.word(name)?;
        let moment = (|| {
            let time = WallTime::parse(&text).ok()?;
            let zone = match self.word("timeZone") {
                Some(zone) => Some(Zone::parse(&zone).ok()?),
                None => None,
            };
            Some(Moment { time, zone })
        })();
        if moment.is_none() {
            loss.add(
                &label_to_show(&format!("{kind} {name}")),
                "this time value is not carried (not a local date-time, a leap second or a zone name)",
            );
        }
        moment
    }

    /// A duration member in any ISO 8601 spelling; a fraction of a second is cut and reported.
    fn span(&self, name: &str, kind: &str, loss: &mut Loss) -> Option<Span> {
        let text = self.word(name)?;
        let Some(read) = read_span(&text) else {
            loss.add(
                &label_to_show(&format!("{kind} {name}")),
                "this duration is not carried (negative, an unknown unit or out of range)",
            );
            return None;
        };
        if read.lossy {
            loss.add(
                &label_to_show(&format!("{kind} {name}")),
                "a fraction of a second was cut off",
            );
        }
        Some(read.span)
    }

    /// Names every member this slice does not carry; the time members start, due and duration are carried.
    fn note(&self, kind: &str, carried: &[&str], loss: &mut Loss) {
        for (name, _) in &self.list {
            if carried.contains(&name.as_ref()) {
                continue;
            }
            let reason = if matches!(
                name.as_ref(),
                "recurrenceRules"
                    | "recurrenceOverrides"
                    | "excludedRecurrenceRules"
                    | "created"
                    | "updated"
                    | "showWithoutTime"
            ) {
                "time values are not carried yet"
            } else {
                "this member is not carried"
            };
            loss.add(&label_to_show(&format!("{kind} {name}")), reason);
        }
    }
}

fn object_of(
    node: &Node<'_>,
    group_ok: bool,
    count: &mut usize,
    loss: &mut Loss,
) -> Result<CalendarObject, CalendarError> {
    *count += 1;
    if *count > OBJECTS_MAX {
        return Err(CalendarError::new(Problem::TooManyObjects));
    }
    let members = Members::of(node).ok_or(CalendarError::new(Problem::Syntax))?;
    let kind = members
        .word("@type")
        .ok_or(CalendarError::new(Problem::Syntax))?;
    let uid = match members.text("uid")? {
        Some(uid) if !uid.is_empty() => uid,
        _ => return Err(CalendarError::new(Problem::Syntax)),
    };
    let title = members.text("title")?;
    match kind.as_str() {
        "Event" => {
            let mut event = Event::new(&uid);
            event.title = title;
            event.description = members.text("description")?;
            event.status = members.word("status").and_then(|word| event_status(&word));
            event.priority = members.priority();
            event.keywords = members.keywords()?;
            event.start = members.moment("start", &kind, loss);
            event.duration = members.span("duration", &kind, loss);
            members.note(
                &kind,
                &[
                    "@type",
                    "uid",
                    "title",
                    "description",
                    "status",
                    "priority",
                    "keywords",
                    "start",
                    "duration",
                    "timeZone",
                ],
                loss,
            );
            Ok(CalendarObject::Event(event))
        }
        "Task" => {
            let mut task = Task::new(&uid);
            task.title = title;
            task.description = members.text("description")?;
            task.status = members.word("progress").and_then(|word| task_status(&word));
            task.priority = members.priority();
            task.keywords = members.keywords()?;
            task.start = members.moment("start", &kind, loss);
            task.due = members.moment("due", &kind, loss);
            task.estimated = members.span("estimatedDuration", &kind, loss);
            members.note(
                &kind,
                &[
                    "@type",
                    "uid",
                    "title",
                    "description",
                    "progress",
                    "priority",
                    "keywords",
                    "start",
                    "due",
                    "estimatedDuration",
                    "timeZone",
                ],
                loss,
            );
            Ok(CalendarObject::Task(task))
        }
        "Group" if group_ok => {
            let mut entries = Vec::new();
            for item in members
                .get("entries")
                .and_then(Node::as_array)
                .unwrap_or_default()
            {
                entries.push(object_of(item, false, count, loss)?);
            }
            members.note(&kind, &["@type", "uid", "title", "entries"], loss);
            Ok(CalendarObject::Group(CalendarGroup {
                uid,
                title,
                entries,
            }))
        }
        _ => Err(CalendarError::new(Problem::Syntax)),
    }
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
