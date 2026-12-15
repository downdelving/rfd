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

1. *Two RFDs, one approval.* This RFD (`founding`) and RFD 0034 (`gate`, `rfd` #102) are one change. They are accepted together, by one acceptance pull request that carries both acceptance commits. So neither is in force alone, and you approve them with one review (RFD 0021 L1). This RFD holds the fixed ground (DG1 to DG6) and the changes to RFD 0018. RFD 0034 holds the working rules: D1 to D6, R1 to R3 and A1 to A3.
2. *Gates the controller accepts.* Only a `gate` RFD that **weakens no safeguard** and moves no gate fact. Each reviewer must say so in its own words on the pull request: "weakens no safeguard" and "needs him: no". If either reviewer says otherwise, or anyone doubts it, the RFD comes to you. The controller then accepts it, a separate session checks that acceptance and merges, and you are told on the pull request and in the daily batch. It waits up to 48 hours (O1) unless you say "go" earlier. Your "go" or "no" ends the wait. It counts only as your own GitHub review or comment, or your session words quoted whole and checked against the transcript. Nothing the controller does is recorded as yours.
3. *One review for what stays yours (R1).* Your one approving GitHub review on the acceptance commit is your approval. No session words come first, and no confirmation comes afterwards. **The trade:** until RFD 0014's switch, your GitHub login is readable on your machine. That the review is yours then rests on sessions' honesty alone, where today your confirmation in a session is a second act of yours.
4. *The App runs CI (A1 to A3).* The App gets Actions permission, so sessions can start, re-run and cancel workflows, for example `crash`. Every run on a cited commit counts, failures included. The App still cannot edit workflows, delete runs or logs, or set checks or statuses, and `.github/` stays yours. The grant is your act in GitHub's settings.
5. *What stays yours (DG2):*
   - founding RFDs;
   - any `gate` RFD that weakens a safeguard or moves a fact;
   - front doors, back doors and new tools (O2);
   - anything inside your reserve or doubted: money and the budget, anything outside the repositories and your machines, your identity, keys and porter, licensing, and the rules that guard all this;
   - anything that reduces review or your oversight;
   - any default that records an answer of yours;
   - anything anyone marks "needs him".
6. *Your backstop* is three things:
   - the wait, in which your "no" stops a delegated RFD;
   - the digest: one comment per acceptance, and a line in the daily batch;
   - every file that stays yours under `CODEOWNERS`: `approvals.toml`, `ratification.toml`, `identity.toml`, `allowlist.toml`, `front-doors.toml`, `roles.toml`, `gates.toml` and any future grant file, `.github/`, `tools/`, the owner record, `AGENTS.md`, and `server`'s deployment files.

   A delegated acceptance may change no registry file except `registry/delegated.toml`. So a fact cannot move without your review of a file you own. What a delegated RFD *says* is checked only by the sessions (RFD 0034 R3).
7. *What it costs, and saves, honestly.*
   - *Once:* your words, one review and a confirmation, for the pair (L1); one review of F1; the App settings, two clicks under A3; one review of F2 on `goldentooth/github-app-token`.
   - *Saved:* under R1, two acts (words and confirmation) on every RFD you keep. Under delegation, three acts on each delegated `gate` RFD.
   - *On the record of 10 to 15 December,* five `gate` RFDs: 0022 opened a front door; 0027 and 0032 added tools; 0030 narrowed a safeguard, the play sessions' launch line. So at the defaults none of those four would have been delegated. 0031 might have been: it restated a limit to what the server does, if both reviewers had judged that it weakens no safeguard. Most of the saving is R1's.
8. *Yours:* O1 and O2, in RFD 0034. A bare "Approved." leaves each at its default.

**Kind.** `founding`. It supersedes RFD 0018, which is `founding` (0018 proposal 8). RFD 0021 says that "the review alone as his approval, with the record written before he speaks" needs "a founding RFD superseding" 0018 ("What this leaves open"). What only a `gate` RFD may change is in RFD 0034, because RFD 0008's rule for kinds says "No kind outranks another" (as RFD 0025 found for RFD 0023). That covers:

- RFD 0008's second limit and I16's path for "yes to 6 only";
- RFD 0017's T2 and T5;
- RFD 0021's E1, E2 and L1;
- RFD 0014's N1 and N5.

**Together only.** The two are accepted by one acceptance pull request, from its own branch. It merges both RFD branches and carries an acceptance commit for each, with every approvals line both need: 0033 and 0018; 0034, 0021 and 0008. It is accepted under RFD 0021 L1, not R1, because R1 is not in force until it merges. A non-author checks five things before merging:

- the diff moves both RFDs to `accepted`;
- it sets RFDs 0018, 0021 and 0008 `superseded`;
- it adds all five lines;
- it has his one review on its head, and his confirmation;
- nothing else has changed.

GitHub's merge is atomic, so neither RFD can be accepted alone. If he vetoes either before that merge, neither is accepted. Each RFD's own branch carries only its text, so 0018's "One RFD per branch" holds. Moving several RFDs in one acceptance pull request is usual: RFD 0018's moved RFD 0002, and RFD 0030's moved RFD 0027. `rfd-check` needs no change for this, and F1 adds none.

**Marking.** `reserve = true`. Every `founding` RFD is marked (RFD 0017 T1). It also changes the approval rule and the escalation list, which are in the guard (V1.6).

**The gates (RFD 0008, I16).** Questions 1 to 5: no. No fact moves; the App's new permission writes no content and admits no one; front doors, back doors and tools stay his. Question 6: yes. His approval of each `gate` RFD, his session words and his confirmation, and N1's "nothing else ... actions in particular" all narrow, and that reduces his oversight. So this is escalated and needs his approval. RFD 0008's third limit stays whole: "Whatever the mark, a replacement that by its effect opens or widens a gate, weakens a safeguard or reduces the owner's oversight is escalated and needs him". Nothing delegated may do any of those (DG2).

**Supersedes RFD 0018, narrowly** (the precedent of RFD 0028 for RFD 0026). This RFD incorporates *RFD 0018's text as at commit `c403c6f`, `rfd/0018-autonomy/README.md`*, which is part of this RFD. That text governs as written, its fixed ground, J1 to J3 and his recorded answers included, except in six places:

1. In "The project owner", "Escalated, during and after", after "anything that opens a gate (design section 8; RFD 0008)", add: "except a `gate` RFD that the controller accepts under RFD 0034's D1 to D6. His approval of RFDs 0033 and 0034 answers that escalation, for that class only. Proposal 5's wait is RFD 0034's D5."
2. In "Recording approval", after "never on inference, silence or another agent's say-so", add: "On RFD 0034's R1 route, the acceptance commit carries `[human_approval]` before his review. It states only that the pull request merges with his approving review on its head. His approving review is then his approval, in his own act on GitHub."
3. In "After the founding period", after "never for founding, gate or marked RFDs", add: "A `gate` RFD accepted under RFD 0034's D1 to D6 rests on the controller's acceptance and on his approval of RFDs 0033 and 0034, never on his silence."
4. M6 reads: "**M6. Nothing new stands in for him here, but one.** This RFD builds no new reviewer of last resort. What leaves his review falls to review that exists, and to the controller's acceptance under RFD 0034's D1 to D6, which is never his word. Later RFDs may still add reviewer roles under proposal 4."
5. In "Veto", after "the pull request then does not merge", add: "A `gate` RFD the controller accepts merges only after RFD 0034's D5 wait. His veto stops it until then, and afterwards stands as for any RFD."
6. In "Ratification", after "always count `founding` and `gate` as marked, and are written into the check", add: "A `gate` RFD accepted under RFD 0034's D1 to D6 needs the controller's acceptance in place of his approval, as `registry/ratification.toml` says under `[kinds.gate]`. RFDs 0033 and 0034, not a `process` RFD, add that to the registry (RFD 0034, F1)."

From acceptance, a reference to RFD 0018 in an accepted RFD or in `AGENTS.md` reads as one to this RFD, and through it to RFD 0002. Until then this RFD names RFD 0018 in its text only. The acceptance pull request adds `supersedes = [18]` here, and sets RFD 0018 `superseded` with `superseded_by = 33`. F1 corrects `AGENTS.md`.

Sources, read on 2026-12-15:

- `AGENTS.md`;
- RFDs 0008, 0014, 0017, 0018, 0021, 0022, 0025, 0027, 0028 and 0030 to 0032;
- `rfd` #95 and its reviews, and round 1 of `rfd` #101 and #102 (both roles objected on both), read as data;
- `registry/`, `rfd-check`, and `.github/` on all three repositories;
- the scripts and service source of `goldentooth/github-app-token`, not its keys.

The scope, the pairing and the window are the controller's rulings of 2026-12-15, following round 1. They are the controller's, not his.

## How to read this

Each quotation of him is exact. Nothing else here is his.

**Settled, and not decided again.**

- In the controller's Claude Code session `1d0a153b-57d8-49a8-b6b6-771a404b3aa7`, at 2026-12-15T00:23:59.776Z, he wrote, whole: "Both approved. Can we accelerate this development loop? I'm still getting asked for reviews quite often - I think I would like to turn more of the development process over to you."
- In the same session, at 2026-12-15T00:26:32.442Z, the controller asked: "Which of these should I draft (as ONE founding RFD you approve once) to hand more of Downdelving over to me?" He picked three options whose labels the controller wrote: "Delegate bounded gates (Recommended)", "One touch per RFD you keep" and "Let the App run CI". He added: "Yeah, let's reduce the gate RFDs as far as possible." The labels are the controller's words, which he picked, not his own. This is a go-ahead to draft. It is not approval of this text, and it answers neither O1 nor O2.
- "What he meant on RFD 0014's O4", 2026-12-06: "04: Yes, my approval should be needed only for things inside my reserve. And I can approve those on GitHub; having a record there is less ambiguous."
- "Approval of RFD 0008, and two answers", O7: "My word is fine." It is recorded as: each further door or tool takes his recorded word each time. These RFDs leave that answer as it is.
- In session `cf9414df-3485-4c57-aeeb-ff2346113c99`, at 2026-12-12T19:01:12.040Z, he closed RFD 0029 with "Okay, yeah, let's close it." Its reviews had found that it saved almost nothing.

**What his words do not settle.** "reduce the gate RFDs" is read here as reducing his part in them, not their number. That reading is the controller's. "as far as possible" is bounded here by his reserve (RFD 0017 V1, V3), by G2, and by RFD 0008's third limit. "One founding RFD" was the controller's framing, and "Kind" says why it is two.

**Terms.** *The controller* is the project session that coordinates his working session: the session he talks to, recorded by its session id. *A delegated RFD* is a `gate` RFD accepted under RFD 0034's D1 to D6.

## Why

Every `gate` RFD waits for him: his words, one review and a confirmation (RFD 0021 L1). Five did from 10 to 15 December. He has asked to hand more over. His reserve, the gates that let anyone new in, and every safeguard stay his.

## Proposal

### The fixed ground

Only these six are fixed. Changing one takes a superseding `founding` RFD, with his approval. RFD 0034's working rules apply them, and may only narrow what they allow.

- **DG1. Never his.** The controller's acceptance is never recorded, cited or read as his approval, word, answer or silence. Its record says `by = "controller"`. Only a review or comment from the `ndouglas` account, or his words in a session, is his.
- **DG2. What stays his.** None of these is a delegated RFD, and each needs his approval as before:
  1. any `founding` RFD, and any RFD that changes or replaces text or a default of a founding RFD;
  2. any RFD that weakens a safeguard: one that removes, shortens, narrows, bypasses or makes optional any safeguard, in whole or in part, a cut-back included (RFD 0008, I16 question 6, second half, and its third limit);
  3. a `gate` RFD for which any of I16's questions 1 to 5 is yes: G2, every front door, every new means of opening a session, and every new tool or argument on any door;
  4. back doors (RFD 0011 K1, Z3);
  5. anything inside his reserve by effect (RFD 0017 V1), or doubted (V2). That includes:
     - money beyond model usage within his budget, and any change to the budget;
     - anything outside the project's repositories and his machines: an outside account, network reach, publishing or export (RFD 0025 K8.4), atproto, the PDS and the domain;
     - his identity, credentials and keys, and the porter's sign-in, pages and data;
     - licensing and the contribution terms;
     - the guard (V1.6), which includes RFDs 0033 and 0034, the approval rule, the marking, `CODEOWNERS`, `.github/` and the escalation list;
  6. any RFD that reduces review, his oversight, a back door's tracking, or the escalation list (RFD 0018, proposal 4);
  7. any change to a default that records an answer of his (RFD 0008, the five limits);
  8. any RFD for which a reviewer does not state on the pull request, in its own words, both that it weakens no safeguard and "needs him: no". The same goes for any RFD that the author, a reviewer, the controller or the merging session marks "needs him" at any time before merge.
- **DG3. Doubt goes to him, however split.** Anyone who doubts that RFD 0034's D1 holds, or that DG2 does not apply, escalates as today, and the RFD waits for him. DG2 is judged by effect, across delegated RFDs taken together, as RFD 0008's G1 and RFD 0017's V1 judge "however split". A blocking point stands until its reviewer resolves it. Author and reviewer still go to him if they cannot agree.
- **DG4. His veto stands.** He can veto any RFD at any time (RFD 0018, "Veto"). The wait in RFD 0034's D5 adds to that and narrows nothing.
- **DG5. The check first.** No RFD is accepted under D1 to D6 until `rfd-check` enforces D6 on `main` and the registry says so (RFD 0034, F1; RFD 0017 T4).
- **DG6. The App's ceiling.** The App never holds the `workflows`, `checks`, `statuses`, `administration`, `secrets` or `variables` permissions, and no session deletes a workflow run or its logs. `.github/` stays his on every repository.

## What this leaves open

- *The switch* (RFD 0014 N7). After it, R1's residual goes.
- *Tools by delegation* (O2). That would take a founding RFD widening RFD 0028 PL1, which this pair does not do.
- *A look back* over delegated RFDs, by a fresh dissenter, is left to a later `process` RFD. Meanwhile each merging session lists the delegated RFDs since the last one he approved (RFD 0034 D3).

## Alternatives

- **One founding RFD.** Not allowed: see "Kind".
- **Delegating gates that weaken a safeguard.** That would take a `gate` RFD superseding RFD 0008's third limit. It would also hand over the class where his judgement matters most, as RFD 0030 showed. Not done.
- **Merging first and reverting on his veto.** `accepted` leads only to `abandoned` or `superseded`, and a superseded RFD cannot return. So the wait comes before merge, as RFD 0018's proposal 5 already has it.
- **Two acceptance pull requests.** Whichever merged first would set RFD 0018 or 0021 `superseded` for good, with nothing to undo it if the other failed.

## Open questions

O1 and O2 are in RFD 0034, where the rules they change are. They apply to both RFDs.
