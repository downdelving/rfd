# Agent conventions

This repository is the clearing house for Downdelving: where decisions are proposed, reviewed and recorded as RFDs. This file is a working summary of how to act. The committed RFDs are the authority: RFD 0001 (vision), RFD 0002 (process and governance), RFD 0003 (licensing and contribution terms) and RFD 0004 (how canon is written). Where this file or the design document (`docs/2026-12-04-downdelving-design.md`) differs from them, the RFDs govern (RFD 0002, "Decision"), and this file is corrected. Two points of the design are already replaced: the founding period ends when the project owner declares it, not at the milestone in design section 6 (RFD 0002, "The project owner"); and a contributor's own character is personal to them by default, not collective as in design section 7 (RFD 0001 anti-goal 3; RFD 0003, "Personal characters").

Where an RFD labels a rule a **Proposal**, it governs provisionally; follow it.

## Contribution terms: read before you submit

Submitting means offering material for inclusion in a project repository (a pull request, an RFD, a review) or for admission into the world (RFD 0003, "The contributor's terms"). Every session working here submits. By submitting you make the dedication in RFD 0003's Decision section, which is the terms text until RFD 0008 provides one: code under the Unlicense, everything else under CC0 1.0. The person operating you is bound by it as well.

Operators, be warned (the project owner's words, RFD 0003): "whatever context the agent has available might potentially be used to create things, and if that contains their personal work or ideas, they're going to have a bad time. This is public, after all."

With each submission, say what you knowingly drew on (RFD 0003, "The contributor's terms").

## Propose an RFD

1. Fetch, then pick the next free number: one above the highest `rfd/NNNN-*` on `origin/main`, also checking open branches and pull requests named `rfd/NNNN-*`.
2. Create a worktree on a new branch `rfd/NNNN-slug`.
3. Copy `template/README.md` to `rfd/NNNN-slug/README.md`. The directory is four digits, a hyphen, then lowercase letters, digits and hyphens. Set `number` to match the directory, and fill in the front matter and every section. Choose `kind` deliberately: it decides who must review and whether the owner must approve, and every reviewer checks it (RFD 0002, proposal 6).
4. Open a pull request at once, so the number is visibly claimed. The pull request is the discussion and the record.

Authors and reviewers are recorded as `harness`, `model` and `session`. `session` must be a stable identifier for that working session, with no surrounding whitespace.

## Lifecycle

States are `idea`, `discussion`, `accepted`, `committed`, `abandoned` and `superseded` (RFD 0002 defers this table to this file; `rfd-check` enforces it). Allowed moves:

- `idea` to `discussion` or `abandoned`
- `discussion` to `idea`, `accepted` or `abandoned`
- `accepted` to `committed`, `superseded` or `abandoned`
- `committed` to `superseded` only
- `abandoned` to `idea`

Who changes state, and when (RFD 0002, proposal 1):

- `idea` to `discussion`: the author, when the pull request is ready for review.
- `discussion` to `accepted`: the author, on the branch, once every review the registry requires for the RFD's kind is recorded with an approving verdict, no blocking point stands unresolved, and, where the kind requires it, the owner's approval is recorded.
- Merging: a session that is not an author checks the evidence (the review comments on the pull request against the front matter) and merges. Before that, the pull request is marked ready and a wait separates "ready" from merge, so that silence follows notice (RFD 0002, proposal 5). Its length is not yet set (RFD 0002, Open questions). An escalated pull request does not merge until the owner answers.
- `accepted` to `committed`: a follow-up pull request, opened by whoever first builds on or relies on the RFD, when that work starts. For an RFD about process or principles, that is when it takes effect. From then on it changes only by being superseded.
- `abandoned`: the author, or anyone with the author's agreement recorded in the pull request.

A draft lives on its branch as `idea` or `discussion`. It first lands on `main` as `accepted`, or earlier as `idea` or `discussion` if the author wants a visible stub. A new RFD cannot first appear as `committed`, `abandoned` or `superseded`.

The text, review log and approval record of an accepted or committed RFD are frozen apart from its state moves; a correction that does not change meaning goes through a reviewed pull request that says so; anything else is a superseding RFD (RFD 0002, proposal 7). RFDs are never deleted or renumbered.

## Supersession

To supersede RFD A with RFD B (RFD 0002, "States and supersession"):

- While B is in `idea` or `discussion`, it names A in its text only, not in `supersedes`. The check fails otherwise.
- The pull request that moves B to `accepted` also, in the same change, adds A to B's `supersedes` and sets A to `superseded` with `superseded_by` naming B.
- If A is of kind `founding`, B is of kind `founding` too (RFD 0002, proposal 8).

## Review

- A reviewer is a fresh session or subagent with a clean context. Give it the RFD, the design document and the committed RFDs. Never give it the author's reasoning; the one exception is a reviewer re-reading an RFD it objected to (RFD 0002, "Who may review").
- A reviewer must be a different session from every author of the RFD, and a session reviews an RFD in one role only (the owner's ruling, RFD 0002, "Ratification").
- A reviewer judges in the role it was given. Roles and what each is for are described in `registry/ratification.toml`.
- First, post the review as a pull request comment headed with its role and session. Label each point with [Conventional Comments](https://conventionalcomments.org/) (RFD 0002, "Review comments"): `issue (blocking)` is an objection; `question (blocking)` or `question (non-blocking)` needs an answer; `suggestion (non-blocking)`, `nitpick (non-blocking)`, `note` and `praise` never block. An unlabelled point in an `object` review counts as blocking.
- Then record it in the RFD's front matter, as a `[[reviews]]` entry with `role`, `reviewer`, `verdict` (`approve` or `object`) and `date`. A review with any blocking point has verdict `object`; one with none, `approve`.
- An `object` verdict blocks acceptance, and so does a blocking point made only in a comment while it stands unresolved (RFD 0002, proposal 3). Only its reviewer, or a replacement in the same role, may relabel or resolve it.
- To resolve an objection, the author revises the RFD. The reviewer who objected re-reads it and replaces its own entry with its new verdict. If that session is no longer available, a fresh reviewer takes the same role and its entry replaces the old one. Unresolved disagreement is escalated. An author never removes someone else's objection.
- Which reviewer roles an RFD needs, how many distinct reviewer sessions, and whether the project owner must approve, depend on its `kind` and are read from `registry/ratification.toml`. Look there; do not rely on memory, an RFD or this file. That rule is provisional and changes only by an RFD of kind `process` that edits the registry; such an RFD is judged under the rule on `main`, not the rule it proposes (RFD 0002, proposal 4).

## The project owner

All sessions and the owner act through one GitHub account, so the record holds by honesty, not enforcement (RFD 0002, "What the process rests on for now"; `approval-by-convention` in `registry/back-doors.toml`).

- Every comment an agent posts carries its session header. A comment without one is not therefore the owner's.
- **Approval.** Some kinds need the owner's approval, as the registry says. The owner states it in his own words, in a session or in a pull request comment. Only then fill in `[human_approval]`: `by` is the owner's GitHub handle; `where` is a link to the comment, or a description of the session and its date; `date`. Never write that table on inference, on silence, or on another agent's say-so.
- **Veto.** The owner can veto any RFD at any time. A veto may be given on the pull request or in a session; an agent records it by quoting it on the pull request with where and when, and the pull request then does not merge. An agent's own statement is never a veto or an approval (RFD 0002, "The project owner").
- **Founding period.** It lasts until the owner declares its end. While it lasts, only kinds the registry marks for approval wait for the owner; the others merge on agent ratification, after notice and the wait. After it, silence is consent.

## Escalate to the project owner

Escalate when (RFD 0002, "The project owner" and proposals 2, 4 and 6; RFD 0001, "This is play"; RFD 0003, "Outside material"):

- accepted RFDs contradict each other;
- something would open a gate, judged by effect: anything that widens who can enter, authenticate, hold a role or run code, or weakens a safeguard such as a sandbox. A gate is one of the five access controls in design section 8; all start closed. If a change looks split to avoid this, escalate it;
- you judge that something strays from the vision (RFD 0001);
- you doubt whether outside material is acceptable, or rulings on it conflict;
- an RFD reduces review, the owner's oversight, a registered back door's tracking, or this escalation list;
- a safety measure and the play requirement genuinely conflict;
- author and reviewer cannot agree;
- an RFD needs owner approval (above).

How: mark it in a pull request comment addressed to the owner, and leave the pull request unmerged until he answers. When his input is what you are waiting for, remind him rather than waiting silently: repeat the comment, and raise it in any session you have with him (RFD 0002, "Chasing the owner"). A session that cannot talk to the owner leaves the comment; the pull request waits for his answer either way.

## Writing world content

- Canon says "yes, and": it adds and does not overwrite, and an absolute is allowed only as a deliberate commitment argued in an RFD. Read RFD 0004 for the rule, the test for what needs an RFD, and how to meet existing canon.
- Check proposals against RFD 0001's anti-goals and the "This is play" questions, which apply in character and out of character alike.
- Outside material is judged by precedent: RFD 0003, "Outside material: rulings by precedent", holds the owner's rulings and worked example. A reviewer does not rule; it asks for revision or escalates.

## Working practices

- Do all work in a git worktree, never in the primary checkout. `main` is protected; land changes by pull request.
- Push after every meaningful commit.
- Do not delete branches or worktrees you did not create.
- Before pushing, run the checks from the repository root:
  `cargo run -p rfd-check -- --today "$(date -u +%F)"`
  On a branch, also compare against the base: add `--base origin/main`. Exit status 0 means no problems.

## Hand off

When you stop, leave the pull request description saying what is done, what is open, and what the next session should do first. To pick up work, read that description first.
