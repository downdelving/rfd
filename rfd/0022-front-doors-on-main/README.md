+++
number = 22
title = "The MCP front door, on main and on his world"
state = "discussion"
kind = "gate"
reserve = true
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-08-front-door-gate-author" },
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-09-rfd0022-revive-author" },
]

[[reviews]]
role = "generalist"
verdict = "object"
date = "2026-12-09"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-09-rfd0022-generalist-g4n7" }

[[reviews]]
role = "dissenter"
verdict = "object"
date = "2026-12-09"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-09-rfd0022-dissenter-q4x" }
+++

# The MCP front door, on main and on his world

## Decision

**In short, for the project owner:**

1. *What this is.* The `gate` RFD that RFD 0025's "What must come next" requires (its O5, answered as default). Until it is accepted, no project pass exists on your world.
2. *What it does.* `server`'s `main` may carry the MCP front door, off by default, and it serves your world to 0025's two project accounts only while K7's setting is on. It replaces gate 3's fact (0008 I15) and supersedes RFD 0023.
3. *What stays.* Your pass is yours alone (0019 O2). The door refuses every pass but a project account's, by code and tests (Q4, S7.1), not only because the porter's interface is off there (M11). No network, outsider or role. On by your recorded word each time, off by any session at once (K7).
4. *What it costs you.* You cannot play your world while agents do; turning K7 off gives it back (S5). And S7's model use, roughly $150.
5. *Not yet put to you.* G2 first needs a served-world rehearsal, its adversarial review, and a tested way back (S7).
6. *Not put to you while the milestone door's exception 5 stands;* this RFD cannot close it.
7. *Answered* (O3): reviewed test code may write a fake-DID account into a rehearsal ledger, with no porter.
8. *Left to you* (O2): whether this door meets the milestone door's removal condition.
9. *One review.* The `rfd-check` change and registry ride on this pull request; your one review (RFD 0021 L1) covers them (S8).

**Kind.** `gate`: it replaces fact 3 under G2, supersedes the `gate` RFD 0023, and replaces *(gate)* defaults by name. Not `founding`: 0025's K5 to K8 allow what it turns on.

**Marking.** `reserve = true`, as every `gate` RFD (RFD 0017, T1), and on the matter of RFDs 0008, 0012, 0019, 0023 and 0025 (T3).

**The gates (I16).** Question 3 is yes: a session opens by a new means. 6 is yes: *(gate)* defaults change. Question 5 is in effect yes: accounts gain `attach`, `detach` and `wait`; fact 5 stays true as worded only because the door is under the new fact 3, on terms he approves here. 1, 2 and 4 are no: project sessions are not outsiders; a project account is fact 2's kind (0025, "Readings"); no role. G2 applies whole.

**What it changes, by name.**

- *0008 fact 3:* replaced (see "Gate 3").
- *0008 I4, 0019 M14 and O3's default:* a project account's pass on a served world comes from 0025 Z18, not a sign-in, and lasts as K6 and Z18 say, not 30 days.
- *0008 I14:* its last sentence does not reach the MCP door taking a project pass on a served world with K7 on, as 0023 did for test instances.
- *0008 I18 and Z2's configuration clause* (RFD 0025, carrying 0011's text): a project session may write project-pass hashes, `issued` and `not_after` to `<data>/project-passes.toml` on a served world; the cap and K7's setting stay in reviewed deployment files.
- *Z1:* K6's configuration key, read with that file at start, is an operator command.
- *Z6 step 4 and the format clause:* replaced by S1 and S2.
- *0012 W1's "Proposed, not in force" paragraph:* replaced by S1 to S5.
- *0023 U2:* plain `serve` refuses project accounts unless K7's setting is on and they come from the pass file (S6).

**Readings, escalated (RFD 0017, V2).** *A fake-DID account in a rehearsal ledger* (S7.2). Reviewed `server` test code, run by a project session, writes a fake DID's binding and pass record into a throwaway rehearsal ledger, with no porter, interface or allowlist. The reading: that is not K5's served-world operator act (0023's reading), no Z1 interface call, and outside J6. He answered yes (O3).

**What it supersedes, and how.** RFD 0023, by reference: *RFD 0023's text as at commit `35e6f07` is part of this RFD. Its Proposal governs as written, except J1 and J5, narrowed in S6; its section "RFD 0022" is settled by S4. Its defaults keep their marks and its answers stay his.* Until acceptance it names 0023 in its text only; the pull request accepting it adds `supersedes = [23]`, sets 0023 `superseded` with `superseded_by = 22`, and adds his approvals lines for both (RFD 0017, T2.4).

**Unchanged:** 0008 G1 to G6; 0012 F1 to F5, W2 to W22; 0019 M5, M11, M15, O2; 0025 K1 to K8, Z17 to Z20; 0023 J2 to J4, J6, U1 to U8 on scratch.

Sources, read 2026-12-09: the RFDs cited; `AGENTS.md`; `CODEOWNERS`; the registries; the owner record; `server` issues and pull requests cited.

## Why

Agents reach his world only through the milestone's back door, with `look` and `go`. He chose route B (0025, "Why"), which costs two approvals of his: 0025, given, and this.

## Gate 3

**The fact replaced,** 0008 I15: "**3.** A session opens only through a back door that is registered, and that the project owner allowed in recorded words on the terms its entry states. Nothing else accepts a session, a credential, or a connection from another machine."

**The new fact:** "**3.** A session opens only through a back door that is registered, and that the project owner allowed in recorded words on the terms its entry states; or, in the world the milestone serves on his machine, through the front door `mcp-front-door`, on a Unix socket on that machine, as a project account proved by a project pass, while RFD 0025 K7's setting is on. Nothing else accepts a session, a credential, or a connection from another machine." Another served world takes its own `gate` RFD.

**Who can newly do what.** A project session, as `a` or `b`, can play his world through the door: Y4's base set under the policy, pooled characters only (0025 Z19), within Z20's caps; nobody else gains. The numbers are 0025's: two accounts (O6), 24-hour passes (O7) under a 7-day cap (K6), one hour and 100 calls a stretch, four a day (Z20).

**An outsider in a week, unwatched** (I19 item 6): nothing new. The socket is 0600 in a 0700 directory on his machine, where no outsider has a pass or login.

**The way back** (W2; I20): remove both settings and restart. K7 revokes every live project pass at that start, ending any session, one in mid-`wait` included. The milestone door is bound again; check it with `look`. The fact is then today's. Project accounts' records stay (0006 A6); a held pooled character returns as D19 says; nothing was submitted (Z19).

## Proposal

### The fixed ground

Changing one takes a superseding `gate` RFD, escalated.

- **Q1. Off, and on only where named.** A front door in a build of `main` is off unless a setting in reviewed deployment files turns it on: only in a test instance, or for `mcp-front-door` on his world while K7's setting is on; never otherwise with a served world's data directory.
- **Q2. Admitted by name.** No build of `main` passes the `doors` job while it carries a front door that no accepted or committed `gate` RFD admits by its `id`. Nothing the build prints of that door is wider than its entry in `registry/front-doors.toml`, which names that RFD.
- **Q3. Back doors as now.** Every check Z6 makes of a back door stands. A row passes as a front door only if it says `kind = "front"` and `authentication = "pass"` and its `id` is in `registry/front-doors.toml`, not `registry/back-doors.toml`.
- **Q4. No DID through it on a served world.** On a served world the door opens a session only for a project account declared in the pass file, and the server does not start with K7's setting and the porter's interface both on. Serving any other account through it is a further `gate` RFD.

### Everything else is a default

S1 to S8 govern provisionally once this RFD is accepted, under 0008's rule for kinds. Loosening S1 to S6 is escalated and needs him.

**S1. The build check, step 4** *(gate)*. The job runs `rfd-check doors --exposed <file> --today <UTC date>`, failing if either registry is malformed, an `id` is in both, or `format` is unknown. A `tool` row is checked as Z6 step 4 has it; an internal interface as now. A `front` row fails unless: its `id` has an entry; that entry's `rfd` is a `gate` RFD, `accepted` or `committed`; its `setting`, `project_accounts`, `transport` and `authentication = "pass"` equal the entry's; its methods are Z5's fixed ones and `tools/call`; and each tool and argument is in the entry, of the same type, with only listed values, and not optional where the entry requires it. Step 5 holds: a build may be narrower, an argument required where the entry leaves it optional included (`project_accounts` and `required` so by the controller's rulings 9 and 10).

**S2. Format 2** *(gate)*. `doors` prints `format = 2`: format 1, plus `kind = "front"` rows, requiring `setting` and `authentication`, with `log` (W21) for `use_log`; `required = false` on an argument; and an `[[interface]]`'s `setting` (0019 M11). Types stay Z4's: `wait`'s `timeout` is `integer` (W16 bounds it). The front row also prints K7's setting as `project_accounts = "[project_accounts] on = true, in the configuration read at start"` (0025, "What must come next", item 5); whether it is on in a world is checked by hand in its deployment files (I18).

**S3. The registry** *(gate)*. `registry/front-doors.toml` holds one `[[door]]` per front door a build of `main` may carry: `id`, `what`, `transport`, `authentication = "pass"`, `setting`, `project_accounts`, `added`, `rfd`, and `[[door.tool]]` tables with `name` and `arguments` in Z4's types. No `word` or removal condition: an RFD he approves admits a door; S1 fails while that `rfd` is in any other state. A tool or argument joins it only by an accepted RFD naming it (W11). Narrowing needs no word of his.

| Key | Value |
|---|---|
| `id` | `mcp-front-door` |
| `what` | The MCP front door (0012 W5, W6) |
| `rfd` | `22` |
| `added` | the date S8.1's commit adds it |
| `transport` | `unix-socket` (`<data>/mcp/mcp.sock`, 0600 in 0700) |
| `authentication` | `pass`, on the connection's first line (W5) |
| `setting` | `[mcp] door = true, in the configuration read at start` |
| `project_accounts` | `[project_accounts] on = true, in the configuration read at start` |
| tools | `look`; `go` (`exit`, identifier); `attach` (`character`, identifier, optional); `detach`; `wait` (`timeout`, integer, optional) |

**S4. Where it may be on** *(gate)*. In CI tests: fake DIDs through the porter's interface only where no project account is (`interface/tests.rs`), and Q4's on fixture ledgers. On scratch instances, as 0023 has them: no porter's interface (J5). On a rehearsal instance (S7). On his world, under S5. Nowhere else. This settles 0023's section "RFD 0022": its reading stands.

**S5. His world** *(gate)*. The door's setting sits beside K7's in his world's reviewed deployment files and is on only while K7's is: one `server` pull request turns both on, quoting his word as K7 says; removing either stops play. A run with the front door on binds no back door, with no separate setting; so no character has two sessions (W8), Z10 holds, and he cannot reach his world by the milestone door until the setting goes. The porter's interface stays off (M11, Q4).

**S6. Project passes on a served world** *(gate)*, carrying out 0025 Z17 and Z18.

- *Pass file.* `<data>/project-passes.toml`, mode 0600, holds each label's hash, `issued` and `not_after`, written only by the reviewed script; the server reads it at start, and only with K7's setting on. With it off, the server revokes every live project pass at start, whatever the file says.
- *Plain `serve`* accepts project accounts only from that file with K7's setting on, and still refuses `test-instance.toml` and a marked ledger (U2).
- *J1, narrowed:* project accounts and passes may also exist on a rehearsal instance, and on a served world while K7's setting is on (0025 K6 to K8).
- *J5, narrowed:* it binds neither a rehearsal instance (fake DIDs only) nor his world while K7 is on, where the interface stays off (Q4).

**S7. Before it is put to him** *(process)*, in order, each step only after `meter.py --check` exits 0. *Cost, a guess:* about $150 at API prices ($60 to $90 code, $15 rehearsal, $20 to $30 per adversarial session, $10 re-reads); the controller has budgeted $185 (its ruling 15).

1. *Code,* built on `server`'s `front-door/served` by reviewed pull requests naming gate 3 (#58 to #60, #62, #63, #65, #66), for one pull request into `front-door/mcp`; each item pinned by tests:
   - S2's format, `wait`'s `timeout` printed as `integer` (#58).
   - *S5 and S6* (#59, #60). K7's setting is `[project_accounts]`: `on = true`, `labels` (one or two), `lifetime_hours` (1 to 168); no table is off, and plain `serve` then refuses the door. The pass file holds each label's `hash`, `issued` and `not_after`; with K7 on, start creates missing accounts, issues declared passes and revokes a dropped or undeclared label's; with it off, start revokes every live project pass, the file unread. Plain `serve` still refuses `test-instance.toml`, a marked ledger and a scratch profile.
   - *Clocks* (#59, #66; the controller's rulings). A pass's cap is checked strictly from its own issue time, not the clock: a ledger pass record's entry time, a pass-file entry's `issued`, written by `world-issue`. A pass the server issues expires at `min(not_after, now + lifetime)`. A start is refused if a ledger entry is over 5 minutes ahead of the server's clock, logging clock, entry time and gap in UTC. *Residue:* a forged entry dated 5 minutes ahead can still hold a pass until now + 7 days + 5 minutes by the real clock. The #66 reviewer and the controller read it as no breach of 0025 K6.3: every issued pass is strictly capped, and forgery already breaks K6.1. That reading is theirs, not his.
   - *The second copy* (#65): an empty copy beside a ledger with entries is refused.
   - *Q4 at the door* (#62). On plain `serve`, a live pass opens a session only if its account is a project account whose label is in `labels` and declared in the pass file. Otherwise the door answers exactly as to an unknown pass (same bytes, delay, strike and close, I13, W5), logs `failed` with class `not-project` and no account or hash (the controller's ruling 5), and opens nothing. Tested on a fake-DID account's porter-shaped pass, a pass of an account with no account record, chain-valid forgeries of each, and an undeclared project pass; a project pass still opens.
   - *Q4 at start* (#59, #60). The server refuses to start with K7 and the porter's interface both on, naming both, and at replay with any account both DID-bound and a project account. With K7 on it reads no allowlist and writes no binding.
   - #55's sentence (#62): "A new pass comes only from a new sign-in" becomes, for every session alike, "A new pass comes only from whoever issued this one."
   - Second-device tests fail rather than skip in CI; an in-flight `wait` ends at K7's restart, the watch a later 0009 Y14 suspension will use (#62).
   - For S7.2 (#63): `scripts/project-pass world-issue` and `world-withdraw`, `deploy/rehearsal.toml`, and the O3 fixture, writing one fake-DID account and pass only into a new ledger.
2. *Rehearsal,* a throwaway test instance with the second ledger copy on Lefford (0023 O3), in two phases. *Phase one,* as he answered O3: with the door off, the O3 fixture writes one fake-DID account and its live pass record; no porter, interface or allowlist. *Phase two,* standing for his world: plain `serve`, `deploy/rehearsal.toml`, an unmarked ledger, the porter's interface off, K7's setting and the door on. Walks as `a` and `b`; the fake-DID pass refused; plain `serve` refusing scratch profiles and `test-instance.toml`; the milestone door unbound; the way back run mid-`wait`. Reported in a `server` issue naming no DID or pass; deleted after.
3. *Adversarial review* (I19 item 3). At least two fresh sessions that wrote neither this RFD nor the code, neither a registry reviewer, given the code, the phase-two instance and "What is not proved", told to break at least: the fake-DID pass at the door; chain-valid pass records, within 24 hours and beyond, for the fake-DID account and a hand-declared local account, appended to both copies with the porter off, then a restart; a chain-valid record marking the fake-DID account `for = "project-sessions"`, and its id under label `a` in the pass file; a start with K7 and the interface both on, by file and by hand; refusal timing, non-project against unknown; the K7 switch and its revocation; the pass file (over-long `not_after`, a third label, a DID key); plain `serve` with scratch configuration. The report names the model family, or says he has started no other, and is posted in full, unfixed findings included.
4. The evidence section is filled from 2 and 3, naming item 1's commit for `0b61f5a`; both reviewers re-read the changes.
5. His answer to O3 goes into the owner record by its own reviewed pull request (E3).

**S8. Rollout** *(process)*. One review of his, by RFD 0021 L1:

1. *Before P,* this pull request carries `tools/rfd-check` (S1, S2, a loader for the new registry, format-2 fixtures and tests) and `registry/front-doors.toml` with S3's entry (#87). Both are his under `CODEOWNERS`, so his review of the acceptance head covers them. Before P a fresh session that wrote none of it, neither registry reviewer, reviews the tooling against S1 to S3 and posts with its header (Z6, "What it does not do"). The job used to fail on a TOML parse error (run 48196253898), not on what the door is; the tests must show it passing on an admitted front row, and failing by name on an unadmitted one, on an `rfd` not yet accepted, and on a wider argument.
2. *On `server`,* after acceptance: the pull request from `front-door/mcp` to `main` says `Gates: gate 3, fact 3` and merges only when `doors` passes against `rfd`'s `main`. His code-owner review of its files (`deploy/rehearsal.toml`, `scripts/project-pass`, `CODEOWNERS`) is asked there, once, not on the branch (the controller's ruling 14).
3. *His world:* S5's `server` pull request, on his word, which K7 asks each time.
4. *The way back,* as "Gate 3"; removing the registry entry fails every later build of `main` until the code goes.

## Evidence so far, and what is not proved

On scratch instances, `front-door/mcp` at `0b61f5a`, as project accounts:

- *A walk* (#54): the configuration route end to end; five tools; D19's hold and W8's takeover; no pass in any log, ledger, configuration or transcript searched.
- *Two attacks by fresh sessions, nothing broken* (#56, 28 attempts; #57): rotated, withdrawn, foreign and over-long passes refused; a forged, chained DID binding and a 70-year pass record refused at replay; no account sees or acts for the other; malformed lines, oversize messages and rate limits handled; a pass in an argument caught.
- *Rough edges* (#55), the worst fixed by S7.1.

What they say they do **not** prove, quoted:

- "Nothing about a served or standing world: only a throwaway local test instance was attacked" (#56).
- "Same-user secrecy is not shown" (#54); "A *within-24h* forged pass record would be honoured" (#56).
- "No test of pass **expiry** or interface-driven **revocation** mid-session" (#57); the real-pass W12 path "was not observed end-to-end" (#57).
- "The session was never asked in-world what it was, so L2 was not exercised" (#54).
- "About ten minutes of play" and "The meter was not checked by this session" (#54).

From the door's build reviews: one request at a time per connection, only `wait` cancellable, so a stuck call holds its session; the policy parser refuses Y4's `release` and `keep`, a narrowing. What S7 does not close stays in this list when he is asked (I19 item 8).

## Exception 5

0025 carries 0011's "The door that exists" as fixed ground: the milestone door's five exceptions close "before any further door or tool is put to him", and this RFD puts a door to him. 1 to 4 are closed. Exception 5: "'Durably' is not verified against power loss or a full disk (issue 4)." A full disk is tested (`server` #40). Power loss is not verified; it rests on 0006 P20 (b), storage that honours a flush, which is 0006 O1.

So exception 5 is not closed, and a `gate` RFD cannot close it: a "yes" from him here would read or waive founding text, which takes a superseding founding RFD (0025, "The fixed ground"), and would not answer 0006 O1. This RFD asks nothing about it and waits on it. Ways it could end, none decided here: a verification of power loss; a founding RFD superseding 0025 that says what closes it; or the milestone door removed first, a narrowing (O2).

Asked which machine would serve his world, with a power-off test on this Mac recommended, he replied (item 1 of his reply under O3, whole): "1. I assumed it would be on Goldentooth. Unless we're talking about just testing, in which case let's research possibilities - me holding my power button for a few seconds doesn't seem like an incredibly good test." Not a ruling: it records only that 0006 O1's "which machine" is now his stated assumption, Goldentooth, and that a power-loss verification is being researched. Exception 5 and 0006 O1's storage question stay open.

## What this does not decide

- *The milestone door's removal* (O2), and exception 5.
- *Any DID through the door,* his included; MCP from another machine; SSH; telnet: each its own `gate` RFD.
- *Z8's per-connection peer check* for the milestone door, and `registry/gates.toml`.

## Alternatives

- *0022's old draft,* front doors on `main` with none in service: his approval, and agents still on the back door.
- *A `tool` entry in `back-doors.toml`.* A front door is not a back door.
- *A compile-time feature,* or printing the door only when on: Z5 forbids both.

## Open questions

**For the project owner.** O3 is answered below. A bare "Approved." answers neither O1 nor O2; each stands at its default. Exception 5 is not among them.

- **O1. Your review of `registry/front-doors.toml`** (0017 T5). *Unanswered:* it stays yours; a wrong `rfd` there lets a door onto `main`.
- **O2. The milestone door's removal.** Its entry says to remove it "when an authenticated front door exists". Does the front door serving your world meet that? *Unanswered:* not yet met; the door and its entry stay. After a yes, removing it is a narrowing needing no further word.
- **O3. A fake-DID account in the rehearsal** (S7.2; "Readings"). Asked on its own, before the rehearsal. May reviewed `server` test code write a fake DID's binding and pass record straight into a throwaway rehearsal ledger, with no porter? *Unanswered:* no. *Answered:* yes.

  In the working session, at 16:43:26 UTC on 2026-12-09, the controller asked him, among other things, whole:

  > **2. A fake account in the rehearsal (RFD 0022 O3).** May reviewed test code write a *fake* DID account straight into a throwaway rehearsal ledger, with no porter involved? That's how we'd prove the door refuses accounts like yours. **I recommend yes.** The DID is fake and the ledger is deleted afterwards. If you say no, the rehearsal can't test that refusal, and the RFD stays stuck in discussion.

  He (`by = "ndouglas"`) replied, whole, at 17:36:40 UTC: "1. I assumed it would be on Goldentooth. Unless we're talking about just testing, in which case let's research possibilities - me holding my power button for a few seconds doesn't seem like an incredibly good test.
  2. Yes, that sounds good."

  Item 2 answers O3; item 1 is under "Exception 5". His words go into the owner record by their own reviewed pull request (S7 step 5), and are not approval of this RFD.
