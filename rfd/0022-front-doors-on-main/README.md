+++
number = 22
title = "Front doors on main, off by default"
state = "discussion"
kind = "gate"
reserve = true
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-08-front-door-gate-author" },
]
+++

# Front doors on main, off by default

## Decision

**In short, for the project owner:**

1. *What changes.* Today `server`'s `doors` job fails any build of `main` that carries a front door (RFD 0011, Z6), so the MCP door is built only on the branch `front-door/mcp`. After this RFD a build of `main` may carry a front door that is off unless a setting turns it on, if an accepted `gate` RFD admits that door by name and `registry/front-doors.toml` lists it. This RFD admits one: `mcp-front-door`, MCP on a local socket with a pass, on with `[mcp] door = true`.
2. *What stays.* No front door is on anywhere but a test instance; turning one on elsewhere still takes gate 3's RFD (RFD 0008, G2; RFD 0012, W2). Back doors are checked exactly as now. Your pass is still yours alone, and project sessions still get no passes and keep the milestone's door (RFD 0019, O2 and O3 at their defaults). No gate opens.
3. *What rests on honesty.* That nobody turns the door on with a served world's data directory: no deployment files exist yet, and the binary cannot tell a test instance from a served world. That the default is off: tests and review check it, the `doors` job cannot. And, until the switch, that approvals are yours.
4. *What rests on a reading.* The milestone door's entry says to remove it "when an authenticated front door exists". This RFD reads that as a front door in service, which none is until gate 3's RFD. Approving this RFD settles that reading.
5. *Asked first, on its own* (O1). RFD 0011 says the milestone door's five standing exceptions close "before any further door or tool is put to him". Four are closed. Whether the fifth, power loss, closes on RFD 0006 P20 (b) is yours. Unanswered, it stays open and the rest of this RFD is not put to you.
6. *One more question* (O2): whether the new registry stays under your code-owner review. Unanswered, it does. The companion `rfd-check` pull request also needs your review.

**Kind.** `gate`. It replaces part of 0011's Z6, a *(gate)* default, by name, as RFD 0008's rule for kinds requires. Under 0008 I16, question 6 is yes (a *(gate)* default, and the check that tracks doors); 1 to 5 are no, since the door is off on every server that is not a test instance. So the "yes to 6 only" path applies, as for RFDs 0017, 0019 and 0021: escalated and needing his approval, without G2's exercise, adversarial review or way back. It changes no fixed rule, so it is not `founding`.

**Marking.** `reserve = true`, as every `gate` RFD (RFD 0017, T1), and on its own grounds: it takes up the matter of RFDs 0008, 0011 and 0012, all marked (T3), and it widens what reaches `main`, which is in doubt under V1.6 (V2).

**What it changes, by name.**

- *0011 Z6*: step 4 and the format clause are replaced by S1 and S2. Steps 1 to 3, 5 and 6, "At which commit", and "What it does not do" stand.
- *0012 W1*: its paragraph "*Proposed, not in force:* … Until then a front door is built only on a branch and run only in a test instance" is replaced by S1 to S4.

Unchanged, and still holding: 0008 G1 to G6 and its facts; 0011 K1 to K5, Z1, Z5, Z10 and "The door that exists"; 0012 F1 to F5 and W2 to W22; 0019 M5, M11, O2 and O3.

Sources, read 2026-12-08: the RFDs cited; `CODEOWNERS`; both registries; `rfd-check` at ae5d9cb; `server` at 72e7886 and `front-door/mcp` at 97028f9; `server` issue 4; the [owner record](../../docs/2026-12-04-owner-record.md).

## Why

Under Z6 the MCP door (0012 W6) cannot reach `main`. The session machinery merged there (`server` #35 to #39, #42); the listener, pass check and MCP surface sit on `front-door/mcp` (#43; B2 and B3 to follow), drifting as `main` moves. W1 names the way out: a `gate` RFD naming Z6.

## How to read this

**Settled**, and not decided again. Nothing here quotes him except where it says so.

- "Each front door is off unless a setting in `server`'s reviewed deployment files turns it on (0008 I18), which anywhere but a test instance is for a gate RFD alone. Any project session may turn one off, and reports" (W2).
- A test instance "holds no live state of the admitted world, and opens a session for nobody but the project owner and project sessions" (0008 I15); a served world is on any other server (0011).
- The porter's interface is already on `main` and off by default, "turned on only for a test instance" until gate RFDs replace facts 2, 3 and 5 (0019 M11). This RFD gives a front door the same standing.

## Proposal

### The fixed ground

Changing one takes a superseding `gate` RFD, escalated.

- **Q1. Off, and on only in a test instance.** A front door carried by a build of `server`'s `main` is off unless a setting turns it on. Until an accepted gate RFD replaces 0008's fact 3 and names the door, it is turned on only in a test instance, never with a served world's data directory. So fact 3 stays true on every server that is not a test instance.
- **Q2. Admitted by name.** No build of `main` passes the `doors` job while it carries a front door that no accepted or committed `gate` RFD admits by its `id`. Nothing the build prints of that door is wider than its entry in `registry/front-doors.toml`, which names that RFD.
- **Q3. Back doors as now.** Every check Z6 makes of a back door stands. A door passes as a front door only if its row says `kind = "front"` and `authentication = "pass"`, and its `id` has an entry in `registry/front-doors.toml` and none in `registry/back-doors.toml`. No row is checked against the other registry. So no back door passes by being called a front door.

### Everything else is a default

S1 to S7 govern provisionally once this RFD is accepted. Each is marked *(gate)*, *(process)* or *(engine)*. 0008's rule for kinds and 0011's five limits apply. A replacement that loosens S1 to S4 is escalated and needs him.

**S1. The build check, step 4** *(gate)*. In place of Z6 step 4:

4. From that checkout it runs `rfd-check doors --exposed <file> --today <UTC date>`. It fails if either registry is malformed, if an `id` is in both, or if `format` is unknown.
   - *A row of kind `tool`* is checked exactly as Z6 step 4 has it.
   - *A row of kind `front`* fails unless all of these hold:
     - an entry in `registry/front-doors.toml` has its `id`;
     - that entry's `rfd` is a `gate` RFD whose state is `accepted` or `committed`;
     - the row prints a `setting`, equal to the entry's;
     - its `authentication` is `pass`;
     - its `transport` equals the entry's;
     - its methods are among Z5's fixed methods and `tools/call`;
     - every tool and argument it prints is in the entry, of the same type, with only listed values, as for a `tool` entry.
   - *An internal interface* is checked as now.

Step 5 holds for front doors too. A build may be narrower than its entry, and an entry with no door in the build is no failure.

**S2. Format 2** *(gate)*. `doors` prints `format = 2`. It is format 1 with two additions:

- a row may have `kind = "front"`, which requires `setting` and `authentication`, and may print `log` (W21's file) in place of `use_log`;
- an `[[interface]]` table may print its `setting` (0019 M11, "Printing it").

`rfd-check` reads format 1 and format 2, and format 1 has no front rows. Anything else is unknown and fails.

**S3. The registry of front doors** *(gate)*. `registry/front-doors.toml` holds one `[[door]]` for each front door a build of `main` may carry. Each entry has:

- `id`, `what`, `transport`, `authentication = "pass"`, `setting`, `added`;
- `rfd`, the number of the `gate` RFD that admits the door;
- `[[door.tool]]` tables with `name` and `arguments`, in Z4's types.

It has no `word` and no removal condition: a front door is admitted by an RFD he approves, and its RFDs govern what its tools do and record (RFD 0012).

*The admitting act is the RFD's acceptance.* The entry is needed and not enough: S1 fails while its `rfd` is in any other state, abandoned or superseded included. An entry names only a door its RFD names. A tool or argument joins an entry only by the pull request that carries out an accepted RFD naming that command (W11). His review catches a wrong number (O2). Narrowing, or removing an entry once its door has left `server`, needs no word of his.

This RFD admits one door:

| Key | Value |
|---|---|
| `id` | `mcp-front-door` |
| `transport` | `unix-socket` (`<data>/mcp/mcp.sock`, 0600 in 0700) |
| `authentication` | `pass`, on the connection's first line (W5) |
| `setting` | `[mcp] door = true, in the configuration read at start` |
| tools | `look`, `go`, `attach`, `detach`, `wait`, with the arguments the evidence section records from B2 |

**S4. What carrying it permits and forbids** *(gate)*.

- *Permits:* merging the door's code to `main`; turning it on in CI tests and scratch test instances, with fake DIDs and passes admitted through the porter's interface, as `server`'s `tests/interface.rs` does.
- *Forbids:* turning it on anywhere but a test instance, which stays for a gate RFD alone (W2); with a served world's data directory, the milestone's on his machine included; or in a served world's configuration, by deployment files or by hand (0011 Z2).
- *A standing test instance* needs deployment files, his to review under `server`'s `CODEOWNERS`. Any project session may turn the door off, and reports (W2).

The porter's interface is off on a served world too (M11), so no pass exists there for the door to prove. That is a second line of defence, not the rule.

**S5. One door or the other** *(engine)*. In a run with a front door on, no back door is bound: the narrowing `front-door/mcp` already makes, which Z3 step 5 lets go first. So no back-door session crosses W8's "a character has at most one session", and Z10 holds. Binding both is a widening, for gate 3's RFD.

**S6. Before it is put to him** *(process)*.

1. B2 and B3 are merged into `front-door/mcp` after their own reviews.
2. The trial in "Evidence" is run and reported in a `server` issue naming no DID, and the section is filled from it.
3. This RFD is marked ready for review only then. It takes two reviews, a generalist and a dissenter.
4. O1 is put to him first, on its own (see "Exception 5").

**S7. Rollout** *(process)*.

1. *The companion pull request on `rfd`* changes `tools/rfd-check` (`exposed.rs` for format 2 and S1, a loader for the new registry, a format-2 fixture and tests) and adds `registry/front-doors.toml` with S3's entry and, per O2, its `CODEOWNERS` line or none. `tools/` and new files are his under `CODEOWNERS` (`*`; 0017 T5, kept by RFD 0021). So it is put to him with this RFD, for one sitting, and merges only after this RFD's acceptance commit. Its reviewer also compares by hand (Z6, "What it does not do").
2. *Acceptance* follows RFD 0021 L1, in S6's order.
3. *On `server`,* the branch's `doors` prints format 2. The pull request from `front-door/mcp` to `main` says `Gates: gate 3, fact 3; gate 5, fact 5`, and that both stay true because the door is off. It merges after its own review, once the `doors` job passes against `rfd`'s `main`.
4. *The way back:* removing the entry fails every later build of `main` until the code is gone.

## Exception 5, and when this is put to him

0011, "The door that exists", lists five ways the milestone's door falls short of K1 and K3. "All five close … before any further door or tool is put to him." Asking him to approve this RFD puts a door to him: it lets the MCP door onto `main`. Reading that otherwise would be doubt, and doubt means inside (V2).

Exceptions 1 to 4 are closed. The entry quotes him and states the tools and arguments (1). `server`'s door logs each connection before a session opens and each request with an unknown method (2, 4; `crates/downdelving/src/door.rs` at 72e7886). Issue 3 is closed (3).

Exception 5 reads: "'Durably' is not verified against power loss or a full disk (issue 4)."

- *A full disk:* verified by `server` #40: ENOSPC injected at each record, a filled APFS image by hand, and kills at each point of a call (issue 4, comment of 2026-12-08).
- *Power loss:* cannot be tested. #40 gave the store `F_FULLFSYNC` on macOS, as the use log and ledger had. What remains rests on RFD 0006 P20 (b): "Against power loss the same holds only on storage that honours a flush. Where it does not, or nobody knows, a power loss is treated as a damaged store (P25)." Whether his cluster's storage honours a flush is 0006 O1, unanswered.

Whether that closes exception 5 turns on what "verified" means in a founding RFD, which is not the author's to decide. So:

- *The order.* O1 is put to him first and on its own, in the same sitting. Asking it puts no door to him: it concerns the existing door's record and asks for nothing new.
- *If he answers that it is closed,* the rest is then put to him. His words go into the owner record with the rest (L1, step 4), or by their own pull request if the rest does not follow.
- *If he answers otherwise, or not at all,* the default stands. Nothing more of this RFD is put to him, and it stays in `discussion`, its pull request saying why. Nothing else waits on it: the branch work goes on.
- *A bare "Approved."* answers no question, as always. O1 needs words that answer it.

## Evidence: the trial on a test instance

> **Placeholder.** Nothing below is a result. This section is filled when B3 is merged into `front-door/mcp` and the trial listed below has been run and reported. Until then this RFD is a draft and is not reviewed.

G2's "exercised apart from the world in service" is not required of a "yes to 6 only" RFD; S6 makes it a condition of this one, so that what reaches `main` has run. So far, B1 (`server` #43) is merged into the branch; its CI ran the door's tests on Linux, and the `doors` job failed, as W1 says it must.

To be filled: the commits of B1 to B3 and the head tried; the CI test (`tests/front_door.rs`), its walk and what it greps the logs for; the run by hand on macOS from a Claude Code session, with a scratch data directory and a fake pass, deleted afterwards; whether a harness times out before W16's 120 seconds; the `server` issue reporting it; and what is not proved (the operator and the superuser can read the pass file, W5; 0019 M18). No session touches his porter, browser, pass or data (0019 M5).

## What this does not decide

- *Who may use the door.* 0019 O2 (his pass is his alone) and O3 (no passes for project sessions, who keep the milestone's door) stand at their defaults, so the door serves fake passes only. No session gets a pass.
- *Gate 3:* serving any front door beyond a test instance, MCP from another machine, SSH, telnet. Each is its own `gate` RFD under G2.
- *Retiring the milestone door,* which needs 0019 O3's gap closed, gate 3's RFD, then 0011 Z3 step 7.
- *0011 Z8's per-connection peer check* for the milestone door, still unbuilt (the front door has one); and `registry/gates.toml`, which does not exist (0008 I18).

## What this leaves open

What gate 3's RFD asks of the job once a door is in service; whether format 2's interface `setting` becomes required.

## Alternatives

- *W1 as proposed:* pass a front door only where an accepted gate fact names it. None can until gate 3's RFD, so the door would stay on a drifting branch, while G2 wants the mechanism first.
- *A `tool` entry in `back-doors.toml`.* A front door is not a back door (0012, terms), and the job would check the wrong things.
- *A compile-time feature,* or printing the door only when on. Z5 forbids both.
- *The entry as the admitting act.* A gate default changes only by an RFD he approves (I16, question 6).
- *`registry/gates.toml`.* It holds facts (I18), and an off door is no fact.

## Open questions

**For the project owner.** Neither is decided here. Each default is the narrower choice. A bare "Approved." answers neither.

- **O1. Exception 5 (a safeguard; 0011 K3, "The door that exists"; 0006 P20).** A full disk is tested. Power loss cannot be, and rests on storage that honours a flush, which for your cluster is 0006 O1. Do you count exception 5 closed on that basis? *Unanswered:* not closed. This RFD is not put to you, and stays in discussion (see "Exception 5").
- **O2. Your review of `registry/front-doors.toml` (his oversight; 0017 T5).** You released the back-door, role and gate registries from your code-owner review, replying "I agree with your suggested resolution." (owner record, "Answer on RFD 0017's U1", 2026-12-06). The new file is not among them. Should it stay yours? *Unanswered:* it stays yours, since a wrong `rfd` number there is what lets a door onto `main`.
