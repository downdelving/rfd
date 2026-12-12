+++
number = 29
title = "What stays his under CODEOWNERS, and one approval per RFD"
state = "discussion"
kind = "gate"
reserve = true
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-12-codeowners-author" },
]

[[reviews]]
role = "generalist"
verdict = "object"
date = "2026-12-12"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-12-rfd0029-generalist-7q2k" }

[[reviews]]
role = "dissenter"
verdict = "object"
date = "2026-12-12"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-12-rfd0029-dissenter-k7w2" }
+++

# What stays his under CODEOWNERS, and one approval per RFD

## Decision

**In short, for the project owner:**

1. *What this is.* Option 3, which you picked, with option 1 added, as you said ("Yeah, let's do B.").
2. *What stays yours (P1).* Anything that decides what CI checks or what gets deployed; `CODEOWNERS` and the rulesets; every record of your words or approvals; text that states a rule binding you or your reserve; and, on `rfd`, any new path until a line releases it. Everything else is reviewed and merged by sessions (P2).
3. *One approval per RFD (P6).* You approve the final text P′ with one review and confirm it in a session. That also covers the acceptance commit A, if A changes only the bookkeeping and leaves the text byte-identical. Today you review again on A.
4. *What it cuts, honestly.* Under option 1, one GitHub review per RFD that needs you, once F4 to F6 are built. Under option 3, your reviews of `AGENTS.md`'s practice and gates sections (P3), which is where most of the `AGENTS.md` updates you review land (#91, #92). **It does not cut** your approval of each RFD that needs you, your review of the owner record, or your review of `rfd-check` and the Cargo files. RFD 0021 kept the tooling yours, because unreviewed checker code would run on your machine while your credentials are readable there. On `server` and `world` nothing changes: their `CODEOWNERS` already list only CI and deployment paths.
5. *The new risks.* Under option 3, a change that a session merges and you never see. Under option 1, an acceptance commit merged without your eyes on it. P4 and P6 say what bounds each.
6. *Cost.* No money. One approval and one answer (W2). Six follow-ups (P5), each yours to review. Two you do yourself: the workflow (F5) and the ruleset (F6).

**Kind.** `gate`, though the brief first asked for `founding`. P6 changes RFD 0021's E2, a fixed rule that changes only by "a superseding `gate` RFD with his approval". P1 replaces RFD 0017's T5, a *(gate)* default. RFD 0008's rule for kinds gives that to a `gate` RFD. No founding text changes. RFD 0018's J3 asked him about T5's paths, and `AGENTS.md` places a narrowing of T5 in RFD 0017 ("narrowing T5's paths (J3) changes RFD 0017"), as RFD 0021 did as a `gate` RFD.

**Marking.** `reserve = true`. Every `gate` RFD is marked (RFD 0017, T1). It also narrows his review and changes how his approval is recorded, which are in the guard (V1.6; V5; RFD 0018, M4).

**Gates.** Under RFD 0008's I16, questions 1 to 5 are no. Question 6 is yes, because a safeguard narrows: his review, and dismissal of stale approvals. The "yes to 6 only" path applies, as it did for RFDs 0017, 0020 and 0021: escalated, his approval, no G2 exercise. No fact moves.

**What it changes, by name.**

- *It supersedes RFD 0021,* narrowly, as RFD 0028 did 0026. This RFD incorporates RFD 0021's text as at commit `1a74bca`, `rfd/0021-fewer-reviews/README.md`. That text governs as written except E2 and L1, which read as P6 gives them. From acceptance, a reference to RFD 0021 reads as one to this RFD. Until then it names 0021 in its text only (`AGENTS.md`, "Supersession").
- *It changes RFD 0017's T5,* read through P1 with the releases P3 and P5 name, without superseding 0017, whose fixed ground V1 to V6 it leaves untouched. T6 stands, and P1 states the principle T6 already follows.
- *It answers RFD 0018's J3,* on his approval.
- *It changes RFD 0014's N6* in one respect: the check may read reviews (F4).

Unchanged: RFD 0020's S2 (every `Cargo.toml` on `server` stays his under P1(a)), RFD 0021's E1 and E3 to E5 and L2 to L7, and RFD 0023's U8 deployment files (his under P1(a)).

**Before it is put to him.** His words below go into the owner record by their own reviewed pull request (RFD 0021, E3).

Sources, read 2026-12-12: `AGENTS.md`; RFDs 0008, 0014 (N5 to N7), 0017, 0018 (M4, J3), 0020 (S2, S7), 0021, 0023 (U8), 0028; the `CODEOWNERS` files and `main` rulesets of `rfd`, `server` and `world`.

## How to read this

Each quotation of him is exact; nothing else here is his. All are from the working session `cf9414df-3485-4c57-aeeb-ff2346113c99`, 2026-12-12.

- The controller put three options to him. Option 1: "**One approval per RFD (my recommendation).** Your approval of the proposal would also cover the acceptance commit, as long as that commit changes only bookkeeping: the state, the approval record and the quote of your words. `rfd-check` would check that mechanically, so it wouldn't rest on my word. This halves the RFD asks." Option 3: "**Fewer files you own (optional, larger).** CODEOWNERS would keep only what's truly yours: the founding rules and the sections about you. Routine code would then be merged by an agent that didn't write it, after review and CI." His reply, whole, at 2026-12-12T02:12:10.381Z: "yeah, let's do #3."
- After a first draft, the controller asked: "A. Continue 0029 with W1 set to yes. B. Also add option 1 (one approval per RFD). C. Drop it. My recommendation is B." His reply, whole, at 2026-12-12T14:48:54.933Z: "Yeah, let's do B."

**What his words do not settle.** They ask for a draft and approve nothing in it. That B means A plus option 1, so W1 is yes, is the controller's reading, not his words; his approval of this RFD would settle it. P1's wording, F4's design, and every default are this RFD's. Option 2 (batching asks) he did not pick.

## Why

He spends most of his attention on approvals. Today `rfd` is his by default (`*`). Its releases grew one path at a time (T5, his U1 answer, RFD 0021's L2), with no stated rule, so practice text reaches him as often as the rules on him do. Each RFD that needs him also takes two acts on GitHub-visible text: his approval of P′, then his review of A, which adds only bookkeeping.

## Proposal

### What stays his

**P1. What stays his** *(gate)*. On every repository, a path is his to review if a change to it could do any of these:

- **(a)** decide what a required check runs or how, or what is built or deployed. That means workflows, the checker's code, and build and toolchain files. It also means the files checks read to decide (`Cargo.toml`, `Cargo.lock` where no check guards it, `deny.toml`, lint configs), and deployment files and scripts.
- **(b)** decide who must review what: `CODEOWNERS`, and the rulesets, which are settings only he changes.
- **(c)** record his words, approvals or answers. That means the owner record, the design document, `registry/approvals.toml` and `registry/ratification.toml`, and the registries that quote him or name his DID (`allowlist.toml`, `identity.toml`).
- **(d)** state a rule binding him or his reserve that no check holds. That means files beside an RFD's `README.md` (`terms-1.md`; RFD 0005's `hearings.md`), the root `README.md` and the licence files, and every sentence of `AGENTS.md` on him, his approval and veto, the reserve, escalation, identity, the budget or the terms.
- **(e)** on `rfd`, be a new path. It stays his until a reviewed line releases it (V2: doubt means inside).

These stay released, by T5's own reasons or by his recorded word:

- each RFD's `README.md`, which the check holds under T2, so founding text still needs his line;
- `/hearings/`, `/template/` and `/court/`;
- `registry/back-doors.toml` and, once they exist, `roles.toml` and `gates.toml` (his U1 answer);
- `docs/owner-words-unreviewed.md` (RFD 0021, L2).

`registry/front-doors.toml` stays his under (a). Anyone who doubts whether a path meets (a) to (d) keeps it his.

**P2. Everything else** *(process)*. A pull request that touches only released paths merges once three things hold:

- a fresh session that wrote none of it has reviewed it, with its session header, asking RFD 0017's V1 and RFD 0008's I16, and escalating in doubt;
- the required checks pass;
- a session that did not author it merges it.

`Gates:` and `Terms: 1` lines stay as now. RFDs still move through `AGENTS.md`'s lifecycle and the registry.

**P3. Splitting `AGENTS.md`** *(process)*. `CODEOWNERS` works per file, so F1 moves sections into a new root file, `PRACTICE.md`. It moves only text, with no change of meaning. The sections are "Propose an RFD", "Lifecycle", "Review", "Writing world content" and "Working practices". By his answer to W1, "The gates" and "The other repositories" move too.

Every sentence of those sections that says when he is needed stays in `AGENTS.md`. Examples: a gate change waiting for his word, the escalated wait, the approval rule under Supersession, and the registry deciding his approval. `AGENTS.md` opens by saying: read `PRACTICE.md` with this file; where they differ, this file and accepted RFDs win; a sentence in `PRACTICE.md` that states a rule from P1(d) is void and escalated. `CLAUDE.md` stays a link to `AGENTS.md`.

**P4. The risk under option 3, and what bounds it.** A change he never saw, merged by sessions. Five things bound it:

1. It reaches only paths that decide no check or deployment, record nothing of his, and bind nothing of his (P1).
2. No pull request releases itself, because `CODEOWNERS` is read from the base branch and is his.
3. The required checks are pinned to GitHub Actions, where the App cannot set statuses (RFD 0014, N1).
4. Owned text and accepted RFDs win over `PRACTICE.md`. A misstated gate fact there cannot open a gate: the gate RFD governs, and I16 is asked of every change.
5. History is public, and his veto and a revert stand at any time.

What rests on honesty: the rulesets require no approving review for unowned paths, and every session pushes as `downdelving[bot]`. So "fresh" and "non-author" are convention, as for every session-merged change today (RFD 0014, N7).

### One approval per RFD

**P6. E2 and L1, as they read in the RFD 0021 text this RFD incorporates** *(gate)*.

- **E2** reads: "An RFD needing his approval is accepted only with his approving review either on the head that merges, carrying the record, or on P′ under L1 step 3, where the head adds only L1 step 4's bookkeeping. In both cases he confirms the review in a session. Dismissal of stale approvals on push stays on until `rfd-check` enforces L1 step 4 against his latest review (F4) as a required check."
- **L1 step 3** reads: "*His approval:* an approving review from the ndouglas account on head P′, and his own words in a session approving P′ and confirming that review. With answers, as before."
- **L1 step 4** adds: "A leaves every file of P′ byte-identical except these four: the RFD's `state` line, set to `accepted`; its `[human_approval]` table; one added line in `registry/approvals.toml` naming this RFD and P′; and one added owner-record section quoting his words whole. A merge of `main` with no conflict, which leaves the pull request's own change otherwise identical, is allowed. Anything else in A or after it falls back to the full route, and he reviews the head again. Examples: supersession bookkeeping, as in RFD 0028's acceptance, a conflicted merge, or any other edit."
- **L1 step 5** reads: "None, on this route; his step 3 review covers A."
- **L1 step 6** adds: "The merger checks that his review is on P′; that P′ is an ancestor of the head; and that every change after P′ meets step 4. It records in the merge commit: 'His review on P′ <link, time> covers acceptance commit A under RFD 0029 P6; checked by <session>: A changes only state, [human_approval], the approvals line and the owner-record section.' Until F4 is a required check, that check and note are the only enforcement."
- **`[human_approval]`'s `where`** ends: "...on the text as at commit <P′>, by his approving review on P′ <link>, confirmed by him in a session; recorded by the acceptance commit of pull request #N, which changes only bookkeeping (RFD 0029, P6)."

**Why it needs building.** A touches owned files, the approvals line and the owner record. While stale approvals are dismissed on push, A dismisses his P′ review, and GitHub then blocks the merge until he reviews again. So the reduced route needs the ruleset's dismissal turned off. On its own, that would let any later push to any owned path, in any pull request, keep an old approval of his. F4 closes that gap.

**The risk under option 1, and what bounds it.** A merges without his eyes on it. Three things bound it:

1. A is limited to four mechanical edits, the text he approved is byte-identical, and anything more falls back to his review.
2. Once F4 is required, the check fails any pull request whose change to owned paths, after his latest approving review, is anything but those four edits for one RFD. That restores, by machine, what dismissal did.
3. The merge note names who checked.

Still on honesty: the record's wording, like all of A, is written by a session, and before the switch anyone with his credentials could review as him, as today.

### Follow-ups

**P5. Follow-ups, in order, after acceptance.** Each is his to review:

- **F1** (`rfd`): the `AGENTS.md` split (P3). It also updates "Approval" and "One review" to P6, and the code-owner bullet to cite this RFD.
- **F2** (`rfd`): `CODEOWNERS` states P1 in its header and releases `/PRACTICE.md` and `/.gitignore`. After F1.
- **F3** (`server`, `world`): `CODEOWNERS` header comments cite this RFD. Comments only, and optional.
- **F4** (`rfd`, `tools/`): `rfd-check` reads the pull request's reviews. It takes the commit of the latest approving review from a code owner of each owned path changed. It fails unless the pull request's own change to owned paths is the same at that commit and at the head, or differs only by P6's step 4 edits for one RFD, with that commit an ancestor of the head. It comes with tests, including a non-bookkeeping push after approval, which must fail.
- **F5** (his, since the App cannot change workflows): `check.yml` reruns on `pull_request_review` and grants `pull-requests: read`.
- **F6** (his, in settings): once F4 and F5 are on `main` and exercised, he turns off "dismiss stale approvals on push" in `rfd`'s `main` ruleset.

## What this leaves open

- Whether `server` and `world` should own new paths by default as `rfd` does (T6 leaves them not).
- Option 2, batching asks.
- Releasing the tooling, which RFD 0021 withdrew.

## Alternatives

- *Release `tools/` and the Cargo files.* That is the "routine code" option 3 names. On `rfd`, though, the code is the checker. RFD 0021 withdrew that release under RFD 0014's H1.
- *Release `AGENTS.md` whole.* It carries the escalation list and the rules on him (RFD 0014, N5; V1.6).
- *Option 1 with dismissal left on.* That cannot work: A touches owned files, so GitHub needs his review on A.
- *Turning dismissal off with no check (F4).* His old approval would then survive any later push to an owned path. W2 asks about this.
- *Supersede RFD 0017.* That would carry the fixed ground V1 to V6 for a change to one default.

## Open questions

**For the project owner.** A bare "Approved." answers neither W1 nor W2. W2 then stands at its default.

- **W1. The gates sections of `AGENTS.md`.** *Answered yes,* by the controller's reading of "Yeah, let's do B." (see "How to read this"). P3 moves them.
- **W2. When the one-approval route starts.** Does it apply before F4 is a required check, or only after? *Default: only after.* Before F4, the route needs dismissal turned off with nothing to catch a later push to any owned path, in any pull request. The merger's check would cover only acceptance pull requests. Until F4, each RFD takes the full L1 route, with your review on A. "Before" would save the review sooner, at that cost.
