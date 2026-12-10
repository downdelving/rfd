+++
number = 26
title = "Power loss as a damaged store: closing exception 5 for putting doors to him"
state = "discussion"
kind = "founding"
reserve = true
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-10-routea-author" },
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-10-cite-update-author" },
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-10-rfd0026-r3-author" },
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-10-controller-c7" },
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

[[reviews]]
role = "generalist"
verdict = "object"
date = "2026-12-10"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-10-rfd0026-generalist-k7p2" }

[[reviews]]
role = "dissenter"
verdict = "object"
date = "2026-12-10"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-10-rfd0026-dissenter-k8w5" }

[[reviews]]
role = "generalist"
verdict = "approve"
date = "2026-12-10"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-10-rfd0026-generalist-q2h6" }

[[reviews]]
role = "dissenter"
verdict = "object"
date = "2026-12-10"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-10-rfd0026-dissenter-q2m7" }

[[reviews]]
role = "generalist"
verdict = "approve"
date = "2026-12-10"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-10-rfd0026-generalist-r5x3" }

[[reviews]]
role = "dissenter"
verdict = "object"
date = "2026-12-10"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-10-rfd0026-dissenter-r5x4" }

[[reviews]]
role = "generalist"
verdict = "approve"
date = "2026-12-10"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-10-rfd0026-generalist-g6t9" }

[[reviews]]
role = "dissenter"
verdict = "approve"
date = "2026-12-10"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-10-rfd0026-dissenter-r6d2" }
+++

# Power loss as a damaged store: closing exception 5 for putting doors to him

## Decision

**In short, for the project owner:**

1. *What this is.* Route (a), which you picked. The milestone door's exception 5 ("'Durably' is not verified against power loss or a full disk") must close before any further door is put to you. A full disk is tested; power loss is not, and you deferred the test. This RFD lets exception 5 count as closed for that one purpose, on fixed terms, without the test. A door counts with the tools its own `gate` RFD puts to you with it; a tool added later to a door already registered still waits for a real test.
2. *The terms.* After a known power cut on the machine serving your world, the world stays shut until you decide, as RFD 0006 P20 (b) and P25 already say; a project session gathers what it can for you first. The server itself checks only the ledger when it opens; nothing else is checked automatically (PL2). Crash tests must pass on the code that serves your world, including the door put to you, and must cover the use log, which they now do on the door's code (`server` #79), though not yet on `main` (PL3).
3. *What it does not show.* That your disk keeps what it says it saved. A power cut could still silently lose the last things the server answered for, on both ledger copies at once, and a power cut nobody notices sets nothing off ("What is risked").
4. *What ends it.* A real power-loss test; another machine or disk; any observed loss; a power cut after which the world served again without your word; quarantine or redaction records; outsiders playing (PL4).
5. *Fixed.* PL1 to PL4 change only by a founding RFD you approve.
6. *Cost.* Nothing bought; no hardware; one approval from you. RFD 0022 is still put to you separately, and only after this RFD is accepted with your approval, citing it.

**Kind.** `founding`. It supersedes RFD 0025, which is `founding` and carries RFD 0011's "The door that exists" as fixed ground (RFD 0018, proposal 8). So it needs two reviews and his approval (`registry/ratification.toml`; RFD 0017, T2.5).

**Marking.** `reserve = true`, as every `founding` RFD (RFD 0017, T1). It takes up the matter of RFDs 0006, 0011 and 0025, all marked (T3).

**Gates.** Under 0008 I16, questions 1 to 5 are no: no one new may enter, no account arises, no session opens another way, no role, nothing new may be done. Question 6 is yes: the exceptions' closing is a safeguard on a back door's tracking (K3's "durably") and on A6, and this RFD lets one count as closed without the verification it names. So, as I16 requires for "yes to 6 only", nothing opens without a `gate` RFD he approves. The order (the controller's ruling, 2026-12-10): PL1 takes effect when this RFD is accepted with his approval, and is *applied* to a door only by that door's own `gate` RFD, escalated and approved by him (today the draft RFD 0022), which cites this RFD, states that exception 5 is closed by this reading, not verified, and cites PL3's passing runs. No door goes to him on PL1 without its own such `gate` RFD. This RFD is accepted first; then PL1 is in force, and RFD 0022 is put to him citing it. This RFD's acceptance does not wait on 0022's; 0022 waits on this one, so there is no cycle.

**What it supersedes, and how.** RFD 0025, whole, by reference, as 0025 did 0011: *RFD 0025's text as at commit `8fb3233`, `rfd/0025-served-world-passes/README.md`, is part of this RFD, and with it RFD 0011's text as 0025 carries it. Both govern as written, except that in RFD 0011's "The door that exists" the sentence "All five close before it is served on any machine but the one where it runs today, and before any further door or tool is put to him." reads with PL1 to PL4 added after it.* Nothing else changes: K1 to K8, Z1 to Z20, 0025's readings, its "What must come next", its recorded answers and 0011's O1 to O4 stand. Exceptions 1 to 5 stay listed; exception 5 stays open for putting a further tool to him and for the milestone door being served elsewhere. This RFD's questions start at O9. From acceptance, a reference to RFD 0025, or through it to RFD 0011, in an accepted RFD or `AGENTS.md` reads as one to this RFD. Until then it names 0025 in its text only. The pull request accepting it adds `supersedes = [25]`, sets RFD 0025 `superseded` with `superseded_by = 26`, adds his approvals lines for both (RFD 0017, T2.4), and corrects `AGENTS.md`'s "Back doors", whose "close before it is served elsewhere or a further door is put to him" then differs from this RFD.

**RFD 0006 is not superseded, and no P-rule changes.** P20 (b): "Where it does not, or nobody knows, a power loss is treated as a damaged store (P25)." P25 sets the damaged file aside and restores a snapshot, or "Otherwise it stays shut and raises the alarm." P23's snapshots and P25's restore are not built, so today P20 (b) means: after a known power loss the world stays shut, and what happens next is his word. PL2 says exactly that. 0006 O1 ("whether that storage honours a flush") stays open.

Sources, read 2026-12-10: RFDs 0006, 0008 (I16), 0011, 0017, 0018, 0021, 0025; the draft RFD 0022 (`rfd` #82, "Exception 5"); the [owner record](../../docs/2026-12-04-owner-record.md), "RFD 0022's O3, and the power-loss test (2026-12-09)"; on `server`'s `main` at `0a598ff`: `crates/store/tests/crash.rs`, `scripts/lazyfs-crash-test.sh`, `.github/workflows/crash.yml`, `crates/store/src/ledger.rs`, `crates/store/src/lib.rs`, `crates/downdelving/src/uselog.rs`; `server` #40, #70, #71, #74, #78 and issue 4; the `crash` run 48473100930 on #78. Read later, 2026-12-10, on `server`'s `front-door/mcp` at `6a38bae`: `server` #78 (merged as `8757bba`), #79 (`6a38bae`), #80 (`2a83c38`), #81 (`be9cb66`), issues #82 and #83; `crates/downdelving/tests/uselog_crash.rs`, `.github/workflows/ci.yml`; the `ci` run 48596296327 and the `crash` runs 48594048640, 48480336687 and 48481544602. Where this text relies on the controller's rulings on the reviews (2026-12-10), it says so; those are the controller's, not his.

## Why

RFD 0022 cannot be put to him while exception 5 stands, and says a `gate` RFD cannot close it; it could end "by a power-loss verification, a founding RFD superseding 0025, or the milestone door removed first" (0022, "Exception 5"). This is the second.

Asked which machine would serve his world, with a power-off test on this Mac recommended, he replied at 17:36:40 UTC on 2026-12-09 (owner record, above, item 1, whole): "1. I assumed it would be on Goldentooth. Unless we're talking about just testing, in which case let's research possibilities - me holding my power button for a few seconds doesn't seem like an incredibly good test." A plan followed, with hardware for real power cuts on a Pi 5 put to him. He (`by = "ndouglas"`) wrote, whole, in the controller's Claude Code session at 20:59:37 UTC on 2026-12-09: "Yeah, let's just skip the power-loss test for the time being."

The controller then offered, at 20:59:56 UTC, among the routes (this part only quoted): "(a) Short founding RFD. It would say that until power cuts are tested, the server treats a power loss as a damaged store and restores from its ledger, which is what RFD 0006 P20(b) already calls for. Free CI crash tests would check that recovery." He (`by = "ndouglas"`) replied, whole, at 04:32:14 UTC on 2026-12-10, in a Claude Code session: "yes, route (a)".

Those words pick a route to draft and defer a test. They are not his approval of this text, which did not exist, nor an answer to any question here. "For the time being" is kept: PL4 ends this reading when a test is done. The offer promised more than exists: the ledger is replayed at every start, but no snapshot restore is built, so a damaged store keeps the world shut until he decides (PL2). His words go into the owner record with the acceptance commit (RFD 0021, L1 step 4).

## What the crash tests show, and do not

`server` #70 and #71 added `crates/store/tests/crash.rs`; #74 (merged as `0a598ff`) added the `crash` workflow, which passed on that pull request. A short kill loop runs in `ci` with every `cargo test`; `crash` runs 300 kills and 200 more on LazyFS, weekly on `main` only, by his dispatch, and on pull requests touching the store's paths. On `front-door/mcp`, #78 merged them in (`8757bba`), #80 and #81 fixed the ledger's torn-line scan (`2a83c38`, `be9cb66`), and #79 (`6a38bae`) added the use log's kill test; minor findings are `server` issues #82 and #83.

**Shown, for the store and the ledger only** (P20 a, and the ordering half of P20 b): after a process kill, and after LazyFS drops everything not synced, every answered command is still there, nothing is half applied, SQLite's `integrity_check` passes, the ledger replays to what was written, and its two copies agree or one is a valid prefix one entry short, which `ledger::open` catches up. The loop caught each of three planted ordering bugs in every one of 10 seeds.

**Shown, for the use log** (#79, ordering and recovery only): `crates/downdelving/tests/uselog_crash.rs` kills the real server at points armed on its progress, and after each kill checks that no move is stored without its `call`, that the log is a prefix of `call`, commit, `outcome`, that a torn last line is named at the next start, and that the server reopens. Its short loop runs in `ci` with every `cargo test`; `crash` runs it on LazyFS. On LazyFS it caught a planted skipped sync (`crash` run 48480336687, failure) and passed after the revert (48481544602); the plain kill loop cannot catch that, as a process kill keeps the page cache.

**On the door's code** (PL1; PL3 item 1). On `front-door/mcp` at `6a38bae`, the code RFD 0022 puts to him: `ci` run 48596296327 (push) passed, its `cargo test` running the short kill loops of the store and ledger (one loop over both) and of the use log. `crash` run 48594048640 passed on #79's final head `b17f4fc`, whose tree is identical to `6a38bae`'s (`fc2885f`) and which contains its base: a run on an identical tree, not on the merge commit, on which the App cannot dispatch `crash`. On #78 before its merge, `crash` had failed to compile (run 48473100930, 2026-12-10T04:35:28Z).

**Not shown:**

- *The use log beyond a kill.* Its test, like the store's, shows ordering and recovery after a process kill, and on LazyFS after unsynced data is dropped; nothing more. It runs on `front-door/mcp`; it is not on `server`'s `main`.
- *Any real storage.* In the test's words: "That any real storage honours a flush. Nothing here cuts power to a device." Nor dm-log-writes, which the test names as the next step. Whether this Mac's disk honours `F_FULLFSYNC`, which the store, ledger and use log all ask for, is unknown. So 0006 O1 stays open.

## Proposal

### The fixed ground

PL1 to PL4 are fixed. Changing any of them takes a superseding founding RFD, escalated (the controller's ruling, following the dissenter).

**PL1. Exception 5, closed for putting doors to him.** Exception 5 counts as closed for putting a further door to him (the "door" in "before any further door or tool is put to him"), and for nothing else, while PL2 and PL3 are met and nothing in PL4 has happened. A door here includes the tools its own `gate` RFD puts to him with it, and PL3 item 1 binds them on that commit. It stays open for putting a further tool to him, meaning a tool added to a door already registered (the controller's ruling, 2026-12-10: such a tool joins by an accepted RFD under 0022 S3 or as a question under I17, not by the door's own `gate` RFD, so PL3's runs on that door's commit would not bind it), and for the milestone door being served on any other machine. "Durably" stays unverified against power loss: any RFD that puts a door to him on this reading says so in its Decision, and cites this RFD.

**PL2. A known power loss keeps the world shut until he decides.** This applies 0006 P20 (b) and P25 as written, to the machine serving his world, whose storage is not shown to honour a flush.

1. *What counts.* The serving machine lost power or was hard-reset while the server ran, or nobody can tell. The first project session to use the door after any server start reads the use log: a run with no `stop` is an unclean end, and the session then reads the machine's own record (on macOS, the previous shutdown cause). A power loss, a hard reset, or no answer counts.
2. *The world stays shut.* The store is treated as damaged; with no snapshot restore built, the world does not serve again without his recorded word. The server itself checks only the ledger when it opens (`ledger::open`, A6); it checks nothing else.
3. *Evidence, not permission.* Before asking him, a project session reads, changing nothing (0011 Z2): whether the ledger opens whole, and SQLite's `integrity_check` on a copy of the store. Passing checks do not reopen the world: they cannot see a lost tail, which is the risk P20 (b) exists for.
4. *Passes.* When he lets it serve again, every live project pass is rotated first (0025 Z18), since a revocation the server answered may be lost. No session touches his pass, his sign-in or the porter (RFD 0019 M5); his own pass is his to renew.
5. *Report.* An issue in `server` within a day: what was found, what he decided, and that a lost answered entry cannot be ruled out.

PL2 binds sessions by honesty; no code enforces it. A power loss that no one notices, and that leaves no unclean run (the server not running, say), sets PL2 off for no one, and PL1 goes on holding. That is the silent case of "What is risked", and PL4 item 3 cannot fire for it either.

**PL3. Crash tests on the code put to him.** What runs, as GitHub runs it today (the controller's ruling): `ci`, with the short kill loops of the store and ledger and of the use log, on every pull request and push; `crash`, the long loops and LazyFS, on pull requests touching the store's paths (`crates/store/**`, `Cargo.lock`, the script, the workflow), by his dispatch, and weekly on `server`'s `main` only, as GitHub makes scheduled runs only on the default branch. The code put to him is today on `front-door/mcp`, since #78 merged the store's tests into it (`8757bba`), a correction of "once #78 merges". `main` has no use-log test until RFD 0022's S8 item 2 merges that branch into it.

1. PL1 holds for a door only if, on the commit its `gate` RFD puts to him, the short kill loops of the store, the ledger and the use log pass, and `crash` has passed on that commit's tree. "Failed" and "not run" both count as not passing. That RFD cites the runs.
2. Until the use log's kill test exists and passes there, PL1 holds for no door.
3. A `server` pull request that changes how the store, ledger or use log write or sync merges only with those tests passing on it. One that changes the use log's write or sync path waits for a `crash` run on its tree, which, until his edit to `crash.yml` adding path triggers for the use log's and the door's paths (queued for him), only his dispatch can start.
4. While any of them fails on `main` or on such a branch, or has not passed on the commit put to him, PL1 does not hold for a door built there.

**PL4. What ends the reading.** PL1 stops holding, and exception 5 is open again for putting doors to him, when any of these happens; it is reported in an issue here:

1. *A test:* a power-loss verification of the serving machine's storage, reviewed by a fresh session, recorded in `server` issue 4. Exception 5 then closes outright, for this machine, and this reading is spent.
2. *Another machine or disk:* his world, its data directory or the ledger's second copy moves to other hardware, Goldentooth included. The new home needs its own test or a new reading.
3. *An observed loss:* an answered command, ledger entry or use-log record found missing after a crash or power loss. It cannot fire for a silent loss.
4. *PL2 skipped:* after a power loss as PL2 item 1 has it, the world served again without his recorded word.
5. *Graver records:* the ledger on a served world is about to hold a quarantine or redaction. Losing one could republish a real person's details (RFD 0017 V1.3, V1.5).
6. *Outsiders:* a world served on this reading is about to admit anyone but him and project sessions. The `gate` RFD doing so must close exception 5 by test or argue a new reading.

## What is risked

On storage that answers a flush it has not done, a power cut can lose writes the server already answered for. The crash tests cannot see this, and the ledger's two copies, both on the one machine and usually behind one power supply, can lose the same tail. Each copy's chain is then whole and the two agree, so the ledger opens without knowing.

| What | Lost by a power cut on such storage | How bad | What limits it |
|---|---|---|---|
| Live state (positions, clock, holds) | The last moves; or a damaged file | Low: a game, his and two project accounts | P24 already accepts losing recent play; PL2 keeps it shut |
| Ledger: a pass record or binding | A pass stops working, or a binding is gone | Low: fails closed; he signs in again | Re-enrolment at the porter, his alone |
| Ledger: a revocation | A revoked pass is honoured again | Medium: fails open | Expiry (24 h project, 7-day cap; 30 days his); PL2 item 4 rotates project passes |
| Use log: a back-door call | A use carried out with no surviving record | Medium: K3's tracking | The door is local, his user only (0011 K2, its entry) |
| Ledger: quarantine, redaction | A real person's details back | High | None exist yet; PL4 item 5 ends the reading first |

If the loss goes unnoticed (PL2's last paragraph), only expiry and the table's other limits apply. P32's second device limits one disk failing, not one power cut. A second copy on another machine with its own power would turn a silent loss into a mismatch that keeps the server shut; it is not required here (O10). Most of this is also the risk the milestone door has run since he allowed it.

## His reserve

"Don't spend me into the poor house, don't get me fired, don't get me shunned by the internet, don't get me remembered as a traitor to humanity for prompting the invention of the Torment Nexus, etc." (owner record, "Autonomy, a budget, the PDS and the domain, and the scope of his veto").

- *Money:* no hardware or plug bought; CI on GitHub's free runners. Model use is this RFD's review and PL3's test only.
- *Fired, shunned:* nothing leaves his machine; nothing public beyond the repositories.
- *Torment Nexus:* nothing new for agents. The data at risk is his game's and his agents', with no outsider in it (PL4 item 6), and the worst kind, a person's details, is excluded (item 5). Both are fixed.

## What this leaves open

- 0006 O1, and the power-loss test, deferred by him "for the time being".
- The use log's kill test (PL3), and `crash` passing on `front-door/mcp`: both done (#79; "What the crash tests show, and do not"), and to be kept passing (PL3). Until `crash.yml`'s path triggers cover the use log's and the door's paths (his edit, queued), a pull request changing the use log's write or sync path waits for a `crash` run he dispatches (PL3 item 3).
- RFD 0022 must cite this RFD under "Exception 5", say exception 5 is closed by reading, not test, and cite PL3's runs (PL1).
- P23 to P25, snapshots and unattended restore; a check the server itself runs after an unclean end, which would make PL2 enforced, not remembered.

## Alternatives

- *The test now:* a smart plug on a Pi 5, or a rig; he skipped it. A power-button test on this Mac he judged weak.
- *Remove the milestone door first* (0022 O2): he could not play his world until a later RFD.
- *A `gate` RFD's reading:* it cannot read founding text (0022).
- *Reopen the world when the checks pass:* looser than P20 (b), and blind to a lost tail.
- *Waive exception 5 outright:* PL4 keeps it honest; an open-ended waiver would hide that durability is unverified.

## Open questions

**For the project owner.** RFD 0011's O1 to O4 and 0025's O5 to O8 stand as left; this RFD answers none of them.

- **O9. Scope.** Default: this machine only. Asked "May a Pi 5 be the world's home, and may I run the CI tests (step 1)?", you replied at 17:44:36 UTC on 2026-12-09, whole: "a. Yes." (owner record, above, read there as allowing a Pi 5 as your world's home). So this reading likely covers only the time before that move, which brings the power-loss test back (PL4 item 2).
- **O10. A second ledger copy on another machine.** Default: not required while only you and project sessions play.
