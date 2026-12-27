//! Rows for the Linux format: no extra name rule, and names that differ only in case are two names.
//!
//! Pattern: Table test - one row per rule.

use fs_core_format_path::{KeyProblem, KeyWord, NameProblem, PathFormat, check_name, key};

const LINUX: PathFormat = PathFormat::Linux;
const PORTABLE: PathFormat = PathFormat::Portable;

#[test]
fn what_portable_refuses_for_windows_a_linux_root_accepts() {
    for text in [
        "a:b",
        "a*b",
        "a?b",
        "a\"b",
        "a<b",
        "a>b",
        "a|b",
        "nul",
        "CON",
        "com1.txt",
        "Nul.tar.gz",
    ] {
        assert_eq!(LINUX.check(text), Ok(()), "{text}");
        assert!(
            PORTABLE.check(text).is_err(),
            "{text} stays refused in portable"
        );
    }
}

#[test]
fn what_check_name_refuses_stays_refused_in_every_format() {
    for text in ["", ".", "..", "a/b", "a\0b", "a\u{202E}b", "a\nb"] {
        assert!(check_name(text).is_err(), "{text:?}");
        assert!(LINUX.check(text).is_err(), "{text:?}");
    }
}

#[test]
fn two_names_that_differ_only_in_case_are_two_names_on_linux_and_one_in_portable() {
    for (one, two) in [
        ("Report", "report"),
        ("README", "readme"),
        ("Straße", "STRASSE"),
        ("Äpfel", "äpfel"),
    ] {
        assert_ne!(
            LINUX.compare_key(one),
            LINUX.compare_key(two),
            "{one} {two}"
        );
        assert_eq!(
            PORTABLE.compare_key(one),
            PORTABLE.compare_key(two),
            "{one} {two}"
        );
    }
}

#[test]
fn the_linux_key_is_the_exact_key_and_equal_canonical_forms_are_one_name() {
    assert_eq!(LINUX.compare_key("Straße"), key(KeyWord::Exact, "Straße"));
    assert_eq!(
        LINUX.compare_key("e\u{301}"),
        LINUX.compare_key("\u{e9}"),
        "NFC forms are equal"
    );
}

#[test]
fn a_name_the_format_refuses_has_no_key_and_a_long_name_is_bounded_after_the_key() {
    assert_eq!(
        LINUX.compare_key("a/b"),
        Err(KeyProblem::Name(NameProblem::Separator))
    );
    let longest = "a".repeat(255);
    assert!(LINUX.compare_key(&longest).is_ok());
}
