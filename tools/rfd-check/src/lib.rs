//! rfd-check: validates the RFDs in this repository.

use std::path::PathBuf;

pub mod meta;
pub use meta::*;
pub mod scan;
pub use scan::*;
pub mod ratify;
pub use ratify::*;
pub mod history;
pub use history::*;
pub mod doors;
pub use doors::*;
pub mod front_doors;
pub use front_doors::*;
pub mod exposed;
pub use exposed::*;
pub mod approvals;
pub use approvals::*;
pub mod delegated;
pub use delegated::*;
pub mod reserve;
pub use reserve::*;
pub mod base;
pub use base::*;
pub mod run;
pub use run::*;

/// A single problem found while checking an RFD or registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    /// Path of the offending file, relative to the repository root, as a `PathBuf`.
    pub path: PathBuf,
    /// Human-readable description of what is wrong.
    pub message: String,
}
