//! The owner's reserve: RFD 0017's T1 (the marking) and T2 (approval follows
//! kind or marking), with RFD 0014's N6, which T2 widens: the changes that
//! need a line in `registry/approvals.toml`.

use crate::{ApprovalLine, Base, BaseRfd, Meta, Problem, Rfd, Rules, State};
use std::collections::BTreeMap;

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
/// more times than at the base.
pub fn check_approval_lines(
    rfds: &[Rfd],
    base: &Base,
    head_lines: &[ApprovalLine],
    rules: &Rules,
) -> Vec<Problem> {
    let mut count: BTreeMap<&ApprovalLine, i64> = BTreeMap::new();
    for line in head_lines {
        *count.entry(line).or_default() += 1;
    }
    // An unreadable base file is treated as holding every head line.
    for line in base.approvals.as_deref().unwrap_or(head_lines) {
        *count.entry(line).or_default() -= 1;
    }
    let added = |n: u32| count.iter().any(|(l, &c)| l.rfd == n && c > 0);

    let needs = needs_approval(rfds, base, rules);
    let rules = &registries(rules, base);
    let mut problems = Vec::new();
    for rfd in rfds {
        let n = rfd.meta.number;
        let mut why = line_reasons(rfd, base.rfds.get(&n), needs.contains_key(&n), rules);
        // Fails closed: with no readable base copy, nothing can show what
        // this pull request changes, so it needs his review.
        if base.unreadable.contains(&n) && !base.rfds.contains_key(&n) {
            why.push(
                "its README.md at the base could not be read, so the change cannot be judged"
                    .to_string(),
            );
        }
        if why.is_empty() || added(n) {
            continue;
        }
        problems.push(Problem {
            path: rfd.dir.join("README.md"),
            message: format!(
                "this pull request must add a line to registry/approvals.toml naming RFD {n} and the commit approved, because {}",
                why.join("; ")
            ),
        });
    }
    problems
}
