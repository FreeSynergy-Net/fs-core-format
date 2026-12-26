//! One rule of "this is the format": at an offset the head holds these bytes.
//!
//! Pattern: Value Object - plain declared data, carried unchanged by the catalog. The rule has NO media type: the type of
//! a match is always the type of the `FormatSpec` that declares the rule, so a package cannot name another format's
//! type in its rule (it cannot hijack `%PDF`). The matching itself is not here; `fs-core-format-finding` walks the rules.

/// The byte a rule must end at or before: the 64 KiB head the finder reads. A rule that reaches past it could never match.
pub const MAGIC_REACH_MAX: usize = 65_536;

/// The shortest pattern a rule may have, and the fewest bytes it must compare in full (its significant bytes). One byte proves nothing (a lone `M` is every text file); this is the compiled
/// floor of what a declared rule must prove.
pub const MAGIC_PATTERN_MIN: usize = 2;

/// The longest pattern a rule may have.
pub const MAGIC_PATTERN_MAX: usize = 64;

/// The most rules one declaration may carry.
pub const MAGIC_RULES_MAX: usize = 8;

/// At `offset` the head holds `pattern` (where the optional `mask` has a set bit): one declared rule.
///
/// A spec's rules are alternatives ("any of"): each matching rule is one answer. The rule is data and is never
/// executed; whether it is within the bounds is asked with [`MagicRule::faults`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MagicRule {
    offset: usize,
    pattern: Vec<u8>,
    mask: Option<Vec<u8>>,
}

impl MagicRule {
    /// A rule that wants exactly `pattern` at `offset`.
    #[must_use]
    pub fn exact(offset: usize, pattern: &[u8]) -> Self {
        Self {
            offset,
            pattern: pattern.to_vec(),
            mask: None,
        }
    }

    /// A rule that wants `pattern` at `offset` only in the bits `mask` has set (same length as the pattern).
    #[must_use]
    pub fn masked(offset: usize, pattern: &[u8], mask: &[u8]) -> Self {
        Self {
            offset,
            pattern: pattern.to_vec(),
            mask: Some(mask.to_vec()),
        }
    }

    /// The offset the pattern starts at.
    #[must_use]
    pub const fn offset(&self) -> usize {
        self.offset
    }

    /// The bytes wanted.
    #[must_use]
    pub fn pattern(&self) -> &[u8] {
        &self.pattern
    }

    /// The mask, `None` for an exact rule.
    #[must_use]
    pub fn mask(&self) -> Option<&[u8]> {
        self.mask.as_deref()
    }

    /// Whether every bit of every byte is compared (no mask, or a mask of all set bits).
    #[must_use]
    pub fn is_byte_exact(&self) -> bool {
        self.mask
            .as_ref()
            .is_none_or(|mask| mask.iter().all(|byte| *byte == 0xFF))
    }

    /// How many bytes of the pattern the rule really compares: a pattern byte whose mask byte is `0xFF` (every byte of an
    /// exact rule). A byte with a partial mask (`0x0F`) is not significant: a rule of only such bytes matches too much.
    #[must_use]
    pub fn significant_bytes(&self) -> usize {
        self.mask.as_ref().map_or(self.pattern.len(), |mask| {
            self.pattern
                .iter()
                .zip(mask)
                .filter(|(_, mask_byte)| **mask_byte == 0xFF)
                .count()
        })
    }

    /// What is wrong with this rule alone; empty = within the bounds.
    #[must_use]
    pub fn faults(&self) -> Vec<MagicFault> {
        let mut faults = Vec::new();
        if self.pattern.len() < MAGIC_PATTERN_MIN {
            faults.push(MagicFault::PatternTooShort);
        }
        if self.pattern.len() > MAGIC_PATTERN_MAX {
            faults.push(MagicFault::PatternTooLong);
        }
        if self.offset.saturating_add(self.pattern.len()) > MAGIC_REACH_MAX {
            faults.push(MagicFault::ReachesBeyondHead);
        }
        if self
            .mask
            .as_ref()
            .is_some_and(|mask| mask.len() != self.pattern.len())
        {
            faults.push(MagicFault::MaskLengthDiffers);
        }
        if self.significant_bytes() < MAGIC_PATTERN_MIN {
            faults.push(MagicFault::TooFewSignificantBytes);
        }
        faults
    }
}

/// Why one rule cannot be carried.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MagicFault {
    /// The pattern has fewer than [`MAGIC_PATTERN_MIN`] bytes.
    PatternTooShort,
    /// The pattern has more than [`MAGIC_PATTERN_MAX`] bytes.
    PatternTooLong,
    /// The rule ends beyond [`MAGIC_REACH_MAX`].
    ReachesBeyondHead,
    /// The mask and the pattern differ in length.
    MaskLengthDiffers,
    /// Fewer than [`MAGIC_PATTERN_MIN`] pattern bytes are compared in full (mask byte `0xFF`): the rule proves too little,
    /// and an all-zero mask would match every head.
    TooFewSignificantBytes,
}
