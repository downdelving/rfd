+++
number = 34
title = "Companion to RFD 0033: delegated gates, one review, and CI by the App (supersedes RFDs 0008 and 0021 narrowly)"
state = "accepted"
kind = "gate"
reserve = true
supersedes = [8, 21]
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-15-delegation-author" },
]

[[reviews]]
role = "generalist"
verdict = "approve"
date = "2026-12-15"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-15-rfd0033-generalist-r3k5" }

[[reviews]]
role = "dissenter"
verdict = "approve"
date = "2026-12-15"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-15-rfd0034-dissenter-r3k5" }

[human_approval]
by = "ndouglas"
where = "His words in the working session on 2026-12-15 at 01:10:46Z, whole: 'Approved. Both updated.' (owner record, 'Approval of RFDs 0033 and 0034 (rfd #101, #102; accepted by rfd #103) (2026-12-15)'), on the text as at commit baab0ad. Recorded by the acceptance commit of pull request #103, which merges only with an approving review from the ndouglas account on its head, confirmed by him in a session; the merge commit records both (RFD 0021, L1)."
date = "2026-12-15"
+++

# Companion to RFD 0033: delegated gates, one review, and CI by the App

## Decision

**In short, for the project owner:**

1. *What this is.* The working half of RFD 0033 (`rfd` #101). This RFD is `gate`, and holds the rules that only a `gate` RFD may make or replace: D1 to D6, R1 to R3 and A1 to A3, each stated once, here. RFD 0033 is `founding` and holds the fixed ground (DG1 to DG6).
2. *What it hands over, plainly.* By your pick "Everything but founding", and your words "ideally I would only get involved when I actually *need* to be involved" (both quoted in RFD 0033, "How to read this"), the controller may accept any `gate` RFD that RFD 0033's DG2 does not keep yours. That includes:
   - gates that **weaken a safeguard**, such as RFD 0030's change to what a play session may load. This sets aside RFD 0008's rule that "weakens a safeguard ... needs him" for these RFDs;
   - **new tools** on a front door;
   - **new front doors** on your machines. These need G2's full evidence, and G2's "until he approves it" becomes the controller's acceptance.
3. *Together only.* Both RFDs are accepted by one acceptance pull request, so neither is in force alone.
4. *No wait.* A delegated gate merges once D1 holds and a fresh, non-author session has checked it. Your "no", at any time, stops one that has not merged. A merged one is reversed by a later RFD.
5. *The safeguards you named,* and what holds each (R3 has the full split, which matches RFD 0033's Decision item 3):
   - *Enforced by GitHub:*
     - the App's permission ceiling;
     - your `CODEOWNERS` files (`.github/`, grant files, `server`'s `deploy/`);
     - free runners on public repositories;
     - the Actions spending limit, once you set it (A3).
   - *Enforced on this machine, once F3 lands:* a hook runs `meter.py --check` before any agent or workflow starts, and refuses at the pot.
   - *Honesty only, not enforced:*
     - that `budget.toml` is not edited;
     - the daily CI cap;
     - A2's forbidden list;
     - every legal and reserve judgement;
     - that the controller never accepts what it wrote;
     - that your "no" said in a session is posted;
     - until the switch, that a review from your account is yours.
6. *Questions:* none open. O2 (tools) is answered by your pick. O1 (the wait) is withdrawn by your words.

**Kind.** `gate`. It changes rules that RFD 0008's rule for kinds ("No kind outranks another") gives to a `gate` RFD alone:

- RFD 0008: its second and third limits, G2, I16's paths and I17;
- RFD 0017's T2 and T5;
- RFD 0014's N1 and N5;
- RFD 0022's S3;
- RFD 0021's fixed E1 and E2 ("Changing one takes a superseding `gate` RFD with his approval"), and its L1.

RFD 0008's G2 is its fixed ground: "Changing one takes an RFD of kind `gate` that supersedes this one".

**Marking.** `reserve = true`. Every `gate` RFD is marked (RFD 0017 T1). It also takes up the matter of RFDs 0008, 0014, 0017, 0018, 0021 and 0022, all marked (T3).

**The gates (I16).** As RFD 0033's "The gates": 1 to 5 no; 6 yes.

**Supersedes RFD 0008, narrowly, by his answer.** The setting aside below is his pick of "Everything but founding", quoted whole in RFD 0033's "How to read this", whose option text read: "it sets aside RFD 0008's rule that weakening a safeguard needs you". His approval of this RFD would make it his rule. This RFD incorporates *RFD 0008's text as at commit `23c10f3`, `rfd/0008-identity-and-gates/README.md`*, with its `terms-1.md`. That text governs as written, except in five places. G1 and G3 to G6, every fact in I15, the contribution terms version 1 and every recorded answer but O7's stand as written.

1. *G2*, last two sentences, read: "It is escalated, and does not merge until he approves it in his own recorded words, or, if RFD 0033's DG2 does not keep it his, until the controller accepts it under RFD 0034's D1 to D6 and a fresh session merges it under D3. Restoring the replaced fact needs no approval: any project session may do it, and reports it. Returning to the accepted fact takes his recorded word." Everything else G2 asks stands for both: the mechanism exercised, the adversarial review posted in full, and the tested way back.
2. *The second limit's* last sentence reads: "A *(gate)* default states a gate's facts or a safeguard; a `gate` RFD that replaces one is escalated and waits for the project owner, or, if RFD 0033's DG2 does not keep it his, for the controller's acceptance under RFD 0034's D1 to D6."
3. *The third limit* reads: "Whatever the mark, a replacement that by its effect opens or widens a gate, weakens a safeguard or reduces the owner's oversight is escalated and needs him, except a `gate` RFD that opens or widens a gate or weakens a safeguard and that the controller accepts under RFD 0034's D1 to D6. A replacement that reduces the owner's oversight always needs him."
4. *I16's paths:* "waits for G2" and "waits for a `gate` RFD under the second limit, escalated" each gain "or for the controller's acceptance under RFD 0034's D1 to D6, where RFD 0033's DG2 allows".
5. *I17:* "a back door or a door's tool waits instead for his recorded word" reads "a back door waits instead for his recorded word, and a door's tool waits for his recorded word or for the controller's acceptance under RFD 0034's D1 to D6". Fact 5's "on the terms he allowed" then covers terms in a delegated RFD: he allows that class once, by approving this RFD, as O7 foresaw ("he may allow a class of tools once"). His O7 answer, recorded as "each further door or tool takes his recorded word each time", reads accordingly. Back doors are unchanged.

**Supersedes RFD 0021, narrowly.** This RFD incorporates *RFD 0021's text as at commit `1a74bca`*, which governs as written, O1's answer and L2 to L7 included, except in three places:

1. E1's first sentence reads: "`[human_approval]` and its approvals line are written only once his approval exists in his own words, or, on RFD 0034's R1 route, in the acceptance commit, stating only R2's condition."
2. E2's first sentence reads: "An RFD needing his approval is accepted only with his approving review on the head that merges, carrying the record, and, on L1's route, his confirmation of it in a session."
3. L1 gains R1 beside it. Either route may be used.

From acceptance, a reference to RFD 0008 or 0021 in an accepted RFD or `AGENTS.md` reads as one to this RFD. Until then this RFD names them in its text only. The acceptance pull request, which also accepts RFD 0033, does three things:

- it adds `supersedes = [8, 21]` here;
- it sets both RFDs `superseded`, with `superseded_by = 34`;
- it adds his lines for this RFD and both of them.

**Replaced by name** (as RFD 0017 replaced RFD 0014's N5 and N6). These are named and replaced as set out below: RFD 0017 T2 and T5, T5's paragraph "Why nothing unowned can switch off his review of the rest" included; RFD 0014 N1 and N5; and RFD 0022 S3's "an RFD he approves admits a door".

Sources: as RFD 0033's. The scope and the pairing are the controller's rulings of 2026-12-15. They are the controller's, not his.

## How to read this

His words, and what they do not settle, are in RFD 0033's "How to read this". Its terms apply here. Nothing else here is his.

## Why

RFD 0033's "Why".

## Proposal

### 1. Gates the controller accepts

**D1. Which `gate` RFDs** *(gate)*. Any `gate` RFD that RFD 0033's DG2 does not keep his, when all of these hold at the head put up for acceptance:

1. *Reviewed.* Every reviewer role the registry names for `gate` has approved. Each review is posted in full, and no blocking point stands.
2. *Needs him: no.* Each reviewer states on the pull request, in its own words, "needs him: no". Each also says whether the RFD opens or widens a gate or weakens a safeguard, and how. That goes into the acceptance comment (D3.2).
3. *Evidence.* Every evidence step that the RFD, G2, or an accepted RFD it relies on requires has run. Examples are a rehearsal, crash runs, attacks such as RFD 0027's S7 or RFD 0032's CH6, and for a moved fact, G2's exercise, adversarial review and tested way back. Every finding is posted. None is BROKEN, or the equivalent ("breach", "failed"). Every WEAK point is stated in the RFD's Decision. For CI, A1's counting rule applies. An RFD that loosens a safeguard has at least one attack on the loosened safeguard itself among its evidence, run by sessions that wrote neither the RFD nor its code, with the report posted in full.
4. *Tools and doors* meet RFD 0028 PL1 as RFD 0033 widens it, as if put to him. A tool that keeps a new kind of record has its own kill and LazyFS tests passing.
5. *Money.* The controller accepts only while `meter.py --check` exits 0 or 1, never at 2, the pot. It cites the output in the acceptance comment, and the merging session runs the check again before it merges. Once F3 lands, a hook refuses any agent or workflow at the pot. The acceptance and the merge themselves rest on the two sessions running the check. No session edits `budget.toml`, which is his. The RFD's stated spend fits what is left of the pot. It commits no money to anything but model usage, and no Actions spend (A2).
6. *No registry file but one.* Its acceptance commit changes no file under `registry/` except `registry/delegated.toml`, and no path that `CODEOWNERS` keeps his.
7. *DG2 answered.* Each item of RFD 0033's DG2 is answered in the acceptance comment.

**D2. The controller, the briefs and the reviewers** *(process)*.

- The controller does not accept an RFD it authored or reviewed. Its part is to brief authors, reviewers and the merging session. The merging session checks this. It reads the controller's main transcript, by the session id in `[controller_acceptance]`, only for whether that session wrote or committed the RFD's text or posted a review of it. It quotes nothing from the transcript.
- Every brief it gives a reviewer or the merging session is posted whole on the pull request before that session's work. So is every ruling it makes on the RFD's scope or content.
- The merging session always judges whether a ruling of the controller decided anything that DG2 keeps his. If it doubts, the RFD goes to him.

**D3. How** *(gate)*.

1. The text is final at a commit P. Both reviews are recorded and approve, with D1.2's statements. The evidence is posted.
2. *The acceptance comment.* The controller posts it with its session header. It goes through D1.1 to D1.7, linking each review, evidence report, CI run, meter result and I16 answer. It says in at most five lines what the RFD does, whether it opens a gate or weakens a safeguard and how, and every WEAK point. It ends: "This is the controller's acceptance under RFDs 0033 and 0034. It is not the project owner's approval." One line goes into the controller's handoff and the daily line. He need not read either.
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

   Registry rows the RFD calls for, such as a tool in `registry/front-doors.toml`, follow in their own pull request after merge. Anything in a path that stays his needs his review as now. `server`'s deployment files are an example.
4. *The merging session* is fresh: not an author, a reviewer or the controller. It works from its posted brief, and does five things:
   - It checks D1 against the pull request for itself, not from the acceptance comment.
   - It checks that A changes only what step 3 lists, and that P is an ancestor of the head.
   - It lists every delegated RFD since the last `gate` RFD he approved, and asks DG3's "however split".
   - It checks on GitHub and in his sessions' record that no "no" of his stands (D5).
   - It posts its result with its session header.

   It then merges with a merge commit, whose message cites the acceptance comment and its own result.
5. *Correction and leaving* of a delegated RFD follow RFD 0017 T2.4, with a line in `registry/delegated.toml` in place of his line, while the move is not DG2's.

**D4. Telling him** *(process)*. D3.2's handoff and daily line. Nothing waits for him to read them.

**D5. His "no"** *(gate)*. There is no waiting period (his words, RFD 0033: "you can drop the 48-hour thing"). His "no" at any time before merge stops a delegated RFD, which then needs him as before these RFDs. It counts in either of two forms:

- his own review or comment from the `ndouglas` account, cited by its id;
- his words in a session, quoted whole with their time and session id, and checked against the main transcript as RFD 0021 L3 checks session words, by a session that is not the controller.

The controller, or any session he says it to, posts a "no" given in a session on the pull request at once, quoted whole with its time and session id. That rests on honesty (R3). A veto holds while the check is made (`AGENTS.md`, "How he gives it"). After merge, his "no" is carried out by a later RFD that reverses the merged one. Nothing rests on his silence: the acceptance rests on D3 and on his approval of RFDs 0033 and 0034.

**D6. The check** *(gate)*, in F1. For a `gate` RFD whose `supersedes`, at base or head, names no `founding` RFD, `rfd-check` accepts `[controller_acceptance]`, with a line added to `registry/delegated.toml` in the pull request's own diff, in place of `[human_approval]` and his line. That holds only while `registry/ratification.toml` gives `[kinds.gate]` `controller_may_accept = true`. It fails on any of these:

- `[controller_acceptance]` on any other kind, or beside `[human_approval]`;
- `by` other than `"controller"`;
- a `delegated.toml` line for an RFD that needs a line of his for any reason other than its being a `gate` RFD;
- such a pull request changing any file under `registry/` other than `delegated.toml`.

Today the check refuses the table as an unknown field.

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

If `main` moves after his review, the branch takes it by merge, and he reviews the new head. The pair itself is accepted by L1, not R1.

**R2. The record** *(gate)*. Written in A before his review:

```toml
[human_approval]
by = "ndouglas"
where = "His approving review on the head of pull request #<N>, on the text as at commit <P′> (RFD 0034, R1). Written in the acceptance commit before that review: the pull request merges only with it, because registry/approvals.toml is his under CODEOWNERS and the ruleset dismisses stale approvals. The merge commit gives the review's link and time."
date = "<the date A is written>"
```

**R3. What holds, and what rests on honesty** *(process)*. Only some of what these RFDs promise is enforced by a machine.

- **Enforced by GitHub:**
  - the App's permission ceiling (DG6, A1): no workflow edits, checks, statuses, billing or organisation permissions;
  - `CODEOWNERS`: `.github/`, the grant files, the approval registries, and `server`'s `deploy/` need his review (T5 below);
  - public repositories, where GitHub's standard runners cost nothing;
  - the Actions spending limit, once he sets it (A3).
- **Enforced on this machine, once F3 lands:** a Claude Code `PreToolUse` hook in the masp project runs `meter.py --check` before every Agent or Workflow call, and refuses at the pot (exit 2).
- **Honesty only, not enforced:**
  - that no session edits `budget.toml`, which is his;
  - the daily CI cap, which only the `gh-downdelving` wrapper counts;
  - A2's forbidden uses of the Actions permission;
  - every legal and reserve judgement, which reviewers and the merging session make;
  - that the controller never accepts what it wrote, which the merging session checks from the transcript (D2);
  - that his "no" given in a session reaches the pull request (D5);
  - that a delegated RFD's text is what D1 says it is, and that its reviewers judged it fairly, since the check sees only the record's form and `registry/delegated.toml` is not his;
  - until RFD 0014's switch (N7), that a review from `ndouglas` is his, since his credentials stay readable on his machine and sessions use `gh-downdelving`, never his login (H1).

These honesty items are honest, not enforced. His approving these RFDs accepts them.

### 3. The App runs CI

**A1. Allowed** *(gate)*. RFD 0014 N1's "nothing else, administration, checks, statuses and actions in particular" reads "and, from RFD 0034, read and write Actions; nothing else, administration, checks, statuses and workflows in particular". N5's "the App cannot set checks or statuses or start workflows" reads "the App cannot set checks or statuses, and starts or re-runs workflows only under RFD 0034 A1 and A2".

Through `gh-downdelving`, on `rfd`, `server` and `world`, a session may:

- dispatch a workflow that has a `workflow_dispatch` trigger, on a pull request's branch or `main`;
- re-run a run, or its failed jobs;
- cancel a run that a newer push has replaced.

**A daily cap.** Dispatches and re-runs together come to at most 20 per repository per UTC day (a guess, to be checked against use). Cancelling is not counted. `gh-downdelving` counts and refuses past the cap (F2). Sessions do not get round it by calling the API another way.

**Every run on a cited head counts, failures included.** Evidence that cites a commit lists every run and every attempt on it, with links. A re-run never replaces a failure unless a cause is stated on the pull request, by a reviewer and not the controller, and the failure stays listed.

**A2. Stays forbidden** *(gate)*. Sessions do none of these, and a session that does one tells him:

- delete a workflow run, its logs, an artifact or a cache;
- enable or disable a workflow;
- approve a workflow run for a pull request from a fork;
- change any Actions setting, secret, variable, environment or runner;
- raise or change a spending limit, add a paid or larger runner, or touch billing (the App holds no organisation permission, so GitHub refuses these too; DG6);
- dispatch or re-run past A1's cap;
- dispatch a workflow that contains a required check. Today none can be dispatched.

The token service cannot scope below `actions: write`, so A2 rests on honesty (R3). `.github/` stays his, and without `workflows` the App cannot change a workflow file.

**A3. His steps.**

1. Organisation `downdelving` → Settings → Developer settings → GitHub Apps → Downdelving → Permissions & events. Under Repository permissions, set **Actions** to **Read and write**. Leave Workflows, Checks, Commit statuses and Administration at No access. Save.
2. Organisation settings → GitHub Apps → Downdelving → accept the new permission request.
3. Organisation settings → Billing and plans: set a budget or spending limit for **Actions** of **$0**. In GitHub's newer billing pages, a budget stops usage only if **"Stop usage when budget limit is reached"** is ticked, so tick it. Public repositories' standard runners stay free. Anything that would cost money then stops instead of billing you. Raising that limit is yours alone.
4. Review F2.

To undo: set Actions back to No access.

### 4. RFDs 0017 and 0022, replaced by name

**RFD 0017 T2** *(gate)* reads as written, with this added: "except that a `gate` RFD accepted under RFD 0034 D1 to D6 needs the controller's acceptance instead, and the lines T2.3 to T2.5 ask for it go to `registry/delegated.toml`."

**RFD 0017 T5's list** *(gate)* reads as written, with these changes:

- `/registry/delegated.toml` and `/registry/front-doors.toml` leave his review.
- `registry/roles.toml`, `registry/gates.toml`, `registry/allowlist.toml` and any future file that records a grant, a role, a gate's facts or an allowlist entry **stay his**. The release of roles and gates "once they exist" is withdrawn.
- Everything else T5 keeps stays his: `.github/`, `tools/`, `Cargo.toml`, `Cargo.lock`, `approvals.toml`, `ratification.toml`, `identity.toml`, `/docs/`, `AGENTS.md`, `CLAUDE.md` and the root `README.md`.

**RFD 0017 T5's paragraph** "Why nothing unowned can switch off his review of the rest" reads, from "It reads unowned text only as data": "It reads unowned text only as data: RFD front matter, the door registries and `registry/delegated.toml`. Since RFD 0034, `delegated.toml` decides approval for the `gate` RFDs that RFD 0033's DG2 does not keep his, and the check sees only its form (D6). What stops a wrong delegated acceptance by machine is this: every file that carries a grant, an allowlist entry, a gate's facts, deployment or approval of his stays owned, and D6 fails a delegated acceptance that changes another registry file. Beyond that, two reviewers, the merging session and his "no" at any time are the defence (RFD 0034 R3)." The rest of the paragraph stands. "A gate entry moves only with a gate RFD's acceptance, which needs his line (T2)" gains "or the controller's line, under RFD 0034".

**RFD 0022 S3** *(gate)*: "an RFD he approves admits a door" reads "an RFD he approves, or one the controller accepts under RFD 0034's D1 to D6, admits a door".

### Follow-ups

- **F1.** One pull request after acceptance, his review once. It does three things:
  - It teaches `rfd-check` D6, with tests (`ratify.rs`, `reserve.rs`, `meta.rs`).
  - It sets `controller_may_accept = true` under `[kinds.gate]` in `registry/ratification.toml` (RFD 0033, change 6 to RFD 0018).
  - It creates `registry/delegated.toml` empty, changes `CODEOWNERS` as T5 above says, gives `registry/identity.toml` `actions = "write"` once A3 is done, and corrects `AGENTS.md` and the template.

  Delegation starts when F1 merges (DG5). R1 starts at acceptance. A1 starts when A3 and F2 are done.
- **F2.** A pull request on `goldentooth/github-app-token`, which he reviews. It does two things:
  - it adds `"actions": "write"` to the ceiling, with a comment there quoting A2's forbidden list, since the service cannot enforce it;
  - it makes `gh-downdelving` count `workflow run` and `run rerun` per repository per UTC day, and refuse past A1's cap.
- **F3.** The controller's Claude Code `PreToolUse` hook in the masp project. It runs `meter.py --check` before every Agent or Workflow call, and refuses at exit 2. It is configuration on his machine, not a repository change. It is cited here once it is in place.
- **F4, his act, suggested.** `server` and `world` keep `LICENSE-CC0`, `UNLICENSE` and the licence statement in their `README.md` without an owner. Adding them to those repositories' `CODEOWNERS`, which are his, would make licensing machine-held there too.

## What this leaves open

RFD 0033's.

## Alternatives

RFD 0033's, and: *superseding RFDs 0017, 0014 and 0022 too.* Replacing their defaults by name changes less.

## Open questions

**For the project owner.** None open.

- **O1. The wait. Withdrawn.** It asked how long a delegated gate waits for you. Your words, whole: "Yeah, ideally I would only get involved when I actually *need* to be involved. Honestly, you can drop the 48-hour thing, I'm not going to wander through and read PRs. I'd just rather you all did whatever you felt made sense, and we retain some safeguards so that I can't be driven into the poorhouse by GitHub Actions, sued into oblivion, use all my token credits, etc." (session `1d0a153b-57d8-49a8-b6b6-771a404b3aa7`, 2026-12-15T00:54:40.370Z). There is no wait (D5).
- **O2. Tools. Answered.** Should the controller also be able to accept a `gate` RFD that adds a tool or a door? You picked "Everything but founding", whose text went further than tools (RFD 0033, "How to read this"). That is read as yes: D1.4, RFD 0033's widening of RFD 0028 PL1, and I17 above. Your approval of the pair would settle it.
