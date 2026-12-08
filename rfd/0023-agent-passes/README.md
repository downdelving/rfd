+++
number = 23
title = "Passes for project sessions"
state = "discussion"
kind = "gate"
reserve = true
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-08-agent-passes-author" },
]
+++

# Passes for project sessions

## Decision

**In short, for the project owner:**

1. *What changes.* On a test instance, project sessions get an account of their own and a pass for it, and play through the MCP front door instead of the milestone's back door. The account is declared in that instance's configuration; a session makes the pass and gives the server only its hash. Nothing new listens, and no tool or interface operation is added (U1 to U5).
2. *What stays.* The world on your machine is a served world. There, by RFD 0011's K5 and RFD 0008's fact 3, no project session can be given a pass, and sessions keep the milestone's door. This RFD does not change that; O1 asks what should, later. Your pass stays yours alone (RFD 0019, O2). The accounts hold no role, bind no personal character, and nothing done under them is your word (J2, U6).
3. *What rests on honesty.* Until the switch (RFD 0014, N7), every session runs as your user. Nothing technical stops one declaring such an account on the served world's data directory, reading another session's pass file, or worse. J1 to J4 hold because sessions keep them.
4. *What it costs you.* This review and two answers, each with a narrow default (O1, O2). Model usage when agents play, counted against your budget as any session's (RFD 0013, E5). No money otherwise, and nothing on atproto or `downdelving.net`.
5. This RFD opens no gate.

**Kind.** `gate`. It replaces three *(gate)* defaults by name: 0008 I2's proof of a local anchor, 0008 I4's "A new pass comes only from a new sign-in", and RFD 0019 O3's unanswered default. So 0008 I16's question 6 is yes. Questions 1 to 5 are no: the facts bind only servers that are not test instances (0008 I15), and this RFD gives nothing on any other. The "yes to 6 only" path applies, as RFD 0019 and the draft RFD 0022 take it: escalated, needing his approval, without G2's exercise, adversarial review or way back. It changes no fixed rule, so it is not `founding`.

**Marking.** `reserve = true`, as every `gate` RFD (RFD 0017, T1), and on its own grounds: it says what identities project sessions hold and what agents may do (V1.6, by way of 0014 H1; V2), and it takes up the matter of RFDs 0008, 0011, 0013 and 0019, all marked (T3).

**What it changes, by name.**

- *0008 I2:* a local anchor is proved by reach to a socket, "or, for a project account on a test instance, by a pass made under RFD 0023".
- *0008 I4:* "A new pass comes only from a new sign-in" gains "or, for a project account on a test instance, from its configuration under RFD 0023".
- *0019 O3:* its unanswered default, "none are issued, and sessions keep the milestone's door", becomes: on a test instance, passes are made as RFD 0023 says; on a served world none are, and sessions keep the milestone's door.

It changes nothing in 0013: E1's "accounts created under 0008's fact 2, proved by passes" is what U1 and U3 carry out, on test instances. 0012's O3 concerns SSH and is untouched. Still holding, unchanged: 0008 G1 to G6 and its facts; 0011 K1 to K5, Z1 and Z2; 0012 F1 to F5 and W5; 0019 M1 to M5, M11 and O2.

Sources, read 2026-12-08: RFDs 0007 to 0014, 0017, 0019 and 0021; the draft RFD 0022 (pull request #82); `AGENTS.md`; `registry/back-doors.toml`; the [owner record](../../docs/2026-12-04-owner-record.md); `server` at 72e7886 and `front-door/mcp` at 0912a84.

## Why

The MCP front door exists on `server`'s branch `front-door/mcp` (pull requests #43 to #45): a pass on a Unix socket, `look`, `go`, `attach`, `detach` and `wait`. Nobody may use it. RFD 0019 O2's default keeps his pass his alone, and O3's says of project sessions "none are issued, and sessions keep the milestone's door". So the door has served fake passes in tests only. A dissenting review of RFD 0022 argued that putting the door on `main` is premature while it has no user.

The controller asked him who should use the door first: agents, with passes of their own; he, with his own pass; or nobody yet. In the working session on 2026-12-08 (UTC) he replied, whole: "Yeah, let's go with the agents."

That chose which RFD to draft first. It decides nothing in this RFD's content, and is not his approval of any of it. His words go into the owner record by their own reviewed pull request before this RFD is put to him.

## What the accepted rules allow

**Settled:**

- "On a served world a project session does none of these with operator access either, except to create a local account in the server's configuration as 0008's fact 2 has it" (0011 K5). "These" include issuing a pass. Back doors never issue one, whoever uses them. An internal interface issues none "beyond the enrolment and passes that 0008 I3 and I6 give the porter", which follow a sign-in.
- The interface's caller "is that component, never a session"; "an operation someone decides to perform is a tool" (0011 Z1). So a session calling the porter's `admit` is using a back-door tool.
- The configuration read at start is an operator command, not a back door, while it "carries no operation on a served world's live state or records" (Z1).
- A served world is one on a server that is not a test instance (0011). The milestone's world on his machine is one.
- Fact 3: no front door accepts a session on a served world until gate 3's RFD (0008 I15; 0012 W2).
- "A credential the project issues is stored only as a hash" (0008 G4). Pass records live "only in the server's ledger and store" (0019 M2).
- The collective's DID "anchors no world account, is never listed, and signs into no porter" (0014 N12). Per-agent atproto accounts wait for a later RFD and his word (N10; 0013 E11).

**The author's reading.** On a served world no route to a pass for a project session exists without superseding RFD 0011, a founding RFD, or creating atproto identities for agents, which is his alone to start. On a test instance, K5's sentence on operator access does not apply, and the configuration may act on records. The narrowest route that works now is therefore a test instance's configuration, and nothing else.

## Proposal

### The fixed ground

Changing one takes a superseding `gate` RFD, escalated.

- **J1. Test instances only.** No project account is declared, and no pass made for one, on a served world or with a served world's data directory. There, project sessions keep the milestone's door.
- **J2. Never his.** A project account is never his account, never bound to a DID and never listed. His pass is never given to one. Nothing done under one is his word, his approval or a review of his (0009 R3; 0011 K5; 0014 H1).
- **J3. Only the hash.** No project component holds a project account's pass in the clear. The server stores its hash, and its record in the ledger (G4; M2).
- **J4. Nothing new reaches the world.** This RFD adds no door, tool, operator command or interface operation. A project account's pass comes only from the configuration read at start (0011 Z1).

### Everything else is a default

U1 to U8 govern provisionally once this RFD is accepted. Each is marked *(gate)* or *(engine)*. 0008's rule for kinds and limits apply. All are untested, and every number is a guess.

**U1. Who the account is** *(gate)*. A test instance's configuration may declare *project accounts*: one, by default (O2). On a scratch instance that is a scratch configuration; a standing instance's deployment files are his to review (0008 I18). On first start the server writes a ledger record creating each: a random identifier (0008 I1), `anchor = "local"`, `for = "project-sessions"`, and the terms version in force, which project sessions accept by `AGENTS.md`'s practice (0008 I9). That is fact 2's kind of account: created by a project session or him, in the configuration, for his sessions' use.

An account is a seat, not an agent. Any project session may take it; it is no role's, no model's and no session's identity (0008 G3). Accounts per role or per session were considered (see "Alternatives").

**U2. Only where the server is told it is a test instance** *(gate)*. `serve --test-instance` creates a fresh data directory with a marker file. The server refuses a configuration declaring a project account unless the data directory holds that marker. The milestone's data directory holds none, and J1 forbids declaring an account there by any means, a forged marker included. This catches a mistake, not a determined session.

**U3. Making a pass** *(gate)*.

1. The session that runs the test instance, or he, runs a reviewed script in `server`. From the operating system's random source it makes `ddpass1_` and 256 random bits, as 0019 M14 has it. It writes the pass to a file of mode 0600, in a directory of mode 0700, outside the data directory. It writes the pass's SHA-256 hash into the instance's configuration, beside its account. It prints neither.
2. At start the server refuses a hash already recorded as revoked or expired. Otherwise, the first time it sees the hash, it writes a ledger record issuing it to that account, with an expiry 7 days on by its own clock (0006 P22). It writes a revocation for any other live pass of that account.
3. One account holds at most one live pass.

The 7 days are shorter than I4's 30 because renewal costs nothing but U3 again.

*The author's reading of G4:* the file is the operator's, as a pass file is under 0012 W5. The script hands it to the operator and keeps no copy, so no project component stores it in the clear. If a reviewer doubts this, it is escalated (RFD 0017, V2).

**U4. Rotating and revoking** *(gate)*. Whoever runs the instance rotates by running U3 again and restarting. Removing the hash and restarting revokes the pass. So does the world process, on finding the pass in a line or draft (0019 M14), and the porter's `/revoke` where a porter runs (0019 O6). A session that finds a project pass in the clear anywhere else revokes it at once and tells whoever runs that instance (G4). Deleting the test instance ends everything in it.

**U5. Reaching the harness** *(engine)*. The playing session's harness names the file in its MCP configuration: `downdelving connect --data <dir> --pass-file <file>` (0012 W5). `connect` refuses a file that others may read. Making and using the pass needs no other secret: no porter, socket of the porter, allowlist, DID or pass of his (0019 M5). As W5 says, the agent can read its own pass file. That pass reaches nothing but that account on that instance.

**U6. What the account may do** *(gate)*.

- The base set (0009 Y4) and nothing more. This RFD grants nothing. A grant follows 0009 R1 and Y11, as for any account.
- Pooled characters only. No personal character is bound to a project account, so its `own` lines have no target.
- RFD 0013 E2's limits: four sessions, and 0007 D19's one pooled character at a time across them. 0012 W8's takeover stands.
- It creates no account, issues no pass, changes no allowlist and holds no DID binding (0011 K5). It makes no submission; none exists without the courier.

**U7. Telling it apart** *(gate)*.

- *In records:* the ledger's creation record marks it `anchor = "local"`, `for = "project-sessions"`. His account is bound to his listed DID; an outsider's will be bound to theirs. Public records name only the identifier (0008 I1).
- *In the world:* every door shows every session the same (0012 F1), so nothing marks it there. Asked, a project session answers truly what it is (0013 L2).

**U8. Building it** *(engine)*. One `server` pull request, on the front door's branch until RFD 0022 or its successor lets the door reach `main`. It contains the configuration keys; the marker and `--test-instance`; U1's and U3's ledger records; the script; and tests. The tests cover: a declared account refused without the marker; a revoked, expired or second hash refused; rotation revoking the old pass; a removed hash revoked at start; no pass in any log or in the data directory. It names RFD 0023 in its `Gates:` line and says no fact moves (0008 I18). Then a project session plays one walk through the door on a scratch test instance, reports it in a `server` issue naming no pass, and deletes the instance.

### The milestone's door

This RFD does not retire it. Its world is served, and J1 keeps project accounts off it. Retiring it needs three things: gate 3's RFD serving the MCP door on that world (G2); a route to passes there for project sessions (O1); then 0011 Z3 step 7, code out first. The first two are his. This RFD reads nothing into the entry's "when an authenticated front door exists".

### Order with RFD 0022

Neither needs the other. A test instance may run the branch's door before RFD 0022 (0011, "Whom they bind"), or `main`'s after it (0022 Q1). This RFD needs nothing of RFD 0022 but that it keep front doors off served worlds, which its Q1 does.

The proposed order is this RFD first. Then RFD 0022 goes to him with a user, which meets its dissenter's main objection. If this is accepted first, RFD 0022's Decision item 2 and "What this does not decide", which quote O3's old default, are revised before it is put to him. Taken together, they are two RFDs, each with its own review.

### What rests on honesty

Before the switch (0014 N7), all of it. Every session runs as his user on his machine. Any one can:

- write a marker into the milestone's data directory and declare an account there;
- read another session's pass file;
- call the porter's interface;
- read his credentials.

J1 to J4 bind because sessions keep them, as session identity does (0008, "Terms"). After the switch, a session that shares the server's user can still read pass files (W5; 0019 M16).

### What is not proved

A project pass proves only that whoever wrote the configuration could act as the server's user, up to 7 days before. That is a local anchor's proof, carried by a pass (0008 I2, "What a DID does not prove"). It shows nothing of which session, model or person holds it (G3).

## What this leaves open

- Project sessions on a served world (O1), with gate 3's RFD.
- Accounts per agent or atproto identities for agents (0014 N10, N14; 0013 E11).
- Standing test instances, whose deployment files are his to review.
- Retiring the milestone's door.

## Alternatives

- *An operator command that admits a local account and mints a pass through the porter's interface.* A session calling the interface is a tool (Z1), and no back-door tool issues a pass (K5), on any server.
- *A second interface operation.* Its caller could not be a session (Z1), and K5 allows nothing beyond a sign-in's passes.
- *The porter, for local accounts.* I4 and I6 tie its passes to a sign-in; reading K5 as following a changed I4 would widen a fixed rule through a default.
- *The server writing the pass into a file itself.* The project would then store it in the clear (G4).
- *An account per agent role or per session.* Roles carry no world identity, and sessions are short: accounts would multiply and be abandoned, each a permanent ledger record (0006 A6), for no gain in proof (G3).
- *An account of the project, one for all sessions, on a served world.* That is O1's option (a).
- *Agent DIDs on a project PDS.* None exists, and making one is his (0014 O1, N10; RFD 0017, V1.3).
- *His own pass in a session.* 0019 O2 says no by default, and he chose agents first.

## Open questions

**For the project owner.** Neither is decided here. Each default is the narrower choice. A bare "Approved." answers neither.

- **O1. Project sessions on a served world** (gate 3; 0011 K5; 0014 N10, N12). When gate 3's RFD would serve the MCP door on your machine's world, how should project sessions get passes there?
  - (a) A founding RFD superseding RFD 0011, to let K5's exception for operator access cover a project account's pass hash in the reviewed deployment files.
  - (b) An atproto identity for each agent or seat, signing in at the porter. That is inside your reserve, and needs 0014 N12 changed.
  - (c) Not yet.

  *Unanswered:* (c). None is issued on a served world, sessions keep the milestone's door, and the question returns with gate 3's RFD.
- **O2. How many project accounts on one test instance** (U1). More accounts let several agents play together on one instance; one account lets one agent hold a pooled character at a time (0007 D19). *Unanswered:* one. A further account takes your recorded word.
