//! Ratification check. The rules live only in `registry/ratification.toml`;
//! this module enforces whatever that file says and names no role or count.
//! Which RFDs need the owner's approval also follows RFD 0017's marking
//! (`reserve.rs`). RFD 0034 D6's `[controller_acceptance]` stands in place
//! of `[human_approval]` only where `delegated.rs` allows it.

use crate::{
    form_refusal, key_refusal, needs_approval, record_is_new, Base, Problem, Rfd, State, Verdict,
    CONTROLLER,
};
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
    /// RFD 0034 D6 (RFD 0033, change 6 to RFD 0018): whether the controller
    /// may accept an RFD of this kind in place of the owner. Read only for
    /// `gate`; absent reads as false.
    #[serde(default)]
    pub controller_may_accept: bool,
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
/// input, unknown keys, kinds that name a role not defined under `roles`, and
/// kinds that would let an RFD in without review: no reviewer roles, or a
/// minimum of zero reviewers (the owner's ruling, RFD 0002 "Ratification").
/// Problems are reported against `path`.
pub fn load_rules(path: &Path) -> Result<Rules, Problem> {
    let text = fs::read_to_string(path).map_err(|e| Problem {
        path: path.to_path_buf(),
        message: format!("cannot read rules: {e}"),
    })?;
    parse_rules(path, &text)
}

/// As `load_rules`, from text already read (such as the base's copy).
pub fn parse_rules(path: &Path, text: &str) -> Result<Rules, Problem> {
    let problem = |message: String| Problem {
        path: path.to_path_buf(),
        message,
    };
    let rules: Rules =
        toml::from_str(text).map_err(|e| problem(format!("invalid ratification rules: {e}")))?;
    for (kind, rule) in &rules.kinds {
        if rule.controller_may_accept && kind != "gate" {
            return Err(problem(format!(
                "kind {kind:?} sets controller_may_accept; only gate may (RFD 0034 D6)"
            )));
        }
        if rule.reviewer_roles.is_empty() {
            return Err(problem(format!(
                "kind {kind:?} names no reviewer roles; every kind must require review"
            )));
        }
        if rule.min_reviewers == 0 {
            return Err(problem(format!(
                "kind {kind:?} has min_reviewers = 0; every kind must require review"
            )));
        }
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

/// Applies the rules to every RFD, with no base. Problems point at the RFD's
/// `README.md`.
pub fn check_ratification(rfds: &[Rfd], rules: &Rules) -> Vec<Problem> {
    check_ratification_at(rfds, rules, &Base::default())
}

/// As `check_ratification`, judging the need for the owner's approval at the
/// stricter of `base` and head (RFD 0017 T2.2).
pub fn check_ratification_at(rfds: &[Rfd], rules: &Rules, base: &Base) -> Vec<Problem> {
    let needs = needs_approval(rfds, base, rules);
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

        // The owner's ruling: no reviewer session fills more than one role on
        // the same RFD (RFD 0002 "Ratification"). Checked in every state, like
        // self-review, whatever the verdicts.
        let mut roles_by_session: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        for review in &meta.reviews {
            roles_by_session
                .entry(review.reviewer.session.trim())
                .or_default()
                .insert(review.role.as_str());
        }
        for (session, roles) in &roles_by_session {
            if roles.len() > 1 {
                report(format!(
                    "reviewer session {session:?} reviews in more than one role ({}); a session fills one role only",
                    roles.iter().copied().collect::<Vec<_>>().join(", ")
                ));
            }
        }

        // RFD 0034 D6: the controller's record, in any state. Its first two
        // cases (another kind, or beside `[human_approval]`; `by` other than
        // the controller) fail here, as does a record the key or the
        // superseded RFDs do not allow.
        if let Some(c) = &meta.controller_acceptance {
            if meta.human_approval.is_some() {
                report(
                    "[controller_acceptance] may not stand beside [human_approval] (RFD 0034 D6)"
                        .to_string(),
                );
            }
            if c.by != CONTROLLER {
                report(format!(
                    "[controller_acceptance] by must be {CONTROLLER:?}, not {:?} (RFD 0034 D6)",
                    c.by
                ));
            }
            for (name, value) in [
                ("by", &c.by),
                ("session", &c.session),
                ("where", &c.r#where),
                ("date", &c.date),
            ] {
                if value.trim().is_empty() {
                    report(format!("controller acceptance has an empty {name:?} field"));
                }
            }
            // The key binds only a record this pull request adds or
            // changes; a merged one is checked for its form (RFD 0033 DG4).
            let refusal = form_refusal(meta, rfds, base).or_else(|| {
                record_is_new(meta, base)
                    .then(|| key_refusal(rules, base))
                    .flatten()
            });
            if let Some(why) = refusal {
                report(format!(
                    "[controller_acceptance] is not allowed here, because {why} (RFD 0034 D6)"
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
        // RFD 0017 T2.6: an RFD needing approval, by kind or marking, is
        // accepted only with `[human_approval]` recorded.
        if let Some(reason) = needs.get(&meta.number) {
            match &meta.human_approval {
                // RFD 0034 D6: in its place, the controller's record, whose
                // faults are reported above.
                None if meta.controller_acceptance.is_some() => {}
                None if kind.human_approval => report(format!(
                    "kind {:?} requires human approval, but none is recorded",
                    meta.kind
                )),
                None => report(format!(
                    "this RFD requires human approval because {reason} (RFD 0017 T2), but none is recorded"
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
