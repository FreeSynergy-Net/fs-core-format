//! Rows for the data stamp: stable within a run, well formed, pinned across builds, timed once.
//!
//! Pattern: Table test - one row per property.

use std::time::Instant;

use fs_core_format_path::{DATA_STAMP_VERSION, data_stamp};

/// The stamp of the Unicode data of the ICU4X release in the lock.
///
/// A CHANGED value means the Unicode data moved (normalization, case fold or default-ignorable set) or the key rules did:
/// a security-class change, because every stored compare key must be re-keyed with a collision check before it ships. To
/// update it, run this test, read the new value from the failure, re-key the stored keys, and only then change the text.
const PINNED: &str = "v1:fb45db6d20d9336f";

#[test]
fn two_calls_are_equal() {
    assert_eq!(data_stamp(), data_stamp());
}

#[test]
fn text_form_is_v1_and_sixteen_hex_digits() {
    let stamp = data_stamp();
    let digits = stamp.strip_prefix("v1:").expect("prefix v1:");
    assert_eq!(DATA_STAMP_VERSION, 1);
    assert_eq!(digits.len(), 16);
    assert!(
        digits
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    );
}

#[test]
fn value_is_pinned() {
    assert_eq!(data_stamp(), PINNED);
}

#[test]
fn first_call_time_is_reported() {
    let start = Instant::now();
    let stamp = data_stamp();
    println!("first call of data_stamp: {:?} ({stamp})", start.elapsed());
}
