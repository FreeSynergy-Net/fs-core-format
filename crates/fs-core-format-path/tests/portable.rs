//! Rows for the portable format: Windows characters and device names are refused here, and only here.
//!
//! Pattern: Table test - one row per rule.

use fs_core_format_path::{KeyProblem, KeyWord, NameProblem, PathFormat, check_name, key};

const PORTABLE: PathFormat = PathFormat::Portable;

#[test]
fn each_reserved_character_is_refused() {
    for c in [':', '*', '?', '"', '<', '>', '|'] {
        let text = format!("a{c}b");
        assert_eq!(PORTABLE.check(&text), Err(NameProblem::Reserved), "{c}");
        assert_eq!(
            check_name(&text),
            Ok(()),
            "check_name stays format-independent"
        );
    }
}

#[test]
fn device_names_are_refused_in_every_shape() {
    for stem in [
        "CON",
        "PRN",
        "AUX",
        "NUL",
        "COM1",
        "COM9",
        "LPT1",
        "LPT9",
        "CONIN$",
        "COM\u{B9}",
    ] {
        for text in [
            stem.to_string(),
            stem.to_lowercase(),
            format!("{stem}.txt"),
            format!("{}.tar.gz", stem.to_lowercase()),
            format!("{stem} .txt"),
        ] {
            assert_eq!(
                PORTABLE.check(&text),
                Err(NameProblem::DeviceName),
                "{text}"
            );
        }
    }
    assert_eq!(PORTABLE.check("Nul.tar.gz"), Err(NameProblem::DeviceName));
    assert_eq!(PORTABLE.check("nul.txt"), Err(NameProblem::DeviceName));
}

#[test]
fn near_names_are_accepted() {
    for text in [
        "console",
        "com10",
        "nullable",
        "com0",
        "com",
        "lpt",
        "a.nul",
        "my.con",
        "auxiliary",
        ".nul",
    ] {
        assert_eq!(PORTABLE.check(text), Ok(()), "{text}");
    }
}

#[test]
fn check_name_problems_come_first() {
    assert_eq!(PORTABLE.check("a/b"), Err(NameProblem::Separator));
    assert_eq!(PORTABLE.check("nul."), Err(NameProblem::Edge));
    assert_eq!(PORTABLE.check(".."), Err(NameProblem::Dots));
}

#[test]
fn the_building_block_is_format_independent() {
    assert!(key(KeyWord::Case, "a:b").is_ok());
    assert_eq!(
        PORTABLE.compare_key("a:b"),
        Err(KeyProblem::Name(NameProblem::Reserved))
    );
    assert_eq!(
        PORTABLE.compare_key("NUL.txt"),
        Err(KeyProblem::Name(NameProblem::DeviceName))
    );
    assert_eq!(
        PORTABLE.compare_key("Straße"),
        key(KeyWord::Case, "STRASSE")
    );
}

#[test]
fn new_codes_and_texts_are_plain() {
    assert_eq!(NameProblem::Reserved.code(), "name-reserved");
    assert_eq!(NameProblem::DeviceName.code(), "name-device");
    for problem in [NameProblem::Reserved, NameProblem::DeviceName] {
        assert!(problem.to_string().is_ascii());
        assert!(!problem.to_string().contains(':'));
    }
}
