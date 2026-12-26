//! One declaration the finder may use, with what the host knows about it.
//!
//! Pattern: Value Object - a borrowed declaration plus two plain words; the crate holds no list of its own.

use fs_core_format::FormatSpec;

use crate::{Presence, Trust};

/// A declared format and the two facts only the host knows: is its package verified, is it installed.
#[derive(Debug, Clone, Copy)]
pub struct Source<'a> {
    /// The declaration of the format.
    pub spec: &'a FormatSpec,
    /// Whether its package is verified; only then can its magic give `Content`.
    pub trust: Trust,
    /// Whether its package is installed or a catalog copy.
    pub presence: Presence,
}

impl<'a> Source<'a> {
    /// A declaration of an installed, verified package: the one kind that counts for opening now.
    #[must_use]
    pub const fn installed(spec: &'a FormatSpec) -> Self {
        Self {
            spec,
            trust: Trust::Verified,
            presence: Presence::Installed,
        }
    }

    /// A declaration known from a catalog copy (not installed), with the given trust.
    #[must_use]
    pub const fn catalog_copy(spec: &'a FormatSpec, trust: Trust) -> Self {
        Self {
            spec,
            trust,
            presence: Presence::CatalogCopy,
        }
    }
}
