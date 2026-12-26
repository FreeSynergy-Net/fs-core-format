//! The iCalendar reader: the foreign parser behind our values.
//!
//! Pattern: Adapter (`calcard` components to `Event` and `Task`); no calcard type leaves this file and no calcard text is shown.

use calcard::icalendar::{ICalendarComponent, ICalendarEntry, ICalendarValue};
use calcard::{Entry, Parser};
use fs_core_format::label_to_show;

use crate::caps::{OBJECTS_MAX, WORDS_MAX, precheck_ical};
use crate::error::{CalendarError, Problem};
use crate::loss::Loss;
use crate::value::{
    CalendarObject, Event, EventStatus, Priority, Reading, Task, TaskStatus, bounded, bounded_words,
};

/// Reads an iCalendar (RFC 5545) text into neutral values.
///
/// # Errors
/// A fixed refusal ([`CalendarError::code`]) when a bound is broken before or after the parser, when the text is not an
/// iCalendar text, or when an event or task has no `UID`. The refusal holds nothing of the input.
pub fn read_ical(text: &str) -> Result<Reading, CalendarError> {
    precheck_ical(text)?;
    let mut parser = Parser::new(text);
    let mut reading = Reading::default();
    let mut loss = Loss::default();
    let mut calendars = 0usize;
    loop {
        match parser.entry() {
            Entry::ICalendar(calendar) => {
                calendars += 1;
                if calendars > OBJECTS_MAX {
                    return Err(CalendarError::new(Problem::TooManyObjects));
                }
                for component in &calendar.components {
                    take_component(component, &mut reading, &mut loss)?;
                }
            }
            Entry::VCard(_) => {
                loss.add("VCARD", "a contact card is not a calendar object");
            }
            Entry::Eof => break,
            _ => return Err(CalendarError::new(Problem::Syntax)),
        }
    }
    if calendars == 0 {
        return Err(CalendarError::new(Problem::Syntax));
    }
    reading.left_out = loss.finish();
    Ok(reading)
}

fn take_component(
    component: &ICalendarComponent,
    reading: &mut Reading,
    loss: &mut Loss,
) -> Result<(), CalendarError> {
    let kind = component.component_type.as_str();
    match kind {
        "VEVENT" => {
            let mut event = Event::new(&uid_of(component)?);
            event.title = text_of(component, "SUMMARY")?;
            event.description = text_of(component, "DESCRIPTION")?;
            event.status = text_of(component, "STATUS")?.and_then(|word| event_status(&word));
            event.priority = priority_of(component);
            event.keywords = keywords_of(component)?;
            note_left_out(component, kind, loss);
            reading.objects.push(CalendarObject::Event(event));
        }
        "VTODO" => {
            let mut task = Task::new(&uid_of(component)?);
            task.title = text_of(component, "SUMMARY")?;
            task.description = text_of(component, "DESCRIPTION")?;
            task.status = text_of(component, "STATUS")?.and_then(|word| task_status(&word));
            task.priority = priority_of(component);
            task.keywords = keywords_of(component)?;
            note_left_out(component, kind, loss);
            reading.objects.push(CalendarObject::Task(task));
        }
        // The calendar wrapper itself carries only its version and producer.
        "VCALENDAR" => {}
        other => {
            loss.add(&label_to_show(other), "this component kind is not carried");
        }
    }
    if reading.objects.len() > OBJECTS_MAX {
        return Err(CalendarError::new(Problem::TooManyObjects));
    }
    Ok(())
}

fn entries<'a>(
    component: &'a ICalendarComponent,
    name: &'a str,
) -> impl Iterator<Item = &'a ICalendarEntry> {
    component
        .entries
        .iter()
        .filter(move |entry| entry.name.as_str().eq_ignore_ascii_case(name))
}

fn text_of(component: &ICalendarComponent, name: &str) -> Result<Option<String>, CalendarError> {
    entries(component, name)
        .find_map(|entry| entry.values.first().and_then(|value| value.as_text()))
        .map(bounded)
        .transpose()
}

fn uid_of(component: &ICalendarComponent) -> Result<String, CalendarError> {
    match text_of(component, "UID")? {
        Some(uid) if !uid.is_empty() => Ok(uid),
        _ => Err(CalendarError::new(Problem::Syntax)),
    }
}

fn priority_of(component: &ICalendarComponent) -> Option<Priority> {
    let number = entries(component, "PRIORITY")
        .find_map(|entry| entry.values.first().and_then(ICalendarValue::as_integer))?;
    u8::try_from(number).ok().and_then(Priority::new)
}

fn keywords_of(component: &ICalendarComponent) -> Result<Vec<String>, CalendarError> {
    let mut words = Vec::new();
    for word in entries(component, "CATEGORIES")
        .flat_map(|entry| entry.values.iter().filter_map(ICalendarValue::as_text))
    {
        if words.len() >= WORDS_MAX {
            return Err(CalendarError::new(Problem::MemberTooLong));
        }
        words.push(word.to_owned());
    }
    bounded_words(words)
}

fn event_status(word: &str) -> Option<EventStatus> {
    match word.to_ascii_uppercase().as_str() {
        "CONFIRMED" => Some(EventStatus::Confirmed),
        "TENTATIVE" => Some(EventStatus::Tentative),
        "CANCELLED" => Some(EventStatus::Cancelled),
        _ => None,
    }
}

fn task_status(word: &str) -> Option<TaskStatus> {
    match word.to_ascii_uppercase().as_str() {
        "NEEDS-ACTION" => Some(TaskStatus::NeedsAction),
        "IN-PROCESS" => Some(TaskStatus::InProcess),
        "COMPLETED" => Some(TaskStatus::Completed),
        "CANCELLED" => Some(TaskStatus::Cancelled),
        _ => None,
    }
}

/// The properties this slice does not carry, named once per kind of object: the time-typed ones wait for `fs-core-time` 0.3.
fn note_left_out(component: &ICalendarComponent, kind: &str, loss: &mut Loss) {
    const CARRIED: [&str; 7] = [
        "UID",
        "SUMMARY",
        "DESCRIPTION",
        "STATUS",
        "PRIORITY",
        "CATEGORIES",
        "PRODID",
    ];
    for entry in &component.entries {
        let name = entry.name.as_str();
        if CARRIED
            .iter()
            .any(|carried| carried.eq_ignore_ascii_case(name))
        {
            continue;
        }
        let reason = if matches!(
            name.to_ascii_uppercase().as_str(),
            "DTSTART"
                | "DTEND"
                | "DUE"
                | "DURATION"
                | "RRULE"
                | "RDATE"
                | "EXDATE"
                | "RECURRENCE-ID"
                | "COMPLETED"
                | "CREATED"
                | "LAST-MODIFIED"
                | "DTSTAMP"
        ) {
            "time values are not carried yet"
        } else {
            "this property is not carried"
        };
        loss.add(&label_to_show(&format!("{kind} {name}")), reason);
    }
}
