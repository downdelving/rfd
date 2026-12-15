+++
number = 33
title = "Fewer touches: gates the controller accepts, one review for the rest, and CI by the App"
state = "discussion"
kind = "founding"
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
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-15-rfd0033-dissenter-v8n3" }
+++

# Fewer touches: gates the controller accepts, one review for the rest, and CI by the App

## Decision

**In short, for the project owner:**

1. *Gates the controller accepts (D1 to D6).* A `gate` RFD that moves no gate fact, reaches nothing outside the world, keeps no new kind of record, spends within your budget and touches nothing on the list in item 4 no longer waits for you. Once both reviewers approve and its evidence shows nothing broken, the controller accepts it. A second session checks the acceptance independently, and merges it after a window. A delegated gate waits up to 48 hours (O1) unless you say "go" earlier. Your "go" or your "no", in a session or on GitHub, ends the window: "go" lets it merge, and "no" stops it, so it then needs you. You get one comment per acceptance and a line in the daily batch. After the window, your veto stands as it does today. Nothing the controller does is recorded as yours.
2. *One review for what stays yours (R1, R2).* For an RFD that still needs you, your one approving GitHub review on the acceptance commit is your approval. No session words first, and no confirmation in a session afterwards. If you answer a question, the answer is written in and you review once more.
3. *The App runs CI (A1 to A3).* You may give the App permission to start, re-run and cancel workflows. It still cannot edit them: `.github/` stays yours. It also stays without checks, statuses and administration. The grant is your act in GitHub's settings, with steps under A3. Sessions can then run `crash` on a commit themselves (RFD 0028, O11).
4. *What stays yours (DG2):* founding RFDs; a gate RFD that moves a gate fact (RFD 0008 G2), opens a front door, or touches a back door; anything inside your reserve, or doubted: money, the budget, anything outside the project's repositories and your machines, your identity, keys and porter, licensing and the terms, and the rules that guard all of this, this RFD and `.github/` included; any RFD that reduces review or your oversight; any default that records an answer of yours; and anything any reviewer, the controller or the merging session marks "needs him".
5. *What it costs, honestly.* Four acts of yours, once: approving this RFD, approving its companion (item 6), reviewing one follow-up pull request (F1), and the App settings (A3). Measured against 10 to 14 December: you approved four `gate` RFDs (0022, 0027, 0030, 0031). Under D1, three of them (0027, 0030, 0031) would not have come to you. 0022 opened a front door, so it would have. 0027 added a tool, so its registry entry would still have taken one review of yours unless you answer O3 (b) "yes". Each RFD that still comes to you saves your session words and your confirmation.
6. *Two RFDs, not one.* Parts of this change rules that only a `gate` RFD may replace (RFD 0008, "One rule for kinds"). Other parts change RFD 0018, which only a `founding` RFD may supersede (its proposal 8). No single RFD can do both. So the companion `gate` RFD 0034 (`rfd` #102) replaces the gate-marked rules by name, as this RFD states them. Each is accepted only with the other. See "Kind".
7. *Yours:* O1 to O3. A bare "Approved." leaves each at its default.

**Kind.** `founding`. It supersedes RFD 0018, which is `founding` (0018 proposal 8). RFD 0021 also says that "the review alone as his approval, with the record written before he speaks" needs "a founding RFD superseding" 0018 ("What this leaves open"). The rest of this change replaces *(gate)* defaults and fixed rules of `gate` RFDs:

- RFD 0017 T2 and T5 (both *(gate)*);
- RFD 0021 E1 and E2 ("Changing one takes a superseding `gate` RFD") and L1 *(gate)*;
- RFD 0014 N1 and N5 (both *(gate)*);
- RFD 0008 I17 *(gate)*.

RFD 0008's rule for kinds says "No kind outranks another", and RFD 0025 found that a `founding` RFD could not replace RFD 0023's *(gate)* U2. So those replacements are made by the **companion `gate` RFD, RFD 0034** (`rfd` #102). It supersedes RFD 0021 narrowly, as below. It replaces the rest by name, as RFD 0017 replaced RFD 0014's N5 and N6, and says nothing of its own. Its text is the list under "The companion `gate` RFD". This RFD is accepted only together with it, and it only together with this RFD. If either is vetoed or abandoned, so is the other. The controller first ruled for one founding RFD, then ruled for this pair (both rulings 2026-12-15).

**Marking.** `reserve = true`. Every `founding` RFD is marked (RFD 0017 T1). It also changes the approval rule and the escalation list, which are in the guard (V1.6).

**The gates (RFD 0008, I16).**

1. No. The App's new permission writes no content and lets no one new in. Workflows run only code that is already reviewed (`.github/` stays his).
2. No.
3. No. A front door, or a new means of opening a session, stays his (DG2).
4. No.
5. No fact moves. Fact 5 says an account does only what a door offers "on the terms he allowed". Under D1, a tool added to an admitted front door joins on terms he allowed once, for a class: by approving this RFD. RFD 0008 O7 named that choice: "he may allow a class of tools once". His recorded answer to O7, "My word is fine.", was recorded as "each further door or tool takes his recorded word each time". For D1's class of tools only, his approval of this RFD and its companion replaces that answer. This is said plainly because a recorded answer of his changes only with him.
6. Yes. Safeguards narrow: his approval of each `gate` RFD (RFD 0017 T2), his session words and confirmation (RFD 0021 E1, E2, L1), and RFD 0014 N1's "nothing else ... actions in particular". This is the "yes to 6 only" path, escalated. G2's exercise, adversarial review and way back are not required of it, because no fact moves. G2 itself is untouched: a gate RFD that moves a fact still needs him.

**Supersedes RFD 0018, narrowly** (the precedent of RFD 0028 for RFD 0026, and RFD 0030 for RFD 0027). This RFD does not read alongside RFD 0018. Its text and RFD 0018's would contradict each other, and RFD 0018 cannot be changed in part (its proposal 7). So this RFD incorporates *RFD 0018's text as at commit `c403c6f`, `rfd/0018-autonomy/README.md`*, which is part of this RFD. That text governs as written, its fixed ground, J1 to J3 and his recorded answers included, except in five places:

1. In "The project owner", "Escalated, during and after", after "anything that opens a gate (design section 8; RFD 0008)", add: "except a `gate` RFD that the controller accepts under RFD 0033's D1 to D6. His approval of RFD 0033 answers that escalation, for that class only. Proposal 5's wait is D5's window."
2. In "Recording approval", after "never on inference, silence or another agent's say-so", add: "On RFD 0033's R1 route, the acceptance commit carries `[human_approval]` before his review. It states only that the pull request merges with his approving review on its head, and nothing else. His approving review is then his approval in his own act on GitHub."
3. In "After the founding period", after "never for founding, gate or marked RFDs", add: "A `gate` RFD accepted under RFD 0033's D1 to D6 rests on the controller's acceptance and on his approval of RFD 0033, never on his silence."
4. M6 reads: "**M6. Nothing new stands in for him here, but one.** This RFD builds no new reviewer of last resort. What leaves his review falls to review that exists, and to the controller's acceptance under RFD 0033's D1 to D6, which is never his word. Later RFDs may still add reviewer roles under proposal 4."
5. In "Veto", after "the pull request then does not merge", add: "A `gate` RFD the controller accepts merges only after RFD 0033's D5 window. His veto stops it until then, and afterwards stands as for any RFD."

From acceptance, a reference to RFD 0018 in an accepted RFD or in `AGENTS.md` reads as one to this RFD, and through it to RFD 0002. Until then this RFD names RFD 0018 in its text only ("Supersession", `AGENTS.md`). The pull request that accepts it:

- adds `supersedes = [18]` here;
- sets RFD 0018 to `superseded`, with `superseded_by = 33`;
- adds his approvals lines for both (RFD 0017, T2.4);
- corrects `AGENTS.md`'s "Approval", "The project owner" and "Escalate", which then differ from this RFD.

This RFD's own questions are O1 to O3. RFD 0018's J1 to J3 keep their numbers and answers.

Sources, read on 2026-12-15: `AGENTS.md`; RFDs 0008 (G1, G2, the five limits, I15 to I17, O7), 0014 (H1, N1, N5 to N8), 0017, 0018, 0021, 0022 (S3, "Exception 5"), 0025 (K5, K8), 0027, 0028, 0030 and 0031; `rfd` #95 (RFD 0029, closed), with its four reviews and closing note, read as data; draft RFD 0032 (`rfd` #100, CH6); `registry/ratification.toml`, `approvals.toml` and `identity.toml`; `rfd-check` (`reserve.rs`, `ratify.rs`, `meta.rs`); `.github/` on `rfd`, `server` and `world`; and the scripts and service source of `goldentooth/github-app-token`, not its keys. The scope is the controller's ruling of 2026-12-15, which is the controller's, not his.

## How to read this

Each quotation of him is exact. Nothing else here is his.

**Settled, and not decided again.**

- In the controller's Claude Code session `1d0a153b-57d8-49a8-b6b6-771a404b3aa7`, at 2026-12-15T00:23:59.776Z, he wrote, whole: "Both approved. Can we accelerate this development loop? I'm still getting asked for reviews quite often - I think I would like to turn more of the development process over to you."
- In the same session, at 2026-12-15T00:26:32.442Z, the controller asked: "Which of these should I draft (as ONE founding RFD you approve once) to hand more of Downdelving over to me?" He picked three options whose labels the controller wrote: "Delegate bounded gates (Recommended)", "One touch per RFD you keep" and "Let the App run CI". He added: "Yeah, let's reduce the gate RFDs as far as possible." The labels are the controller's words, which he picked, not his own words. This is a go-ahead to draft. It is not his approval of this text, and it answers none of O1 to O3.
- "What he meant on RFD 0014's O4", 2026-12-06: "04: Yes, my approval should be needed only for things inside my reserve. And I can approve those on GitHub; having a record there is less ambiguous."
- "Approval of RFD 0008, and two answers", O7: "My word is fine."
- In session `cf9414df-3485-4c57-aeeb-ff2346113c99`, at 2026-12-12T19:01:12.040Z, he closed RFD 0029 with "Okay, yeah, let's close it." Its reviews found that it saved almost nothing.

**What his words do not settle.** "reduce the gate RFDs" is read here as reducing his part in them, not their number. That is the controller's reading. "as far as possible" is bounded here by his reserve (RFD 0017 V1, V3) and by G2. Where to draw the line is this RFD's proposal, which his approval would settle, and his O4 words point the same way. The ruling that this be one RFD was the controller's. "Kind" says why it is two.

**Terms.** *The controller* is the project session that coordinates his working session: the session he talks to, recorded by its session id. *A delegated RFD* is a `gate` RFD accepted under D1 to D6.

## Why

Every `gate` RFD waits for him: his words, one review and a confirmation (RFD 0021 L1). From 10 to 14 December that happened four times, for RFDs 0022, 0027, 0030 and 0031, and a fifth, RFD 0032, is in review. Most such RFDs adjust a limit, a launch line or a tool inside the world, after two reviews and an attack run. He has asked to hand more of this over. His reserve, and the gates that let anyone new in, stay his.

## Proposal

### The fixed ground

Only these six are fixed. Changing one takes a superseding `founding` RFD, with his approval.

- **DG1. Never his.** The controller's acceptance is never recorded, cited or read as his approval, word, answer or silence. Its record says `by = "controller"`. Only a review or comment from the `ndouglas` account, or his words in a session, is his.
- **DG2. What stays his.** None of these is a delegated RFD, and each needs his approval as before:
  1. any `founding` RFD, and any RFD that changes or replaces text or a default of a founding RFD;
  2. a `gate` RFD for which any of RFD 0008 I16's questions 1 to 5 is yes, except a tool added to an admitted front door under D1.4; so every RFD under G2, every new front door and every new means of opening a session stays his;
  3. back doors: a new one, or a new tool, argument or route for one (RFD 0011 K1, Z3);
  4. anything inside his reserve by effect (RFD 0017 V1), or doubted (V2). That includes money beyond model usage within his budget, and any change to the budget. It includes anything outside the project's repositories and his machines: an outside account, network reach, publishing or export (RFD 0025 K8.4), atproto, the PDS and the domain. It also includes his identity, credentials and keys, and the porter's sign-in, pages and data; licensing and the contribution terms; and the guard (V1.6), which includes this RFD, the approval rule, the marking, `CODEOWNERS`, `.github/` and the escalation list;
  5. any RFD that reduces review, his oversight, a back door's tracking, or the escalation list (RFD 0018, proposal 4);
  6. any change to a default that records an answer of his (RFD 0008, the five limits);
  7. any RFD that the author, a reviewer, the controller or the merging session marks "needs him", on the pull request, at any time before merge.
- **DG3. Doubt goes to him.** Anyone who doubts that D1 holds, or that DG2 does not apply, escalates as today, and the RFD waits for him. A reviewer can always escalate. A blocking point stands until its reviewer resolves it. Author and reviewer still go to him if they cannot agree.
- **DG4. His veto stands.** He can veto any RFD at any time (RFD 0018, "Veto"). The window in D5 adds to that and narrows nothing.
- **DG5. The check first.** No RFD is accepted under D1 to D6 until `rfd-check` enforces D3's record (F1) on `main` (RFD 0017 T4).
- **DG6. The App's ceiling.** The App never holds the `workflows`, `checks`, `statuses`, `administration`, `secrets` or `variables` permissions. `.github/` stays his on every repository.

### 1. Gates the controller accepts

**D1. Which `gate` RFDs** *(gate)*. All of these hold, at the head that merges:

1. *Reviewed.* Every reviewer role the registry names for `gate` has approved, each review posted in full, and no blocking point stands.
2. *Evidence.* Every evidence step that the RFD, or an accepted RFD it relies on, requires has run on the code put up for acceptance. Examples are a rehearsal, crash runs and attacks such as RFD 0027's S7 or 0032's CH6. Every finding is posted. None is BROKEN, or the equivalent ("breach", "failed", "not run"). Every WEAK point is stated in the RFD's Decision.
3. *Inside the world only.* It widens nothing outside the world (RFD 0025 K8.4): no outside account, no network reach, no publishing, no export.
4. *Tools.* A tool added to a front door already admitted counts only if the RFD names it under RFD 0022 S3. Everything an accepted RFD requires before such a tool is *put to him* must hold here as if it were put to him. That includes RFD 0028 PL1's conditions, the runs PL3 names and the citation. A tool added to a back door is never covered (DG2.3).
5. *No new kind of kept record.* It keeps no kind of record that the door's admitted tools, or RFD 0026's "What is risked", do not already keep (PL1's first condition). Otherwise it stays his, unless O3 is answered yes.
6. *Money.* `meter.py --check` exits 0 when the controller accepts. The RFD's own stated spend fits what is left of the budget. It commits no money to anything but model usage.
7. *Not on DG2's list.* Each item is answered in the controller's acceptance comment (D3).

**D2. What the controller does not do** *(process)*. It does not accept an RFD it authored or reviewed, or one whose text it ruled on beyond scope and routine points, unless it says so in the acceptance comment. In that case, the merging session (D3.4) judges whether the ruling decided anything DG2 keeps his. If it doubts, the RFD goes to him.

**D3. How** *(gate)*.

1. The text is final at a commit P. Both reviews are recorded and approve. The evidence is posted.
2. *The acceptance comment.* The controller posts it with its session header. It goes through D1.1 to D1.7 one by one, linking each review, evidence report, meter result and I16 answer. It ends: "This is the controller's acceptance under RFD 0033. It is not the project owner's approval."
3. *The acceptance commit* A, on P, changes only these:
   - `state = "accepted"`;
   - this table, in place of `[human_approval]`:

     ```toml
     [controller_acceptance]
     by = "controller"
     session = "<the controller's session id>"
     where = "<link to the acceptance comment>, on the text as at commit <P>"
     date = "<UTC date>"
     window_ends = "<UTC time>"
     ```
   - a line in `registry/delegated.toml` naming the RFD and P:

     ```toml
     [[acceptance]]
     rfd = <n>
     commit = "<P>"
     by = "controller"
     ```
   - for supersession, the superseded RFD's `state` and `superseded_by`, with a line for it in the same file. That is allowed only if it is a `gate` RFD and DG2.1 and DG2.6 allow it.

   A delegated RFD touches no owned path. If its acceptance needs one, such as `registry/front-doors.toml` while O3 stands at no, that change goes in its own pull request, which he reviews as now.
4. *The merging session* is fresh. It is not an author, a reviewer or the controller. It checks D1 against the pull request for itself, not from the comment. It also checks that A changes only what step 3 lists and that P is an ancestor of the head, and it posts its result with its session header. Once D5's window has ended (at 48 hours, or on his "go") with no word of his against the RFD, and no point under DG2.7 or DG3 stands, it merges with a merge commit. The commit's message cites both comments.
5. *Correction and leaving* of a delegated RFD follow RFD 0017 T2.4, with a line in `registry/delegated.toml` in place of his line. That holds only while the move is not DG2's. Otherwise it is his.

**D4. Telling him** *(process)*. When A is pushed, the controller posts on the pull request a comment addressed to him (`ndouglas`). It says, in at most five lines, what the RFD does, every WEAK point, and when the window ends. The same goes in the next daily batch, as one line.

**D5. The window** *(gate)*. A delegated gate waits up to 48 hours from D4's comment (O1), unless he says "go" earlier. His "go" or his "no", in a session or on GitHub, ends the window. His "go" is quoted on the pull request with where and when, and it lets the merging session merge at once. It is his word to end the wait, not his approval of the RFD. Until the window ends the pull request does not merge, and nothing anywhere relies on the RFD. If he says "no", or anything else against it, in that time, on the pull request or in a session, nothing merges, and the RFD then needs him as any `gate` RFD does. Quoting his word starts that; the veto holds meanwhile (`AGENTS.md`, "How he gives it"). A delegated RFD's acceptance rests on D3 and on his approval of this RFD, not on his silence in the window.

**D6. The check** *(gate)*, in F1. For a `gate` RFD whose `supersedes`, at base or head, names no `founding` RFD, `rfd-check` accepts `[controller_acceptance]` with a line added to `registry/delegated.toml` in the pull request's own diff in place of `[human_approval]` and a line in `approvals.toml`. It fails on any of these:

- `[controller_acceptance]` on any other kind, or beside `[human_approval]`;
- `by` other than `"controller"`;
- a `delegated.toml` line naming an RFD that needs a line of his for any reason other than its being a `gate` RFD;
- a `window_ends` less than D5's window after `date`.

Today the check refuses the table as an unknown field, so nothing can be accepted this way before F1.

### 2. One review for what stays his

**R1. The route** *(gate)*. For an RFD that needs his approval, beside RFD 0021 L1, which stays allowed:

1. The text is final at P, both reviews are recorded, and no blocking point stands. The author puts it to him on the pull request and in the daily batch: what it does, P, and each question with its default.
2. If he answers anything, wherever he says it, his review's body included, the answer is written in at P′ and he is shown the diff. Session words go into the owner record in A, as L1 step 4 has it. With no answers, P′ is P.
3. The author merges `main` in. The acceptance commit A, on P′, changes only `state`, `[human_approval]` (R2), the approvals line naming P′, any supersession bookkeeping, and any owner-record section step 2 needs.
4. He gives one approving review on the head. That review is his approval. No session words before it and no confirmation after it are needed.
5. A non-author checks five things:
   - the review is from `ndouglas`, with state `APPROVED`, on the head commit;
   - it is his latest review on the pull request, and no later comment of his objects;
   - P′ is an ancestor of the head;
   - the RFD file and the line are unchanged since A;
   - anything else since A came only from merging `main`.

   It then merges with a merge commit whose message gives the review's link and time.

If `main` moves after his review, the branch takes it by merge, never rebase, and he reviews the new head. That review is again his approval.

**R2. The record** *(gate)*. Written in A before his review, it states only what has happened, and the condition GitHub sets on merging:

```toml
[human_approval]
by = "ndouglas"
where = "His approving review on the head of pull request #<N>, on the text as at commit <P′> (RFD 0033, R1). Written in the acceptance commit before that review: the pull request merges only with it, because registry/approvals.toml is his under CODEOWNERS and the ruleset dismisses stale approvals. The merge commit gives the review's link and time."
date = "<the date A is written>"
```

**R3. What rests on honesty** *(process)*. Until RFD 0014's switch (N7), his credentials stay readable on his machine. His confirmation in a session was a second act of his against a session approving in his name. Without it, that a review from `ndouglas` is his rests on H1's practice alone: sessions use `gh-downdelving`, never his login. A session that used his login to review would break H1. His approving this RFD accepts that.

### 3. The App runs CI

**A1. Allowed** *(gate)*. Replaces RFD 0014 N1's "nothing else, administration, checks, statuses and actions in particular" with: "and, from RFD 0033, read and write Actions; nothing else, administration, checks, statuses and workflows in particular". In N5, "the App cannot set checks or statuses or start workflows" reads "the App cannot set checks or statuses, and starts or re-runs workflows only under RFD 0033 A1 and A2". Through `gh-downdelving`, on `rfd`, `server` and `world`, a session may:

- dispatch a workflow that has a `workflow_dispatch` trigger, on a commit of a pull request or of `main` (for example `crash` on `server`);
- re-run a run, or its failed jobs;
- cancel a run that a newer push or run has replaced.

A re-run of a required check is stated in a pull request comment, with the reason.

**A2. Forbidden** *(gate)*. The Actions permission allows more than A1. Sessions do none of these, and a session that does one tells him:

- enable or disable a workflow;
- delete a run, log, artifact or cache;
- approve a workflow run for a pull request from a fork;
- change any Actions setting, secret, variable, environment or runner;
- dispatch a workflow that contains a required check, since a dispatched run reports under that check's name on the ref's head commit, from a different event. Today none of `rfd`'s, `server`'s or `world`'s required checks has a `workflow_dispatch` trigger.

DG6 holds. `.github/` stays his under `CODEOWNERS`, and the App cannot push changes to workflow files without the `workflows` permission. The App only runs workflows as he wrote them.

**A3. His steps.**

1. On GitHub, open the organisation `downdelving` → Settings → Developer settings → GitHub Apps → Downdelving → Permissions & events. Under Repository permissions, set **Actions** to **Read and write**. Leave everything else as it is: Workflows, Checks, Commit statuses and Administration stay at No access. Save.
2. Organisation settings → GitHub Apps → Downdelving (installed) → accept the new permission request.
3. Review the pull request on `goldentooth/github-app-token` that adds `"actions": "write"` to the token service's ceiling, and its deployment.

To undo: set Actions back to No access. On public repositories, GitHub-hosted runners cost nothing. If a repository became private, minutes could cost money, which is his (V1.1).

### Follow-ups

- **F1. One pull request, his review once.** It does four things:
  - it teaches `rfd-check` D6, with tests (`ratify.rs`, `reserve.rs`, `meta.rs`), and creates `registry/delegated.toml`, empty;
  - `CODEOWNERS` releases `/registry/delegated.toml` (T5, by the companion);
  - `registry/identity.toml` gains `actions = "write"`, once A3 is done;
  - `AGENTS.md` and the template gain D3, R1 and A1 to A2.

  Code comes here, not in the acceptance commit, which under L1 and R1 changes only the record.
- **F2.** The token service's ceiling (A3 step 3).

Delegation starts when F1 merges (DG5). R1 starts at acceptance: `rfd-check` needs no change for it, since L1's record shape already passes. A1 starts when A3 is done.

### The companion `gate` RFD: RFD 0034 (`rfd` #102)

Its whole proposal is the following, each by name:

1. It supersedes RFD 0021 narrowly, incorporating its text as at `1a74bca`, except for three changes:
   - E1 adds "or, on RFD 0033's R1 route, in the acceptance commit, stating only R2's condition";
   - E2 reads "... with his approving review on the head that merges, carrying the record, and, on L1's route, his confirmation of it in a session";
   - L1 gains R1 beside it.
2. It replaces RFD 0017 T2 by adding: "except that a `gate` RFD accepted under RFD 0033 D1 to D6 needs the controller's acceptance instead, and the lines T2.3 to T2.5 ask for it go to `registry/delegated.toml`".
3. It replaces RFD 0017 T5's list by releasing `/registry/delegated.toml`, and, if O3 is yes, `/registry/front-doors.toml`.
4. It replaces RFD 0014 N1 and N5 as A1 says.
5. It replaces RFD 0008 I17's "a back door or a door's tool waits instead for his recorded word" for D1.4's class of tools, which wait instead for D3.
6. It adopts D1, D3, D5, D6, R1, R2, A1 and A2 as its own *(gate)* defaults.

Its kind is `gate`, its marking `reserve = true`, and I16 question 6 is yes. It needs two reviews and his approval.

## What this leaves open

- *The switch* (RFD 0014 N7). After it, R3's residual goes.
- *Whether delegation reaches anything in DG2.* Only a founding RFD with his approval can do that.
- *Who checks the controller over time.* D3.4's merging session checks each acceptance. A periodic look back over delegated RFDs, by a fresh dissenter, is left to a later `process` RFD.
- *What 0029 tried:* `CODEOWNERS` narrowing beyond `registry/delegated.toml` and O3. Not reopened.
- *RFD 0032,* accepted with his approval (`rfd` #100). It was not a delegated RFD.

## Alternatives

- **One founding RFD, as ruled.** Not allowed: see "Kind". A `gate` RFD alone cannot supersede RFD 0018, and a `founding` RFD alone cannot replace *(gate)* defaults.
- **Merging first and reverting on his veto,** as the controller first put it. The controller has since ruled for the window before merge (2026-12-15). A merged acceptance cannot simply be undone: `accepted` returns only to `abandoned` or `superseded`, and a superseded RFD cannot return to `accepted`. So the window runs before merge, as RFD 0018's proposal 5 already has a wait run before merge. Nothing relies on the RFD in the window either way, so the delay is the same.
- **A new kind, `bounded-gate`, needing no approval.** The (gate) defaults it would replace can be replaced only by a `gate` RFD naming them.
- **Delegating `gate` RFDs that move a fact.** G2 is RFD 0008's fixed ground ("does not merge until he approves it in his own recorded words"). That would take a `gate` RFD superseding RFD 0008, and it would hand over who gets in.
- **The App sets statuses itself,** to report crash runs. A status could then stand in for a required check. DG6 keeps that off.

## Open questions

**For the project owner.** A bare "Approved." leaves each at its default and answers none of them. An answer before your approval is written in. After it, a change needs a superseding RFD.

- **O1. The window (D5).** How long after the controller tells you does a delegated RFD wait before merging? *Default:* 48 hours.
- **O2. Tools on a front door (D1.4).** May the controller accept a `gate` RFD that adds a tool to a front door already admitted, as D1.4 has it? *Default:* yes, as drafted. *A "no"* keeps every new tool yours (RFD 0008 I17, your O7 answer as recorded), and D1 then covers only RFDs that add no tool.
- **O3. New kinds of record, and the door registry.** Two parts:
  - (a) May the controller also accept a `gate` RFD whose tool keeps a new kind of record, once its own kill and LazyFS tests pass on the commit (RFD 0028 PL1)? *Default:* no. Those stay yours.
  - (b) Should `registry/front-doors.toml` leave your code-owner review, as your RFD 0017 U1 answer released the back-door registry? *Default:* no. A delegated tool's registry line then still takes one review of yours.
