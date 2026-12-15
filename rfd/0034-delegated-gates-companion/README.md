+++
number = 34
title = "Companion to RFD 0033: the gate-marked rules, replaced by name (supersedes RFD 0021 narrowly)"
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

# Companion to RFD 0033: the gate-marked rules, replaced by name

## Decision

**In short, for the project owner:**

1. *What this is.* The second half of RFD 0033 (`rfd` #101). RFD 0033 is `founding` and says what changes. This RFD is `gate` and makes the changes that only a `gate` RFD may make. It adds nothing of its own. Approving one without the other does nothing.
2. *Together only.* This RFD is accepted only together with RFD 0033, and RFD 0033 only together with this RFD. If either is vetoed or abandoned, so is the other.
3. *The window.* A `gate` RFD the controller accepts under RFD 0033 waits up to 48 hours (RFD 0033, O1) before it merges, unless you say "go" earlier. Your "go" or your "no", in a session or on GitHub, ends the window. "Go" lets it merge. "No" stops it, and it then needs you as any `gate` RFD does.
4. *Yours:* none here. RFD 0033's O1 to O3 apply to both. A bare "Approved." on both leaves each at its default.

**Kind.** `gate`. It replaces *(gate)* defaults by name: RFD 0017's T2 and T5, RFD 0014's N1 and N5, RFD 0008's I17 and RFD 0021's L1. It also changes RFD 0021's fixed E1 and E2, which "takes a superseding `gate` RFD with his approval". RFD 0008's rule for kinds ("No kind outranks another") gives these to a `gate` RFD alone. Why they are not in RFD 0033 is in RFD 0033's "Kind".

**Marking.** `reserve = true`. Every `gate` RFD is marked (RFD 0017 T1). It also takes up the matter of RFDs 0014, 0017, 0018 and 0021, all marked (T3), and changes the approval rule, which is in the guard (V1.6).

**The gates (RFD 0008, I16).** As RFD 0033's "The gates": 1 to 4 no; 5, no fact moves; 6 yes. This is the "yes to 6 only" path, escalated, without G2's exercise. G2 is untouched.

**Supersedes RFD 0021, narrowly** (the precedent of RFD 0028 for RFD 0026). This RFD does not read alongside RFD 0021, because RFD 0021 allows a change to E1 and E2 only by supersession. So this RFD incorporates *RFD 0021's text as at commit `1a74bca`, `rfd/0021-fewer-reviews/README.md`*, which is part of this RFD. That text governs as written, O1's answer included, except in three places:

1. E1's first sentence reads: "`[human_approval]` and its approvals line are written only once his approval exists in his own words, or, on RFD 0033's R1 route, in the acceptance commit, stating only R2's condition."
2. E2's first sentence reads: "An RFD needing his approval is accepted only with his approving review on the head that merges, carrying the record, and, on L1's route, his confirmation of it in a session."
3. L1 gains RFD 0033's R1 beside it. Either route may be used.

From acceptance, a reference to RFD 0021 in an accepted RFD or in `AGENTS.md` reads as one to this RFD. Until then this RFD names RFD 0021 in its text only (`AGENTS.md`, "Supersession"). The pull request that accepts it:

- adds `supersedes = [21]` here;
- sets RFD 0021 to `superseded`, with `superseded_by = 34`;
- adds his approvals lines for both (RFD 0017, T2.4).

Sources, read on 2026-12-15: RFD 0033 (`rfd` #101), its sources, and RFDs 0008, 0014, 0017 and 0021. The pairing and the window are the controller's rulings of 2026-12-15. They are the controller's, not his.

## How to read this

Nothing here is his. His words, and what they do not settle, are quoted in RFD 0033's "How to read this".

## Why

RFD 0033's "Why". That change needs a `founding` RFD and a `gate` RFD, so it is split in two.

## Proposal

Each item below is the change RFD 0033 lists under "The companion `gate` RFD", made by name. The terms are RFD 0033's.

1. **RFD 0021.** It is superseded narrowly, as "Supersedes RFD 0021, narrowly" says.
2. **RFD 0017 T2** is replaced by T2 as written, with this added: "except that a `gate` RFD accepted under RFD 0033 D1 to D6 needs the controller's acceptance instead, and the lines T2.3 to T2.5 ask for it go to `registry/delegated.toml`".
3. **RFD 0017 T5's list** is replaced by the list as written, except that `/registry/delegated.toml` leaves his review. If RFD 0033's O3 (b) is answered yes, so does `/registry/front-doors.toml`.
4. **RFD 0014 N1 and N5** are replaced as RFD 0033's A1 says.
5. **RFD 0008 I17.** "a back door or a door's tool waits instead for his recorded word" reads, for RFD 0033 D1.4's class of tools only: "such a tool waits instead for RFD 0033's D3". This holds only while RFD 0033's O2 stands at yes. His O7 answer as recorded stands for every other tool.
6. **Its own defaults.** It adopts RFD 0033's D1, D3, D5, D6, R1, R2, A1 and A2 as its own *(gate)* defaults, as RFD 0033 states them, with D5 as item 3 of the Decision has it.

**Together only.** Neither RFD is accepted without the other. The accepting pull requests cite each other. If either is vetoed, abandoned or superseded before both are accepted, the other is too.

**Follow-ups.** RFD 0033's F1 and F2 serve both.

## What this leaves open

RFD 0033's "What this leaves open".

## Alternatives

- *One RFD.* RFD 0033's "Kind" says why not.
- *Superseding RFDs 0017 and 0014 too.* Replacing their defaults by name, as RFD 0017 did RFD 0014's N5 and N6, changes less.

## Open questions

None of its own. RFD 0033's O1 to O3 apply.
