+++
number = 29
title = "What stays his under CODEOWNERS: a principle for RFD 0017's T5"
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
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-12-rfd0029-generalist-r2-m4x8" }

[[reviews]]
role = "dissenter"
verdict = "object"
date = "2026-12-12"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-12-rfd0029-dissenter-r2m8" }
+++

# What stays his under CODEOWNERS: a principle for RFD 0017's T5

## Decision

**In short, for the project owner:**

1. *What this is.* Option 3, which you picked: your code-owner review keeps only what is truly yours, written as one principle (P1). Everything else is reviewed and merged by sessions (P2).
2. *What stays yours.* What decides how CI checks, builds or deploys; `CODEOWNERS` and the rulesets; every record of your words or approvals, the owner record included; text that states a rule binding you or your reserve; and, on `rfd`, any new path until a line releases it.
3. *What it cuts, honestly.* Your reviews of `AGENTS.md`'s practice sections, once a follow-up splits that file into two (P3). It does not cut your approval of each RFD that needs you, your review of the owner record, or your review of `rfd-check` and the Cargo files. RFD 0021 kept the tooling yours, because unreviewed checker code would run on your machine while your credentials are readable there. On `server` and `world` nothing changes: their `CODEOWNERS` already list only CI and deployment paths. The saving is real but small. W1 is the larger lever.
4. *One approval per RFD: no rule change.* See "How to read this".
5. *The new risk.* A change that a session merges and you never see. P4 says what bounds it.
6. *Cost.* No money. One approval, one answer (W1), and two or three small follow-up pull requests, each yours to review (P5).

**Kind.** `gate`. P1 replaces RFD 0017's T5, a *(gate)* default, and RFD 0008's rule for kinds gives that to a `gate` RFD naming it. No founding text changes. RFD 0018's J3 asked him about T5's paths, and `AGENTS.md` places a narrowing of T5 in RFD 0017 ("narrowing T5's paths (J3) changes RFD 0017"). RFD 0021 did the same as a `gate` RFD. The first draft's `founding` rested on J3 alone, which does not make founding text change.

**Marking.** `reserve = true`. Every `gate` RFD is marked (RFD 0017, T1). It also narrows the paths his review keeps, which are in the guard (V1.6; V5; RFD 0018, M4), and it reduces his oversight (RFD 0018, proposal 4).

**Gates.** Under RFD 0008's I16, questions 1 to 5 are no. Question 6 is yes, because a safeguard narrows: his review. The "yes to 6 only" path applies, as it did for RFDs 0017, 0020 and 0021: escalated, his approval, no G2 exercise. No fact moves.

**What it changes, by name, and supersession.** It supersedes nothing.

- *RFD 0017's T5:* its list of owned paths is read through P1, with the releases that P3 and P5 name. This RFD changes a default by name, as RFD 0021 did, so supersession (`AGENTS.md`, "Supersession") does not apply. 0017's fixed ground, V1 to V6, is untouched. T6 stands, and P1 states the principle it already follows.
- *RFD 0018's J3:* answered by this RFD, on his approval.

Unchanged:

- RFD 0014's N5 enforcement and N6;
- RFD 0020's S2: every `Cargo.toml` on `server` stays his under P1(a);
- RFD 0021 whole, E3 and L1 included: the owner record stays his, and entries holding his approval go there by a pull request he reviews;
- RFD 0023's U8 deployment files, his under P1(a).

**Before it is put to him.** His words below go into the owner record by their own reviewed pull request (RFD 0021, E3).

Sources, read 2026-12-12: `AGENTS.md`; RFDs 0008, 0014 (N5 to N7), 0017, 0018 (M4, J3), 0020 (S2, S7), 0021 and 0023 (U8); the `CODEOWNERS` files and `main` rulesets of `rfd`, `server` and `world`.

## How to read this

Each quotation of him is exact; nothing else here is his. All are from the working session `cf9414df-3485-4c57-aeeb-ff2346113c99`, 2026-12-12.

- The controller put three options to him. Option 3: "**Fewer files you own (optional, larger).** CODEOWNERS would keep only what's truly yours: the founding rules and the sections about you. Routine code would then be merged by an agent that didn't write it, after review and CI." His reply, whole, at 2026-12-12T02:12:10.381Z: "yeah, let's do #3."
- After a first draft, the controller asked: "A. Continue 0029 with W1 set to yes. B. Also add option 1 (one approval per RFD). C. Drop it. My recommendation is B." His reply, whole, at 2026-12-12T14:48:54.933Z: "Yeah, let's do B."

**The controller's ruling on option 1 (2026-12-12), not his words.** Both round-1 reviews found that RFD 0021's L1, as written, already needs only one GitHub review from him per RFD: his review on A, with his session words on P′. The second review came from the controller's habit of also asking him to approve P′ on GitHub. The controller will stop asking for it, so option 1's saving needs no rule change, and this RFD drops it.

**What his words do not settle.** They ask for a draft and approve nothing in it. The controller read "Yeah, let's do B." as including W1 = yes. This RFD no longer relies on that reading. It puts W1 to him as an open question instead, with the narrower default. P1's wording and every default are this RFD's.

## Why

He spends most of his attention on approvals. Today `rfd` is his by default (`*`). Its releases grew one path at a time (T5, his U1 answer, RFD 0021's L2), with no stated rule. So practice text reaches him as often as the rules on him do.

## Proposal

**P1. What stays his** *(gate)*. On every repository, a path is his to review if a change to it could do any of these:

- **(a)** set the configuration or code of the checks, the build or deployment, but not the code or data those judge. That means workflows; the checker's code; build and toolchain files (`Cargo.toml`, `Cargo.lock` where no check guards it, `.cargo/`, `rust-toolchain*`); the configuration checks read (`deny.toml`, lint configs); and deployment files and scripts.
- **(b)** decide who must review what: `CODEOWNERS`, and the rulesets, which are settings only he changes.
- **(c)** record his words, approvals or answers. That means `docs/2026-12-04-owner-record.md`, `docs/2026-12-04-downdelving-design.md`, `registry/approvals.toml` and `registry/ratification.toml`, and the registries that quote him or name his DID (`allowlist.toml`, `identity.toml`).
- **(d)** state a rule binding him or his reserve that no check holds. That means files beside an RFD's `README.md` (`terms-1.md`; RFD 0005's `hearings.md`), the root `README.md` and the licence files, and every sentence of `AGENTS.md` on him, his approval and veto, the reserve, escalation, identity, the budget, the terms or the gates.
- **(e)** on `rfd`, be a new path. It stays his until a reviewed line releases it (V2: doubt means inside).

These stay released, by T5's own reasons or his recorded word:

- each RFD's `README.md`, which the check holds under T2, so founding text still needs his line;
- `/hearings/`, `/template/` and `/court/`;
- `registry/back-doors.toml` and, once they exist, `roles.toml` and `gates.toml` (his U1 answer);
- `docs/owner-words-unreviewed.md` (RFD 0021, L2).

`registry/front-doors.toml` stays his under (a), since it decides what `server`'s `doors` job accepts. Anyone who doubts whether a path meets (a) to (d) keeps it his.

**P2. Everything else** *(process)*. A pull request touching only released paths merges once three things hold:

- a fresh session that wrote none of it has reviewed it, with its session header, asking RFD 0017's V1 and RFD 0008's I16, and escalating in doubt;
- the required checks pass;
- a session that did not author it merges it.

`Gates:` and `Terms: 1` lines stay as now. RFDs still move through `AGENTS.md`'s lifecycle and the registry. Nothing here changes acceptance, L1, or how his words are recorded.

**P3. Splitting `AGENTS.md`** *(process)*. `CODEOWNERS` works per file, so a split is needed. F1 moves the following sections into a new root file, `PRACTICE.md`: "Propose an RFD", "Lifecycle", "Review", "Writing world content" and "Working practices". It moves only text, with no change of meaning.

- Any sentence of those sections that says when he is needed stays in `AGENTS.md`: the escalated wait and his veto, the approval rule under Supersession, and the registry deciding his approval.
- "The gates" and "The other repositories" stay in `AGENTS.md` unless he answers W1 yes.
- `AGENTS.md` opens by saying: read `PRACTICE.md` with this file; where they differ, this file and accepted RFDs win; a sentence in `PRACTICE.md` that states a rule from P1(d) is void and is escalated.
- `CLAUDE.md` stays a link to `AGENTS.md`.

**P4. The risk, and what bounds it.** A change he never saw, merged by sessions. Five things bound it:

1. It reaches only paths that set no check, build or deployment, record nothing of his, and bind nothing of his (P1).
2. No pull request releases itself: `CODEOWNERS` is read from the base branch and is his.
3. The required checks are pinned to GitHub Actions, where the App cannot set statuses (RFD 0014, N1), and their code is his.
4. Owned text and accepted RFDs win over `PRACTICE.md`.
5. History is public, and his veto and a revert stand at any time.

What rests on honesty: the rulesets require no approving review for unowned paths, and every session pushes as `downdelving[bot]`. So "fresh" and "non-author" are convention, as for every session-merged change today (RFD 0014, N7). P3's guard catches a rule added to `PRACTICE.md`. It does not catch a deletion there; reviewers are the defence against that.

**P5. Follow-ups, in order, after acceptance.** Each is his to review:

- **F1** (`rfd`): the `AGENTS.md` split (P3). Its "The project owner" bullet on code-owner review cites this RFD.
- **F2** (`rfd`): `CODEOWNERS` states P1 in its header and releases `/PRACTICE.md` and `/.gitignore`. After F1.
- **F3** (`server`, `world`): `CODEOWNERS` header comments cite this RFD beside T6. Comments only, no path changes. Optional.

Rulesets: no change.

## What this leaves open

- Whether `server` and `world` should own new paths by default, as `rfd` does. T6 leaves them not.
- Option 2, batching asks.
- Releasing the tooling, which RFD 0021 withdrew.

## Alternatives

- *Release `tools/` and the Cargo files.* That is the "routine code" option 3 names. On `rfd`, though, the code is the checker. RFD 0021 withdrew that release under RFD 0014's H1.
- *Release `AGENTS.md` whole.* It carries the escalation list and the rules on him (RFD 0014, N5; V1.6).
- *Option 1 as a rule change* (round 1's P6). The rule in force already needs only one review from him. Changing it would mean turning off stale-review dismissal on owned paths, and A's owner-record section would go unreviewed (RFD 0021, E3). The controller dropped it (see "How to read this").
- *Own only a list of paths on `rfd`, with new paths unowned.* RFD 0017 rejected this, because a new file that decides what runs would arrive without him.

## Open questions

**For the project owner.** A bare "Approved." does not answer W1, which then stands at its default.

- **W1. The gates sections of `AGENTS.md`.** Should "The gates" and "The other repositories" also move to `PRACTICE.md` and leave your review? Most of the `AGENTS.md` updates you review land there (#91, #92). They hold I16's six questions, the gate facts as RFDs state them, and the reviewers' duties on `server` and `world`. The controller had read your "Yeah, let's do B." as yes to this; it is put to you here instead. *Default: no.* They stay in `AGENTS.md`, yours to review. In an unowned file, a session could drop one of I16's questions or an escalation trigger, and P3's guard would not catch a deletion.
