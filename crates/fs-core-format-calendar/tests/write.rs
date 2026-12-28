//! The iCalendar writer: every member round-trips through the reader, text is escaped and folded, a group is reported.

use fs_core_format_calendar::{
    CalendarGroup, CalendarObject, Event, EventStatus, Moment, Priority, Task, TaskStatus,
    read_ical, write_ical,
};
use fs_core_time::{Span, Utc, WallTime, Zone};

/// 2026-12-28T08:00:00Z.
fn stamp() -> Utc {
    Utc::from_millis(1_798_444_800_000)
}

fn at(zone: Option<&str>) -> Moment {
    Moment {
        time: WallTime::new(2026, 12, 28, 9, 30, 0).unwrap(),
        zone: zone.map(|name| Zone::parse(name).unwrap()),
    }
}

fn full_event() -> Event {
    let mut event = Event::new("e-1");
    event.title = Some("Planning; first, \\ second".into());
    event.description = Some("line one\nline two".into());
    event.status = Some(EventStatus::Tentative);
    event.priority = Priority::new(3);
    event.keywords = vec!["a,b".into(), "c".into()];
    event.start = Some(at(Some("Europe/Berlin")));
    event.duration = Some(Span::new(0, 5400).unwrap());
    event
}

fn full_task() -> Task {
    let mut task = Task::new("t-1");
    task.title = Some("Write".into());
    task.status = Some(TaskStatus::InProcess);
    task.start = Some(at(None));
    task.due = Some(at(Some("Etc/UTC")));
    task
}

#[test]
fn an_event_and_a_task_round_trip_through_the_reader() {
    let objects = vec![
        CalendarObject::Event(full_event()),
        CalendarObject::Task(full_task()),
    ];
    let written = write_ical(&objects, stamp()).unwrap();
    assert_eq!(written.left_out.len(), 0);
    let back = read_ical(&written.text).unwrap();
    assert_eq!(back.objects, objects);
}

#[test]
fn an_estimated_effort_has_no_icalendar_property_and_is_reported() {
    let mut task = Task::new("t");
    task.estimated = Some(Span::new(1, 7200).unwrap());
    let written = write_ical(&[CalendarObject::Task(task)], stamp()).unwrap();
    assert_eq!(written.left_out.len(), 1);
    assert!(!written.text.contains("DURATION"));
}

#[test]
fn every_line_ends_in_crlf_and_none_is_longer_than_75_octets() {
    let mut event = Event::new("e");
    event.description = Some("ä".repeat(200));
    let written = write_ical(&[CalendarObject::Event(event.clone())], stamp()).unwrap();
    assert!(written.text.ends_with("\r\n"));
    assert!(!written.text.replace("\r\n", "").contains(['\r', '\n']));
    for line in written.text.split("\r\n") {
        assert!(line.len() <= 75, "{}", line.len());
    }
    let back = read_ical(&written.text).unwrap();
    assert_eq!(back.objects, [CalendarObject::Event(event)]);
}

#[test]
fn a_group_has_no_form_its_entries_are_written_and_the_loss_is_named() {
    let mut group = CalendarGroup::new("g");
    group.title = Some("Team".into());
    group.entries = vec![CalendarObject::Event(Event::new("e"))];
    let written = write_ical(&[CalendarObject::Group(group)], stamp()).unwrap();
    assert_eq!(written.left_out.len(), 1);
    let back = read_ical(&written.text).unwrap();
    assert_eq!(back.objects, [CalendarObject::Event(Event::new("e"))]);
}

#[test]
fn every_event_and_task_carries_the_stamp_the_caller_gave_in_utc() {
    let written = write_ical(
        &[
            CalendarObject::Event(full_event()),
            CalendarObject::Task(full_task()),
        ],
        stamp(),
    )
    .unwrap();
    assert_eq!(
        written.text.matches("DTSTAMP:20261228T080000Z\r\n").count(),
        2
    );
    let read = read_ical(&written.text).unwrap();
    assert_eq!(read.objects.len(), 2);
}

#[test]
fn an_object_without_a_uid_is_not_written_and_is_reported() {
    let written = write_ical(
        &[
            CalendarObject::Event(Event::new("")),
            CalendarObject::Task(Task::new("")),
        ],
        stamp(),
    )
    .unwrap();
    assert!(!written.text.contains("BEGIN:VEVENT") && !written.text.contains("BEGIN:VTODO"));
    assert_eq!(written.left_out.len(), 1);
    let blank = write_ical(&[CalendarObject::Event(Event::new("  "))], stamp()).unwrap();
    assert!(!blank.text.contains("BEGIN:VEVENT"));
}

#[test]
fn a_control_character_is_dropped_from_a_text_value_and_the_tab_stays() {
    let mut event = full_event();
    event.title = Some("a\u{7}b\u{1b}c\td".into());
    let written = write_ical(&[CalendarObject::Event(event)], stamp()).unwrap();
    assert!(written.text.contains("SUMMARY:abc\td\r\n"));
    assert_eq!(written.left_out.len(), 1);
    assert_eq!(
        write_ical(&[CalendarObject::Event(full_event())], stamp())
            .unwrap()
            .left_out
            .len(),
        0
    );
}

#[test]
fn a_stamp_outside_the_years_0_to_9999_refuses_the_whole_write() {
    let refused = write_ical(
        &[CalendarObject::Event(full_event())],
        Utc::from_millis(i64::MAX),
    )
    .unwrap_err();
    assert_eq!(refused.code(), "calendar-stamp-out-of-range");
}
