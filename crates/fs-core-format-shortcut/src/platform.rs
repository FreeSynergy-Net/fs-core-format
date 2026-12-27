//! The platform a shortcut is resolved or shown for.
//!
//! Pattern: Value Object - a closed set the host picks from; `Primary` depends on it.

/// The platform a shortcut is shown for.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    /// Linux and the BSDs.
    Linux,
    /// Windows.
    Windows,
    /// macOS.
    Mac,
}

impl Platform {
    /// The platform this program was built for.
    #[must_use]
    pub fn current() -> Self {
        if cfg!(target_os = "macos") {
            Self::Mac
        } else if cfg!(target_os = "windows") {
            Self::Windows
        } else {
            Self::Linux
        }
    }
}
