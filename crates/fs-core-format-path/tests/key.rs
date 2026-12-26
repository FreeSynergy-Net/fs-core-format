//! Rows for the compare key: NFC, full case fold, the bound after the fold, the pinned Unicode version.
//!
//! Pattern: Table test - one row per rule.

use fs_core_format_path::{
    ICU4X_RELEASE, KEY_MAX_BYTES, KeyProblem, KeyWord, NameProblem, PathFormat, key,
};

#[test]
fn exact_joins_composed_and_decomposed() {
    let composed = key(KeyWord::Exact, "caf\u{E9}").unwrap();
    let decomposed = key(KeyWord::Exact, "cafe\u{301}").unwrap();
    assert_eq!(composed, decomposed);
    assert_eq!(composed, "caf\u{E9}");
}

#[test]
fn exact_keeps_case() {
    assert_ne!(
        key(KeyWord::Exact, "Foo").unwrap(),
        key(KeyWord::Exact, "foo").unwrap()
    );
}

#[test]
fn case_folds_fully() {
    let fold = |text| key(KeyWord::Case, text).unwrap();
    assert_eq!(fold("Straße"), fold("STRASSE"));
    assert_eq!(fold("Foo"), fold("foo"));
    assert_eq!(fold("\u{FB03}"), "ffi");
    assert_eq!(fold("cafe\u{301}"), fold("CAF\u{C9}"));
}

#[test]
fn fullwidth_is_not_folded_a_documented_limit() {
    let wide = key(KeyWord::Case, "\u{FF21}").unwrap();
    assert_ne!(wide, key(KeyWord::Case, "A").unwrap());
    assert_ne!(wide, key(KeyWord::Case, "a").unwrap());
}

#[test]
fn zero_width_is_refused_not_dropped() {
    assert_eq!(
        key(KeyWord::Case, "a\u{200B}b"),
        Err(KeyProblem::Name(NameProblem::Invisible))
    );
    assert_eq!(
        key(KeyWord::Exact, ""),
        Err(KeyProblem::Name(NameProblem::Empty))
    );
}

#[test]
fn worst_case_growth_stays_inside_the_bound() {
    // The fold grows a name by at most three times (U+0390: 2 bytes fold to 6), so a name that passes `check_name`
    // (255 bytes) folds to at most 765 bytes, under `KEY_MAX_BYTES`. The bound after the fold is a guard that a later
    // Unicode version or a longer name limit must not break silently; this row fails when the growth reaches it.
    let name = "\u{390}".repeat(127);
    assert!(name.len() <= 255);
    let folded = icu_casemap::CaseMapper::new().fold_string(&name);
    assert_eq!(folded.len(), 762);
    assert!(folded.len() <= KEY_MAX_BYTES);
    assert!(key(KeyWord::Case, &name).is_ok());
}

#[test]
fn portable_is_the_case_key() {
    assert_eq!(
        PathFormat::Portable.compare_key("Straße"),
        key(KeyWord::Case, "STRASSE")
    );
}

#[test]
fn key_is_deterministic() {
    assert_eq!(key(KeyWord::Case, "Äpfel"), key(KeyWord::Case, "Äpfel"));
}

#[test]
fn error_text_never_echoes_input() {
    let shown = key(KeyWord::Case, "a\u{202E}b").unwrap_err().to_string();
    assert!(shown.is_ascii());
    assert_eq!(KeyProblem::TooLong.code(), "key-too-long");
    assert_eq!(KeyProblem::Name(NameProblem::Dots).code(), "name-dots");
}

#[test]
fn icu4x_release_is_pinned_and_data_is_current() {
    assert_eq!(ICU4X_RELEASE, (2, 4, 0));
    // Garay capital letters were added in Unicode 16: the case fold knows them, the normalizer leaves them alone, and
    // the name check does not call them invisible. A data set older than 16 fails the first assert.
    assert_eq!(key(KeyWord::Case, "\u{10D50}").unwrap(), "\u{10D70}");
    assert_eq!(key(KeyWord::Exact, "\u{10D50}").unwrap(), "\u{10D50}");
}
