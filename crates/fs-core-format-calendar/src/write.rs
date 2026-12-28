//! The iCalendar writer: events and tasks of the neutral values to one iCalendar text.
//!
//! Pattern: Builder (the text is built line by line from the values; nothing is read back from foreign code) + Adapter (the
//! values go out in RFC 5545 spelling). What iCalendar has no place for is not written and is named: a group has no iCalendar
//! form, so its entries are written and its identity and title are reported in the loss list of the result.

use std::fmt::Write as _;

use fs_core_format::LeftOut;
use fs_core_time::{Span, WallTime};

use crate::loss::Loss;
use crate::value::{CalendarObject, Event, EventStatus, Moment, Priority, Task, TaskStatus};

/// An iCalendar text and what the writer could not carry.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Written {
    /// The iCalendar text (CRLF lines, folded at 75 octets).
    pub text: String,
    /// What the text cannot hold (a group's identity and title).
    pub left_out: Vec<LeftOut>,
}

/// Write the objects as one iCalendar text. `stamp` is the moment the text is made, in UTC: RFC 5545 requires a `DTSTAMP` on every
/// event and task, and the writer reads no clock, so the caller says when.
#[must_use]
pub fn write_ical(objects: &[CalendarObject], stamp: WallTime) -> Written {
    let mut text = String::new();
    let mut loss = Loss::default();
    line(&mut text, "BEGIN:VCALENDAR");
    line(&mut text, "VERSION:2.0");
    line(
        &mut text,
        "PRODID:-//FreeSynergy//fs-core-format-calendar//EN",
    );
    for object in objects {
        object_lines(&mut text, object, stamp, &mut loss);
    }
    line(&mut text, "END:VCALENDAR");
    Written {
        text,
        left_out: loss.finish(),
    }
}

fn object_lines(text: &mut String, object: &CalendarObject, stamp: WallTime, loss: &mut Loss) {
    match object {
        CalendarObject::Event(event) if event.uid.is_empty() => no_identity(loss),
        CalendarObject::Task(task) if task.uid.is_empty() => no_identity(loss),
        CalendarObject::Event(event) => event_lines(text, event, stamp),
        CalendarObject::Task(task) => task_lines(text, task, stamp, loss),
        CalendarObject::Group(group) => {
            loss.add(
                "group",
                "a group has no iCalendar form: its entries are written, its identity and title are not",
            );
            for entry in &group.entries {
                object_lines(text, entry, stamp, loss);
            }
        }
    }
}

/// RFC 5545 requires a `UID`; an object without one is not written, and the loss list says so.
fn no_identity(loss: &mut Loss) {
    loss.add(
        "object without a UID",
        "RFC 5545 requires a UID on every event and task: an object with an empty one is not written",
    );
}

fn event_lines(text: &mut String, event: &Event, stamp: WallTime) {
    line(text, "BEGIN:VEVENT");
    property(text, "UID", &event.uid);
    line(text, &format!("DTSTAMP:{}Z", compact(stamp)));
    common(
        text,
        event.title.as_deref(),
        event.description.as_deref(),
        &event.keywords,
    );
    if let Some(status) = event.status {
        line(text, &format!("STATUS:{}", event_status(status)));
    }
    priority(text, event.priority);
    moment(text, "DTSTART", event.start.as_ref());
    span(text, "DURATION", event.duration);
    line(text, "END:VEVENT");
}

fn task_lines(text: &mut String, task: &Task, stamp: WallTime, loss: &mut Loss) {
    line(text, "BEGIN:VTODO");
    property(text, "UID", &task.uid);
    line(text, &format!("DTSTAMP:{}Z", compact(stamp)));
    common(
        text,
        task.title.as_deref(),
        task.description.as_deref(),
        &task.keywords,
    );
    if let Some(status) = task.status {
        line(text, &format!("STATUS:{}", task_status(status)));
    }
    priority(text, task.priority);
    moment(text, "DTSTART", task.start.as_ref());
    moment(text, "DUE", task.due.as_ref());
    if task.estimated.is_some() {
        loss.add(
            "task estimated duration",
            "RFC 5545 has no property for the estimated effort of a task: it is not written",
        );
    }
    line(text, "END:VTODO");
}

fn common(text: &mut String, title: Option<&str>, description: Option<&str>, keywords: &[String]) {
    if let Some(title) = title {
        property(text, "SUMMARY", title);
    }
    if let Some(description) = description {
        property(text, "DESCRIPTION", description);
    }
    if !keywords.is_empty() {
        let words: Vec<String> = keywords.iter().map(|word| escape(word)).collect();
        line(text, &format!("CATEGORIES:{}", words.join(",")));
    }
}

fn priority(text: &mut String, priority: Option<Priority>) {
    if let Some(priority) = priority {
        line(text, &format!("PRIORITY:{}", priority.number()));
    }
}

fn moment(text: &mut String, name: &str, moment: Option<&Moment>) {
    let Some(moment) = moment else { return };
    let value = compact(moment.time);
    match moment.zone.as_ref().map(fs_core_time::Zone::as_str) {
        None => line(text, &format!("{name}:{value}")),
        Some("Etc/UTC" | "UTC") => line(text, &format!("{name}:{value}Z")),
        Some(zone) => line(text, &format!("{name};TZID={zone}:{value}")),
    }
}

fn span(text: &mut String, name: &str, span: Option<Span>) {
    if let Some(span) = span {
        line(text, &format!("{name}:{}", span.text()));
    }
}

/// `YYYYMMDDTHHMMSS`.
fn compact(time: WallTime) -> String {
    format!(
        "{:04}{:02}{:02}T{:02}{:02}{:02}",
        time.year(),
        time.month(),
        time.day(),
        time.hour(),
        time.minute(),
        time.second()
    )
}

const fn event_status(status: EventStatus) -> &'static str {
    match status {
        EventStatus::Confirmed => "CONFIRMED",
        EventStatus::Tentative => "TENTATIVE",
        EventStatus::Cancelled => "CANCELLED",
    }
}

const fn task_status(status: TaskStatus) -> &'static str {
    match status {
        TaskStatus::NeedsAction => "NEEDS-ACTION",
        TaskStatus::InProcess => "IN-PROCESS",
        TaskStatus::Completed => "COMPLETED",
        TaskStatus::Cancelled => "CANCELLED",
    }
}

fn property(text: &mut String, name: &str, value: &str) {
    line(text, &format!("{name}:{}", escape(value)));
}

/// RFC 5545 TEXT escaping: backslash, semicolon, comma and line breaks; a control character other than the tab has no place in a
/// TEXT value and is dropped.
fn escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '\\' => out.push_str("\\\\"),
            ';' => out.push_str("\\;"),
            ',' => out.push_str("\\,"),
            '\r' => {}
            '\n' => out.push_str("\\n"),
            other if other.is_control() && other != '\t' => {}
            other => out.push(other),
        }
    }
    out
}

/// One content line, folded at 75 octets on a character boundary, ended by CRLF.
fn line(text: &mut String, content: &str) {
    let mut width = 0;
    for character in content.chars() {
        let size = character.len_utf8();
        if width + size > 75 {
            text.push_str("\r\n ");
            width = 1;
        }
        text.push(character);
        width += size;
    }
    let _ = write!(text, "\r\n");
}
