//! The bounds of one reading and what was left out.

use fs_core_format::{LeftOut, ReadLimits};

#[test]
fn limits_hold_what_they_are_given() {
    let limits = ReadLimits::new(1024, 7);
    assert_eq!((limits.bytes, limits.made), (1024, 7));
    let wide = ReadLimits::new(u64::MAX, usize::MAX);
    assert_eq!((wide.bytes, wide.made), (u64::MAX, usize::MAX));
}

#[test]
fn limits_are_compared_by_value_and_copied() {
    let a = ReadLimits::new(1, 2);
    let b = a;
    assert_eq!(a, b);
    assert_ne!(a, ReadLimits::new(1, 3));
    assert_ne!(a, ReadLimits::new(2, 2));
}

#[test]
fn a_left_out_names_what_and_why() {
    let one = LeftOut::new("x", "unknown");
    assert_eq!((one.what.as_str(), one.reason.as_str()), ("x", "unknown"));
    assert_eq!(one, LeftOut::new("x", "unknown"));
    assert_ne!(one, LeftOut::new("x", "other"));
    assert_eq!(LeftOut::new("", "no name").what, "");
}
