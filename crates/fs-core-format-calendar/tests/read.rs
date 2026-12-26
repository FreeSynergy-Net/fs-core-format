//! The reader rows: both notations, the loss report, the bounds, the fixed refusals.

use std::fmt::Write as _;

use fs_core_format_calendar::{
    CalendarObject, DEPTH_MAX, EventStatus, JSON_DEPTH_MAX, JSON_NODES_MAX, LEFT_OUT_MAX, LINE_MAX,
    OBJECTS_MAX, Priority, TEXT_MAX, TaskStatus, read_ical, read_js,
};

const ICS: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//x//y//EN\r\n\
BEGIN:VEVENT\r\nUID:ev-1\r\nSUMMARY:Planning\r\nDESCRIPTION:Line one\r\n and folded\r\nSTATUS:CONFIRMED\r\nPRIORITY:3\r\n\
CATEGORIES:work,plan\r\nDTSTART:20261227T100000Z\r\nX-VENDOR:secret\r\nDTEND:20261227T110000Z\r\nBEGIN:VALARM\r\nACTION:DISPLAY\r\nEND:VALARM\r\nEND:VEVENT\r\n\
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
    assert_eq!(line("VEVENT DTSTART"), None, "DTSTART is carried now");
    assert_eq!(
        line("VEVENT DTEND"),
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
         "start":"2026-12-27T10:00:00","timeZone":"Europe/Berlin","recurrenceRules":[],"x":1},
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
    assert_eq!(line("Event start"), None, "start is carried now");
    assert_eq!(line("Event timeZone"), None);
    assert_eq!(
        line("Event recurrenceRules"),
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
    assert_eq!(code(&"[".repeat(5000)), "calendar-too-deep");
    assert_eq!(code(&" ".repeat(TEXT_MAX + 1)), "calendar-text-too-long");
    let long = format!(
        r#"{{"@type":"Event","uid":"e","title":"{}"}}"#,
        "a".repeat(20_000)
    );
    assert_eq!(code(&long), "calendar-member-too-long");
}

#[test]
fn multibyte_lines_never_panic_before_the_parser() {
    // Byte 4 or 6 inside a character: no char boundary there.
    for text in [
        "ab\u{20ac}x",
        "\u{20ac}\u{20ac}x\r\n",
        "BEGI\u{20ac}:x",
        "END\u{20ac}",
        "BEGIN:VCALENDAR\r\n\u{20ac}\u{20ac}\u{20ac}\r\nEND:VCALENDAR\r\n",
    ] {
        // Refused or read, but never a panic.
        let _ = read_ical(text);
    }
}

#[test]
fn a_folded_begin_still_counts_for_the_depth() {
    // "B" then a fold then "EGIN:VEVENT" is one BEGIN line for the parser.
    let folded = "B\r\n EGIN:VEVENT\r\n".repeat(DEPTH_MAX + 1);
    assert_eq!(code(&folded), "calendar-too-deep");
    // The same for the count: folded BEGINs beyond the bound of components are refused before the parser.
    let many = format!(
        "BEGIN:VCALENDAR\r\n{}END:VCALENDAR\r\n",
        "BEG\r\n IN:VEVENT\r\nUID:u\r\nEN\r\n D:VEVENT\r\n".repeat(OBJECTS_MAX * 4 + 1)
    );
    assert_eq!(code(&many), "calendar-too-many-objects");
}

#[test]
fn js_bounds_refuse_before_the_parser() {
    let code = |text: &str| read_js(text).expect_err("refused").code();
    assert_eq!(code(&"[".repeat(JSON_DEPTH_MAX + 1)), "calendar-too-deep");
    assert_eq!(
        code(&format!("[{}]", "{},".repeat(JSON_NODES_MAX))),
        "calendar-too-many-objects"
    );
    // Brackets inside strings do not count.
    assert!(read_js(r#"{"@type":"Task","uid":"t","title":"[[[[[[[[[[[[[[[[[[[[[[[[[[["}"#).is_ok());
}

#[test]
fn js_object_cap_counts_all_groups_together() {
    let group = |n: usize| {
        let entry = r#"{"@type":"Task","uid":"t"},"#.repeat(40);
        format!(
            r#"{{"@type":"Group","uid":"g{n}","entries":[{entry}{{"@type":"Task","uid":"x"}}]}}"#
        )
    };
    let all = (0..30).map(group).collect::<Vec<_>>().join(",");
    assert_eq!(
        read_js(&format!("[{all}]")).expect_err("refused").code(),
        "calendar-too-many-objects"
    );
}

#[test]
fn a_bare_carriage_return_is_refused_before_the_parser() {
    // Lines ended by a lone CR would hide BEGIN lines from the depth and count check.
    let text = "BEGIN:VCALENDAR\rBEGIN:VEVENT\rUID:x\rEND:VEVENT\rEND:VCALENDAR\r";
    assert_eq!(code(text), "calendar-syntax");
    assert_eq!(
        code("BEGIN:VCALENDAR\r\nEND:VCALENDAR\r"),
        "calendar-syntax"
    );
}

#[test]
fn the_loss_report_is_bounded_for_hostile_names() {
    // ~1 MiB of distinct sender-chosen names: read within a fixed bound, at most LEFT_OUT_MAX + 1 entries.
    let started = std::time::Instant::now();
    let mut props = String::new();
    let mut n = 0usize;
    while props.len() < 900_000 {
        write!(props, "X-{n}:v\r\n").expect("a string takes it");
        n += 1;
    }
    let ics = format!(
        "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:u\r\n{props}END:VEVENT\r\nEND:VCALENDAR\r\n"
    );
    let reading = read_ical(&ics).expect("reads");
    assert!(reading.left_out.len() <= LEFT_OUT_MAX + 1);
    assert_eq!(
        reading.left_out.last().map(|item| item.what.as_str()),
        Some("")
    );

    let mut members = String::new();
    let mut m = 0usize;
    while members.len() < 900_000 {
        write!(members, r#","k{m}":1"#).expect("a string takes it");
        m += 1;
    }
    let js = format!(r#"{{"@type":"Event","uid":"e"{members}}}"#);
    let reading = read_js(&js).expect("reads");
    assert!(reading.left_out.len() <= LEFT_OUT_MAX + 1);
    assert!(started.elapsed().as_secs() < 20, "bounded time");
}

#[test]
fn the_same_name_is_one_loss_entry() {
    let ics = "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:a\r\nX-A:1\r\nX-A:2\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:b\r\nX-A:3\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    let reading = read_ical(ics).expect("reads");
    assert_eq!(
        reading
            .left_out
            .iter()
            .filter(|item| item.what == "VEVENT X-A")
            .count(),
        1
    );
}

#[test]
fn too_many_keywords_are_refused_while_collecting() {
    let words = (0..100)
        .map(|n| format!("w{n}"))
        .collect::<Vec<_>>()
        .join(",");
    let ics = format!(
        "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:u\r\nCATEGORIES:{words}\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"
    );
    assert_eq!(code(&ics), "calendar-member-too-long");
}
