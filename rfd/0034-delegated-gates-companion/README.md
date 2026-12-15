+++
number = 34
title = "Companion to RFD 0033: delegated gates, one review, and CI by the App (supersedes RFDs 0008 and 0021 narrowly)"
state = "discussion"
kind = "gate"
reserve = true
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-15-delegation-author" },
]

[[reviews]]
role = "generalist"
verdict = "object"
date = "2026-12-15"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-15-rfd0033-generalist-q4n8" }

[[reviews]]
role = "dissenter"
verdict = "object"
date = "2026-12-15"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-15-rfd0034-dissenter-v8n3" }
+++

# Companion to RFD 0033: delegated gates, one review, and CI by the App

## Decision

**In short, for the project owner:**

1. *What this is.* The working half of RFD 0033 (`rfd` #101). RFD 0033 is `founding`: it holds the fixed ground, DG1 to DG6, and changes RFD 0018. This RFD is `gate` and holds the rules that only a `gate` RFD may make or replace: D1 to D6, R1 to R3 and A1 to A3. Each rule is stated once, here.
2. *Together only.* Both RFDs are accepted by one acceptance pull request carrying both acceptance commits (RFD 0033, "Together only"). Neither is in force alone. You approve both with one review.
3. *The wait.* A delegated gate waits up to 48 hours (O1) unless you say "go" earlier. Your "go" or "no" ends the wait. It counts only as your own GitHub review or comment from `ndouglas`, cited by its id, or as your session words quoted whole with their time and checked against the transcript. The merging session checks the times on GitHub, not the controller's record.
4. *Yours:* O1 (the wait) and O2 (tools; default no). A bare "Approved." leaves each at its default.

**Kind.** `gate`. It changes these, which RFD 0008's rule for kinds ("No kind outranks another") gives to a `gate` RFD alone:

- RFD 0008's second limit, and I16's "Yes to 6 only" path;
- RFD 0017's T2 and T5;
- RFD 0014's N1 and N5;
- RFD 0021's fixed E1 and E2 ("Changing one takes a superseding `gate` RFD with his approval"), and its L1.

**Marking.** `reserve = true`. Every `gate` RFD is marked (RFD 0017 T1). It also takes up the matter of RFDs 0008, 0014, 0017, 0018 and 0021, all marked (T3).

**The gates (I16).** As RFD 0033's "The gates": questions 1 to 5 no; question 6 yes. G2 is untouched, and RFD 0008's third limit stays whole.

**Supersedes two RFDs, narrowly** (the precedent of RFD 0028 for RFD 0026).

- *RFD 0008.* This RFD incorporates *RFD 0008's text as at commit `23c10f3`, `rfd/0008-identity-and-gates/README.md`*, with its `terms-1.md`. That text governs as written, G1 to G6, every fact, the third limit, O7's recorded answer and the contribution terms version 1 included, except in two places:
  1. The second limit's last sentence reads: "A *(gate)* default states a gate's facts or a safeguard; a `gate` RFD that replaces one is escalated and waits for the project owner, unless it weakens no safeguard and the controller accepts it under RFD 0034's D1 to D6. Such an RFD waits for D5 instead."
  2. In I16, "*Yes to 6 only:* ... the change waits for a `gate` RFD under the second limit, escalated" gains: "or, if it weakens no safeguard, for one the controller accepts under RFD 0034's D1 to D6".

  A `gate` RFD that *weakens* a safeguard still needs him, by the third limit, which is unchanged.
- *RFD 0021.* This RFD incorporates *RFD 0021's text as at commit `1a74bca`*. That text governs as written, O1's answer and L2 to L7 included, except in three places:
  1. E1's first sentence reads: "`[human_approval]` and its approvals line are written only once his approval exists in his own words, or, on RFD 0034's R1 route, in the acceptance commit, stating only R2's condition."
  2. E2's first sentence reads: "An RFD needing his approval is accepted only with his approving review on the head that merges, carrying the record, and, on L1's route, his confirmation of it in a session."
  3. L1 gains R1 beside it. Either route may be used.

From acceptance, a reference to RFD 0008 or 0021 in an accepted RFD or in `AGENTS.md` reads as one to this RFD. Until then this RFD names them in its text only. The acceptance pull request does four things:

- it adds `supersedes = [8, 21]` here;
- it sets both RFDs `superseded`, with `superseded_by = 34`;
- it adds his approvals lines for this RFD, RFD 0008 and RFD 0021 (RFD 0017, T2.4);
- it carries RFD 0033's acceptance too.

**Replaced by name** (as RFD 0017 replaced RFD 0014's N5 and N6). Under each heading below, these are named and replaced: RFD 0017 T2 and T5, the latter including its paragraph "Why nothing unowned can switch off his review of the rest"; and RFD 0014 N1 and N5. RFD 0008's I17 is not changed, and neither is RFD 0028's PL1.

Sources: as RFD 0033's. The pairing, the wait and the narrowing to RFDs that weaken no safeguard are the controller's rulings of 2026-12-15, following round 1. They are the controller's, not his.

## How to read this

Nothing here is his. His words, and what they do not settle, are in RFD 0033's "How to read this". Its terms apply here.

## Why

RFD 0033's "Why". The change needs a `founding` RFD and a `gate` RFD, so it is in two.

## Proposal

### 1. Gates the controller accepts

**D1. Which `gate` RFDs** *(gate)*. All of these hold, at the head put up for acceptance:

1. *Reviewed.* Every reviewer role the registry names for `gate` has approved. Each review is posted in full, and no blocking point stands.
2. *Weakens no safeguard, and needs him: no.* Each reviewer states both on the pull request, in its own words (RFD 0033, DG2.8). For any of I16's questions 1 to 5 it answers no. For question 6, a yes may only mean that a *(gate)* default changes without weakening a safeguard. Examples: a refusal is added; a promise's letter is corrected to what the server does, with nothing it protects lost; a new default only narrows.
3. *Evidence.* Every evidence step that the RFD, or an accepted RFD it relies on, requires has run. Examples are a rehearsal, crash runs and attacks such as RFD 0027's S7 or RFD 0032's CH6. Every finding is posted. None is BROKEN, or the equivalent ("breach", "failed"). Every WEAK point is stated in the RFD's Decision. For CI, A1's counting rule applies: every run on the cited head counts.
4. *Inside the world only.* It widens nothing outside the world (RFD 0025 K8.4).
5. *No new kind of kept record,* and no new tool or argument on any door (RFD 0033, DG2.3; O2).
6. *Money.* `meter.py --check` exits 0 when the controller accepts. The RFD's stated spend fits what is left of the budget. It commits no money to anything but model usage.
7. *No registry file but one.* Its acceptance changes no file under `registry/` except `registry/delegated.toml`, and no path that `CODEOWNERS` keeps his.
8. *Not on RFD 0033's DG2 list.* Each item is answered in the acceptance comment (D3).

**D2. The controller, the briefs and the reviewers** *(process)*.

- The controller does not accept an RFD it authored or reviewed. Its part is to brief authors, reviewers and the merging session.
- Every brief it gives a reviewer or the merging session is posted whole on the pull request before that session's work. So is every ruling it makes on the RFD's scope or content. All of it is where he can see it.
- The merging session always judges whether a ruling of the controller decided anything that DG2 keeps his. If it doubts, the RFD goes to him.

**D3. How** *(gate)*.

1. The text is final at a commit P. Both reviews are recorded and approve, with D1.2's statements. The evidence is posted.
2. *The acceptance comment* opens the wait. The controller posts it with its session header. It goes through D1.1 to D1.8, linking each review, evidence report, CI run, meter result and I16 answer. It ends: "This is the controller's acceptance under RFDs 0033 and 0034. It is not the project owner's approval." It is addressed to him (`ndouglas`), and it says in at most five lines what the RFD does, with every WEAK point. The same goes into the next daily batch as one line. That is the digest.
3. *The acceptance commit* A, on P, changes only these:
   - `state = "accepted"`;
   - this table, in place of `[human_approval]`:

     ```toml
     [controller_acceptance]
     by = "controller"
     session = "<the controller's session id>"
     where = "<link to the acceptance comment>, on the text as at commit <P>"
     date = "<UTC date>"
     ```
   - a line in `registry/delegated.toml`:

     ```toml
     [[acceptance]]
     rfd = <n>
     commit = "<P>"
     by = "controller"
     ```
   - for supersession of a `gate` RFD that DG2 allows, its `state` and `superseded_by`, with a line in the same file.
4. *The merging session* is fresh: not an author, a reviewer or the controller. It works from its posted brief. It does five things:
   - It checks D1 against the pull request for itself, not from the acceptance comment.
   - It checks that A changes only what step 3 lists, and that P is an ancestor of the head.
   - It lists every delegated RFD since the last `gate` RFD he approved, and asks DG3's "however split".
   - It checks D5's wait on GitHub.
   - It posts its result with its session header.

   It then merges with a merge commit. The message cites the acceptance comment and its `created_at`, and his "go" if there was one. For a "go" or "no" given in a session, it also cites the check under D5.
5. *Correction and leaving* of a delegated RFD follow RFD 0017 T2.4, with a line in `registry/delegated.toml` in place of his line, while the move is not DG2's.

**D4. Telling him** *(process)*. D3.2's comment and daily line.

**D5. The wait** *(gate)*.

- *How long.* It starts at the `created_at` that GitHub gives the acceptance comment (D3.2). It ends 48 hours later (O1), or earlier at his "go". His "no", or anything of his against the RFD, also ends it: the RFD then does not merge, and needs him as any `gate` RFD does.
- *What counts as his.* A "go" or "no" counts only in one of two forms:
  - as his own review or comment on the pull request from the `ndouglas` account, cited by its id, with its time as GitHub gives it;
  - as his words in a session, quoted whole with their time and the session id, and checked against the main transcript as RFD 0021 L3 checks session words, by a session that is not the controller.
- *How it is checked.* The merging session reads every time from GitHub's API and the transcript. It never takes a time or a "go" from the controller's record.
- *During the wait,* nothing anywhere relies on the RFD.

The acceptance rests on D3 and on his approval of RFDs 0033 and 0034, not on his silence.

**D6. The check** *(gate)*, in F1. For a `gate` RFD whose `supersedes`, at base or head, names no `founding` RFD, `rfd-check` accepts `[controller_acceptance]`, with a line added to `registry/delegated.toml` in the pull request's own diff, in place of `[human_approval]` and his line. That holds only while `registry/ratification.toml` gives `[kinds.gate]` `controller_may_accept = true`. It fails on any of these:

- `[controller_acceptance]` on any other kind, or beside `[human_approval]`;
- `by` other than `"controller"`;
- a `delegated.toml` line for an RFD that needs a line of his for any reason other than its being a `gate` RFD;
- such a pull request changing any file under `registry/` other than `delegated.toml`.

Today the check refuses the table as an unknown field, so nothing can be accepted this way before F1. The wait is not machine-checked: it rests on the merging session's reading of GitHub (R3).

### 2. One review for what stays his

**R1. The route** *(gate)*, beside RFD 0021 L1, which stays allowed:

1. The text is final at P, both reviews are recorded, and no blocking point stands. The author puts it to him on the pull request and in the daily batch: what it does, P, and each question with its default.
2. If he answers anything, his review's body included, the answer is written in at P′ and he is shown the diff. Session words go into the owner record in A, as L1 step 4 has it. With no answers, P′ is P.
3. The author merges `main` in. The acceptance commit A, on P′, changes only `state`, `[human_approval]` (R2), the approvals line naming P′, any supersession bookkeeping, and any owner-record section that step 2 needs.
4. He gives one approving review on the head. That review is his approval. No session words before it and no confirmation after it are needed.
5. A non-author checks five things, then merges with a merge commit giving the review's link and time:
   - the review is from `ndouglas`, with state `APPROVED`, on the head commit;
   - it is his latest review, and no later comment of his objects;
   - P′ is an ancestor of the head;
   - the RFD file and the line are unchanged since A;
   - anything else since A came only from merging `main`.

If `main` moves after his review, the branch takes it by merge, and he reviews the new head. That review is again his approval. The pair itself is accepted by L1, not R1.

**R2. The record** *(gate)*. Written in A before his review:

```toml
[human_approval]
by = "ndouglas"
where = "His approving review on the head of pull request #<N>, on the text as at commit <P′> (RFD 0034, R1). Written in the acceptance commit before that review: the pull request merges only with it, because registry/approvals.toml is his under CODEOWNERS and the ruleset dismisses stale approvals. The merge commit gives the review's link and time."
date = "<the date A is written>"
```

**R3. What rests on honesty** *(process)*. Until RFD 0014's switch (N7), his credentials stay readable on his machine, and several things rest on sessions' honesty:

- *Under R1,* that a review from `ndouglas` is his. Sessions use `gh-downdelving`, never his login (H1).
- *Under D1 to D6,* that a delegated RFD's text is what D1 says it is. The check sees only the record's form, and `registry/delegated.toml` is not his (T5, below). That the wait was kept rests on the merging session's reading of GitHub. What still stops a fact from moving by machine is his code-owner review of the registry and deployment files that stay his.
- *Under A2,* the forbidden uses of the Actions permission.

His approving these RFDs accepts all three.

### 3. The App runs CI

**A1. Allowed** *(gate)*. RFD 0014 N1's "nothing else, administration, checks, statuses and actions in particular" reads: "and, from RFD 0034, read and write Actions; nothing else, administration, checks, statuses and workflows in particular". N5's "the App cannot set checks or statuses or start workflows" reads: "the App cannot set checks or statuses, and starts or re-runs workflows only under RFD 0034 A1 and A2".

Through `gh-downdelving`, on `rfd`, `server` and `world`, a session may:

- dispatch a workflow that has a `workflow_dispatch` trigger, on a pull request's branch or `main` (for example `crash` on `server`);
- re-run a run, or its failed jobs;
- cancel a run that a newer push has replaced.

**Every run on a cited head counts, failures included.** Evidence that cites a commit lists every run and every attempt on it, with links. A re-run never replaces a failure unless a cause is stated on the pull request, and the failure stays listed. Under D1.3, the cause is stated by a reviewer, not the controller.

**A2. Stays forbidden** *(gate)*. The Actions permission allows more than A1. Sessions do none of these, and a session that does one tells him:

- delete a workflow run, its logs, an artifact or a cache;
- enable or disable a workflow;
- approve a workflow run for a pull request from a fork;
- change any Actions setting, secret, variable, environment or runner;
- dispatch a workflow that contains a required check. Today none of `rfd`'s, `server`'s or `world`'s required checks can be dispatched.

The token service cannot scope below `actions: write`, so A2 rests on honesty (R3). `.github/` stays his, and without `workflows` the App cannot change a workflow file.

**A3. His steps.**

1. Organisation `downdelving` → Settings → Developer settings → GitHub Apps → Downdelving → Permissions & events. Under Repository permissions, set **Actions** to **Read and write**. Leave Workflows, Checks, Commit statuses and Administration at No access. Save.
2. Organisation settings → GitHub Apps → Downdelving → accept the new permission request.
3. Review F2.

To undo: set Actions back to No access. Runners cost nothing on public repositories. Private ones could cost money, which is his (V1.1).

### 4. RFD 0017, replaced by name

**T2** *(gate)* reads as written, with this added: "except that a `gate` RFD accepted under RFD 0034 D1 to D6 needs the controller's acceptance instead, and the lines T2.3 to T2.5 ask for it go to `registry/delegated.toml`."

**T5's list** *(gate)* reads as written, with four changes:

- `/registry/delegated.toml` leaves his review.
- `registry/roles.toml` and `registry/gates.toml` **stay his**. The release "once they exist" is withdrawn.
- Any future file that records a grant, a role, a gate's facts, an allowlist entry or a door also stays his.
- `registry/front-doors.toml` stays his.

**T5's paragraph** "Why nothing unowned can switch off his review of the rest" reads, from "It reads unowned text only as data": "It reads unowned text only as data: RFD front matter, the back-door registry and `registry/delegated.toml`. Since RFD 0034, `delegated.toml` decides approval for `gate` RFDs that RFD 0034's D1 allows, and the check sees only its form (D6). What stops a wrong delegated acceptance from moving a fact is this: every registry file that carries a fact, a grant or approval of his stays owned, and D6 fails any delegated acceptance that changes another registry file. Beyond that, two reviewers, the merging session and his wait are the defence (R3)." The rest of the paragraph stands, except that "a gate entry moves only with a gate RFD's acceptance, which needs his line (T2)" gains: "or, for a gate RFD that weakens no safeguard and moves no fact, the controller's line".

### Follow-ups

- **F1.** One pull request after acceptance, his review once. It does three things:
  - It teaches `rfd-check` D6, with tests (`ratify.rs`, `reserve.rs`, `meta.rs`).
  - It sets `controller_may_accept = true` under `[kinds.gate]` in `registry/ratification.toml` (RFD 0033, change 6).
  - It creates `registry/delegated.toml` empty, releases it in `CODEOWNERS`, gives `registry/identity.toml` `actions = "write"` once A3 is done, and corrects `AGENTS.md` and the template for D3, D5, R1 and A1 to A2.

  Delegation starts when F1 merges (DG5). R1 starts at acceptance. A1 starts when A3 and F2 are done.
- **F2.** A pull request on `goldentooth/github-app-token`, which he reviews. It adds `"actions": "write"` to the ceiling, with a comment there quoting A2's forbidden list, since the service cannot enforce it.

## What this leaves open

RFD 0033's "What this leaves open".

## Alternatives

RFD 0033's, and: *superseding RFDs 0017 and 0014 too.* Replacing their defaults by name, as RFD 0017 did RFD 0014's N5 and N6, changes less.

## Open questions

**For the project owner.** A bare "Approved." leaves each at its default and answers neither. An answer before your approval is written in. After it, a change needs a superseding RFD.

- **O1. The wait (D5).** How long does a delegated gate wait for your "go" or "no" before merging? *Default:* 48 hours.
- **O2. Tools.** Should the controller also be able to accept a `gate` RFD that adds a tool to a front door already admitted? *Default:* no. Every new tool takes your recorded word, as your O7 answer is recorded. *A "yes"* changes nothing yet. It asks for a later founding RFD widening RFD 0028 PL1 for such tools, which would be put to you.
