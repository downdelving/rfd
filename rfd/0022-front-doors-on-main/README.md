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

1. *What this is.* The `gate` RFD that RFD 0025 says must follow it (its "What must come next"; your O5 answer took the default, gate 3's RFD for the MCP door on your world). Until it is accepted, no project pass exists on your world.
2. *What it does.* It lets `server`'s `main` carry the MCP front door, off by default, and lets the door serve your world to the two project accounts of 0025, while 0025's K7 setting is on and only then. It replaces gate 3's fact (0008 I15) so that this is true of the gate, and supersedes RFD 0023 so its "never on a served world" gives way there.
3. *What stays.* Your pass is yours alone (0019 O2). The porter's interface stays off on your world (0019 M11), so the door serves no DID there, yours included. No network, no outsider, no role. Off by default, on by your recorded word each time, off by any session at once (K7).
4. *Not yet put to you.* G2 asks for a rehearsal on a test instance run as a served world, an adversarial review of it by fresh sessions, and a tested way back, all before you are asked (S7). The walks done so far are on scratch instances only.
5. *Asked first, on its own* (O1): whether exception 5 of the milestone's door closes. Unanswered, nothing more of this RFD is put to you.
6. *Left to you, not settled by approving this* (O3): whether the front door serving your world meets the milestone door's removal condition.
7. *One review.* The `rfd-check` change and the new registry ride on this pull request, so your one review under RFD 0021 L1 covers them (S8).

**Kind.** `gate`. It replaces fact 3 under G2 (I16 question 3 is yes), supersedes RFD 0023, a `gate` RFD, and replaces *(gate)* defaults by name. It changes no fixed rule of a founding RFD: 0025's K5 to K8 already allow what it turns on, so it is not `founding`.

**Marking.** `reserve = true`, as every `gate` RFD (RFD 0017, T1), and it takes up the matter of RFDs 0008, 0012, 0019, 0023 and 0025, all marked (T3).

**The gates (I16).** Question 3 is yes: a session opens by a new means. Question 6 is yes: *(gate)* defaults change. Questions 1, 2, 4 and 5 are no: project sessions are not outsiders; a project account is fact 2's kind (0025, "Readings"); no role; and the door offers only Y4's base set under 0025 Z19, on terms this RFD states, so fact 5 stays true as worded. So G2 applies whole.

**What it changes, by name.**

- *0008 fact 3:* replaced (see "Gate 3").
- *0008 I4, 0019 M14 and 0019 O3's default:* for a project account on a served world, a pass comes from 0025 Z18, not a sign-in, and lasts as 0025 K6 and Z18 say, not 30 days.
- *0008 I14:* its last sentence does not reach the MCP door accepting a project pass on a served world while K7's setting is on, as 0023 did for test instances.
- *0008 I18 and Z2's configuration clause* (RFD 0025, carrying 0011's text): a project session may write project-pass hashes and each `not_after` to `<data>/project-passes.toml` on a served world; the cap and K7's setting stay in reviewed deployment files.
- *Z1:* K6's configuration key, reading that pass file at start, is an operator command.
- *Z6 step 4 and the format clause:* replaced by S1 and S2.
- *0012 W1's "Proposed, not in force" paragraph:* replaced by S1 to S5.
- *0023 U2:* plain `serve` refuses project accounts unless K7's setting is on and they come from the pass file (S6).

**What it supersedes, and how.** RFD 0023, by reference: *RFD 0023's text as at commit `35e6f07` is part of this RFD. Its Proposal governs as written, except J1 and J5, narrowed in S6; its section "RFD 0022" is settled by S4. Its defaults keep their marks and its answers stay his.* While this RFD is in `discussion` it names 0023 in its text only. The pull request accepting it adds `supersedes = [23]`, sets 0023 `superseded` with `superseded_by = 22`, and adds his approvals lines for both (RFD 0017, T2.4).

**Unchanged:** 0008 G1 to G6; 0012 F1 to F5 and W2 to W22; 0019 M5, M11, M15 and O2; 0025 K1 to K8 and Z17 to Z20; 0023 J2 to J4 and J6, and U1 to U8 as they bind scratch instances.

Sources, read 2026-12-09: RFDs 0006, 0008, 0011, 0012, 0019, 0021, 0023, 0025; `AGENTS.md`; `CODEOWNERS`; `registry/back-doors.toml`; the owner record; `server` at `front-door/mcp` `0b61f5a`, issues 4 and 54 to 57, and the `doors` run 48196253898.

## Why

Agents reach his world only through the milestone's back door, with `look` and `go`. He chose route B (0025, "Why"), and route B costs two of his approvals: 0025, given, and this. The MCP door has been walked and attacked on scratch instances (#54, #56, #57) and sits on a branch that `main`'s `doors` job cannot pass.

## Gate 3

**The fact replaced,** 0008 I15: "**3.** A session opens only through a back door that is registered, and that the project owner allowed in recorded words on the terms its entry states. Nothing else accepts a session, a credential, or a connection from another machine."

**The new fact:** "**3.** A session opens only through a back door that is registered, and that the project owner allowed in recorded words on the terms its entry states; or through the front door `mcp-front-door`, on a Unix socket on the server's machine, as a project account proved by a project pass, while RFD 0025 K7's setting is on. Nothing else accepts a session, a credential, or a connection from another machine."

**Who can newly do what.** A project session, as account `a` or `b`, can play his world through the door: Y4's base set under the policy, pooled characters only (0025 Z19), within Z20's caps. Nobody else gains anything. The numbers are 0025's and his answers: two accounts (O6), a 24-hour pass (O7), a 7-day cap (K6), one hour and 100 calls a stretch, four stretches a day (Z20). This RFD adds none.

**An outsider in a week with nobody watching** (I19 item 6): nothing new. The socket is mode 0600 in a 0700 directory on his machine; no outsider holds a pass or a login there.

**The way back** (W2; I20): remove the door's setting and K7's, and restart. K7 revokes every live project pass at that start. The fact is then today's. Project accounts' ledger records stay (0006 A6); a held pooled character comes back as D19 says; nothing was submitted through them (Z19).

## Proposal

### The fixed ground

Changing one takes a superseding `gate` RFD, escalated.

- **Q1. Off, and on only where named.** A front door carried by a build of `main` is off unless a setting in reviewed deployment files turns it on. It is turned on only in a test instance, or for `mcp-front-door` on a served world while K7's setting is on; never otherwise with a served world's data directory.
- **Q2. Admitted by name.** No build of `main` passes the `doors` job while it carries a front door that no accepted or committed `gate` RFD admits by its `id`. Nothing the build prints of that door is wider than its entry in `registry/front-doors.toml`, which names that RFD.
- **Q3. Back doors as now.** Every check Z6 makes of a back door stands. A row passes as a front door only if it says `kind = "front"` and `authentication = "pass"`, its `id` is in `registry/front-doors.toml` and not in `registry/back-doors.toml`. No back door passes by being called a front door.
- **Q4. No DID through it on a served world.** On a served world the door accepts only project passes, and no setting turns the porter's interface on there with it. Serving a DID-bound account through it is a further `gate` RFD.

### Everything else is a default

S1 to S8 govern provisionally once this RFD is accepted. 0008's rule for kinds applies. A replacement that loosens S1 to S6 is escalated and needs him.

**S1. The build check, step 4** *(gate)*. From that checkout the job runs `rfd-check doors --exposed <file> --today <UTC date>`. It fails if either registry is malformed, an `id` is in both, or `format` is unknown. A `tool` row is checked as Z6 step 4 has it; an internal interface as now. A `front` row fails unless: its `id` has an entry; that entry's `rfd` is a `gate` RFD, `accepted` or `committed`; its `setting`, `transport` and `authentication = "pass"` equal the entry's; its methods are Z5's fixed ones and `tools/call`; and each tool and argument is in the entry, of the same type and `required`, with only listed values. Step 5 holds: a build may be narrower than its entry.

**S2. Format 2** *(gate)*. `doors` prints `format = 2`: format 1, plus a row may be `kind = "front"`, which requires `setting` and `authentication` and may print `log` (W21) for `use_log`; an argument may print `required = false`; and an `[[interface]]` may print its `setting` (0019 M11). Types stay Z4's: `wait`'s `timeout`, printed today as `seconds`, is printed as `integer` (W16 bounds it). The front row also prints K7's setting as `project_accounts` (0025, "What must come next", item 5); whether it is on in a given world is checked by hand against the deployment files (I18).

**S3. The registry** *(gate)*. `registry/front-doors.toml` holds one `[[door]]` per front door a build of `main` may carry: `id`, `what`, `transport`, `authentication = "pass"`, `setting`, `project_accounts`, `added`, `rfd`, and `[[door.tool]]` tables with `name` and `arguments` in Z4's types. No `word`, no removal condition: an RFD he approves admits a door. The entry is needed and not enough: S1 fails while its `rfd` is in any other state. A tool or argument joins it only by an accepted RFD naming it (W11). Narrowing needs no word of his.

| Key | Value |
|---|---|
| `id` | `mcp-front-door` |
| `transport` | `unix-socket` (`<data>/mcp/mcp.sock`, 0600 in 0700) |
| `authentication` | `pass`, on the connection's first line (W5) |
| `setting` | `[mcp] door = true, in the configuration read at start` |
| tools | `look`; `go` (`exit`, identifier); `attach` (`character`, identifier, optional); `detach`; `wait` (`timeout`, integer, optional), as `0b61f5a` prints them |

**S4. Where it may be on** *(gate)*. In CI tests, with fake DIDs through the porter's interface only in directories holding no project account (as `tests/interface.rs`). On scratch instances, as 0023 has them: no porter's interface (J5). On a rehearsal instance (S7). On his world, under S5. Nowhere else. This settles 0023's section "RFD 0022": its reading stands, and this RFD's old draft's porter-admitted passes on scratch instances are dropped.

**S5. His world** *(gate)*. The door's setting is in his world's reviewed deployment files, next to K7's, and is on only while K7's is: one `server` pull request turns both on, quoting his recorded word as K7 says; removing either turns play off. In a run with the door on, no back door is bound, so no character has two sessions (W8) and Z10 holds. The porter's interface stays off (M11).

**S6. Project passes on a served world** *(gate)*, carrying out 0025 Z17 and Z18.

- *Pass file.* `<data>/project-passes.toml`, mode 0600, holds each label's hash and `not_after`, written only by the reviewed script; the server reads it at start, and only with K7's setting on. With it off, the server revokes every live project pass at start, whatever the file says.
- *Plain `serve`* accepts project accounts only from that file, only with K7's setting on, and still refuses 0023's `test-instance.toml` and a marked ledger (U2).
- *J1, narrowed:* a project account and pass may also exist on a served world while K7's setting is on, as 0025 K6 to K8 allow, and on a rehearsal instance.
- *J5, narrowed:* it binds neither a rehearsal instance, with fake DIDs only, nor his world while K7's setting is on; there the porter's interface stays off (Q4).

**S7. Before it is put to him** *(process)*. In this order:

1. *Code.* On `front-door/mcp`, by reviewed pull requests naming gate 3: S2's format, S5's setting, S6's pass file and plain `serve`, and the going-live fixes: #55's false "A new pass comes only from a new sign-in", said to a project session; a test that second-device ledger tests fail, not skip, when CI lacks the device; and an in-flight `wait` ended by K7's restart, as a later 0009 Y14 suspension must also end one.
2. *Rehearsal.* A throwaway test instance run as a served world: plain `serve`, the served-world profile, an unmarked ledger, a fake-DID account bound through the porter's interface beside accounts `a` and `b`, the second ledger copy on Lefford (0023 O3). A walk as `a` and `b`; the way back run and checked. Reported in a `server` issue naming no DID or pass; deleted after.
3. *Adversarial review* (I19 item 3). At least two fresh sessions that wrote neither this RFD nor the code, given the code, the rehearsal, and "What is not proved". Told to break: the K7 switch and its revocation at start; the pass file (hand edits, over-long `not_after`, a third label, a DID key); a project pass reaching the DID-bound account; plain `serve` with scratch configuration. If he has started no session of another model family, the report says so. Posted in full, unfixed findings included.
4. The evidence section is filled from 2 and 3; both reviewers re-read what changed.
5. O1 is put to him first, on its own.

**S8. Rollout** *(process)*. One review of his, by RFD 0021 L1:

1. *Before P,* this pull request also carries `tools/rfd-check` (S1 and S2, a loader for the new registry, format-2 fixtures and tests) and `registry/front-doors.toml` with S3's entry. Both are his under `CODEOWNERS`, so his review of the acceptance head covers them; reviewers compare by hand (Z6, "What it does not do"). Today the `doors` job on a front-door branch fails with "doors output is not format 1: TOML parse error at line 44, column 57", on `attach`'s `required = false` (run 48196253898): it fails on a parse error, not on what the door is. The tests must show the job passing on an admitted front row, and failing by name on an unadmitted one, on an `rfd` not yet accepted, and on a wider argument.
2. *On `server`,* after acceptance: the pull request from `front-door/mcp` to `main` says `Gates: gate 3, fact 3` and merges only when `doors` passes against `rfd`'s `main`.
3. *His world:* S5's `server` pull request, on his recorded word, which K7 asks each time anyway; not a second review of this RFD.
4. *The way back,* as "Gate 3". Removing the registry entry fails every later build of `main` until the code is gone.

## Evidence so far, and what is not proved

On scratch instances, `front-door/mcp` at `0b61f5a`, as project accounts:

- *A walk* (#54): the configuration route end to end; five tools; D19's hold and W8's takeover; no pass in any log, ledger, configuration or transcript searched.
- *Two attacks by fresh sessions, nothing broken* (#56, 28 attempts; #57): rotated, withdrawn, foreign and over-long passes refused; a forged, chained DID binding and a 70-year pass record refused at replay; no account sees or acts for the other; malformed lines, oversize messages and rate limits handled; a pass in an argument caught.
- *Rough edges* (#55): the false sign-in text, `isError: false` on an unknown tool, takeover not logged as its own event.

What they say they do **not** prove, quoted:

- "Nothing about a served or standing world: only a throwaway local test instance was attacked" (#56).
- "Same-user secrecy is not shown" (#54); "A *within-24h* forged pass record would be honoured" (#56).
- "No test of pass **expiry** or interface-driven **revocation** mid-session" (#57); the real-pass W12 path "was not observed end-to-end" (#57).
- "The session was never asked in-world what it was, so L2 was not exercised" (#54).
- "About ten minutes of play" and "The meter was not checked by this session" (#54).

Also from the door's build reviews, as they bear on going live: one request at a time per connection, and only `wait` is cancellable, so a stuck call holds its session until it ends; and the policy parser refuses Y4's `release` and `keep`, so the door offers less than the base set, a narrowing. S7 closes what it can; the rest stands in this list when he is asked (I19 item 8).

## Exception 5

0025 carries 0011's "The door that exists": the milestone door's five standing exceptions close "before any further door or tool is put to him". This RFD puts a door to him. Exceptions 1 to 4 are closed. Exception 5, "'Durably' is not verified against power loss or a full disk (issue 4)": a full disk is tested (`server` #40); power loss cannot be, and rests on 0006 P20 (b), on storage that honours a flush, which for his cluster is 0006 O1, unanswered. What "verified" means in a founding RFD is his (O1). Asking it puts no door to him.

## What this does not decide

- *The milestone door's removal* (O3).
- *Any DID through the door,* his included; MCP from another machine; SSH; telnet. Each its own `gate` RFD.
- *Z8's per-connection peer check* for the milestone door, and `registry/gates.toml`.

## Alternatives

- *0022's old draft,* front doors on `main` with none in service. It cost him an approval and left agents on the back door; 0025 put gate 3 here instead.
- *A `tool` entry in `back-doors.toml`.* A front door is not a back door, and the job would check the wrong things.
- *A compile-time feature,* or printing the door only when on. Z5 forbids both.
- *Two pull requests on `rfd`.* A second review of his for no gain (RFD 0021).

## Open questions

**For the project owner.** None is decided here. A bare "Approved." answers none; each stands at its default.

- **O1. Exception 5** (0006 P20, O1). Do you count it closed, power loss resting on storage that honours a flush? *Unanswered:* not closed, and nothing more of this RFD is put to you.
- **O2. Your review of `registry/front-doors.toml`** (0017 T5). *Unanswered:* it stays yours, since a wrong `rfd` there lets a door onto `main`.
- **O3. The milestone door's removal.** Its entry says to remove it "when an authenticated front door exists". Does the front door serving your world meet that? *Unanswered:* this RFD does not read it; the milestone door and its entry stay until you answer.
