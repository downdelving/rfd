//! rfd-check: validates the RFDs in this repository.

/// A single problem found while checking an RFD or registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    /// Path of the offending file, relative to the repository root.
    pub path: String,
    /// Human-readable description of what is wrong.
    pub message: String,
}
