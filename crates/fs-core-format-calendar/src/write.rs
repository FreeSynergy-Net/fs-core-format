//! The iCalendar writer: events and tasks of the neutral values to one iCalendar text.
//!
//! Pattern: Builder (the text is built line by line from the values; nothing is read back from foreign code) + Adapter (the
//! values go out in RFC 5545 spelling). What iCalendar has no place for is not written and is named: a group has no iCalendar
//! form, so its entries are written and its identity and title are reported in the loss list of the result.

use std::fmt::Write as _;

use fs_core_format::LeftOut;
use fs_core_time::{Span, Utc, WallTime};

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

/// Write the objects as one iCalendar text. `stamp` is the instant the text is made (a [`Utc`], so a local wall time can never be
/// passed as a UTC stamp): RFC 5545 requires a `DTSTAMP` on every event and task, and the writer reads no clock, so the caller says
/// when. A stamp no calendar year 0 to 9999 can show is not written and the loss list says so.
#[must_use]
pub fn write_ical(objects: &[CalendarObject], stamp: Utc) -> Written {
    let mut text = String::new();
    let mut loss = Loss::default();
    let stamp = stamp_text(stamp, &mut loss);
    note_control_characters(objects, &mut loss);
    line(&mut text, "BEGIN:VCALENDAR");
    line(&mut text, "VERSION:2.0");
    line(
        &mut text,
        "PRODID:-//FreeSynergy//fs-core-format-calendar//EN",
    );
    for object in objects {
        object_lines(&mut text, object, stamp.as_deref(), &mut loss);
    }
    line(&mut text, "END:VCALENDAR");
    Written {
        text,
        left_out: loss.finish(),
    }
}

fn object_lines(text: &mut String, object: &CalendarObject, stamp: Option<&str>, loss: &mut Loss) {
    match object {
        CalendarObject::Event(event) if event.uid.trim().is_empty() => no_identity(loss),
        CalendarObject::Task(task) if task.uid.trim().is_empty() => no_identity(loss),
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

/// The stamp as `YYYYMMDDTHHMMSSZ`, or `None` (reported) for an instant the calendar cannot show.
fn stamp_text(stamp: Utc, loss: &mut Loss) -> Option<String> {
    let text = stamp.to_rfc3339().map(|rfc| {
        let compact: String = rfc[..19]
            .chars()
            .filter(|c| !matches!(c, '-' | ':'))
            .collect();
        format!("{compact}Z")
    });
    if text.is_none() {
        loss.add(
            "DTSTAMP",
            "the stamp is outside the years 0 to 9999: it is not written",
        );
    }
    text
}

/// Name once that control characters were dropped from the text values.
fn note_control_characters(objects: &[CalendarObject], loss: &mut Loss) {
    let bad = |text: &str| {
        text.chars()
            .any(|c| c.is_control() && c != '\t' && c != '\n' && c != '\r')
    };
    let dirty =
        |uid: &str, title: &Option<String>, description: &Option<String>, keywords: &[String]| {
            bad(uid)
                || title.as_deref().is_some_and(bad)
                || description.as_deref().is_some_and(bad)
                || keywords.iter().any(|word| bad(word))
        };
    for object in objects {
        let found = match object {
            CalendarObject::Event(e) => dirty(&e.uid, &e.title, &e.description, &e.keywords),
            CalendarObject::Task(t) => dirty(&t.uid, &t.title, &t.description, &t.keywords),
            CalendarObject::Group(group) => {
                note_control_characters(&group.entries, loss);
                false
            }
        };
        if found {
            loss.add(
                "control characters",
                "a control character other than the tab and the line break has no place in an iCalendar text value: it is dropped",
            );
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

fn event_lines(text: &mut String, event: &Event, stamp: Option<&str>) {
    line(text, "BEGIN:VEVENT");
    property(text, "UID", &event.uid);
    if let Some(stamp) = stamp {
        line(text, &format!("DTSTAMP:{stamp}"));
    }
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

fn task_lines(text: &mut String, task: &Task, stamp: Option<&str>, loss: &mut Loss) {
    line(text, "BEGIN:VTODO");
    property(text, "UID", &task.uid);
    if let Some(stamp) = stamp {
        line(text, &format!("DTSTAMP:{stamp}"));
    }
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
