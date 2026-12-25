//! The bounds of one reading.
//!
//! Pattern: Value Object - the one shared shape of the limits a host tells a format.

/// The bounds of one reading, as the host TELLS them to the format so it can stop early. They are not what protects the
/// host: the host hands in a reader that ends at the byte bound and a writer that takes no more than its bound, and counts
/// what comes back. A format that ignores this value gains nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ReadLimits {
    /// At most this many bytes are in the reader.
    pub bytes: u64,
    /// At most this many things may be made.
    pub made: usize,
}

impl ReadLimits {
    /// Limits for one reading.
    #[must_use]
    pub const fn new(bytes: u64, made: usize) -> Self {
        Self { bytes, made }
    }
}
