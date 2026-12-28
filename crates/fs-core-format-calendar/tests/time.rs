//! The time-typed members: wall time with zone, floating time, durations in every foreign spelling, the loss entries.

use fs_core_format_calendar::{CalendarObject, Event, Reading, Task, read_ical, read_js};
use fs_core_time::{Span, WallTime, Zone};

fn event_of(reading: &Reading) -> &Event {
    let CalendarObject::Event(event) = &reading.objects[0] else {
        panic!("an event first")
    };
    event
}

fn task_of(reading: &Reading) -> &Task {
    let CalendarObject::Task(task) = &reading.objects[0] else {
        panic!("a task first")
    };
    task
}

fn ics(properties: &str) -> String {
    format!(
        "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:u\r\n{properties}END:VEVENT\r\nEND:VCALENDAR\r\n"
    )
}

fn js(members: &str) -> String {
    format!(r#"{{"@type":"Event","uid":"e"{members}}}"#)
}

fn span(days: u32, seconds: u64) -> Span {
    Span::new(days, seconds).expect("a span")
}

fn wall(text: &str) -> WallTime {
    WallTime::parse(text).expect("a wall time")
}

fn loss<'a>(reading: &'a Reading, what: &str) -> Option<&'a str> {
    reading
        .left_out
        .iter()
        .find(|item| item.what == what)
        .map(|item| item.reason.as_str())
}

#[test]
fn ics_utc_tzid_and_floating() {
    let utc = read_ical(&ics("DTSTART:20261227T100000Z\r\nDURATION:PT1H30M\r\n")).expect("reads");
    let start = event_of(&utc).start.as_ref().expect("a start");
    assert_eq!(start.time, wall("2026-12-27T10:00:00"));
    assert_eq!(start.zone, Some(Zone::parse("Etc/UTC").expect("a zone")));
    assert_eq!(event_of(&utc).duration, Some(span(0, 5400)));

    let zoned = read_ical(&ics("DTSTART;TZID=Europe/Berlin:20261227T110000\r\n")).expect("reads");
    assert_eq!(
        event_of(&zoned)
            .start
            .as_ref()
            .and_then(|s| s.zone.as_ref())
            .map(Zone::as_str),
        Some("Europe/Berlin")
    );

    let floating = read_ical(&ics("DTSTART:20261227T110000\r\n")).expect("reads");
    assert_eq!(
        event_of(&floating).start.as_ref().map(|s| s.zone.clone()),
        Some(None)
    );
}

#[test]
fn ics_week_and_mixed_durations_are_normalised() {
    let weeks = read_ical(&ics("DURATION:P1W\r\n")).expect("reads");
    assert_eq!(event_of(&weeks).duration, Some(span(7, 0)));
    let mixed = read_ical(&ics("DURATION:P1DT2H\r\n")).expect("reads");
    assert_eq!(event_of(&mixed).duration, Some(span(1, 7200)));
}

#[test]
fn ics_unreadable_times_are_reported_not_carried() {
    let date_only = read_ical(&ics("DTSTART;VALUE=DATE:20261227\r\n")).expect("reads");
    assert!(event_of(&date_only).start.is_none());
    assert!(loss(&date_only, "VEVENT DTSTART").is_some());
    let odd_zone = read_ical(&ics(
        "DTSTART;TZID=/mozilla.org/20050126_1/Europe/Berlin:20261227T110000\r\n",
    ))
    .expect("reads");
    assert!(event_of(&odd_zone).start.is_none());
    assert!(loss(&odd_zone, "VEVENT DTSTART").is_some());
    let negative = read_ical(&ics("DURATION:-PT1H\r\n")).expect("reads");
    assert!(event_of(&negative).duration.is_none());
    assert!(loss(&negative, "VEVENT DURATION").is_some());
}

#[test]
fn ics_task_due() {
    let text = "BEGIN:VCALENDAR\r\nBEGIN:VTODO\r\nUID:t\r\nDTSTART:20261201T080000Z\r\nDUE;TZID=Europe/Berlin:20261231T170000\r\nEND:VTODO\r\nEND:VCALENDAR\r\n";
    let reading = read_ical(text).expect("reads");
    let task = task_of(&reading);
    assert_eq!(
        task.due.as_ref().map(|m| m.time),
        Some(wall("2026-12-31T17:00:00"))
    );
    assert!(task.start.is_some());
}

#[test]
fn js_start_with_and_without_zone() {
    let zoned = read_js(&js(
        r#","start":"2026-12-27T10:00:00","timeZone":"Europe/Berlin","duration":"PT1H""#,
    ))
    .expect("reads");
    let start = event_of(&zoned).start.as_ref().expect("a start");
    assert_eq!(start.time, wall("2026-12-27T10:00:00"));
    assert_eq!(start.zone.as_ref().map(Zone::as_str), Some("Europe/Berlin"));
    assert_eq!(event_of(&zoned).duration, Some(span(0, 3600)));
    let floating =
        read_js(&js(r#","start":"2026-12-27T10:00:00","timeZone":null"#)).expect("reads");
    assert_eq!(
        event_of(&floating).start.as_ref().map(|s| s.zone.clone()),
        Some(None)
    );
}

#[test]
fn js_durations_in_foreign_spellings() {
    let read = |text: &str| read_js(&js(&format!(r#","duration":"{text}""#))).expect("reads");
    assert_eq!(event_of(&read("PT90S")).duration, Some(span(0, 90)));
    assert_eq!(event_of(&read("P1W")).duration, Some(span(7, 0)));
    assert_eq!(event_of(&read("PT1H0M")).duration, Some(span(0, 3600)));
    assert_eq!(event_of(&read("P1DT1H")).duration, Some(span(1, 3600)));
    // A fraction of a second is cut and reported.
    let fraction = read("PT1.5S");
    assert_eq!(event_of(&fraction).duration, Some(span(0, 1)));
    assert_eq!(
        loss(&fraction, "Event duration"),
        Some("a fraction of a second was cut off")
    );
    // Not carried: sign, unknown unit, empty, huge.
    for bad in ["-PT1H", "P1Y", "P", "PT", "PT99999999999S", "1H"] {
        let reading = read(bad);
        assert!(event_of(&reading).duration.is_none(), "{bad}");
        assert!(loss(&reading, "Event duration").is_some(), "{bad}");
    }
}

#[test]
fn js_unreadable_times_are_reported_not_carried() {
    // The foreign JSCalendar reader normalises second 60 to the next minute before this crate sees the text (a card);
    // in an ics the second 60 reaches us and is refused.
    let leap = read_js(&js(r#","start":"2026-12-31T23:59:60""#)).expect("reads");
    assert_eq!(
        event_of(&leap).start.as_ref().map(|m| m.time.text()),
        Some("2027-01-01T00:00:00".to_owned())
    );
    let ics_leap = read_ical(&ics("DTSTART:20261231T235960Z\r\n")).expect("reads");
    assert!(event_of(&ics_leap).start.is_none());
    assert!(loss(&ics_leap, "VEVENT DTSTART").is_some());
    let bad_zone =
        read_js(&js(r#","start":"2026-12-27T10:00:00","timeZone":"../x""#)).expect("reads");
    assert!(event_of(&bad_zone).start.is_none());
    assert!(loss(&bad_zone, "Event start").is_some());
}

#[test]
fn js_task_due_and_estimate() {
    let text = r#"{"@type":"Task","uid":"t","due":"2026-12-31T17:00:00","timeZone":"Europe/Berlin","estimatedDuration":"PT2H"}"#;
    let reading = read_js(text).expect("reads");
    let task = task_of(&reading);
    assert_eq!(
        task.due.as_ref().map(|m| m.time),
        Some(wall("2026-12-31T17:00:00"))
    );
    assert_eq!(task.estimated, Some(span(0, 7200)));
}

#[test]
fn a_multibyte_unit_in_a_duration_never_panics() {
    for bad in [
        "P1\u{e9}",
        "PT1.5\u{e9}",
        "PT1\u{e9}",
        "P\u{20ac}",
        "PT\u{1f600}S",
    ] {
        let reading = read_js(&js(&format!(r#","duration":"{bad}""#))).expect("reads");
        assert!(event_of(&reading).duration.is_none(), "{bad}");
        assert!(loss(&reading, "Event duration").is_some(), "{bad}");
    }
}

#[test]
fn ics_numeric_offsets_are_not_stored_as_utc() {
    // A zero offset is UTC; any other offset is reported and not carried (never stored hours wrong).
    let plus_two = read_ical(&ics("DTSTART:20260101T100000+0200\r\n")).expect("reads");
    assert!(event_of(&plus_two).start.is_none());
    assert!(loss(&plus_two, "VEVENT DTSTART").is_some());
    let minus_half = read_ical(&ics("DTSTART:20260101T100000-0030\r\n")).expect("reads");
    assert!(event_of(&minus_half).start.is_none());
    let zero = read_ical(&ics("DTSTART:20260101T100000+0000\r\n")).expect("reads");
    assert_eq!(
        event_of(&zero)
            .start
            .as_ref()
            .and_then(|s| s.zone.as_ref())
            .map(Zone::as_str),
        Some("Etc/UTC")
    );
}

#[test]
fn a_multibyte_character_anywhere_in_a_duration_never_panics() {
    let valid = "P1W2DT3H4M5.6S";
    for at in 0..=valid.len() {
        for insert in ["\u{e9}", "\u{20ac}", "\u{1f600}"] {
            let mut text = valid.to_owned();
            text.insert_str(at, insert);
            let _ = read_js(&js(&format!(
                r#","duration":"{text}","estimatedDuration":"{text}""#
            )));
        }
    }
}

#[test]
fn an_ics_duration_number_cut_by_the_parser_is_not_carried_and_is_reported() {
    for text in [
        "PT99999999999S",
        "P99999999999D",
        "PT99999999999M",
        "PT99999999999H",
        "P99999999999W",
    ] {
        let reading = read_ical(&ics(&format!("DURATION:{text}\r\n"))).expect("reads");
        assert!(event_of(&reading).duration.is_none(), "{text}");
        assert!(loss(&reading, "VEVENT DURATION").is_some(), "{text}");
    }
}
