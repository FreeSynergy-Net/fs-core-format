//! The target grammar: the four forms, round trips, every refusal and every bound, one row each.

use fs_core_contract::command::{
    FormatName, FrontendName, ParamName, RefusalCode, Target, WorkflowName,
};
use fs_core_format_target::{Fault, parse, render};
use fs_core_types::ObjectId;
use fs_core_types::names::{CheckedName, CommandWord, KindName, ModuleName, ProgramName};

const ID: &str = "01934f5e-7b3c-7a11-8c2d-123456789abc";

fn fault(text: &str) -> Fault {
    parse(text).expect_err(text).fault()
}

fn param(name: &str, value: &str) -> (ParamName, String) {
    (ParamName::parse(name).unwrap(), value.to_owned())
}

fn ok_roundtrip(text: &str) {
    let (target, params) = parse(text).unwrap();
    assert_eq!(render(&target, &params).unwrap(), text);
}

#[test]
fn a_word() {
    let (target, params) = parse("fs:event.create").unwrap();
    assert_eq!(
        target,
        Target::Word {
            module: ModuleName::parse("event").unwrap(),
            word: CommandWord::parse("create").unwrap()
        }
    );
    assert_eq!(params, Vec::new());
}

#[test]
fn an_object() {
    let (target, _) = parse(&format!("fs:object/Task/{ID}")).unwrap();
    assert_eq!(
        target,
        Target::Object {
            kind: KindName::parse("Task").unwrap(),
            id: ID.parse::<ObjectId>().unwrap()
        }
    );
}

#[test]
fn a_program_without_and_with_a_frontend() {
    let name = ProgramName::parse("tasks").unwrap();
    assert_eq!(
        parse("fs:program/tasks").unwrap().0,
        Target::Program {
            name: name.clone(),
            frontend: None
        }
    );
    let (target, params) = parse("fs:program/tasks?frontend=board&a=1").unwrap();
    let frontend = Some(FrontendName::parse("board").unwrap());
    assert_eq!(target, Target::Program { name, frontend });
    assert_eq!(params, vec![param("a", "1")]);
}

#[test]
fn a_workflow_with_params() {
    let (target, params) = parse("fs:workflow/weekly-review?day=mon").unwrap();
    assert_eq!(
        target,
        Target::Workflow {
            name: WorkflowName::parse("weekly-review").unwrap()
        }
    );
    assert_eq!(params, vec![param("day", "mon")]);
}

#[test]
fn the_frontend_param_of_a_word_is_an_ordinary_param() {
    assert_eq!(
        parse("fs:event.create?frontend=x").unwrap().1,
        vec![param("frontend", "x")]
    );
}

#[test]
fn text_round_trips() {
    for text in [
        "fs:event.create",
        "fs:event.create?a=1&b=2",
        "fs:program/tasks",
        "fs:program/tasks?frontend=board",
        "fs:program/tasks?frontend=board&a=%C3%A4%26%3D%20",
        "fs:workflow/weekly-review?x=",
        &format!("fs:object/Task/{ID}?v=%F0%9F%98%80"),
    ] {
        ok_roundtrip(text);
    }
}

#[test]
fn values_round_trip_through_any_text() {
    let value = "tab\t \u{e4}\u{1f600} \u{0} a&b=c?d#e%f/g+h";
    let target = parse("fs:event.create").unwrap().0;
    let text = render(&target, &[param("v", value)]).unwrap();
    assert!(text.is_ascii());
    assert_eq!(parse(&text).unwrap().1, vec![param("v", value)]);
}

#[test]
fn lower_case_escapes_are_read() {
    assert_eq!(
        parse("fs:a.b?v=%c3%a4").unwrap().1,
        vec![param("v", "\u{e4}")]
    );
}

#[test]
fn other_schemes_are_refused() {
    for text in [
        "https://example.org",
        "mailto:a@b.c",
        "FS:event.create",
        "event.create",
        "",
        "fs",
    ] {
        assert_eq!(fault(text), Fault::NotCommand, "{text}");
    }
}

#[test]
fn the_forms_are_exact() {
    for text in [
        "fs:",
        "fs:nodot",
        "fs:a.b.c",
        "fs:a/b.c",
        "fs:object/Task",
        "fs:object/Task/x/y",
        "fs:program",
        "fs:program/a/b",
        "fs:workflow",
        "fs:workflow/a/b",
        "fs:a.b#frag",
        "fs:a.b/",
    ] {
        assert!(
            matches!(fault(text), Fault::Form | Fault::Module | Fault::Word),
            "{text}"
        );
    }
}

#[test]
fn every_name_is_checked() {
    assert_eq!(fault("fs:Event.create"), Fault::Module);
    assert_eq!(fault("fs:event.Create"), Fault::Word);
    assert_eq!(fault("fs:.create"), Fault::Module);
    assert_eq!(fault("fs:event."), Fault::Word);
    assert_eq!(fault(&format!("fs:object/1x/{ID}")), Fault::Kind);
    assert_eq!(fault("fs:program/Tasks"), Fault::Program);
    assert_eq!(fault("fs:program/fs-tasks"), Fault::Program);
    assert_eq!(fault("fs:program/tasks?frontend=Board"), Fault::Frontend);
    assert_eq!(fault("fs:program/tasks?frontend="), Fault::Frontend);
    assert_eq!(fault("fs:workflow/Weekly"), Fault::Workflow);
}

#[test]
fn the_object_id_is_a_lower_case_hyphenated_uuid_v7() {
    for id in [
        "01934F5E-7B3C-7A11-8C2D-123456789ABC",
        "01934f5e7b3c7a118c2d123456789abc",
        "urn:uuid:01934f5e-7b3c-7a11-8c2d-123456789abc",
        "01934f5e-7b3c-4a11-8c2d-123456789abc",
        "00000000-0000-0000-0000-000000000000",
        "",
    ] {
        assert_eq!(
            fault(&format!("fs:object/Task/{id}")),
            Fault::ObjectId,
            "{id}"
        );
    }
}

#[test]
fn the_query_is_exact() {
    assert_eq!(fault("fs:a.b?"), Fault::EmptyQuery);
    assert_eq!(fault("fs:a.b?x"), Fault::QueryPart);
    assert_eq!(fault("fs:a.b?=1"), Fault::QueryPart);
    assert_eq!(fault("fs:a.b?x=1&"), Fault::QueryPart);
    assert_eq!(fault("fs:a.b?&x=1"), Fault::QueryPart);
    assert_eq!(fault("fs:a.b?X=1"), Fault::ParamName);
    assert_eq!(fault("fs:a.b?x=1&x=2"), Fault::DuplicateParam);
    assert_eq!(
        fault("fs:program/p?frontend=a&frontend=b"),
        Fault::DuplicateParam
    );
}

#[test]
fn the_encoding_is_exact() {
    assert_eq!(fault("fs:a.b?v=%"), Fault::Encoding);
    assert_eq!(fault("fs:a.b?v=%4"), Fault::Encoding);
    assert_eq!(fault("fs:a.b?v=%zz"), Fault::Encoding);
    assert_eq!(fault("fs:a.b?v=a b"), Fault::RawCharacter);
    assert_eq!(fault("fs:a.b?v=\u{e4}"), Fault::RawCharacter);
    assert_eq!(fault("fs:a.b?v=a=b"), Fault::RawCharacter);
    assert_eq!(fault("fs:a.b?v=%FF"), Fault::NotText);
    assert_eq!(fault("fs:a.b?v=%C3"), Fault::NotText);
}

fn with_params(count: usize) -> String {
    let query: Vec<String> = (0..count).map(|i| format!("p{i:02}x=v")).collect();
    format!("fs:a.b?{}", query.join("&"))
}

#[test]
fn thirty_two_params_pass_and_thirty_three_are_refused() {
    assert_eq!(parse(&with_params(32)).unwrap().1.len(), 32);
    assert_eq!(fault(&with_params(33)), Fault::TooManyParams);
}

#[test]
fn a_value_of_1024_bytes_passes_and_1025_is_refused() {
    assert!(parse(&format!("fs:a.b?v={}", "a".repeat(1024))).is_ok());
    assert_eq!(
        fault(&format!("fs:a.b?v={}", "a".repeat(1025))),
        Fault::ValueTooLong
    );
}

#[test]
fn the_text_of_2048_bytes_passes_and_2049_is_refused() {
    let at = |len: usize| {
        let fixed = format!("fs:a.b?x={}&y={}&z=", "a".repeat(1000), "a".repeat(1000));
        format!("{fixed}{}", "a".repeat(len - fixed.len()))
    };
    assert_eq!(at(2048).len(), 2048);
    assert!(parse(&at(2048)).is_ok());
    assert_eq!(fault(&at(2049)), Fault::TooLong);
}

#[test]
fn render_refuses_what_it_cannot_read_back() {
    let program = parse("fs:program/tasks").unwrap().0;
    let word = parse("fs:a.b").unwrap().0;
    let refused = |target: &Target, params: &[(ParamName, String)]| {
        render(target, params).unwrap_err().fault()
    };
    assert_eq!(
        refused(&program, &[param("frontend", "x")]),
        Fault::ReservedParam
    );
    assert_eq!(
        refused(&word, &[param("a", "1"), param("a", "2")]),
        Fault::DuplicateParam
    );
    let many: Vec<_> = (0..33).map(|i| param(&format!("p{i:02}x"), "v")).collect();
    assert_eq!(refused(&word, &many), Fault::TooManyParams);
    assert_eq!(
        refused(&word, &[param("a", &"x".repeat(1025))]),
        Fault::ValueTooLong
    );
    let big: Vec<_> = (0..3)
        .map(|i| param(&format!("p{i}"), &"%".repeat(1000)))
        .collect();
    assert_eq!(refused(&word, &big), Fault::TooLong);
}

#[test]
fn a_program_with_a_frontend_counts_it_among_the_32() {
    let target = parse("fs:program/tasks?frontend=board").unwrap().0;
    let params: Vec<_> = (0..32).map(|i| param(&format!("p{i:02}x"), "v")).collect();
    assert_eq!(
        render(&target, &params).unwrap_err().fault(),
        Fault::TooManyParams
    );
}

#[test]
fn a_refusal_is_format_syntax_with_the_place() {
    let error = parse("fs:a.b?x=1&x=2").unwrap_err();
    assert_eq!(error.param(), Some("x"));
    let refusal = error.refusal(&FormatName::parse("markdown").unwrap());
    assert_eq!(refusal.code.as_text(), "markdown-syntax");
    assert!(matches!(refusal.code, RefusalCode::FormatSyntax(_)));
    assert_eq!(
        refusal.detail.as_deref(),
        Some("parameter given twice (parameter `x`)")
    );
}

#[test]
fn a_long_parameter_name_is_cut_in_the_message() {
    let error = parse(&format!("fs:a.b?{}", "X".repeat(500))).unwrap_err();
    assert!(error.param().unwrap().len() <= 64);
}
