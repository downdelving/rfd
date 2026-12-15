//! Front-matter types and the parser that splits an RFD into metadata and body.

use crate::Problem;
use serde::Deserialize;
use std::path::Path;

/// Lifecycle state of an RFD.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Idea,
    Discussion,
    Accepted,
    Committed,
    Abandoned,
    Superseded,
}

/// A reviewer's verdict.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Verdict {
    Approve,
    Object,
}

/// An agent session, identified by harness, model and session id.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Agent {
    pub harness: String,
    pub model: String,
    pub session: String,
}

/// One review of an RFD. Dates are `YYYY-MM-DD` strings, not validated here.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Review {
    pub role: String,
    pub reviewer: Agent,
    pub verdict: Verdict,
    pub date: String,
}

/// Record of a human's approval. Dates are `YYYY-MM-DD` strings.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HumanApproval {
    pub by: String,
    pub r#where: String,
    pub date: String,
}

/// RFD 0034 D3.3: the controller's acceptance of a delegated `gate` RFD,
/// written in place of `[human_approval]`. `rfd-check` sees only its form
/// (RFD 0034 D6, R3); `ratify.rs` and `delegated.rs` say when it stands.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ControllerAcceptance {
    pub by: String,
    pub session: String,
    pub r#where: String,
    pub date: String,
}

/// The TOML front matter of an RFD.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Meta {
    pub number: u32,
    pub title: String,
    pub state: State,
    pub kind: String,
    pub authors: Vec<Agent>,
    #[serde(default)]
    pub supersedes: Vec<u32>,
    pub superseded_by: Option<u32>,
    #[serde(default)]
    pub reviews: Vec<Review>,
    pub human_approval: Option<HumanApproval>,
    /// RFD 0034 D6: allowed only on a delegated `gate` RFD, never beside
    /// `human_approval`.
    pub controller_acceptance: Option<ControllerAcceptance>,
    /// RFD 0017 T1: whether the RFD touches the owner's reserve. Absent on
    /// an existing RFD reads as unmarked; see `reserve.rs` for the rules.
    pub reserve: Option<bool>,
}

/// Splits `text` into front matter and body and parses the front matter.
/// The first line must be exactly `+++`; the front matter ends at the next
/// line that is exactly `+++`. Everything after that line is the body.
pub fn parse_rfd(path: &Path, text: &str) -> Result<(Meta, String), Problem> {
    let problem = |message: String| Problem {
        path: path.to_path_buf(),
        message,
    };

    let rest = text
        .strip_prefix("+++\n")
        .ok_or_else(|| problem("file must start with +++ on its own line".to_string()))?;

    // Find the closing delimiter: a line that is exactly `+++`.
    let mut offset = 0;
    let mut close = None;
    for line in rest.split_inclusive('\n') {
        if line.trim_end_matches('\n') == "+++" {
            close = Some((offset, offset + line.len()));
            break;
        }
        offset += line.len();
    }
    let (front_end, body_start) =
        close.ok_or_else(|| problem("missing closing +++ after front matter".to_string()))?;

    let meta: Meta = toml::from_str(&rest[..front_end])
        .map_err(|e| problem(format!("invalid front matter: {e}")))?;
    if meta.authors.is_empty() {
        return Err(problem(
            "front matter must list at least one author".to_string(),
        ));
    }
    Ok((meta, rest[body_start..].to_string()))
}
