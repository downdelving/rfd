+++
number = 22
title = "The MCP front door, on main and on his world"
state = "discussion"
kind = "gate"
reserve = true
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-08-front-door-gate-author" },
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-09-rfd0022-revive-author" },
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-10-cite-update-author" },
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-10-rfd0022-r3-author" },
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-10-rfd0022-r4-author" },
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

[[reviews]]
role = "generalist"
verdict = "object"
date = "2026-12-10"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-10-rfd0022-generalist-r7m2" }

[[reviews]]
role = "dissenter"
verdict = "object"
date = "2026-12-10"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-10-rfd0022-dissenter-r2m" }

[[reviews]]
role = "dissenter"
verdict = "object"
date = "2026-12-10"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-10-rfd0022-dissenter-k8w" }

[[reviews]]
role = "generalist"
verdict = "object"
date = "2026-12-10"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-10-rfd0022-generalist-k3v8" }

[[reviews]]
role = "dissenter"
verdict = "approve"
date = "2026-12-10"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-10-rfd0022-dissenter-p5t" }

[[reviews]]
role = "generalist"
verdict = "object"
date = "2026-12-10"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-10-rfd0022-generalist-t9w4" }

[[reviews]]
role = "generalist"
verdict = "approve"
date = "2026-12-10"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-10-rfd0022-generalist-h6q2" }

[[reviews]]
role = "dissenter"
verdict = "approve"
date = "2026-12-10"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-10-rfd0022-dissenter-w6r" }
+++

# The MCP front door, on main and on his world

## Decision

**In short, for the project owner:**

1. *What this is.* The `gate` RFD 0025's "What must come next" requires (its O5, answered as default). Until accepted, no project pass exists on your world.
2. *What it does.* `server`'s `main` may carry the MCP front door, off by default; it serves your world, on the machine where the milestone runs, to 0025's two project accounts while K7 is on. It replaces gate 3's fact and supersedes RFD 0023. The code put to you is `front-door/mcp` at `6a38bae`; what lands after it, before `main`, may only narrow (S8.2).
3. *Not Goldentooth.* The evidence ran on one Mac, one user. Serving your world on Goldentooth, or from elsewhere, takes another `gate` RFD with its own rehearsal and attacks.
4. *What stays.* Your pass is yours alone (0019 O2); the door refuses all but project passes (Q4). No network, outsider or role. On by your word each time, off by any session (K7).
5. *What it costs you.* You cannot play your world while agents do (S5); S7's model use (budget $185). Nobody can yet ask an agent through this door what it is: there is no speech tool (#73).
6. *Exception 5, by RFD 0026's reading.* Not put to you until RFD 0026 is accepted with your approval: 0026 first, then this RFD. Exception 5 then counts as closed for putting this door to you, with the tools this RFD puts to you with it, by 0026's reading (PL1), not verified: "durably" stays unverified against power loss. PL3's runs on the code put to you, `6a38bae`, pass ("Exception 5"). This RFD cannot close it itself.
7. *Yours:* O1, O2, and two readings of founding text, O4 and O5; O3 is answered. Your one review covers the tooling too (S8; 0021 L1).

**Kind.** `gate`: it replaces fact 3 under G2, supersedes the `gate` RFD 0023, and replaces *(gate)* defaults by name. Not `founding`: 0025's K5 to K8 allow what it turns on.

**Marking.** `reserve = true`: every `gate` RFD (0017 T1), and the matter of RFDs 0008, 0012, 0019, 0023, 0025 (T3).

**The gates (I16).** Question 3 is yes (a new means), 6 yes (*(gate)* defaults), 5 in effect yes (`attach`, `detach`, `wait`; fact 5 stays true only as the door is under the new fact 3, on terms he approves). 1, 2, 4 are no: project sessions are not outsiders; a project account is fact 2's kind (0025, "Readings"); no role. G2 applies whole.

**What it changes, by name.**

- *0008 fact 3:* replaced ("Gate 3").
- *0008 I4, 0019 M14, O3's default:* a project pass on a served world comes from 0025 Z18, not a sign-in, and lasts as K6 and Z18 say.
- *0008 I14:* its last sentence does not reach the MCP door taking a project pass on a served world with K7 on (as 0023 for test instances).
- *0008 I18 and Z2's configuration clause* (0025, carrying 0011's): a project session may write project-pass hashes, `issued` and `not_after` to `<data>/project-passes.toml` on a served world; the cap and K7's setting stay in reviewed deployment files.
- *Z1:* K6's configuration key is an operator command.
- *Z6 step 4 and the format clause:* replaced by S1 and S2.
- *0012 W1's "Proposed, not in force":* replaced by S1 to S5.
- *0023 U2:* plain `serve` refuses project accounts unless K7 is on and they come from the pass file (S6).

**Readings, escalated (RFD 0017, V2).** Reviewed test code writing a fake DID's account into a throwaway rehearsal ledger (S7.2) is not K5's served-world operator act (0023's reading), no Z1 call, and outside J6: he answered yes (O3). O4 and O5 are the others.

**The controller's notes on the built code** (`server` #68's review), not his; its readings of founding text are O4 and O5:

- *Order at start.* Refusals needing no ledger run before it opens; those needing it (a revoked hash, a terms change) after, before this start writes anything of its own. Opening may cut a torn line or catch up a lagging copy, never mend an empty one (#65).
- *K8.1.* The door log names a project account's label (#69).

**What it supersedes, and how.** RFD 0023, by reference: *RFD 0023's text as at commit `35e6f07` is part of this RFD. Its Proposal governs as written but J1 and J5, narrowed in S6; S4 settles its section "RFD 0022". Its defaults keep their marks; its answers stay his.* The pull request accepting it adds `supersedes = [23]`, sets 0023 `superseded` (`superseded_by = 22`), and adds his approvals lines for both (T2.4).

**Unchanged:** 0008 G1 to G6; 0012 F1 to F5, W2 to W22; 0019 M5, M11, M15, O2; 0025 K1 to K8, Z17 to Z20; 0023 J2 to J4, J6, U1 to U8 (scratch).

Sources: those cited; `AGENTS.md`; `CODEOWNERS`; the registries; the owner record.

## Why

Agents reach his world only by the milestone's back door (`look`, `go`). He chose route B (0025, "Why"): two approvals, 0025's, given, and this.

## Gate 3

**The fact replaced,** 0008 I15: "**3.** A session opens only through a back door that is registered, and that the project owner allowed in recorded words on the terms its entry states. Nothing else accepts a session, a credential, or a connection from another machine."

**The new fact:** "**3.** A session opens only through a back door that is registered, and that the project owner allowed in recorded words on the terms its entry states; or, in the world the milestone serves on the development machine where it runs today (2026-12-10), through the front door `mcp-front-door`, on a Unix socket on that machine, as a project account proved by a project pass, while RFD 0025 K7's setting is on. Nothing else accepts a session, a credential, or a connection from another machine." Another served world, or his on another machine (Goldentooth included), takes its own `gate` RFD: this evidence does not transfer.

**Who can newly do what.** A project session, as `a` or `b`, can play his world through the door: Y4's base set under the policy, pooled characters only (0025 Z19); nobody else gains. The numbers are 0025's: two accounts (O6), 24-hour passes (O7), a 7-day cap (K6), Z20's stretches.

**An outsider in a week, unwatched** (I19 item 6): nothing new. The socket is 0600 in 0700 on that machine, where no outsider has a pass or login.

**The way back** (W2; I20): keep `[ledger]`, remove `[project_accounts]` and `[mcp]`, and restart. That start revokes every live project pass (K7), ending sessions, mid-`wait` too, and binds the milestone door again (check with `look`): fact 3 is today's. Project accounts' records stay (A6); a held pooled character returns per D19; nothing was submitted (Z19).

## Proposal

### The fixed ground

Changing one takes a superseding `gate` RFD, escalated.

- **Q1. Off, and on only where named.** A front door in a build of `main` is off unless reviewed deployment files turn it on: only in a test instance, or for `mcp-front-door` on his world while K7's setting is on; never otherwise with a served world's data directory.
- **Q2. Admitted by name.** No build of `main` passes the `doors` job while it carries a front door that no accepted or committed `gate` RFD admits by its `id`. Nothing the build prints of that door is wider than its entry in `registry/front-doors.toml`, which names that RFD.
- **Q3. Back doors as now.** Every check Z6 makes of a back door stands. A row passes as a front door only if it says `kind = "front"` and `authentication = "pass"` and its `id` is in `registry/front-doors.toml`, not `registry/back-doors.toml`.
- **Q4. No DID through it on a served world.** On a served world the door opens a session only for a project account declared in the pass file, and the server does not start with K7's setting and the porter's interface both on. Serving any other account through it is a further `gate` RFD.

### Everything else is a default

S1 to S8 govern provisionally once this RFD is accepted, under 0008's rule for kinds. Loosening S1 to S6 is escalated and needs him.

**S1. The build check, step 4** *(gate)*. `rfd-check doors --exposed <file> --today <UTC date>` fails if a registry is malformed, an `id` is in both, or `format` is unknown. `tool` rows and interfaces are checked as now. A `front` row fails unless its `id` has an entry whose `rfd` is an accepted or committed `gate` RFD; its `setting`, `project_accounts`, `transport` and `authentication = "pass"` equal the entry's; its methods are Z5's and `tools/call`; and each tool and argument is in the entry, same type, listed values only, not optional where the entry requires it. A build may be narrower (step 5), requiring what the entry leaves optional (`project_accounts` and `required` by the controller's rulings 9, 10).

**S2. Format 2** *(gate)*. Format 1 plus `kind = "front"` rows, with `setting`, `authentication`, `log` (W21) for `use_log`, and K7's setting as `project_accounts` (0025, "What must come next", item 5); `required = false` on an argument; an `[[interface]]`'s `setting` (M11). Types stay Z4's: `timeout` is `integer` (W16). Whether K7 is on is checked by hand in deployment files (I18).

**S3. The registry** *(gate)*. `registry/front-doors.toml` holds one `[[door]]` per front door a build of `main` may carry: `id`, `what`, `transport`, `authentication = "pass"`, `setting`, `project_accounts`, `added`, `rfd`, and `[[door.tool]]` tables with `name` and `arguments` in Z4's types. No `word` or removal condition: an RFD he approves admits a door. A tool or argument joins only by an accepted RFD naming it (W11); narrowing needs no word of his.

| Key | Value |
|---|---|
| `id` | `mcp-front-door` |
| `what` | The MCP front door (0012 W5, W6) |
| `rfd` | `22` |
| `transport` | `unix-socket` (`<data>/mcp/mcp.sock`, 0600 in 0700) |
| `authentication` | `pass`, on the connection's first line (W5) |
| `setting` | `[mcp] door = true, in the configuration read at start` |
| `project_accounts` | `[project_accounts] on = true, in the configuration read at start` |
| tools | `look`; `go` (`exit`, identifier); `attach` (`character`, identifier, optional); `detach`; `wait` (`timeout`, integer, optional) |

**S4. Where it may be on** *(gate)*. CI tests (fake DIDs through the interface only where no project account is; Q4's on fixture ledgers); scratch instances as 0023 has them, without the interface (J5); a rehearsal instance (S7); his world under S5. Nowhere else. 0023's section "RFD 0022" reading stands.

**S5. His world** *(gate)*. The door's setting sits beside K7's in his world's reviewed deployment files and is on only while K7's is: one `server` pull request turns both on, quoting his word as K7 says; removing either stops play. A run with the front door on binds no back door, so no character has two sessions (W8), Z10 holds, and he cannot use the milestone door meanwhile. The interface stays off (M11, Q4).

**S6. Project passes on a served world** *(gate)*, carrying out 0025 Z17 and Z18.

- *Pass file.* `<data>/project-passes.toml`, 0600, holds each label's hash, `issued` and `not_after`, written only by the reviewed script, read only with K7 on. With K7 off, a start revokes every live project pass, whatever the file says; one that would open no ledger beside an existing ledger or pass file refuses (#77). A label removed from the setting has its pass revoked at the next start, record kept; a pass-file label never in it is refused (Z17).
- *Plain `serve`* takes project accounts only from that file with K7 on, and still refuses `test-instance.toml` and a marked ledger (U2).
- *J1, narrowed:* project accounts and passes may also exist on a rehearsal instance, and on a served world while K7 is on (K6 to K8).
- *J5, narrowed:* it binds neither a rehearsal instance (fake DIDs only) nor his world while K7 is on, where the interface stays off (Q4).

**S7. Before it is put to him** *(process)*, in order, each after `meter.py --check` exits 0; guessed at $150, budgeted $185 (the controller's ruling 15).

1. *Code,* by reviewed pull requests naming gate 3 (#58 to #60, #62, #63, #65, #66, #69) into `front-door/served`, merged to `front-door/mcp` as `32132f8` (#68), then #77 (`f8f0b63`); each item pinned by tests:
   - S2's format, `wait`'s `timeout` printed as `integer` (#58).
   - *S5 and S6* (#59, #60, #77). K7's setting is `[project_accounts]`: `on = true`, `labels` (one or two), `lifetime_hours` (1 to 168); without it plain `serve` refuses the door. With K7 on, start creates missing accounts, issues declared passes and revokes a removed or undeclared label's; off, as S6. Plain `serve` still refuses scratch configuration and a marked ledger.
   - *Clocks* (#59, #66; the controller's rulings). A pass's cap is checked strictly from its own issue time, not the clock: a ledger pass record's entry time, a pass-file entry's `issued`, written by `world-issue`. Issued passes expire at `min(not_after, now + lifetime)`. A start is refused, logging both times and the gap in UTC, if a ledger entry is over 5 minutes ahead of the clock. *Residue:* a forged entry dated 5 minutes ahead can hold a pass until now + 7 days + 5 minutes by the real clock (O5).
   - *The second copy* (#65): an empty copy beside a ledger with entries is refused.
   - *Q4 at the door* (#62). On plain `serve`, a live pass opens a session only for a project account whose label is in `labels` and the pass file; otherwise the door answers as to an unknown pass (bytes, delay, strike, close; I13, W5), logs `failed`, class `not-project`, no account or hash (the controller's ruling 5). Tested on a fake-DID pass, an orphan pass record, chain-valid forgeries of each, an undeclared project pass.
   - *Q4 at start* (#59, #60). Start is refused with K7 and the interface both on, naming both, and at replay for an account both DID-bound and a project account. With K7 on no allowlist is read and no binding written.
   - #55 (#62): "A new pass comes only from a new sign-in" becomes, for every session, "A new pass comes only from whoever issued this one."
   - Second-device tests fail, not skip, in CI; a `wait` ends at K7's restart, the watch a 0009 Y14 suspension will use (#62).
   - For S7.2 (#63): `world-issue`, `world-withdraw`, `deploy/rehearsal.toml`, and the O3 fixture (new ledgers only).
2. *Rehearsal* (done, #73), second ledger copy on Lefford (0023 O3). Phase one, as he answered O3: door off, the O3 fixture writes a fake-DID account and pass, without porter, interface or allowlist. Phase two, standing for his world: plain `serve` with `deploy/rehearsal.toml`, unmarked ledger, interface off, K7 and the door on. Reported naming no DID or pass; deleted.
3. *Adversarial review* (done, #75, #76, #77; I19 item 3): fresh sessions, neither author nor registry reviewer, told to break the gate, forged records, the pass file, K7 and timing; each posted whole with its model family and unfixed findings; fixes re-attacked.
4. Evidence filled; both reviewers re-read. 5. His O3 answer recorded (#88).

**S8. Rollout** *(process)*. One review of his, by RFD 0021 L1:

1. *Before P,* this pull request carries `tools/rfd-check` (S1, S2, the registry's loader, fixtures, tests) and `registry/front-doors.toml` (#87), his under `CODEOWNERS`, so his review of the acceptance head covers them. A fresh session, neither author nor registry reviewer, reviewed the tooling against S1 to S3 (#87; Z6, "What it does not do"); its tests pass an admitted front row and fail by name an unadmitted one, an unaccepted `rfd` and a wider argument.
2. *On `server`,* after acceptance: the pull request from `front-door/mcp` to `main` says `Gates: gate 3, fact 3` and merges only when `doors` passes against `rfd`'s `main`. His code-owner review of its files (`deploy/rehearsal.toml`, `scripts/project-pass`, `CODEOWNERS`) is asked there once, not on the branch (the controller's ruling 14). *Code after `6a38bae`* (the controller's ruling, 2026-12-10): he approves the door at `6a38bae`. Anything that lands on `front-door/mcp` after it, before or in this pull request, may only narrow (add refusals, remove behaviour) or change docs, tests or messages; each comes by a reviewed `server` pull request whose body carries `Gates:` (0008 I16, I18) and `Terms: 1`, with `ci` and `crash` passing on its tree, and each is cited in this pull request. #84's W1 and W2 fixes fall under this. Anything that widens what the door, its tools, passes or the ledger accept is a new ask to him.
3. *His world:* S5's `server` pull request, on his word, which K7 asks each time.
4. *The way back,* as "Gate 3"; removing the registry entry fails every later build of `main` until the code goes.

## Evidence so far, and what is not proved

The code put to him is `front-door/mcp` at `6a38bae` (the controller's ruling, 2026-12-10): the S7.1 merge `32132f8`, then #77 (`f8f0b63`), then #78 to #81. All sessions were Claude Opus; no other family was started. Each piece of evidence below names the commit it ran on.

- *At `32132f8`.* Rehearsal (#73): walks as `a` and `b`, takeover, cross-account refusal; the fake-DID pass refused as an unknown pass is, in bytes and timing, logged `not-project`; scratch configuration refused; the milestone door unbound; the way back mid-`wait`; an expired pass refused. Adversarial A (#75, passes, ledger): nothing broken; forged records for the fake-DID and an orphan account open no session; relabelling the fake-DID account a project account shuts the server. Adversarial B (#76, settings, door): one break on 0025 K7's letter (a K7-off start with no ledger revoked nothing), three weak.
- *At `f8f0b63`: #77, after the rehearsal,* changed the way-back path: that start now refuses, a removed label is revoked (Z17), and the door no longer says "test instance". Its review and re-attack, by a fresh session at `f0d5f6f` (same tree), posted whole on #77, held on 18 attempts: B1 exactly; starts without `[ledger]`, or with only a ledger or pass file; the door without K7; Z17 removal, expiry, third, swapped and re-added labels; reissue; off and on again; the script against the server; the door's text; a leak search. Not re-run: timing, concurrency, the full suite, a forged project account.
- *From `f8f0b63` to `6a38bae`.* Crash tests (#70, #71, #74, `0a598ff`) are on `server`'s `main`. On `front-door/mcp`, all merged since: #78 merged them in, with the crash tests' adaptation (`8757bba`); #80 (`2a83c38`) and #81 (`be9cb66`) changed the ledger's torn-line scan (`crates/store/src/ledger.rs`) and plain `serve`'s refusal of a torn first line (`TORN_FIRST_PLAIN`, `crates/downdelving/src/test_instance.rs`), and steadied the kill loop; #79 (`6a38bae`, the branch's head) added the use log's kill loop. Reviews by fresh Opus sessions are posted whole on those pull requests (controller comments, 2026-12-10): #79 two (at `2f5cae7`, and the re-review at `b17f4fc`), #80 one, #81 one. #78 has no saved review. Minor findings are `server` issues #82 and #83. None of the bodies of #78 to #81 carries a `Gates:` line (0008 I18); `server` issue #84, below, supplies the I16 answers for the range after the fact.
- *At `6a38bae`: attack of `f8f0b63..6a38bae`* (`server` #84), by a fresh Opus session that wrote and reviewed none of it: 0 broken, 2 weak, 13 held, among them Z17's revocation under a 40-kill loop, a torn revocation cut at each of its bytes, and plain `serve`'s refusal of marked and torn-genesis ledgers. Its I16 answers for the range: 1 to 6 no; nothing inside the reserve. *W1:* forged torn lines with a space or tab before `"kind"`'s colon, or an escaped `"kind"` key, are cut, not refused as the doc comment says; only a hand-forged ledger reaches them (M16); by #84's reading of the diff, the space and tab forms were refused at `f8f0b63` (that baseline was never built, so the "before" is inferred, not run). *W2:* a refusal message's wording (`TORN_FIRST_PLAIN` can call a copy's torn line the ledger's "only line" while the second copy holds more; the start is still refused). Neither blocks (the controller's ruling, 2026-12-10): both are fixed before S8.2's pull request into `main`, W1 by the code refusing those forms or the doc saying they are cut, under S8.2's rule for code after `6a38bae`.
- *Crash runs at `6a38bae`* (or `b17f4fc`, the same tree) are under "Exception 5". They show ordering and recovery after a kill, not that a disk honours flushes.
- *Earlier,* scratch walks at `0b61f5a` (#54, #56, #57).

**Not proved**, per the reports:

- His world, Lefford under load, a real porter: all runs were local, one user, one Mac (#75, #76).
- L2's "asked out of character what it is": the door has no speech tool (#73).
- Expiry or interface revocation mid-session (#73, #57); the real-pass W12 path (#57).
- "Same-user secrecy is not shown" (#54); a within-cap forged pass record for a *project* account is honoured (#73).
- No replay cap for non-project accounts, safe only while the gate excludes them; a live pass's `issued` is not checked against the ledger (#75).
- #76's M1 to M3: a wrong `world-withdraw` message; any ledger refuses a start without `[ledger]` (by ruling); a ledger moved out by hand escapes that.
- K7 on, door off starts and binds the milestone door while project passes live; dropping only K7, `[mcp]` kept, is refused and revokes nothing until a real start (#76, #77).
- W3: one strike counter per door (kept by ruling): ten wrong lines slow everyone for an hour; each refused `connect` logs two `failed` lines, which may double the count (#73).
- Crash tests for the served-world writes (project accounts, revocation at start, Z17, the pass file); #72's follow-ups are open.
- The leak search missed second copies, macOS unified logs and swap (#76). The walks were scripted, minutes long, in the fixture world (#73).
- Build reviews: one request at a time per connection, only `wait` cancellable; the policy refuses Y4's `release` and `keep`, a narrowing.
- What #84 leaves open (the controller's ruling, 2026-12-10): W1 and W2, unfixed at `6a38bae` (above; S8.2). Its baseline `f8f0b63` was never built, so its "before" claims are inferred from the diff. Its byte sweeps covered only the revocation, an account labelled `kind` and pass entries: not the K7 start's other entries, a two-account entry, or tears that differ between the copies. Its kill loop was 40 kills on one Mac, the second copy on the attached image, not Lefford. `door.log`'s torn-line handling was not attacked.
- Open minors: `server` #82 (a space before `"kind"`'s colon now cut; the kill loop's `entry0_refused` mend and `tear` at entry 0; no test telling `TORN_FIRST_PLAIN` from the old text) and #83 (the use-log kill loop's `last_run` counting and its unchecked newline before `start`; an unnamed torn line accepted silently, #79's review M1; the LazyFS `mknod` patch).

These go into his question (I19 item 8).

## Exception 5

0025 carries 0011's "The door that exists" as fixed ground: the milestone door's five exceptions close "before any further door or tool is put to him", as this RFD would. 1 to 4 are closed. Exception 5: "'Durably' is not verified against power loss or a full disk (issue 4)." A full disk is tested (`server` #40). Power loss is not verified; it rests on 0006 P20 (b), storage that honours a flush, which is 0006 O1.

A `gate` RFD cannot close it itself: his "yes" here would read or waive founding text, which takes a founding RFD (0025, "The fixed ground"), and would not answer 0006 O1. It could end by a power-loss verification, a founding RFD superseding 0025, or the milestone door removed first (O2). The second is chosen, below.

That founding RFD is RFD 0026 (`rfd` #89). Applying its PL1 as written, this RFD says: once RFD 0026 is accepted with his approval, exception 5 counts as closed for putting this door to him, with the tools this RFD puts to him with it, by RFD 0026's reading, not verified; "durably" stays unverified against power loss. It so counts only while 0026's PL2 and PL3 are met and nothing in its PL4 has happened. 0026's PL2 item 1 binds the first project session to use the door after any server start; this door's `initialize` instructions do not carry that duty, since they say the same to every session (0025 K8.2). RFD 0026 does not say `AGENTS.md` carries it, so the pull request accepting this RFD adds it to `AGENTS.md`'s "Back doors" (the controller's ruling, 2026-12-10). The order (the controller's ruling, 2026-12-10): RFD 0026 first, put to him and accepted; then this RFD, put to him citing it. They may be asked in one sitting, not in one question. This RFD is accepted only after RFD 0026 is accepted with his approval; the pull request accepting this RFD cites 0026's acceptance. Until 0026 is accepted, exception 5 is open and this RFD is not put to him. PL3's runs, on the code this RFD puts to him (`front-door/mcp` at `6a38bae`), all passing:

- `ci` run 48596296327 (push, on `6a38bae`): its `cargo test` runs the short kill loops of the store and ledger (one loop over both, `crates/store/tests/crash.rs`) and of the use log (`crates/downdelving/tests/uselog_crash.rs`).
- `crash` run 48594048640, on #79's final head `b17f4fc`, whose tree is identical to `6a38bae`'s (`fc2885f`) and which contains its base: a run on an identical tree, not on the merge commit, on which the App cannot dispatch `crash`. The long store and ledger loop, and both on LazyFS, use log included.
- The use log's LazyFS loop caught a planted skipped sync (`crash` run 48480336687, failure) and passed after its revert (48481544602), both on #79.

Asked which machine would serve his world, with a power-off test on this Mac recommended, he replied (item 1 of his reply under O3, whole): "1. I assumed it would be on Goldentooth. Unless we're talking about just testing, in which case let's research possibilities - me holding my power button for a few seconds doesn't seem like an incredibly good test." Not a ruling: 0006 O1's "which machine" is now his stated assumption, Goldentooth (see "Gate 3"). Later he (`by = "ndouglas"`) wrote, whole, in session at 2026-12-09T20:59:37Z: "Yeah, let's just skip the power-loss test for the time being." At 2026-12-10T04:32:14Z he answered the controller's offer of a short founding RFD with "yes, route (a)"; that RFD is RFD 0026, above. Neither is approval of this RFD. Until RFD 0026 is accepted with his approval, exception 5 stays open and this RFD waits; then it is put to him as above.

## What this does not decide

- *The milestone door's removal* (O2); exception 5.
- *Any DID through the door,* his too; MCP from elsewhere; SSH; telnet: each a `gate` RFD.
- *Z8's peer check* for the milestone door; `registry/gates.toml`.

## Alternatives

- *0022's old draft,* no door in service: an approval of his, agents still on the back door.
- *A `tool` entry in `back-doors.toml`:* a front door is no back door.
- *A compile-time feature,* or printing the door only when on: Z5 forbids it.

## Open questions

**For the project owner.** O3 is answered below. A bare "Approved." leaves O1, O2, O4 and O5 each at its default, as stated here, and is your ruling on none. Exception 5 is not among them.

- **O1. Your review of `registry/front-doors.toml`** (0017 T5). *Unanswered:* it stays yours; a wrong `rfd` there lets a door onto `main`.
- **O2. The milestone door's removal.** Its entry says to remove it "when an authenticated front door exists". Does the front door serving your world meet that? *Unanswered:* not met; the door and entry stay. After a yes, removing it is a narrowing needing no more word.
- **O3. A fake-DID account in the rehearsal** (S7.2; "Readings"). Asked on its own, before the rehearsal. May reviewed `server` test code write a fake DID's binding and pass record straight into a throwaway rehearsal ledger, with no porter? *Unanswered:* no. *Answered:* yes.

  In the working session, at 16:43:26 UTC on 2026-12-09, the controller asked him, among other things, whole:

  > **2. A fake account in the rehearsal (RFD 0022 O3).** May reviewed test code write a *fake* DID account straight into a throwaway rehearsal ledger, with no porter involved? That's how we'd prove the door refuses accounts like yours. **I recommend yes.** The DID is fake and the ledger is deleted afterwards. If you say no, the rehearsal can't test that refusal, and the RFD stays stuck in discussion.

  He (`by = "ndouglas"`) replied, whole, at 17:36:40 UTC: "1. I assumed it would be on Goldentooth. Unless we're talking about just testing, in which case let's research possibilities - me holding my power button for a few seconds doesn't seem like an incredibly good test.
  2. Yes, that sounds good."

  Item 2 answers O3; item 1 is under "Exception 5". His words are in the owner record (#88), and are not approval of this RFD.
- **O4. W12 and K6.4.** With K7 on, if a project session sends your pass in a message, the door revokes it and stores a notice on your account. Within K6.4? *Unanswered:* yes, the controller's reading: G4's revocation of a leaked pass, not making or causing one.
- **O5. K6.3's cap.** Caps are checked strictly from each pass's issue time; a forged entry dated 5 minutes ahead could hold a pass to now + 7 days + 5 minutes (S7.1). Is K6.3 met? *Unanswered:* yes, the #66 reviewer's and controller's reading: issued passes are strictly capped; forgery already breaks K6.1.
