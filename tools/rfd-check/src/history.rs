//! Supersession consistency and state-history checks.

use crate::{Problem, Rfd, State};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Lowercase state name as written in front matter.
fn name(state: State) -> &'static str {
    match state {
        State::Idea => "idea",
        State::Discussion => "discussion",
        State::Accepted => "accepted",
        State::Committed => "committed",
        State::Abandoned => "abandoned",
        State::Superseded => "superseded",
    }
}

fn readme(rfd: &Rfd) -> PathBuf {
    rfd.dir.join("README.md")
}

/// Checks that "supersedes" / "superseded_by" links agree across the set.
pub fn check_supersession(rfds: &[Rfd]) -> Vec<Problem> {
    let mut problems = Vec::new();
    let by_number: BTreeMap<u32, &Rfd> = rfds.iter().map(|r| (r.meta.number, r)).collect();

    for rfd in rfds {
        let n = rfd.meta.number;
        let mut report = |on: &Rfd, message: String| {
            problems.push(Problem {
                path: readme(on),
                message,
            })
        };

        // A superseder that is later superseded itself keeps its `supersedes`
        // list: the record of what it replaced is history, not rewritten.
        if !rfd.meta.supersedes.is_empty()
            && !matches!(
                rfd.meta.state,
                State::Accepted | State::Committed | State::Superseded
            )
        {
            report(
                rfd,
                format!(
                "an RFD may supersede another only once it is accepted or committed, and keep the list once it is superseded itself (state is {})",
                name(rfd.meta.state)
            ),
            );
        }

        for &target in &rfd.meta.supersedes {
            if target == n {
                report(rfd, format!("RFD {n:04} cannot supersede itself"));
                continue;
            }
            match by_number.get(&target) {
                None => report(rfd, format!("supersedes {target:04}, which does not exist")),
                Some(t) => {
                    // Problems about the target are reported on the target.
                    if t.meta.state != State::Superseded {
                        report(
                            t,
                            format!(
                                "RFD {target:04} is superseded by {n:04}, so it must have state superseded"
                            ),
                        );
                    } else if t.meta.superseded_by != Some(n) {
                        report(
                            t,
                            format!(
                                "RFD {n:04} supersedes {target:04}, so superseded_by {n:04} is required"
                            ),
                        );
                    }
                }
            }
        }

        if rfd.meta.state == State::Superseded {
            match rfd.meta.superseded_by {
                None => report(
                    rfd,
                    "state is superseded but superseded_by is not set".to_string(),
                ),
                Some(by) => match by_number.get(&by) {
                    None => report(rfd, format!("superseded_by {by:04}, which does not exist")),
                    Some(b) if !b.meta.supersedes.contains(&n) => report(
                        rfd,
                        format!(
                        "superseded_by {by:04}, but RFD {by:04} does not list {n:04} in supersedes"
                    ),
                    ),
                    Some(_) => {}
                },
            }
        }
    }
    problems
}

/// Whether a state may move from `from` to `to`; staying put is always fine.
fn transition_allowed(from: State, to: State) -> bool {
    use State::*;
    from == to
        || matches!(
            (from, to),
            (Idea, Discussion | Abandoned)
                | (Discussion, Idea | Accepted | Abandoned)
                | (Accepted, Committed | Superseded | Abandoned)
                | (Committed, Superseded)
                | (Abandoned, Idea)
        )
}

/// Compares `new` with the states in the base revision `old`.
pub fn check_transitions(old: &BTreeMap<u32, State>, new: &[Rfd]) -> Vec<Problem> {
    let mut problems = Vec::new();
    let present: BTreeMap<u32, &Rfd> = new.iter().map(|r| (r.meta.number, r)).collect();

    for &number in old.keys() {
        if !present.contains_key(&number) {
            problems.push(Problem {
                path: PathBuf::from("rfd"),
                message: format!("RFD {number:04} was deleted; RFDs are never deleted"),
            });
        }
    }

    for rfd in new {
        let to = rfd.meta.state;
        let message = match old.get(&rfd.meta.number) {
            None => match to {
                State::Idea | State::Discussion | State::Accepted => continue,
                _ => format!(
                    "a new RFD may first appear as idea, discussion or accepted, not {}",
                    name(to)
                ),
            },
            Some(&from) if transition_allowed(from, to) => continue,
            Some(&from) => format!(
                "state may not change from {} to {}; a committed decision can only be undone by a new RFD that supersedes it",
                name(from),
                name(to)
            ),
        };
        problems.push(Problem {
            path: readme(rfd),
            message,
        });
    }
    problems
}
