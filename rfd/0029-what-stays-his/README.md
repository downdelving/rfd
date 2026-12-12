+++
number = 29
title = "What stays his under CODEOWNERS: a principle for RFD 0017's T5"
state = "discussion"
kind = "founding"
reserve = true
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-12-codeowners-author" },
]
+++

# What stays his under CODEOWNERS: a principle for RFD 0017's T5

## Decision

**In short, for the project owner:**

1. *What this is.* Option 3, which you picked: your code-owner review keeps only what is truly yours, written as one principle (P1). Everything else is reviewed and merged by sessions (P2).
2. *What stays yours.* Anything that decides what CI checks or what gets deployed; `CODEOWNERS` and the rulesets; every record of your words or approvals; text that states a rule binding you or your reserve; and, on `rfd`, any new path until a line releases it.
3. *What it cuts, honestly.* Your reviews of practice text, chiefly about half of `AGENTS.md`, once a follow-up splits it into two files (P3). **It does not cut your L1 approval of RFDs**, your review of the owner record, or your review of `rfd-check` and the Cargo files: RFD 0021 kept the tooling yours, because unreviewed checker code would run on your machine while your credentials are readable there. On `server` and `world` it changes nothing: their `CODEOWNERS` already list only CI and deployment paths, and routine code there is already merged by sessions. So the saving is real but small. W1 is the larger lever.
4. *The new risk.* A change merged by a session that you never saw. P4 says what bounds it.
5. *Cost.* No money. One approval, one answer (W1), and two small follow-up pull requests that are yours to review (P5).

**Kind.** `founding`, as the controller's brief asks. Its grounds: this RFD answers RFD 0018's J3, a question in a founding RFD that he approved at its default ("T5 stands as it is"), by a standing principle rather than one path; and T5 replaced the list of RFD 0014's N5, a founding RFD's default. RFD 0008's rule for kinds lets an RFD replace a *(gate)* default when an accepted RFD hands it the matter by number and it names both: J3 names RFD 0017's T5, and this RFD names J3 and T5. RFD 0021 narrowed one bullet of T5 as a `gate` RFD. A reviewer who reads the rule for kinds as requiring `gate` here should block on the kind line alone: both kinds take two reviews and his approval (`registry/ratification.toml`), so nothing else would change.

**Marking.** `reserve = true`. Every `founding` RFD is marked (RFD 0017, T1); it also narrows the paths his review keeps, which is in the guard (V1.6; V5; RFD 0018, M4), and it reduces his oversight (RFD 0018, proposal 4).

**Gates.** Under RFD 0008's I16, questions 1 to 5 are no. Question 6 is yes: a safeguard, his review, narrows. The "yes to 6 only" path applies, as for RFDs 0017, 0020 and 0021: escalated, his approval, no G2 exercise. No fact moves.

**What it changes, by name, without superseding.** RFD 0017's T5: its list of owned paths is read through P1, with the releases P3 and P5 name. RFD 0017's T6 stands; P1 states the principle it already follows. RFD 0018's J3 is answered by this RFD, on his approval. Per `AGENTS.md`, "Supersession", superseding is for replacing an RFD; this one replaces a default by name, as RFD 0021 did with T5, and does not supersede RFD 0017, whose fixed ground V1 to V6 it leaves untouched. Unchanged: RFD 0014's N5 enforcement and N7 item 3; RFD 0020's S2 (every `Cargo.toml` on `server` stays his under P1(a)); RFD 0021's L1 and L2; RFD 0023's U8 deployment files (his under P1(a)); RFD 0008's I16, which reviewers of released paths still ask.

**Before it is put to him.** His words below go into the owner record by their own reviewed pull request (they concern the guard, so not the unreviewed file; RFD 0021, E3).

Sources, read 2026-12-12: `AGENTS.md`; RFDs 0008 (I16, rule for kinds), 0014 (N5, N7), 0017, 0018 (M4, J3), 0020 (S2, S7), 0021 (L1, L2), 0023 (U8); the `CODEOWNERS` files and `main` rulesets of `rfd`, `server` and `world`.

## How to read this

Each quotation of him is exact; nothing else here is his.

The controller put three options to him in the working session (session `cf9414df-3485-4c57-aeeb-ff2346113c99`, 2026-12-12). The third, as the controller wrote it: "**Fewer files you own (optional, larger).** CODEOWNERS would keep only what's truly yours: the founding rules and the sections about you. Routine code would then be merged by an agent that didn't write it, after review and CI." His reply, whole, at 2026-12-12T02:12:10.381Z: "yeah, let's do #3."

**What his words do not settle.** They ask for a draft and approve nothing in it. P1's wording, what it releases, and every default here are this RFD's. The other two options (one approval per RFD covering the acceptance commit; batching asks) he did not pick, and this RFD does not take them up.

## Why

He spends most of his attention on approvals. Today `rfd` is his by default (`*`), with a short list of releases. That list grew one path at a time (T5, his U1 answer, RFD 0021's L2) with no stated rule, so each new release has needed its own argument, and practice text in `AGENTS.md` reaches him as often as the rules on him do.

## Proposal

**P1. What stays his** *(gate)*. On every repository, a path is his to review if a change to it could:

- **(a)** decide what a required check runs or how, or what is built or deployed: workflows, the checker's code, build and toolchain files, the files checks read to decide (`Cargo.toml`, `Cargo.lock` where no check guards it, `deny.toml`, lint configs), and deployment files and scripts;
- **(b)** decide who must review what: `CODEOWNERS`, and the rulesets, which are settings only he changes;
- **(c)** record his words, approvals or answers: the owner record, the design document's record of his decisions, `registry/approvals.toml`, `registry/ratification.toml`, and the registries that quote him or name his DID (`allowlist.toml`, `identity.toml`);
- **(d)** state a rule binding him or his reserve that no check holds: files beside an RFD's `README.md` (`terms-1.md`; RFD 0005's `hearings.md`), the root `README.md` and the licence files, and the parts of `AGENTS.md` on him, his approval and veto, the reserve, escalation, identity, the budget, the terms and the gates (P3);
- **(e)** on `rfd`, any new path, until a reviewed line releases it (V2: doubt means inside).

These stay released, by T5's own reasons or his recorded word: each RFD's `README.md` (held by the check under T2, so founding text still needs his line), `/hearings/`, `/template/`, `/court/`, `registry/back-doors.toml` and, once they exist, `roles.toml` and `gates.toml` (his U1 answer), and `docs/owner-words-unreviewed.md` (RFD 0021, L2). `registry/front-doors.toml` stays his under (a), since it decides what `server`'s `doors` job accepts. Anyone in doubt whether a path meets (a) to (d) keeps it his.

**P2. Everything else** *(process)*. A pull request touching only released paths merges when a fresh session that wrote none of it has reviewed it, with its session header, asking RFD 0017's V1 and RFD 0008's I16 and escalating in doubt; required checks pass; and a session that did not author it merges. `Gates:` and `Terms: 1` lines as now. RFDs still move by `AGENTS.md`'s lifecycle and the registry; nothing here changes acceptance, L1, or how his words are recorded.

**P3. Splitting `AGENTS.md`** *(process)*. `CODEOWNERS` is per file, not per section, so a split is needed. A follow-up pull request (F1) moves to a new root file, `PRACTICE.md`, the sections "Propose an RFD", "Lifecycle", "Review", "Writing world content" and "Working practices", moved text only, no change of meaning. Any sentence of those that says when he is needed (Lifecycle's escalated wait and veto, Supersession's approval rule, the registry deciding his approval) stays in `AGENTS.md`. `AGENTS.md` opens by saying: read `PRACTICE.md` with this file; where they differ, this file and accepted RFDs win; `PRACTICE.md` states no rule from P1(d), and a sentence there that does is void and escalated. `CLAUDE.md` stays a link to `AGENTS.md`. Everything else in `AGENTS.md` stays his unless W1 says otherwise.

**P4. The risk, and what bounds it.** New: a change he never saw, merged by sessions. Bounds:

1. It reaches only paths that decide no check or deployment, record nothing of his, and bind nothing of his or his reserve (P1).
2. No pull request can release itself: `CODEOWNERS` is read from the base branch and is his (b).
3. Required checks are pinned to GitHub Actions, where the App cannot set statuses (RFD 0014, N1); their code is his (a).
4. Owned text wins over released text (P3), and accepted RFDs win over both (`AGENTS.md`, opening).
5. Every change is public in git history; his veto and a revert stand at any time.

What still rests on honesty: the rulesets require no approving review for unowned paths and cannot tell one session from another, since all push as `downdelving[bot]`. That the review is fresh and the merger a non-author is convention, as for every session-merged change today (`approval-by-convention`; RFD 0014, N7). A misleading `PRACTICE.md` could steer sessions for a while; bound 4 is the defence, with reviewers.

**P5. Follow-ups, in order, after acceptance.** Each is his to review, since `AGENTS.md` and `CODEOWNERS` are his:

- **F1** (`rfd`): the `AGENTS.md` split (P3). Its "The project owner" bullet on code-owner review cites this RFD.
- **F2** (`rfd`): `CODEOWNERS` states P1 in its header and releases `/PRACTICE.md` and `/.gitignore` (which decides nothing a check runs). Merges after F1.
- **F3** (`server`, `world`): `CODEOWNERS` header comments cite this RFD beside T6. Comment only; no path changes. Optional.

Rulesets: no change.

## What this leaves open

- Whether `server` and `world` should own new paths by default as `rfd` does. They do not today (T6); this RFD leaves that.
- The two options he did not pick.
- Releasing tooling, which RFD 0021 withdrew. Not reopened here.

## Alternatives

- *Release `tools/` and the Cargo files too.* That is the "routine code" the option names, but on `rfd` the code is the checker. RFD 0021 withdrew it, because unreviewed checker code would run on his machine while his credentials are readable there (RFD 0014, H1). Unchanged until the switch.
- *Release `AGENTS.md` whole.* It carries the escalation list and the rules on him (RFD 0014, N5; V1.6). No.
- *Own only a list of paths on `rfd`, new paths unowned,* as on `server`. RFD 0017 rejected it: a new file that decides what runs would arrive without him.
- *Supersede RFD 0017.* It would carry the fixed ground V1 to V6 and every reference to 0017 for a change to one default.

## Open questions

**For the project owner.** A bare "Approved." leaves W1 at its default; it is not your ruling on W1.

- **W1. The gates in `AGENTS.md`.** Should "The gates" and "The other repositories" also move to `PRACTICE.md` and leave your review? They restate gate RFDs you approved, and most `AGENTS.md` updates you review are there (#91, #92). *Default:* no, they stay yours (V2), since a misstatement there could lead a session to open a gate.
