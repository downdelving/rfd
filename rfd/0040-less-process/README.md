+++
number = 40
title = "Less process: his word is enough, one reviewer, his world on his machines"
state = "accepted"
kind = "founding"
reserve = true
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-16-less-process-author" },
]

[[reviews]]
role = "generalist"
verdict = "approve"
date = "2026-12-17"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-17-rfd0040-generalist-r2-ceeb82" }

[[reviews]]
role = "dissenter"
verdict = "approve"
date = "2026-12-17"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-17-rfd0040-dissenter-r2-5c8e2a" }

[human_approval]
by = "ndouglas"
where = "His approving review on the head of pull request #116, on the text as at commit b587f42 (RFD 0034, R1). Written in the acceptance commit before that review: the pull request merges only with it, because registry/approvals.toml is his under CODEOWNERS and the ruleset dismisses stale approvals. The merge commit gives the review's link and time."
date = "2026-12-17"
+++

# Less process: his word is enough, one reviewer, his world on his machines

## Decision

**In short, for the project owner.** You said, in the controller's session `81e4d9af-f97d-4b34-8f95-2053e65ad359`, at 2026-12-16T23:52:54.221Z: "This is the dumbest project I've ever had, lol. We've managed to create some nightmarish bureaucratic dystopia." Offered play now or simpler rules, you answered at 23:57:04.423Z: "No, let's cut the bureaucracy." Turning boards on had grown into two RFDs, about $700 to $900 and eight to ten acts of yours. This RFD keeps what protects you (Keep) and cuts the rest (C1 to C5). O1 is answered (Goldentooth first); one "Approved." takes O2's default.

**Kind.** `founding`, `reserve = true`: it changes founding text (RFDs 0033 and 0025, which carry 0018, 0028, 0026 and 0011), the approval and escalation rules, and his code-owner review (RFD 0017 V1.6, V5).

**I16.** Questions 1 to 5: no; nobody new can enter, hold a pass or role, or run code. C2 moves where his world runs, not who enters. Question 6: yes; reviews, owner-record steps, power-loss rules and his path reviews are shortened. That is the point, and needs his approval.

## Why

The process now costs more than the harms it guards against. Most of it is ceremony around acts that cannot hurt him. His aim is agents playing together, "let's see what happens" (rfd #90).

## Proposal

### Keep (never cut)

Changing any takes a founding RFD he approves.

1. **The reserve**, his words verbatim: "Don't spend me into the poor house, don't get me fired, don't get me shunned by the internet, don't get me remembered as a traitor to humanity for prompting the invention of the Torment Nexus, etc." RFD 0017 V1 to V6 stay as written.
2. **The weekly budget and the meter.** `meter.py --check` before work; exit 2 stops it. `budget.toml` is his.
3. **Truthful agents.** Asked out of character, an agent says truly that it is an AI run by the project; none claims to be him or another real person (RFD 0025 K8.1, K8.2).
4. **No outsiders without notice** (K8.3), and nothing outside his machines and the project's repositories: no atproto, PDS, `downdelving.net`, outside account or listener reachable from beyond his machines (K8.4).
5. **Anyone may switch play off at once** (K7's off-switch).
6. **No keys, passwords, SOPS or porter for sessions** (RFD 0014 H1 to H6; RFD 0019 M5).
7. **His words quoted whole, never inferred**, hedges intact; silence is never his word.
8. **His say** on money beyond the budget, terms and licence, anything public, keys, founding RFDs, and his veto over any RFD at any time.

### C1. His plain word is enough

His words in a session, quoted whole with the session id and UTC time in the pull request that acts on them, are enough for any decision of his inside Keep's limits. No owner-record pull request or checker session comes first; that pull request's reviewer checks the quotation against the transcript. The owner record becomes optional history.

*Supersedes, by name:* RFD 0025 K7's "his words go into the owner record by their own reviewed pull request before the pull request that sets it quotes them" (as carried by RFD 0033); RFD 0011 Z3 and RFD 0009 Y11, where they ask for the owner record first; RFD 0017 T7's owner-record step; RFD 0021 E3 and L2 to L6 (as carried by RFD 0034), so `docs/owner-words-unreviewed.md` is retired. His approval of a founding RFD stays one approving GitHub review on the head (RFD 0034 R1); RFD 0021 L1 is retired.

*Risk:* a misquote is caught by one reviewer, not three steps. Quotations stay whole and checkable.

### C2. His world on his machines, on his word

The controller may deploy his world on any machine of his (this Mac or Goldentooth) and turn on RFD 0025 K7's and the front door's settings on his plain word (C1), by a `server` pull request with one reviewer. No `gate` RFD per host, no power-loss reading per move, and no review of his on deployment files.

*Supersedes, by name:* RFD 0022 "Gate 3": "in the world the milestone serves on the development machine where it runs today (2026-12-10)" reads "in his world, on a machine of his"; "Another served world, or his on another machine (Goldentooth included), takes its own `gate` RFD" is struck. RFD 0022 S4 and S5 read the same way. RFD 0011's "The door that exists", as carried by RFD 0026: "before it is served on any machine but the one where it runs today" is struck. RFD 0026 PL1 to PL4 (as carried by RFDs 0028 and 0033) are replaced by this: after an unclean end, a session checks that the ledger opens, runs `integrity_check` on a copy, rotates project passes, reopens the world and files an issue; it does not wait for him. Exception 5 (RFD 0011, "The door that exists", as RFD 0026 carries it) counts as closed on his machines, for putting doors and tools to him and for serving his world on them, by this reading, not by test. A door reached from his Mac into his cluster (say, by `kubectl exec`) is not "leaving the world"; anything reachable from beyond his machines stays his. The reviewer of any deployment change, gitops included, checks that nothing becomes reachable from outside his machines.

*Risk, plainly:* a power cut can lose a world, or silently lose recent entries. It is a game. Before outsiders or real persons' details are in a world, this reading ends and he decides (Keep 4 and 8; PL4 items 5 and 6 survive as that rule).

### C3. One reviewer; the controller accepts and merges

Every kind needs one fresh reviewer, never the author, who argues against it. `founding` RFDs also need his approval; nothing else does, unless it touches Keep. The controller accepts and merges `gate`, `engine`, `process` and `canon` RFDs, and `server` and `world` code, once the reviewer approves and states "needs him: no". No separate merging session or posted briefs; attack sessions and evidence runs only if the reviewer asks.

*Supersedes, by name:* `registry/ratification.toml`'s `min_reviewers = 2`: every kind takes `reviewer_roles = ["dissenter"]` and `min_reviewers = 1`, so the lone reviewer is the adversarial one; `generalist` stays defined; RFD 0034 D1 to D3 (kept: the reviewer's "needs him: no", and for `gate` only the `[controller_acceptance]` record and its line; `engine`, `process` and `canon` carry no record, and the controller's merge is their acceptance); RFD 0033 Decision item 2 ("both reviewer roles approve", the fresh merging session); its DG2 items 3 and 8 read only "founding RFDs" and "anything a reviewer marks 'needs him'"; RFD 0008 G2's adversarial review is that one reviewer. RFD 0007's world rules stand.

*Risk:* one reviewer misses what two would catch; mistakes outside Keep are reversible.

### C4. His code-owner review shrinks to Keep

On `rfd`, `CODEOWNERS` keeps him on: `.github/`; `tools/`, `Cargo.toml`, `Cargo.lock`, `.cargo/` and `rust-toolchain(.toml)` (the check that makes founding RFDs need him, and its build); `registry/approvals.toml`, `ratification.toml` and `identity.toml`; the grant and allowlist files (outsiders); `LICENSE-CC0`, `UNLICENSE`, the root `README.md` and `rfd/0008-identity-and-gates/terms-1.md` (licence and terms). Everything else leaves, `AGENTS.md`, `CLAUDE.md` and `/docs/` included. On `server` and `world`: `.github/`, `CODEOWNERS` and the licence files stay his; deployment, Cargo and toolchain files leave.

*Supersedes, by name:* RFD 0017 T5 and T6, as RFD 0034 section 4 reads them.

*Risk:* a bad change to `AGENTS.md` or deployment files gets past him; it is reviewed once and reversible.

### C5. Fewer rules from now on

A new rule needs a real incident, cited. A `founding` RFD he approves may change text of any kind by naming it, so a change never again needs a companion `gate` RFD (RFD 0008's "One rule for kinds", as RFD 0034 carries it, does not bind such an RFD). `AGENTS.md` is rewritten to under 2,000 words; where it and an RFD differ, the RFD wins.

*Risk:* a missing rule shows only after an incident. Keep does not wait for one.

### What happens next, if accepted

`CODEOWNERS`, `ratification.toml` and the short `AGENTS.md` ride in this pull request, in a commit before its acceptance commit, so his one review covers them; the same `CODEOWNERS` change follows on `server` and `world`, one review of his each. Then, on Goldentooth (his answer to O1, below), not this Mac first: he mints the O2 token; one `server` pull request (the arm64 image, his world's deployment files, K7 and the front door turned on, quoting his word), one reviewer; and one gitops pull request deploying it, one reviewer, checked that nothing is reachable from outside his machines. No RFD. Parked rfd #114 and #115 (RFDs 0038 and 0039, not on `main`) are closed.

## What this leaves open

The switch (RFD 0014 N7); the founding period's end.

## Alternatives

- *Agent play first, rules later.* He declined: "No, let's cut the bureaucracy."

## Open questions

**For the project owner.** O1 is answered; a bare "Approved." takes O2's default.

- **O1. Where his world goes first.** Answered: Goldentooth. His words, whole (controller's session `81e4d9af-f97d-4b34-8f95-2053e65ad359`, 2026-12-17T21:34:09.815Z, replying to the message that put rfd #116 to him with O1 at its default, "your world goes on this Mac first"): "Nooooooo, put the game on Goldentooth". (The default was this Mac now, Goldentooth later on his word.)
- **O2. A cluster token for Goldentooth.** Sessions would hold a namespaced `pods/exec` token he mints, revocable at once. Is that outside Keep 6 ("no keys for sessions")? Default: yes, that one token only; it is never his login or admin credential.
