//! `registry/approvals.toml`: RFD 0014's N6 lines, widened by RFD 0017's
//! T2. A pull request that needs the owner's review adds a line here in its
//! own diff; once RFD 0017 T5 is built (T4 step 2) the file is owned, so
//! GitHub waits for him. Until then a line holds by honesty. This
//! module only reads the file; `reserve.rs` decides when a line is needed.
//!
//! # Format
//!
//! ```toml
//! [[approval]]
//! rfd = 17                 # required: the RFD's number
//! commit = "6690bdf"       # required: the commit approved, 7 to 40
//!                          # lowercase hex digits
//! ```
//!
//! Every other key is an error. An absent file reads as empty.

use crate::Problem;
use serde::Deserialize;
use std::fs;
use std::path::Path;

/// One line: the owner's review of RFD `rfd` as at `commit`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApprovalLine {
    pub rfd: u32,
    pub commit: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ApprovalsFile {
    #[serde(default)]
    approval: Vec<ApprovalLine>,
}

/// Parses the text of an approvals file. Problems are reported against `path`.
pub fn parse_approvals(path: &Path, text: &str) -> Result<Vec<ApprovalLine>, Problem> {
    let problem = |message: String| Problem {
        path: path.to_path_buf(),
        message,
    };
    let file: ApprovalsFile =
        toml::from_str(text).map_err(|e| problem(format!("invalid approvals file: {e}")))?;
    for line in &file.approval {
        if line.rfd == 0 {
            return Err(problem("an approval line names RFD 0000".to_string()));
        }
        let c = &line.commit;
        if !is_commit(c) {
            return Err(problem(format!(
                "approval line for RFD {:04}: commit {c:?} must be 7 to 40 lowercase hex digits",
                line.rfd
            )));
        }
    }
    Ok(file.approval)
}

/// Whether `c` names a commit as a line must: 7 to 40 lowercase hex digits.
/// Shared with `registry/delegated.toml`.
pub fn is_commit(c: &str) -> bool {
    (7..=40).contains(&c.len())
        && c.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Reads the approvals file at `path`; an absent file is empty.
pub fn load_approvals(path: &Path) -> Result<Vec<ApprovalLine>, Problem> {
    match fs::read_to_string(path) {
        Ok(text) => parse_approvals(path, &text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(Problem {
            path: path.to_path_buf(),
            message: format!("cannot read approvals: {e}"),
        }),
    }
}
