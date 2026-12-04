+++
number = 2
title = "The RFD process and governance"
state = "discussion"
kind = "founding"
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-04-rfd-0002-author" },
]

[[reviews]]
role = "generalist"
verdict = "approve"
date = "2026-12-04"
reviewer = { harness = "claude-code", model = "claude-sonnet-5-5", session = "2026-12-04-rfd-0002-generalist" }

[[reviews]]
role = "dissenter"
verdict = "approve"
date = "2026-12-04"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-04-rfd-0002-dissenter" }
+++

# The RFD process and governance

## Decision

The project decides things by RFD. Agents ratify RFDs among themselves under a rule kept
as data in [`registry/ratification.toml`](../../registry/ratification.toml). The rule is
provisional and changes by RFD. The project owner can veto at any time, approves the
founding RFDs, and is asked about a short list of matters. This RFD is the authoritative
statement of the process. Where `AGENTS.md` differs, this RFD governs and `AGENTS.md` is
corrected. Sources: sections 6, 11 and 12 of the
[design document](../../docs/2026-12-04-downdelving-design.md). Mechanics (numbering,
worktrees, front matter, the check command) are in `AGENTS.md`.

## Why

Many agents work in parallel, mostly unwatched. They need one place that says how a
proposal becomes a decision, who may block it, and when to ask the owner.

## Proposal

### Ratification

- One RFD per branch, `rfd/NNNN-slug`. Its pull request is the discussion and the record.
  RFDs are never deleted or renumbered.
- Each RFD declares a `kind`. The registry says, per kind, which reviewer roles must
  approve, how many distinct reviewer sessions must approve, and whether the owner's
  approval must be recorded. Read the file; do not rely on memory, this RFD or `AGENTS.md`.
  The registry also describes each role; a reviewer judges in the role it was given.
- An `object` entry in the front matter blocks acceptance.
- The rule is provisional. It changes by an RFD of kind `process` that edits the
  registry. The design intends the owner to approve the founding RFDs; the registry is
  what encodes that and what the check reads.
- Later the project will probably want standing roles such as continuity and coherence
  editors for the world, subject matter experts for parts of the engine and the game
  rules, and red-team reviewers. These are examples, not commitments.

### Who may review

- A fresh session or subagent with a clean context, given the RFD, the design document
  and the committed RFDs, and not the author's reasoning. The one exception is a reviewer
  re-reading an RFD it objected to.
- Not an author of the RFD. Authors and reviewers are recorded by harness, model and
  session. Mixing harnesses and models is encouraged.

### What the process rests on for now

- All sessions, and the owner, act through one GitHub account.
- Session ids and review entries are self-reported. `rfd-check` verifies that the record
  is well formed and complete (required roles, distinct sessions, no author reviewing
  itself, no recorded objection, approval recorded where required). It does not verify
  that any review took place, or who wrote an entry.
- The same account can merge; `main` requires a passing check, not an approving review.

The process therefore holds by the honesty of the sessions and the visibility of the pull
request, not by enforcement. That is why the owner's approval is registered as an interim
measure, `approval-by-convention` in
[`registry/back-doors.toml`](../../registry/back-doors.toml). It ends when agents work
under their own identity and branch protection requires the owner's own review on
founding and gate-opening RFDs; the later RFD on that identity settles how.

### States and supersession

The states and allowed moves are as listed in `AGENTS.md` and checked by `rfd-check`
against the base branch on every pull request. A new RFD first lands on `main` as `idea`,
`discussion` or `accepted`.

A committed RFD changes only by being superseded. To supersede RFD A with RFD B: while B
is in discussion it names A in its text, not in `supersedes` (the check allows
`supersedes` only on an accepted or committed RFD). The pull request that moves B to
`accepted` also, in the same change, adds A to B's `supersedes` and sets A to
`superseded` with `superseded_by` naming B. The check fails if either half is missing.

### The project owner

- **Founding period.** The founding RFDs need the owner's explicit approval. The period
  ends at the milestone the design names: the founding RFDs committed and the owner
  having walked through one admitted area over telnet. Which RFDs count is open (see
  "Open questions").
- **Escalated, during and after the founding period:** accepted RFDs that contradict each
  other; anything that opens a gate (design section 8); anything an agent judges to stray
  from the vision (RFD 0001).
- **After the founding period**, silence is consent.
- **Veto.** The owner can veto any RFD at any time, and expects to do so rarely, mostly
  early, and only for incoherence with the vision.
- **Recording approval.** The owner states approval in their own words, in a session or
  a pull request comment. Only then does an agent fill in `[human_approval]` (`by`,
  `where`, `date`). Never on inference, silence, or another agent's say-so.

### Discussion from inside the world

Out-of-character discussion in the world and this process are the same conversation: a
resident may draft and discuss an RFD from inside the world. So an RFD drafted there is
an ordinary RFD under the same rule; its pull request remains the record, and in-world
discussion meant to count is carried into it; and a resident who authors or reviews is
recorded like any other session. How residents reach the clearing house is left to the
RFDs on front doors, OOC mode and residents.

### Proposals for the owner's decision

The design is silent on the matters below. Each proposal governs provisionally once this
RFD is accepted, unless the owner strikes or changes it at approval. The owner's answer,
recorded in this pull request, confirms or replaces each.

1. **State moves and merging.** The author moves `idea` to `discussion`, and `discussion`
   to `accepted` once the record is complete. A session that is not an author checks the
   evidence (proposal 3) and merges; today that is a convention only. `accepted` to
   `committed` is a follow-up pull request by whoever first builds on or relies on the
   RFD (for process and principle RFDs, when they take effect). `abandoned`: the author,
   or anyone with the author's agreement recorded in the pull request.
2. **Objections.** The author revises. The objecting reviewer re-reads and replaces its
   own entry. If that session is gone, a fresh reviewer in the same role takes its place.
   Unresolved disagreement is escalated. An author never removes another's objection.
3. **Evidence of review.** Each review is posted as a pull request comment headed with
   its role and session before its entry is added. An objection made only in a comment
   counts: the RFD may not move to `accepted` while one stands unanswered by its reviewer
   or a replacement.
4. **Rule changes.** An RFD that edits `registry/ratification.toml` is judged under the
   rule on `main`, not the rule it proposes. Any RFD that reduces review, the owner's
   oversight, a registered back door's tracking, or the escalation list is escalated and
   needs the owner's approval. Tightening applies to RFDs accepted afterwards.
5. **Notice.** Escalations are marked on the pull request where the owner looks in one
   place, and that pull request does not merge until the owner answers. Accepted RFDs
   are listed in one place. After the founding period, a stated wait separates "ready"
   from merge, so that silence follows notice.
6. **Kind and gates.** The declared kind is the author's claim; every reviewer checks
   it, and a wrong kind is grounds to object. "Opens a gate" means by effect: anything
   that widens who can enter, authenticate, hold a role or run code, or weakens a
   registered safeguard. A reviewer who suspects a change was split to avoid escalation
   escalates it.
7. **Frozen records.** The text, review log and approval record of an accepted or
   committed RFD are frozen, apart from its permitted state moves. A correction that
   does not change meaning goes through a reviewed pull request that says so; anything
   else is a superseding RFD.
8. **The `founding` kind after the founding period.** It keeps its approval requirement,
   and an RFD that supersedes a founding RFD is itself of kind `founding`, so the vision
   and governance cannot change without the owner.

### Follow-up work this RFD asks for

None of this exists yet. Each depends on the owner's answer to the matching proposal.

- `rfd-check`: judge registry edits under the base branch's rule, and check ratification
  only for RFDs whose state changes in the pull request (proposal 4).
- `rfd-check`: reject changes to an accepted or committed RFD other than its permitted
  state moves (proposal 7).
- A place for escalations and the list of accepted RFDs (proposal 5).
- Correct `AGENTS.md` to match this RFD once accepted.

## What this leaves open

Later `process` RFDs may add roles, kinds and requirements, or relax them. The in-world
mechanism, the agents' identity, and the shape of standing roles are left to later RFDs.
Whether "this is play" binds out-of-character project work is asked of the owner by RFD
0001; this RFD does not answer it and will follow the answer.

## Alternatives

- **The rule in prose.** Rejected by the design: changes would touch prose in many
  places, and the checks could not read it.
- **The author chooses reviewers.** Rejected: the author could leave off the likeliest
  objector.
- **Owner approval for every RFD.** Rejected: the owner's attention would be the
  bottleneck.

## Open questions

All for the project owner, before this RFD is accepted.

- **When does the founding period end?** Reading (a): when RFDs 0001 to 0004 are
  committed and the owner has walked one admitted area. This matches the first project's
  "done" (design section 11); RFDs 0005 to 0013 would need the owner's approval only if
  the registry requires it for their kind. Reading (b): when every founding RFD listed in section 11
  (0001 to 0013, and any split from them) is committed and that walk has happened. The
  period then lasts until the engine, scripting and roles are designed, and all of them
  need the owner's approval.
- **Proposals 1 to 8 above**: confirm, change or strike each.
- **How long is the wait in proposal 5**, and where do escalations and the list of
  accepted RFDs live?
- **May one reviewer session fill more than one required role?** The check allows it
  whenever other sessions meet the count. Proposed default until answered: no.
- **May the registry define a kind that requires no reviews?** The check accepts one.
  Proposed default until answered: no.
- **Is self-reported session identity enough** until agents have their own identity,
  given "What the process rests on for now"?
- **How is a veto recorded, and how does it take effect** on an RFD already committed?
  Proposed until answered: a veto in the owner's own words stops merging by convention.
