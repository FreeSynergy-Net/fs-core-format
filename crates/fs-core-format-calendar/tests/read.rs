//! The reader rows: both notations, the loss report, the bounds, the fixed refusals.

use fs_core_format_calendar::{
    CalendarObject, DEPTH_MAX, EventStatus, LINE_MAX, OBJECTS_MAX, Priority, TEXT_MAX, TaskStatus,
    read_ical, read_js,
};

const ICS: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//x//y//EN\r\n\
BEGIN:VEVENT\r\nUID:ev-1\r\nSUMMARY:Planning\r\nDESCRIPTION:Line one\r\n and folded\r\nSTATUS:CONFIRMED\r\nPRIORITY:3\r\n\
CATEGORIES:work,plan\r\nDTSTART:20261227T100000Z\r\nX-VENDOR:secret\r\nBEGIN:VALARM\r\nACTION:DISPLAY\r\nEND:VALARM\r\nEND:VEVENT\r\n\
BEGIN:VTODO\r\nUID:td-1\r\nSUMMARY:Write\r\nSTATUS:IN-PROCESS\r\nEND:VTODO\r\nEND:VCALENDAR\r\n";

fn code(text: &str) -> &'static str {
    read_ical(text).expect_err("refused").code()
}

#[test]
fn ics_gives_one_event_and_one_task() {
    let reading = read_ical(ICS).expect("reads");
    assert_eq!(reading.objects.len(), 2);
    let CalendarObject::Event(event) = &reading.objects[0] else {
        panic!("event first")
    };
    assert_eq!(event.uid, "ev-1");
    assert_eq!(event.title.as_deref(), Some("Planning"));
    assert_eq!(event.description.as_deref(), Some("Line oneand folded"));
    assert_eq!(event.status, Some(EventStatus::Confirmed));
    assert_eq!(event.priority, Priority::new(3));
    assert_eq!(event.keywords, ["work", "plan"]);
    let CalendarObject::Task(task) = &reading.objects[1] else {
        panic!("task second")
    };
    assert_eq!(task.status, Some(TaskStatus::InProcess));
}

#[test]
fn ics_loss_report_names_what_was_not_carried() {
    let reading = read_ical(ICS).expect("reads");
    let line = |what: &str| {
        reading
            .left_out
            .iter()
            .find(|item| item.what == what)
            .map(|item| item.reason.as_str())
    };
    assert_eq!(
        line("VEVENT DTSTART"),
        Some("time values are not carried yet")
    );
    assert_eq!(
        line("VEVENT X-VENDOR"),
        Some("this property is not carried")
    );
    assert_eq!(line("VALARM"), Some("this component kind is not carried"));
}

#[test]
fn ics_without_uid_is_refused() {
    let text = "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nSUMMARY:x\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    assert_eq!(code(text), "calendar-syntax");
}

#[test]
fn garbage_and_empty_are_syntax_refusals_without_input_bytes() {
    for text in [
        "",
        "hello world",
        "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nEND:VCALENDAR\r\n",
    ] {
        let error = read_ical(text).expect_err("refused");
        assert_eq!(error.code(), "calendar-syntax");
        assert!(!error.to_string().contains("hello"));
    }
}

#[test]
fn ics_bounds_refuse_before_the_parser() {
    assert_eq!(code(&"x".repeat(TEXT_MAX + 1)), "calendar-text-too-long");
    assert_eq!(
        code(&format!(
            "BEGIN:VCALENDAR\r\nX-A:{}\r\nEND:VCALENDAR\r\n",
            "a".repeat(LINE_MAX)
        )),
        "calendar-line-too-long"
    );
    // Many short continuation lines make one unfolded line that is too long.
    let folded = format!(
        "BEGIN:VCALENDAR\r\nX-A:a\r\n{}END:VCALENDAR\r\n",
        " bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\r\n".repeat(600)
    );
    assert_eq!(code(&folded), "calendar-line-too-long");
    let deep = "BEGIN:VEVENT\r\n".repeat(DEPTH_MAX + 1);
    assert_eq!(code(&deep), "calendar-too-deep");
}

#[test]
fn ics_too_many_objects_is_refused_in_bounded_time() {
    let one = "BEGIN:VEVENT\r\nUID:u\r\nEND:VEVENT\r\n";
    let text = format!(
        "BEGIN:VCALENDAR\r\n{}END:VCALENDAR\r\n",
        one.repeat(OBJECTS_MAX + 1)
    );
    let start = std::time::Instant::now();
    assert_eq!(code(&text), "calendar-too-many-objects");
    assert!(start.elapsed().as_secs() < 5);
}

#[test]
fn js_event_task_and_group() {
    let text = r#"{"@type":"Group","uid":"g1","title":"Week","entries":[
        {"@type":"Event","uid":"e1","title":"Plan","status":"tentative","priority":2,"keywords":{"a":true,"b":false},
         "start":"2026-12-27T10:00:00","timeZone":"Europe/Berlin","x":1},
        {"@type":"Task","uid":"t1","progress":"completed"}]}"#;
    let reading = read_js(text).expect("reads");
    let CalendarObject::Group(group) = &reading.objects[0] else {
        panic!("group")
    };
    assert_eq!(group.title.as_deref(), Some("Week"));
    let CalendarObject::Event(event) = &group.entries[0] else {
        panic!("event")
    };
    assert_eq!(event.status, Some(EventStatus::Tentative));
    assert_eq!(event.keywords, ["a"]);
    let CalendarObject::Task(task) = &group.entries[1] else {
        panic!("task")
    };
    assert_eq!(task.status, Some(TaskStatus::Completed));
    let line = |what: &str| {
        reading
            .left_out
            .iter()
            .find(|item| item.what == what)
            .map(|item| item.reason.as_str())
    };
    assert_eq!(line("Event start"), Some("time values are not carried yet"));
    assert_eq!(
        line("Event timeZone"),
        Some("time values are not carried yet")
    );
    assert_eq!(line("Event x"), Some("this member is not carried"));
}

#[test]
fn js_refusals_are_fixed_codes() {
    let code = |text: &str| read_js(text).expect_err("refused").code();
    assert_eq!(code("not json"), "calendar-syntax");
    assert_eq!(code(r#"{"@type":"Event"}"#), "calendar-syntax");
    assert_eq!(code(r#"{"@type":"Journal","uid":"x"}"#), "calendar-syntax");
    // A group inside a group is refused.
    assert_eq!(
        code(r#"{"@type":"Group","uid":"g","entries":[{"@type":"Group","uid":"h"}]}"#),
        "calendar-syntax"
    );
    assert_eq!(code(&"[".repeat(5000)), "calendar-syntax");
    assert_eq!(code(&" ".repeat(TEXT_MAX + 1)), "calendar-text-too-long");
    let long = format!(
        r#"{{"@type":"Event","uid":"e","title":"{}"}}"#,
        "a".repeat(20_000)
    );
    assert_eq!(code(&long), "calendar-member-too-long");
}
