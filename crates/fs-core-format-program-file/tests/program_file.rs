//! The program file: the fs-tasks example, the same bytes as the command line, every refusal and every bound.

use fs_core_contract::command::{Mode, Target, encode};
use fs_core_format_program_file::{Fault, parse, parse_command};

const TASKS: &str = r#"format = "fs-program/1"

[program]
name = "tasks"
version = "0.0.24"
title = "tasks-title"
icon = "task-list"

[[module]]
name = "task"
requires = ">=0.1.1, <0.2.0"

[[module]]
name = "planning"
requires = ">=0.6.0, <0.7.0"

[[frontend]]
name = "board"
description = "forms/board.toml"
start = true
"#;

const HEAD: &str = "format = \"fs-program/1\"\n[program]\nname = \"tasks\"\nversion = \"0.0.24\"\ntitle = \"t\"\nicon = \"i\"\n";
const FRONTEND: &str =
    "[[frontend]]\nname = \"board\"\ndescription = \"forms/board.toml\"\nstart = true\n";

fn fault(text: &str) -> (Fault, String) {
    let error = parse(text).expect_err(text);
    (error.fault(), error.place().to_owned())
}

fn with(parts: &[&str]) -> String {
    parts.concat()
}

/// The head with `line` as a root key, between `format` and `[program]`.
fn top(line: &str) -> String {
    HEAD.replacen("\n[program]", &format!("\n{line}\n[program]"), 1) + FRONTEND
}

fn place(fault: Fault, place: &str) -> (Fault, String) {
    (fault, place.to_owned())
}

#[test]
fn the_tasks_file_is_read() {
    let file = parse(TASKS).unwrap();
    assert_eq!(file.name().to_string(), "tasks");
    assert_eq!(file.version().to_string(), "0.0.24");
    assert_eq!(file.title().as_str(), "tasks-title");
    assert_eq!(file.icon().as_str(), "task-list");
    let modules: Vec<_> = file
        .modules()
        .iter()
        .map(|m| (m.name.to_string(), m.requires.to_string()))
        .collect();
    assert_eq!(
        modules[0],
        ("task".to_owned(), ">=0.1.1, <0.2.0".to_owned())
    );
    assert_eq!(modules[1].0, "planning");
    assert_eq!(file.frontends().len(), 1);
    assert_eq!(file.frontends()[0].description.as_str(), "forms/board.toml");
    assert_eq!(file.start_frontend().unwrap().name.as_str(), "board");
}

#[test]
fn the_command_is_render_of_the_program_in_its_start_frontend() {
    let command = parse_command(TASKS).unwrap();
    assert_eq!(command.mode(), Mode::Render);
    assert_eq!(command.params(), []);
    assert!(matches!(
        command.target(),
        Target::Program {
            frontend: Some(_),
            ..
        }
    ));
    assert_eq!(command.target_text(), "fs:program/tasks?frontend=board");
}

#[test]
fn the_command_bytes_are_those_of_the_command_line_text() {
    let from_file = encode(&parse_command(TASKS).unwrap()).unwrap();
    let line = fs_core_format_command_line::parse(["fs:program/tasks?frontend=board"]).unwrap();
    assert_eq!(from_file, encode(&line).unwrap());
    let bare = fs_core_format_command_line::parse(["fs:program/tasks"]).unwrap();
    assert_ne!(
        from_file,
        encode(&bare).unwrap(),
        "the file names its start frontend; the bare text does not"
    );
}

#[test]
fn the_text_of_the_target_grammar_agrees() {
    let command = parse_command(TASKS).unwrap();
    let (target, params) = fs_core_format_target::parse(&command.target_text()).unwrap();
    assert_eq!(&target, command.target());
    assert_eq!(params, Vec::new());
}

#[test]
fn zero_modules_pass_and_a_frontend_without_start_is_refused() {
    assert!(parse(&with(&[HEAD, FRONTEND])).is_ok());
    let no_start = with(&[
        HEAD,
        "[[frontend]]\nname = \"b\"\ndescription = \"x.toml\"\n",
    ]);
    assert_eq!(fault(&no_start).0, Fault::NoStart);
}

#[test]
fn the_format_key_is_first_and_exact() {
    assert_eq!(
        fault("[program]\nname = \"t\"\nformat = \"fs-program/1\"\n").0,
        Fault::FormatNotFirst
    );
    assert_eq!(fault("").0, Fault::FormatNotFirst);
    assert_eq!(
        fault(&HEAD.replace("fs-program/1", "fs-program/2")).0,
        Fault::WrongFormat
    );
    assert_eq!(
        fault(&HEAD.replace("\"fs-program/1\"", "1")).0,
        Fault::WrongType
    );
}

#[test]
fn text_that_is_not_toml_is_refused() {
    assert_eq!(fault("format = ").0, Fault::NotToml);
}

#[test]
fn unknown_keys_are_refused_at_every_level() {
    assert_eq!(fault(&top("extra = 1")), place(Fault::UnknownKey, "extra"));
    let inside = with(&[&HEAD.replace("icon", "summary = \"x\"\nicon"), FRONTEND]);
    assert_eq!(fault(&inside), place(Fault::UnknownKey, "program.summary"));
    let module = with(&[
        HEAD,
        "[[module]]\nname = \"a\"\nrequires = \"1\"\nkind = \"x\"\n",
        FRONTEND,
    ]);
    assert_eq!(fault(&module), place(Fault::UnknownKey, "module[0].kind"));
    let frontend = FRONTEND.to_owned() + "colour = \"red\"\n";
    assert_eq!(
        fault(&with(&[HEAD, &frontend])),
        place(Fault::UnknownKey, "frontend[0].colour")
    );
}
