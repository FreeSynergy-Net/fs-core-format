//! The declaration of one format, as the package writes it, and what is wrong with it.
//!
//! Pattern: Value Object (the declaration of a package, carried unchanged by the catalog). The question "does this
//! declaration handle what was found?" (`Declared`) waits for the finding types and is not here.

use fs_core_types::MediaType;

use crate::{Capability, Ending, FamilyKey, FeatureName, FormatNode, KindKey, NodeKey, Openness};

/// One format a package handles, as the package declares it.
///
/// The declaration says what the package CAN do. Whether a closed format may be written at all is a policy of the
/// catalog (data, changeable by the person who runs it), not a rule in this value.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct FormatSpec {
    /// The format, by its media type.
    pub media_type: MediaType,
    /// The more general types a file of this format also IS, by the word of shared-mime-info (`sub-class-of`):
    /// Markdown is a `text/plain`, an ODF text is an `application/zip`. Every ancestor a sniffer may name from the
    /// bytes is listed (the list is not walked further). It lets a name or a claim count when the bytes only prove the
    /// general type (`Declared::answers`); it never lets it count against bytes that prove something else.
    pub sub_class_of: Vec<MediaType>,
    /// The endings its files carry, for detection and file dialogs.
    pub endings: Vec<Ending>,
    /// The package reads this format into our model.
    pub reads: bool,
    /// The package writes our model in this format.
    pub writes: bool,
    /// The kinds it fills or writes from.
    pub shapes: Vec<KindKey>,
    /// The standard, by name (`ODF 1.3 (ISO/IEC 26300)`).
    pub standard: String,
    /// Open or closed.
    pub open: Openness,
    /// Why it is classed so, one line.
    pub open_reason: String,
    /// What the format cannot carry of our model (or the package of the format), one line each - said BEFORE an import
    /// or export, not found out after.
    pub loses: Vec<String>,
    /// The features inside the format this package can read beside the plain format (for glTF: the extensions it may find in
    /// `extensionsRequired`). A file that REQUIRES a feature not listed here is not this package's to read; the catalog picks
    /// the package that lists all of them, and none matching means the file is refused, never read wrong.
    pub reads_features: Vec<FeatureName>,
    /// The families of the format graph this format hangs under (`picture`, `text`, `package`): at least one for the format to attach.
    /// A family of the directory, never one of ours: a name that is no family there is refused when the format attaches. Replaces
    /// `sub_class_of` (the first consumer's move deletes that field).
    pub families: Vec<FamilyKey>,
}

impl FormatSpec {
    /// A format that is declared closed and does nothing yet; the reader fills the rest.
    #[must_use]
    pub fn new(media_type: MediaType) -> Self {
        Self {
            media_type,
            sub_class_of: Vec::new(),
            endings: Vec::new(),
            reads: false,
            writes: false,
            shapes: Vec::new(),
            standard: String::new(),
            open: Openness::Closed,
            open_reason: String::new(),
            loses: Vec::new(),
            reads_features: Vec::new(),
            families: Vec::new(),
        }
    }

    /// The same declaration, also hanging under this family.
    #[must_use]
    pub fn under(mut self, family: FamilyKey) -> Self {
        if !self.families.contains(&family) {
            self.families.push(family);
        }
        self
    }

    /// This declaration as a node of the format graph under the key of the package that handles it. The claims are what the declaration
    /// says (`reads`, `writes`): claims, checked at use. With no family the node is refused when it attaches (`NoFamily`).
    #[must_use]
    pub fn to_node(&self, key: NodeKey) -> FormatNode {
        let mut claims = Vec::new();
        if self.reads {
            claims.push(Capability::Read);
        }
        if self.writes {
            claims.push(Capability::Write);
        }
        FormatNode::new(key, self.families.clone())
            .with_media_types(vec![self.media_type.clone()])
            .with_claims(&claims)
    }

    /// Whether every feature in `needed` is one this package reads (the plain format needs none).
    #[must_use]
    pub fn covers_features(&self, needed: &[FeatureName]) -> bool {
        needed.iter().all(|one| self.reads_features.contains(one))
    }

    /// What is wrong with the declaration itself; empty = it can be carried.
    #[must_use]
    pub fn faults(&self) -> Vec<SpecFault> {
        let mut faults = Vec::new();
        if !self.reads && !self.writes {
            faults.push(SpecFault::NoDirection);
        }
        if self.shapes.is_empty() {
            faults.push(SpecFault::NoShape);
        }
        if self.open.is_open() && self.open_reason.trim().is_empty() {
            faults.push(SpecFault::OpenWithoutReason);
        }
        faults
    }
}

/// Why a declaration cannot be carried. A reader reports it; it never mends the declaration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SpecFault {
    /// It neither reads nor writes.
    NoDirection,
    /// It names no kind it fills.
    NoShape,
    /// It says "open" and gives no reason.
    OpenWithoutReason,
}

impl SpecFault {
    /// The code for messages and reports.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::NoDirection => "format-spec-no-direction",
            Self::NoShape => "format-spec-no-shape",
            Self::OpenWithoutReason => "format-spec-open-without-reason",
        }
    }
}
