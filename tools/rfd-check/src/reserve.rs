//! The owner's reserve: RFD 0017's T1 (the marking) and T2 (approval follows
//! kind or marking), with RFD 0014's N6, which T2 widens: the changes that
//! need a line in `registry/approvals.toml`.

use crate::{
    his_reason, not_delegable, ApprovalLine, Base, BaseRfd, DelegatedLine, Meta, Problem, Rfd,
    Rules, State,
};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

/// RFD 0017 T1: kinds that always count as marked. Written into the checker,
/// never read from `registry/ratification.toml`, so that no registry edit can
/// unmark every founding or gate RFD at once (RFD 0017, "Alternatives").
pub const ALWAYS_MARKED: [&str; 2] = ["founding", "gate"];

/// The registries a kind is judged under: the head's and, if present, the
/// base's; a kind needs approval if either marks it (RFD 0002 proposal 4
/// judges a registry change under the rule on `main`; RFD 0017 V5 judges a
/// split change whole). `None` when the base's could not be read: then every
/// kind needs approval (fails closed).
type Registries<'a> = Option<Vec<&'a Rules>>;

fn registries<'a>(rules: &'a Rules, base: &'a Base) -> Registries<'a> {
    (!base.rules_unreadable).then(|| std::iter::once(rules).chain(base.rules.as_ref()).collect())
}

/// Why `meta` on its own needs the owner's approval (RFD 0017 T2: a registry
/// marks its kind, or it is marked by T1), or `None`.
fn own_need(meta: &Meta, registries: &Registries) -> Option<String> {
    if ALWAYS_MARKED.contains(&meta.kind.as_str()) {
        Some(format!("kind {:?} is always marked", meta.kind))
    } else if meta.reserve == Some(true) {
        Some("it is marked reserve = true".to_string())
    } else if registries.is_none() {
        Some("the base's registry could not be read, so every kind needs approval".to_string())
    } else if registries
        .iter()
        .flatten()
        .any(|r| r.kinds.get(&meta.kind).is_some_and(|k| k.human_approval))
    {
        Some(format!(
            "the registry marks kind {:?} for approval",
            meta.kind
        ))
    } else {
        None
    }
}

/// The RFDs that need the owner's approval, by number, each with a reason.
/// Matched by number (T2.1), at the stricter of base and head (T2.2), and
/// passed on to every RFD whose `supersedes`, at base or head, names one that
/// needs it (T2.5; RFD 0017 V5), repeated until nothing changes.
pub fn needs_approval(head: &[Rfd], base: &Base, rules: &Rules) -> BTreeMap<u32, String> {
    let rules = &registries(rules, base);
    let mut needs = BTreeMap::new();
    let mut supersedes: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for rfd in head {
        let n = rfd.meta.number;
        if let Some(reason) = own_need(&rfd.meta, rules) {
            needs.entry(n).or_insert(reason);
        }
        supersedes
            .entry(n)
            .or_default()
            .extend(&rfd.meta.supersedes);
    }
    for (&n, b) in &base.rfds {
        if let Some(reason) = own_need(&b.meta, rules) {
            needs.entry(n).or_insert(format!("at the base, {reason}"));
        }
        supersedes.entry(n).or_default().extend(&b.meta.supersedes);
    }
    loop {
        let mut added = false;
        for (&n, targets) in &supersedes {
            if needs.contains_key(&n) {
                continue;
            }
            if let Some(&t) = targets.iter().find(|t| needs.contains_key(t)) {
                needs.insert(n, format!("it supersedes RFD {t:04}, which needs approval"));
                added = true;
            }
        }
        if !added {
            return needs;
        }
    }
}

/// RFD 0017 T1. `reserve = false` on an always-marked kind is an error; with
/// a base, so is an RFD of any other kind that is new on the branch and does
/// not state the field. An existing RFD without it reads as unmarked.
pub fn check_marking(rfds: &[Rfd], base: Option<&Base>) -> Vec<Problem> {
    let mut problems = Vec::new();
    for rfd in rfds {
        let meta = &rfd.meta;
        let always = ALWAYS_MARKED.contains(&meta.kind.as_str());
        let message = if always && meta.reserve == Some(false) {
            format!(
                "kind {:?} is always marked, so reserve = false is not allowed (RFD 0017 T1)",
                meta.kind
            )
        } else if !always
            && meta.reserve.is_none()
            && base.is_some_and(|b| !b.rfds.contains_key(&meta.number))
        {
            format!(
                "a new RFD of kind {:?} must state reserve = true or reserve = false (RFD 0017 T1)",
                meta.kind
            )
        } else {
            continue;
        };
        problems.push(Problem {
            path: rfd.dir.join("README.md"),
            message,
        });
    }
    problems
}

/// Whether head differs from base only by the `state` line's move from
/// `accepted` to `committed`: the one change RFD 0014's N6 and RFD 0017's
/// T2.4 exempt. Exactly one line may differ, and the front matter must be
/// the same once the state is put back.
fn lone_commit(base: &BaseRfd, head: &Rfd) -> bool {
    if base.meta.state != State::Accepted || head.meta.state != State::Committed {
        return false;
    }
    let mut restated = head.meta.clone();
    restated.state = State::Accepted;
    let (old, new): (Vec<_>, Vec<_>) = (base.text.lines().collect(), head.text.lines().collect());
    restated == base.meta
        && old.len() == new.len()
        && old.iter().zip(&new).filter(|(a, b)| a != b).count() == 1
        && base.text.ends_with('\n') == head.text.ends_with('\n')
}

/// Why this pull request needs a line for `head`, or an empty list.
fn line_reasons(
    head: &Rfd,
    base: Option<&BaseRfd>,
    needs: bool,
    rules: &Registries,
) -> Vec<String> {
    let meta = &head.meta;
    let mut why = Vec::new();
    if needs {
        // RFD 0014 N6, widened by RFD 0017 T2.
        let was = base.map(|b| b.meta.state);
        if meta.state == State::Accepted && was != Some(State::Accepted) {
            why.push("it is set to accepted (RFD 0014 N6)".to_string());
        }
        if base.map_or(meta.human_approval.is_some(), |b| {
            b.meta.human_approval != meta.human_approval
        }) {
            why.push("its [human_approval] is added or changed (RFD 0014 N6)".to_string());
        }
        if base.map_or(meta.controller_acceptance.is_some(), |b| {
            b.meta.controller_acceptance != meta.controller_acceptance
        }) {
            why.push("its [controller_acceptance] is added or changed (RFD 0034 D6)".to_string());
        }
    }
    let Some(base) = base else { return why };

    // RFD 0017 T2.3: unmarking, for an RFD present on the base in any state.
    if base.meta.reserve == Some(true) && meta.reserve != Some(true) {
        why.push("it removes or reverses reserve = true (RFD 0017 T2.3)".to_string());
    }
    if base.meta.kind != meta.kind
        && own_need(&base.meta, rules).is_some()
        && own_need(meta, rules).is_none()
    {
        why.push(format!(
            "its kind changes from {:?} to {:?}, which no longer needs approval (RFD 0017 T2.3)",
            base.meta.kind, meta.kind
        ));
    }

    // RFD 0017 T2.4 and RFD 0014 N6: leaving, for an RFD needing approval.
    // `needs` covers every marked RFD, at base or head, and more.
    if needs {
        if meta.state != base.meta.state
            && matches!(meta.state, State::Abandoned | State::Superseded)
        {
            why.push("it moves to abandoned or superseded (RFD 0017 T2.4)".to_string());
        }
        if meta.superseded_by.is_some() && meta.superseded_by != base.meta.superseded_by {
            why.push("it sets superseded_by (RFD 0017 T2.4)".to_string());
        }
        if matches!(base.meta.state, State::Accepted | State::Committed)
            && base.text != head.text
            && !lone_commit(base, head)
        {
            why.push(
                "it changes the file of an accepted or committed RFD (RFD 0017 T2.4, RFD 0014 N6)"
                    .to_string(),
            );
        }
    }
    why
}

/// RFD 0014 N6 and RFD 0017 T2.3, T2.4: a pull request that makes one of the
/// changes `line_reasons` lists must add, in its own diff, a line to
/// `registry/approvals.toml` naming the RFD. Added means present at the head
/// more times than at the base. As `check_lines` with no delegated line.
pub fn check_approval_lines(
    rfds: &[Rfd],
    base: &Base,
    head_lines: &[ApprovalLine],
    rules: &Rules,
) -> Vec<Problem> {
    check_lines(rfds, base, head_lines, &[], &[], rules)
}

/// Counts, by RFD number, the lines present at the head more times than at
/// the base. An unreadable base file is treated as holding every head line.
fn added_lines<L: Ord>(head: &[L], base: Option<&[L]>, rfd: impl Fn(&L) -> u32) -> BTreeSet<u32> {
    let mut count: BTreeMap<&L, i64> = BTreeMap::new();
    for line in head {
        *count.entry(line).or_default() += 1;
    }
    for line in base.unwrap_or(head) {
        *count.entry(line).or_default() -= 1;
    }
    count
        .into_iter()
        .filter(|&(_, c)| c > 0)
        .map(|(l, _)| rfd(l))
        .collect()
}

/// `check_approval_lines`, with RFD 0034 D6. A line added to
/// `registry/delegated.toml` (`head_delegated` against the base's) stands in
/// place of his line for an RFD that `not_delegable` and `his_reason` both
/// allow. The pull request fails on each of D6's cases that the diff shows:
/// a delegated line for an RFD that needs a line of his for any reason other
/// than its being a `gate` RFD, or that the key or its kind does not allow;
/// `[controller_acceptance]` added or changed with no delegated line; and a
/// delegated line beside a change to any other file under `registry/`, whose
/// paths are given in `registry_changes`.
pub fn check_lines(
    rfds: &[Rfd],
    base: &Base,
    head_lines: &[ApprovalLine],
    head_delegated: &[DelegatedLine],
    registry_changes: &[String],
    rules: &Rules,
) -> Vec<Problem> {
    let his = added_lines(head_lines, base.approvals.as_deref(), |l| l.rfd);
    let delegated = added_lines(head_delegated, base.delegated.as_deref(), |l| l.rfd);

    let needs = needs_approval(rfds, base, rules);
    // Why a delegated line cannot stand for RFD `meta.number`, if it cannot.
    let refused = |meta: &Meta| {
        not_delegable(meta, rfds, base, rules).or_else(|| his_reason(meta, rfds, base, &needs))
    };
    let registries = &registries(rules, base);
    let mut problems = Vec::new();
    let delegated_path = PathBuf::from("registry/delegated.toml");
    for rfd in rfds {
        let meta = &rfd.meta;
        let n = meta.number;
        let readme = rfd.dir.join("README.md");
        let old = base.rfds.get(&n);
        let mut why = line_reasons(rfd, old, needs.contains_key(&n), registries);
        // Fails closed: with no readable base copy, nothing can show what
        // this pull request changes, so it needs his review.
        if base.unreadable.contains(&n) && old.is_none() {
            why.push(
                "its README.md at the base could not be read, so the change cannot be judged"
                    .to_string(),
            );
        }
        let refusal = delegated.contains(&n).then(|| refused(meta)).flatten();
        if delegated.contains(&n) {
            if let Some(reason) = &refusal {
                // D6's third case, and the key and kind.
                problems.push(Problem {
                    path: delegated_path.clone(),
                    message: format!(
                        "a line added for RFD {n} cannot stand in place of his line, because {reason} (RFD 0034 D6)"
                    ),
                });
            }
        }
        // D6: the controller's record needs its own line in this diff.
        let accepted_by_controller = meta.controller_acceptance.is_some()
            && old.is_none_or(|b| b.meta.controller_acceptance != meta.controller_acceptance);
        if accepted_by_controller && !delegated.contains(&n) {
            problems.push(Problem {
                path: readme.clone(),
                message: format!(
                    "this pull request adds or changes [controller_acceptance], so it must add a line to registry/delegated.toml naming RFD {n} (RFD 0034 D6)"
                ),
            });
        }
        let stands = delegated.contains(&n) && refusal.is_none();
        if why.is_empty() || his.contains(&n) || stands {
            continue;
        }
        problems.push(Problem {
            path: readme,
            message: format!(
                "this pull request must add a line to registry/approvals.toml naming RFD {n} and the commit approved, because {}",
                why.join("; ")
            ),
        });
    }
    // A delegated line for an RFD that is not here at all.
    for n in &delegated {
        if !rfds.iter().any(|r| r.meta.number == *n) {
            problems.push(Problem {
                path: delegated_path.clone(),
                message: format!("a line is added for RFD {n}, which does not exist"),
            });
        }
    }
    // D6's fourth case (and RFD 0034 D1.6).
    if !delegated.is_empty() {
        for path in registry_changes {
            problems.push(Problem {
                path: delegated_path.clone(),
                message: format!(
                    "this pull request adds a line here, so it may change no other file under registry/, but it changes {path} (RFD 0034 D6)"
                ),
            });
        }
    }
    problems
}
