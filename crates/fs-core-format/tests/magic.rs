//! The declared magic rules: the bounds a spec's `faults` enforces and what a rule can never say.

use fs_core_format::{
    FormatSpec, MAGIC_PATTERN_MAX, MAGIC_PATTERN_MIN, MAGIC_REACH_MAX, MAGIC_RULES_MAX, MagicFault,
    MagicRule, SpecFault,
};
use fs_core_value::{CheckedName, KindKey, MediaType};

/// A spec that is otherwise in order, so only the magic can be at fault.
fn plain_spec() -> FormatSpec {
    let mut spec = FormatSpec::new(MediaType::parse("application/pdf").expect("a media type"));
    spec.reads = true;
    spec.shapes = vec![KindKey::parse("document").expect("a kind key")];
    spec
}

fn bad(fault: MagicFault) -> SpecFault {
    SpecFault::BadMagicRule(fault)
}

#[test]
fn a_spec_without_magic_has_no_magic_fault() {
    assert_eq!(plain_spec().faults(), []);
}

#[test]
fn a_rule_within_its_bounds_is_carried() {
    let spec = plain_spec().with_magic(MagicRule::exact(0, b"%PDF"));
    assert_eq!(spec.faults(), []);
}

#[test]
fn the_pattern_floor_is_two_bytes() {
    assert_eq!(MAGIC_PATTERN_MIN, 2);
    let empty = plain_spec().with_magic(MagicRule::exact(0, b""));
    assert_eq!(
        empty.faults(),
        [
            bad(MagicFault::PatternTooShort),
            bad(MagicFault::TooFewSignificantBytes)
        ]
    );
    let one = plain_spec().with_magic(MagicRule::exact(0, b"M"));
    assert_eq!(
        one.faults(),
        [
            bad(MagicFault::PatternTooShort),
            bad(MagicFault::TooFewSignificantBytes)
        ]
    );
    let two = plain_spec().with_magic(MagicRule::exact(0, b"MZ"));
    assert_eq!(two.faults(), []);
}

#[test]
fn the_pattern_ceiling_is_sixty_four_bytes() {
    let longest = vec![7_u8; MAGIC_PATTERN_MAX];
    assert_eq!(
        plain_spec()
            .with_magic(MagicRule::exact(0, &longest))
            .faults(),
        []
    );
    let over = vec![7_u8; MAGIC_PATTERN_MAX + 1];
    assert_eq!(
        plain_spec().with_magic(MagicRule::exact(0, &over)).faults(),
        [bad(MagicFault::PatternTooLong)]
    );
}

#[test]
fn a_rule_ending_at_the_head_edge_is_carried_and_one_byte_beyond_is_refused() {
    let edge = plain_spec().with_magic(MagicRule::exact(MAGIC_REACH_MAX - 2, b"ab"));
    assert_eq!(edge.faults(), []);
    let beyond = plain_spec().with_magic(MagicRule::exact(MAGIC_REACH_MAX - 1, b"ab"));
    assert_eq!(beyond.faults(), [bad(MagicFault::ReachesBeyondHead)]);
    let at_cap = plain_spec().with_magic(MagicRule::exact(MAGIC_REACH_MAX, b"ab"));
    assert_eq!(at_cap.faults(), [bad(MagicFault::ReachesBeyondHead)]);
    let huge = plain_spec().with_magic(MagicRule::exact(usize::MAX, b"ab"));
    assert_eq!(
        huge.faults(),
        [bad(MagicFault::ReachesBeyondHead)],
        "no overflow"
    );
}

#[test]
fn eight_rules_are_carried_and_nine_are_refused() {
    let mut spec = plain_spec();
    for _ in 0..MAGIC_RULES_MAX {
        spec = spec.with_magic(MagicRule::exact(0, b"ab"));
    }
    assert_eq!(spec.faults(), []);
    let nine = spec.with_magic(MagicRule::exact(0, b"ab"));
    assert_eq!(nine.faults(), [SpecFault::TooManyMagicRules]);
}

#[test]
fn a_spec_that_declares_magic_needs_one_byte_exact_rule() {
    let partial = MagicRule::masked(0, b"abc", &[0xFF, 0xFF, 0x0F]);
    let only_partial = plain_spec().with_magic(partial);
    assert_eq!(only_partial.faults(), [SpecFault::NoExactMagicRule]);
    let with_exact = only_partial.with_magic(MagicRule::exact(4, b"cd"));
    assert_eq!(with_exact.faults(), []);
    let full_mask = plain_spec().with_magic(MagicRule::masked(0, b"ab", &[0xFF, 0xFF]));
    assert_eq!(full_mask.faults(), [], "a mask of all set bits is exact");
}

#[test]
fn a_mask_of_another_length_is_refused() {
    let spec = plain_spec().with_magic(MagicRule::masked(0, b"abc", &[0xFF]));
    assert!(spec.faults().contains(&bad(MagicFault::MaskLengthDiffers)));
}

#[test]
fn a_rule_has_no_media_type_so_a_match_can_only_name_the_declaring_type() {
    // The rule's whole content is offset, pattern and mask; the type is the spec's.
    let rule = MagicRule::exact(3, b"xy");
    assert_eq!(
        (rule.offset(), rule.pattern(), rule.mask()),
        (3, &b"xy"[..], None)
    );
    let spec = plain_spec().with_magic(rule);
    assert_eq!(spec.media_type.as_str(), "application/pdf");
}

#[test]
fn the_fault_codes_are_stable() {
    assert_eq!(
        SpecFault::TooManyMagicRules.code(),
        "format-spec-magic-too-many"
    );
    assert_eq!(
        SpecFault::NoExactMagicRule.code(),
        "format-spec-magic-no-exact-rule"
    );
    assert_eq!(
        bad(MagicFault::PatternTooShort).code(),
        "format-spec-magic-pattern-short"
    );
    assert_eq!(
        bad(MagicFault::PatternTooLong).code(),
        "format-spec-magic-pattern-long"
    );
    assert_eq!(
        bad(MagicFault::ReachesBeyondHead).code(),
        "format-spec-magic-reach"
    );
    assert_eq!(
        bad(MagicFault::MaskLengthDiffers).code(),
        "format-spec-magic-mask-length"
    );
}

#[test]
fn an_all_zero_mask_next_to_an_exact_rule_is_refused() {
    // The hole: one exact rule satisfied the spec-level floor while a wildcard rule matched every head.
    let wildcard = MagicRule::masked(0, b"\0\0", b"\0\0");
    let spec = plain_spec()
        .with_magic(MagicRule::exact(0, b"%PDF"))
        .with_magic(wildcard);
    assert_eq!(spec.faults(), [bad(MagicFault::TooFewSignificantBytes)]);
}

#[test]
fn every_rule_needs_the_minimum_of_significant_bytes() {
    let exactly_min = MagicRule::masked(0, b"abc", &[0xFF, 0xFF, 0x00]);
    assert_eq!(exactly_min.significant_bytes(), MAGIC_PATTERN_MIN);
    let spec = plain_spec()
        .with_magic(MagicRule::exact(0, b"%PDF"))
        .with_magic(exactly_min);
    assert_eq!(spec.faults(), []);
    let partial_byte = MagicRule::masked(0, b"abc", &[0xFF, 0x0F, 0x00]);
    assert_eq!(
        partial_byte.significant_bytes(),
        1,
        "a 0x0F mask byte is not significant"
    );
    assert_eq!(
        plain_spec()
            .with_magic(MagicRule::exact(0, b"%PDF"))
            .with_magic(partial_byte)
            .faults(),
        [bad(MagicFault::TooFewSignificantBytes)]
    );
    assert_eq!(MagicRule::exact(0, b"abc").significant_bytes(), 3);
}
