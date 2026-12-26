//! Rows for the name check: one hostile example per refusal, and names that pass.
//!
//! Pattern: Table test - one row per refusal.

use fs_core_format_path::{NAME_MAX_BYTES, NameProblem, check_name};

#[test]
fn each_problem_has_a_row() {
    let long = "a".repeat(NAME_MAX_BYTES + 1);
    let rows: [(&str, NameProblem); 15] = [
        ("", NameProblem::Empty),
        (&long, NameProblem::TooLong),
        ("a\0b", NameProblem::Control),
        ("a\tb", NameProblem::Control),
        ("a\nb", NameProblem::Control),
        ("a\u{2028}b", NameProblem::Control),
        ("a\u{202E}b", NameProblem::Bidirectional),
        ("a\u{200B}b", NameProblem::Invisible),
        ("a\u{E0041}b", NameProblem::Invisible),
        ("a\u{3164}b", NameProblem::Invisible),
        ("a\u{AD}b", NameProblem::Invisible),
        ("a/b", NameProblem::Separator),
        ("..", NameProblem::Dots),
        (" a", NameProblem::Edge),
        ("a.", NameProblem::Edge),
    ];
    for (text, expected) in rows {
        assert_eq!(check_name(text), Err(expected), "{expected:?}");
    }
}

#[test]
fn more_refusals() {
    assert_eq!(check_name("."), Err(NameProblem::Dots));
    assert_eq!(check_name("a\\b"), Err(NameProblem::Separator));
    assert_eq!(check_name("a "), Err(NameProblem::Edge));
    assert_eq!(check_name("a\u{FEFF}"), Err(NameProblem::Invisible));
    assert_eq!(check_name("a\u{FE0F}"), Err(NameProblem::Invisible));
    assert_eq!(check_name("a\u{200D}b"), Err(NameProblem::Invisible));
}

#[test]
fn limit_is_in_bytes() {
    assert_eq!(check_name(&"a".repeat(NAME_MAX_BYTES)), Ok(()));
    let two_bytes = "é".repeat(128);
    assert_eq!(two_bytes.len(), 256);
    assert_eq!(check_name(&two_bytes), Err(NameProblem::TooLong));
}

#[test]
fn good_names_pass() {
    for text in ["report.txt", "Straße", "日本語", ".hidden", "a b", "é"] {
        assert_eq!(check_name(text), Ok(()), "{text}");
    }
}

#[test]
fn display_never_echoes_the_character() {
    let hostile = ["a\u{202E}b", "a\u{200B}b", "a\0b", "a/b", "a\u{E0041}b"];
    for text in hostile {
        let problem = check_name(text).unwrap_err();
        let shown = problem.to_string();
        assert!(shown.is_ascii(), "{shown}");
        assert!(problem.code().is_ascii());
        for c in text.chars().filter(|c| !c.is_ascii_alphabetic()) {
            assert!(!shown.contains(c));
        }
    }
}

#[test]
fn codes_are_kebab() {
    assert_eq!(NameProblem::Empty.code(), "name-empty");
    assert_eq!(NameProblem::TooLong.code(), "name-too-long");
}
