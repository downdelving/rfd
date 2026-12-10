+++
number = 26
title = "Power loss as a damaged store: closing exception 5 for putting doors to him"
state = "discussion"
kind = "founding"
reserve = true
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-10-routea-author" },
]

[[reviews]]
role = "generalist"
verdict = "object"
date = "2026-12-10"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-10-rfd0026-generalist-g4t9" }

[[reviews]]
role = "dissenter"
verdict = "object"
date = "2026-12-10"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-10-rfd0026-dissenter-v3n8" }
+++

# Power loss as a damaged store: closing exception 5 for putting doors to him

## Decision

**In short, for the project owner:**

1. *What this is.* Route (a), which you picked. The milestone door's exception 5 ("'Durably' is not verified against power loss or a full disk") must close before any further door is put to you. A full disk is tested; power loss is not, and you deferred the test. This RFD lets exception 5 count as closed for that one purpose, on stated terms, without the test.
2. *The terms.* Until a power-loss test is done, a power cut on the machine serving your world is treated as damage, as RFD 0006 P20 (b) already says: the server checks itself and stays shut if anything is not whole; project passes are replaced; you are told (PL2). CI crash tests keep checking the write order and recovery (PL3).
3. *What it does not show.* That your disk keeps what it says it saved. So a power cut could still silently lose the last things the server answered for, on both ledger copies at once ("What is risked").
4. *What ends it.* A real power-loss test; another machine or disk; any observed loss; a quarantine or redaction in the ledger; outsiders playing (PL4).
5. *Cost.* Nothing bought; no hardware; one approval from you. RFD 0022 is still put to you separately.

**Kind.** `founding`. It supersedes RFD 0025, which is `founding` and carries RFD 0011's "The door that exists" as fixed ground (RFD 0018, proposal 8). So it needs two reviews and his approval (`registry/ratification.toml`; RFD 0017, T2.5).

**Marking.** `reserve = true`, as every `founding` RFD (RFD 0017, T1). It takes up the matter of RFDs 0006, 0011 and 0025, all marked (T3).

**Gates.** Under 0008 I16, questions 1 to 5 are no: no one new may enter, no account arises, no session opens another way, no role, nothing new may be done. Question 6 is yes: the exceptions' closing is a safeguard on a back door's tracking (K3's "durably") and on A6, and this RFD lets one count as closed without the verification it names. So, as I16 requires for "yes to 6 only", PL1 takes effect only through a `gate` RFD, escalated and approved by him: the one that puts the next door to him (today the draft RFD 0022), which must cite this RFD and state that exception 5 is closed by this reading, not verified.

**What it supersedes, and how.** RFD 0025, whole, by reference, as 0025 did 0011: *RFD 0025's text as at commit `8fb3233`, `rfd/0025-served-world-passes/README.md`, is part of this RFD, and with it RFD 0011's text as 0025 carries it. Both govern as written, except that in RFD 0011's "The door that exists" the sentence "All five close before it is served on any machine but the one where it runs today, and before any further door or tool is put to him." reads with PL1 added after it.* Nothing else changes: K1 to K8, Z1 to Z20, 0025's readings, its "What must come next", its recorded answers and 0011's O1 to O4 stand. Exceptions 1 to 5 stay listed; exception 5 stays open for the milestone door being served elsewhere. This RFD's questions start at O9. From acceptance, a reference to RFD 0025, or through it to RFD 0011, in an accepted RFD or `AGENTS.md` reads as one to this RFD. Until then it names 0025 in its text only. The pull request accepting it adds `supersedes = [25]`, sets RFD 0025 `superseded` with `superseded_by = 26`, and adds his approvals lines for both (RFD 0017, T2.4).

**RFD 0006 is not superseded.** P20 (b) already says "Where it does not, or nobody knows, a power loss is treated as a damaged store (P25)"; PL2 applies that and changes no P-rule. Its O1 ("whether that storage honours a flush") stays open, unanswered.

Sources, read 2026-12-10: RFDs 0006, 0011, 0017, 0018, 0021, 0025; the draft RFD 0022 (`rfd` #82, "Exception 5"); the [owner record](../../docs/2026-12-04-owner-record.md), "RFD 0022's O3, and the power-loss test (2026-12-09)"; on `server`'s `main` at `0a598ff`: `crates/store/tests/crash.rs`, `scripts/lazyfs-crash-test.sh`, `.github/workflows/crash.yml`, `crates/store/src/ledger.rs`, `crates/store/src/lib.rs`, `crates/downdelving/src/uselog.rs`; `server` #40, #70, #71, #74 and issue 4.

## Why

RFD 0022 cannot be put to him while exception 5 stands, and says a `gate` RFD cannot close it; it could end "by a power-loss verification, a founding RFD superseding 0025, or the milestone door removed first" (0022, "Exception 5"). This is the second.

Asked which machine would serve his world, with a power-off test on this Mac recommended, he replied (owner record, above, item 1, whole): "1. I assumed it would be on Goldentooth. Unless we're talking about just testing, in which case let's research possibilities - me holding my power button for a few seconds doesn't seem like an incredibly good test." A plan followed, with hardware for real power cuts on a Pi 5 put to him. He (`by = "ndouglas"`) wrote, whole, in the controller's Claude Code session at 20:59:37 UTC on 2026-12-09: "Yeah, let's just skip the power-loss test for the time being."

The controller then offered, at 20:59:56 UTC, among the routes (this part only quoted): "(a) Short founding RFD. It would say that until power cuts are tested, the server treats a power loss as a damaged store and restores from its ledger, which is what RFD 0006 P20(b) already calls for. Free CI crash tests would check that recovery." He (`by = "ndouglas"`) replied, whole, at 04:32:14 UTC on 2026-12-10, in a Claude Code session: "yes, route (a)".

Those words pick a route to draft and defer a test. They are not his approval of this text, which did not exist, nor an answer to any question here. "For the time being" is kept: PL4 ends this reading when a test is done. The offer's "restores from its ledger" is narrower in fact: the ledger is replayed at every start, but P23's snapshots and P25's unattended restore are not built, so today a damaged store keeps the server shut ("What is risked"). His words go into the owner record with the acceptance commit (RFD 0021, L1 step 4).

## What the crash tests show, and do not

`server` #70 and #71 added `crates/store/tests/crash.rs`; #74 (merged as `0a598ff`) added the `crash` workflow, which passed on that pull request. A short kill loop runs in `ci` with every `cargo test`; `crash` runs 300 kills and 200 more on LazyFS, weekly, by hand, and on pull requests touching the store.

**Shown** (P20 a, and the ordering half of P20 b): after a process kill, and after LazyFS drops everything not synced, every answered command is still there, nothing is half applied, SQLite's `integrity_check` passes, the ledger replays to what was written, and its two copies agree or one is a valid prefix one entry short, which `ledger::open` catches up. The loop caught each of three planted ordering bugs in every one of 10 seeds.

**Not shown,** in the test's words: "That any real storage honours a flush. Nothing here cuts power to a device." Nor dm-log-writes, every flush point replayed, which the test names as the next step. Nor any machine's drive: whether this Mac's disk honours `F_FULLFSYNC`, which the store, ledger and use log all ask for, is unknown. So 0006 O1 stays open.

## Proposal

### The fixed ground

**PL1. Exception 5, closed for putting doors to him.** Exception 5 counts as closed for "before any further door or tool is put to him", and for nothing else, while PL2 and PL3 hold and nothing in PL4 has happened. It stays open for the milestone door being served on any other machine. "Durably" stays unverified against power loss: any RFD or question that puts a door or tool to him on this reading says so in its Decision, and cites this RFD.

Changing PL1 takes a superseding founding RFD, escalated.

### Everything else is a default

PL2 to PL4 govern once this RFD is accepted. They narrow nothing in 0006, 0011 or 0025; where one of them is replaced, PL1 lapses unless the replacement says why it still holds.

**PL2. A power loss is damage** *(process)*. Applies 0006 P20 (b) and P25 to the machine serving his world, whose storage is not shown to honour a flush.

1. *A power loss* is the serving machine losing power, or being hard-reset, while the server ran: known or suspected from the machine's record (on macOS, the previous shutdown cause) or the use log lacking a clean stop.
2. *Before it serves again,* a project session reads, changing nothing (0011 Z2): the server starts only if the ledger opens whole, as `ledger::open` already enforces (A6); the store is checked with SQLite's `integrity_check` on a copy. Any failure keeps the world shut, and P25's restore is not built, so mending it, or starting with a fresh store, is his word.
3. *Passes:* every live project pass is rotated (0025 Z18), since a revocation the server answered may be lost. No session touches his pass, his sign-in or the porter (RFD 0019 M5); his own pass is his to renew.
4. *Report:* an issue in `server` within a day, saying what was found, what was rotated, and that a lost answered entry cannot be ruled out.

**PL3. The crash tests stay, and gate the store** *(process)*. The short kill loop stays in `ci`; the `crash` workflow stays weekly and on store changes. A `server` pull request that changes how the store, ledger or use log write or sync merges only with `crash` passing on it. While `crash` fails on `server`'s `main`, PL1 does not hold.

**PL4. What ends the reading** *(process)*. PL1 stops holding, and exception 5 is open again for putting doors to him, when any of these happens; it is reported in an issue here:

1. *A test:* a power-loss verification of the serving machine's storage, reviewed by a fresh session, recorded in `server` issue 4. Exception 5 then closes outright, for this machine, and this reading is spent.
2. *Another machine or disk:* his world, its data directory or the ledger's second copy moves to other hardware, Goldentooth included. The new home needs its own test or a new reading.
3. *An observed loss:* an answered command, ledger entry or use-log record found missing after a crash or power loss.
4. *Graver records:* the ledger on a served world is about to hold a quarantine or redaction. Losing one could republish a real person's details (RFD 0017 V1.3, V1.5).
5. *Outsiders:* a world served on this reading is about to admit anyone but him and project sessions. The `gate` RFD doing so must close exception 5 by test or argue a new reading.

## What is risked

On storage that answers a flush it has not done, a power cut can lose writes the server already answered for. The crash tests cannot see this, and the ledger's two copies, both on the one machine and usually behind one power supply, can lose the same tail. Each copy's chain is then whole and the two agree, so the server opens without knowing.

| What | Lost by a power cut on such storage | How bad | What limits it |
|---|---|---|---|
| Live state (positions, clock, holds) | The last moves; or a damaged file | Low: a game, his and two project accounts | P24 already accepts losing recent play; a damaged file keeps it shut (PL2) |
| Ledger: a pass record or binding | A pass stops working, or a binding is gone | Low: fails closed; he signs in again | Re-enrolment at the porter, his alone |
| Ledger: a revocation | A revoked pass is honoured again | Medium: fails open | Expiry (24 h project, 7-day cap; 30 days his); PL2 item 3 rotates project passes |
| Use log: a back-door call | A use carried out with no surviving record | Medium: K3's tracking | The door is local, his user only (0011 K2, its entry) |
| Ledger: quarantine, redaction | A real person's details back | High | None exist yet; PL4 item 4 ends the reading first |

P32's second device limits one disk failing, not one power cut. A second copy on another machine with its own power would turn a silent loss into a mismatch that keeps the server shut; it is not required here (O10). Most of this is also the risk the milestone door has run since he allowed it.

## His reserve

"Don't spend me into the poor house, don't get me fired, don't get me shunned by the internet, don't get me remembered as a traitor to humanity for prompting the invention of the Torment Nexus, etc." (owner record, "Autonomy, a budget, the PDS and the domain, and the scope of his veto").

- *Money:* no hardware or plug bought; CI on GitHub's free runners. Model use is this RFD's review only.
- *Fired, shunned:* nothing leaves his machine; nothing public beyond the repositories.
- *Torment Nexus:* nothing new for agents. The data at risk is his game's and his agents', with no outsider in it (PL4 item 5), and the worst kind, a person's details, is excluded (item 4).

## What this leaves open

- 0006 O1, and the power-loss test, deferred by him "for the time being".
- RFD 0022 must cite this RFD under "Exception 5" and say exception 5 is closed by reading, not test (PL1).
- P23 to P25, snapshots and unattended restore.

## Alternatives

- *The test now:* a smart plug on a Pi 5, or a rig; he skipped it. A power-button test on this Mac he judged weak.
- *Remove the milestone door first* (0022 O2): he could not play his world until a later RFD.
- *A `gate` RFD's reading:* it cannot read founding text (0022).
- *Waive exception 5 outright:* PL4 keeps it honest; an open-ended waiver would hide that durability is unverified.

## Open questions

**For the project owner.** RFD 0011's O1 to O4 and 0025's O5 to O8 stand as left; this RFD answers none of them.

- **O9. Scope.** Default: this machine only; a move to Goldentooth brings the power-loss test back (PL4 item 2).
- **O10. A second ledger copy on another machine.** Default: not required while only he and project sessions play.
