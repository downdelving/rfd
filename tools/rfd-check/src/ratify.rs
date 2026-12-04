//! Ratification check. The rules live only in `registry/ratification.toml`;
//! this module enforces whatever that file says and names no role or count.

use crate::{Problem, Rfd, State, Verdict};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

/// What a kind of RFD needs before it may be accepted.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KindRule {
    /// Roles that must each have at least one approving review.
    pub reviewer_roles: Vec<String>,
    /// Minimum number of distinct reviewer sessions among approving reviews.
    pub min_reviewers: u32,
    /// Whether `human_approval` must be recorded in the front matter.
    pub human_approval: bool,
}

/// A reviewer role, defined by the registry.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Role {
    pub description: String,
}

/// The whole ratification rule set, as loaded from the registry.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    #[serde(default)]
    pub kinds: BTreeMap<String, KindRule>,
    #[serde(default)]
    pub roles: BTreeMap<String, Role>,
}

/// Reads and validates the rules file. Fails on unreadable or unparseable
/// input, unknown keys, and kinds that name a role not defined under `roles`.
/// Problems are reported against `path`.
pub fn load_rules(path: &Path) -> Result<Rules, Problem> {
    let problem = |message: String| Problem {
        path: path.to_path_buf(),
        message,
    };
    let text = fs::read_to_string(path).map_err(|e| problem(format!("cannot read rules: {e}")))?;
    let rules: Rules =
        toml::from_str(&text).map_err(|e| problem(format!("invalid ratification rules: {e}")))?;
    for (kind, rule) in &rules.kinds {
        for role in &rule.reviewer_roles {
            if !rules.roles.contains_key(role) {
                return Err(problem(format!(
                    "kind {kind:?} names role {role:?}, which is not defined under roles"
                )));
            }
        }
    }
    Ok(rules)
}

/// Applies the rules to every RFD. Problems point at the RFD's `README.md`.
pub fn check_ratification(rfds: &[Rfd], rules: &Rules) -> Vec<Problem> {
    let mut problems = Vec::new();
    for rfd in rfds {
        let meta = &rfd.meta;
        let mut report = |message: String| {
            problems.push(Problem {
                path: rfd.dir.join("README.md"),
                message,
            })
        };

        // Sessions are opaque and case-sensitive, but must be non-empty and
        // unpadded. Rejected rather than normalised; the comparisons below
        // still trim, so padding cannot be used to dodge them.
        let malformed = |s: &str| s.is_empty() || s != s.trim();
        for author in &meta.authors {
            if malformed(&author.session) {
                report(format!(
                    "author session {:?} must be non-empty with no leading or trailing whitespace",
                    author.session
                ));
            }
        }
        for review in &meta.reviews {
            if malformed(&review.reviewer.session) {
                report(format!(
                    "reviewer session {:?} (role {:?}) must be non-empty with no leading or trailing whitespace",
                    review.reviewer.session, review.role
                ));
            }
        }

        let kind = rules.kinds.get(&meta.kind);
        if kind.is_none() {
            report(format!("unknown kind {:?}", meta.kind));
        }

        for review in &meta.reviews {
            if !rules.roles.contains_key(&review.role) {
                report(format!("review names unknown role {:?}", review.role));
            }
            if meta
                .authors
                .iter()
                .any(|a| a.session.trim() == review.reviewer.session.trim())
            {
                report(format!(
                    "reviewer session {:?} (role {:?}) is also an author of this RFD",
                    review.reviewer.session, review.role
                ));
            }
        }

        let Some(kind) = kind else { continue };
        if !matches!(meta.state, State::Accepted | State::Committed) {
            continue;
        }

        let approving: Vec<_> = meta
            .reviews
            .iter()
            .filter(|r| r.verdict == Verdict::Approve)
            .collect();
        for role in &kind.reviewer_roles {
            if !approving.iter().any(|r| &r.role == role) {
                report(format!(
                    "kind {:?} requires an approving review from role {role:?}",
                    meta.kind
                ));
            }
        }
        let sessions: BTreeSet<&str> = approving
            .iter()
            .map(|r| r.reviewer.session.trim())
            .collect();
        if sessions.len() < kind.min_reviewers as usize {
            report(format!(
                "kind {:?} requires approvals from at least {} distinct sessions, found {}",
                meta.kind,
                kind.min_reviewers,
                sessions.len()
            ));
        }
        if meta.reviews.iter().any(|r| r.verdict == Verdict::Object) {
            report("an outstanding objection blocks acceptance".to_string());
        }
        if kind.human_approval {
            match &meta.human_approval {
                None => report(format!(
                    "kind {:?} requires human approval, but none is recorded",
                    meta.kind
                )),
                Some(h) => {
                    for (name, value) in [("by", &h.by), ("where", &h.r#where), ("date", &h.date)] {
                        if value.trim().is_empty() {
                            report(format!("human approval has an empty {name:?} field"));
                        }
                    }
                }
            }
        }
    }
    problems
}
