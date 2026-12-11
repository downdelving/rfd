+++
number = 23
title = "Passes for project sessions"
state = "superseded"
kind = "gate"
reserve = true
superseded_by = 22
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-08-agent-passes-author" },
]

[[reviews]]
role = "dissenter"
verdict = "approve"
date = "2026-12-08"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-08-agent-passes-dissenter-3" }

[[reviews]]
role = "generalist"
verdict = "approve"
date = "2026-12-08"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-08-agent-passes-generalist-4" }

[human_approval]
by = "ndouglas"
where = "His words in the working session on 2026-12-08 at 20:58:43Z, whole: 'Approved!' (owner record, 'Passes for project sessions, and approval of RFD 0023 (2026-12-08)'), on the text as at commit f4fcda1. Recorded by the acceptance commit of pull request #83, which merges only with an approving review from the ndouglas account on its head, confirmed by him in a session; the merge commit records both (RFD 0021, L1)."
date = "2026-12-08"
+++

# Passes for project sessions

## Decision

**In short, for the project owner:**

1. *What this is for.* Before the MCP door can serve your world, gate 3's RFD must show it exercised and attacked on a test instance by fresh sessions (RFD 0008, G2, I19). Today only your pass could do that, and it is yours alone (RFD 0019, O2). Here, on throwaway test instances, a project session gets an account and pass of its own.
2. *Where agents will play.* Only there: none of your world's live state, deleted after use. In your world they keep the milestone's back door; the front door cannot serve it for anyone, you included, until gate 3's RFD. You chose this, "and then" your real world through the door (O1).
3. *What stays.* Nothing listens that does not already, and no tool or interface operation is added. The accounts hold no role, bind no personal character, never meet your DID or a porter, and nothing done under them is your word (J2, J5).
4. *What rests on readings.* Approving this RFD settles the readings under "Readings, escalated" and the I14 change: chiefly, that on a scratch test instance the configuration may declare project accounts and their pass hashes, and that the pass file a session keeps for its harness is the bearer's copy, not a project record (J3).
5. *What rests on honesty.* Until the switch (RFD 0014, N7), every session runs as your user and could break J1 to J6; they hold because sessions keep them. After the switch, a session sharing the server's user can still read pass files (0012 W5; 0019 M16).
6. *What it costs you.* This review; your answers to O2 and O3, given; mounting the Lefford share when a test runs; and model usage, capped per walk and counted against your budget (RFD 0013, E5). Nothing on atproto or `downdelving.net`.
7. This RFD opens no gate.

**Kind.** `gate`. It replaces *(gate)* defaults by name, so 0008 I16's question 6 is yes. Questions 1 to 5 are no: the facts bind only servers that are not test instances (I15), and on those, `main`'s builds included, no build serves a project pass unless started with `--test-instance` on a ledger born marked (U2), which a served world's ledger cannot become without a hand edit Z2 forbids. The "yes to 6 only" path applies: escalated, needing his approval, without G2's exercise, adversarial review or way back. It changes no fixed rule (see "Readings"), so it is not `founding`.

**Marking.** `reserve = true`, as every `gate` RFD (RFD 0017, T1), and on its own grounds: it says what identities project sessions hold (V1.6, by way of 0014 H1), and it takes up the matter of RFDs 0008, 0011, 0013 and 0019, all marked (T3).

**What it changes, by name.** Each change applies only to a *project account* (U1) on a test instance; elsewhere the text stands.

- *0008 I2:* a local anchor is proved by reach to a socket, "or, for a project account, by a pass made under RFD 0023".
- *0008 I4:* "After a sign-in, the porter shows a pass once" and "A new pass comes only from a new sign-in" gain "or, for a project account, as RFD 0023's U3 says"; its 30 days become 24 hours.
- *0008 I14:* its last sentence, "A door whose only proof is a local anchor is a back door", does not reach a front door accepting a project pass on a test instance. See "The back-door question".
- *0019 M14:* "I4's numbers stand" and "The server sets the expiry, 30 days" give way to U3 for project passes.
- *0012 W2:* unchanged. The door's setting for a scratch instance is in a reviewed file in `server` (U8), so W2 is met as written.
- *0019 O3:* its default, "none are issued, and sessions keep the milestone's door", becomes: on a test instance, passes are made as U3 says; on a served world none are, and sessions keep the milestone's door.

**Named and unchanged.** 0008 I3 *(engine)* describes the porter; passes come only from it by I4, which is changed above. 0013 E1's "accounts created under 0008's fact 2, proved by passes" is what U1 and U3 carry out. All fixed rules, and 0019 M11, M15 and O2, hold.

**Readings, escalated (RFD 0017, V2).**

- *0011 K5 and Z1, the configuration route.* K5's sentence on operator access and Z1's limit on configuration speak of a served world. So on a scratch test instance the configuration read at start may declare project accounts and their pass hashes as U1 and U3 say. The reading frees nothing else in K5's list on a test instance, and J6 keeps his identity out of reach on any instance.
- *0008 G4 and 0019 M2.* "A credential the project issues is stored only as a hash" governs the project's records: its store, ledger, configuration, data directory, logs, snapshots and repositories. A bearer's copy that its harness must read is not "stored" by the project, as G4's own list of wrong places implies. M2's "in the clear only in the one response that shows it", read literally, would be broken by every operator's pass file under 0012 W5; so it governs the porter, which no project pass touches. M2 is fixed, so changing it would take a superseding `gate` RFD; this is a reading.
- *0008 I18 (process).* The door's setting and the porter's interface being off are in a reviewed file in `server` (U8), and the 24-hour cap and the refusals are fixed in reviewed code (U3). What remains, a scratch instance's account, hash and `not_after`, is its own data, carries no fact or *(gate)* default (the server caps whatever it says), and dies with the instance, so it is not I18's settings. His use of local config files for his own test sign-in was "for this test sign-in only" (owner record, "The first sign-in") and is not relied on.
- *0008 I9 (process and engine).* I9 names "the ledger record of I6 step 5" as an account's acceptance. U1's creation record is read as that record for a project account, which no `gate` RFD could change; a new terms version takes a new instance. U6 forbids submissions, so nothing rests on it.
- *0011 K5, on the porter.* K5 lets an internal interface issue "the enrolment and passes that 0008 I3 and I6 give the porter". Whether that follows a later `gate` RFD amending I6 is unsettled; this RFD does not rely on it (O1).

Sources, read 2026-12-08: RFDs 0006, 0007 to 0014, 0017 to 0019, 0021; the draft RFD 0022 (#82); `AGENTS.md`; `registry/back-doors.toml`; the [owner record](../../docs/2026-12-04-owner-record.md); `server` at 72e7886 and `front-door/mcp` at 0912a84.

## Why

The MCP front door exists on `server`'s branch `front-door/mcp` and has served fake passes in tests only. G2 and I19 need it exercised and attacked on a test instance by sessions that wrote neither it nor its RFD. Without this RFD, every such run needs his pass, which 0019 O2 keeps his.

In the working session on 2026-12-08, at 16:12:17 UTC, the controller sent a message that opened with a status report on the MCP front door, the parked RFD 0022 and the untested harness trial, and ended, whole:

> **Still open for you:** who uses the door first?
> 1. **Agents (my recommendation):** project sessions get passes of their own. That needs a new RFD, in your reserve.
> 2. **You:** with your own pass.
> 3. **Not yet:** the door stays on its branch.

He replied, whole, at 16:28:51 UTC: "Yeah, let's go with the agents." The reviewers of this RFD's first draft asked whether he knew it meant test instances only. At 16:42:14 UTC the controller asked him, whole:

> Both reviewers want changes, and both raise the same point. You chose "agents", but the accepted rules only allow agent passes on throwaway test worlds. The generalist confirmed the strict reading of K5: your real world counts as "served", and K5 shuts every pass route there.
>
> So I need to check what you meant. Which of these do you want?
>
> 1. **Agents test the door on throwaway worlds (my recommendation for now).** This is RFD 0023, fixed up, and costs you one review. Agents can exercise and attack the door without your pass, which any later step needs anyway. In your real world, agents stay on the milestone back door.
> 2. **Agents play your real world through the door.** This needs one of two things, both in your reserve and both much later:
>    - a founding change loosening K5;
>    - atproto identities for each agent, on a PDS at downdelving.net.
> 3. **Agents play your real world sooner, through the old back door.** The existing back door would be widened on your word to allow attach and `wait`. It's quicker, but it's not the authenticated door, and it expands an unauthenticated route.
>
> If you pick 1, I'll then draft 2's identity route as the next RFD.

He replied, whole, at 19:15:44 UTC: "Yeah, 1, and then 2."

That set this RFD's scope and what follows. It is not his approval of this text, and it did not choose between option 2's routes. His words go into the owner record with the acceptance commit (RFD 0021, L1 step 4). This RFD does not answer RFD 0022's dissenting review: a test instance can run the branch's door without 0022.

## What the accepted rules allow

**Settled.** A served world is one on a server that is not a test instance (0011); the milestone's world on his machine is one. There:

- "a project session does none of these with operator access either, except to create a local account in the server's configuration" (0011 K5), "these" including issuing a pass; no back door issues one, "whoever makes it";
- a configuration key that operates on "a served world's live state or records" is a back door (0011 Z1), so none issues a pass, used by him or anyone;
- a session calling the interface performs a tool: "an operation someone decides to perform is a tool" (Z1);
- fact 3 keeps every front door off until gate 3's RFD (0008 I15; 0012 W2).

**On a test instance,** the narrowest route that works now is its configuration, on the reading of K5 and Z1 escalated in the Decision.

## Proposal

### The fixed ground

Changing one takes a superseding `gate` RFD, escalated.

- **J1. Scratch test instances only.** No project account is declared, and no project pass made, except on a scratch test instance under U2, and never on a served world or a standing instance. A marked ledger (U2) is never served or promoted, and never takes in a served world's data: no snapshot, store or export of one.
- **J2. Never his.** A project account is never his, never bound to a DID and never listed. His pass is never used for one or given to a session (0019 M15). Nothing done under one is his word, his approval or a review of his (0009 R3; 0011 K5; 0014 H1).
- **J3. Only the hash in the project's records.** No project record, configuration, data directory, log or repository holds a project pass in the clear; the server and ledger hold only its hash (G4; M2). The pass is in the clear only in its file, kept as 0012 W5 says, and in the memory of the script that makes it and of `connect`.
- **J4. Nothing new reaches the world.** No door, tool, operator command or interface operation is added. A project pass comes only from the configuration read at start (Z1).
- **J5. Apart from his identity** (0019 M5, M16). A data directory holding a project account never has the porter's interface on, an allowlist configured, or a DID binding in its ledger.
- **J6. No pass for him but by the porter.** On any instance, no project session creates, writes or causes a pass or pass record for any DID the owner record states is his, or for an account bound to one or created for him, by any means but his own sign-in at the porter. Fake DIDs in tests (0019 M17) are outside this rule; RFD 0022's question stays open.

### Everything else is a default

U1 to U8 govern provisionally once this RFD is accepted. 0008's rule for kinds and limits apply. All are untested, and every number is a guess.

**U1. The account** *(gate)*. A scratch instance's configuration may declare *project accounts*: at most two, as he answered (O2), so that an attack can check that one cannot see or act for the other. A third takes his recorded word. At first start the server writes a ledger record creating each: a random identifier (0008 I1), `anchor = "local"`, `for = "project-sessions"`, and the terms version in force, which project sessions accept by `AGENTS.md`'s practice (I9). It is fact 2's kind of account, and a seat, not an agent: any project session may take it (G3).

**U2. The genesis marker** *(gate)*. On a new directory, `serve --test-instance` writes, as the ledger's first record, a genesis record holding a random instance identifier and `test_instance = "project-sessions"`, chained like any other (0006 P32). On an existing one, it starts only if the genesis carries the marker. Plain `serve` refuses to start on a marked ledger, or with any project account declared. With the flag, the server refuses to start if a project account is declared and the marker is absent, naming the cause, and in a marked ledger it refuses the porter's interface, an allowlist, a DID binding (J5) and any snapshot or store from another ledger. A served world's ledger cannot gain the marker without rewriting its chain, a hand edit 0011 Z2 forbids, and a new chain is a new world. It catches a slip such as `--test-instance --data <the milestone's directory>`. It never makes a server a test instance (I15 is the server's property), and only J1 stops a session determined to forge it.

**U3. Making a pass** *(gate)*.

1. The session that runs the instance runs a reviewed script in `server`. It makes `ddpass1_` and 256 random bits from the operating system (0019 M14). It writes the pass to a file of mode 0600 in `<instance>/pass/`, mode 0700, beside the data directory, never in it. Into the instance's configuration, never a repository's, it writes the pass's SHA-256 hash, replacing any earlier one for that account, with the genesis identifier and `not_after`, 24 hours on (a guess). It prints neither pass nor hash.
2. At start the server refuses to start, naming no pass, if a declared hash is revoked, past `not_after`, names another genesis, or has a `not_after` more than 24 hours off. Otherwise, the first time it sees the hash, it writes a ledger record issuing it, expiring at the earlier of `not_after` and 24 hours on by its own clock (as M14 sets expiry), and revokes any other live pass of that account.
3. One account holds at most one live pass.

24 hours, not 30 days: a scratch instance lives for one piece of work, and renewal is U3 again.

**U4. Rotating and revoking** *(gate)*. Running U3 again and restarting rotates. Removing the hash and restarting revokes. So does the world process, on finding the pass in a line or draft (0019 M14). A session that finds a project pass in the clear anywhere but its file revokes it at once and tells whoever runs the instance (G4). Deleting `<instance>` deletes data, configuration and pass file together, and a copied configuration fails the genesis check.

**U5. Reaching the harness** *(engine)*. The playing session's harness runs `downdelving connect --data <instance>/data --pass-file <instance>/pass/<file>` (0012 W5); `connect` refuses a file that others may read. No porter, allowlist, DID or pass of his is involved (0019 M5). The pass reaches nothing but its account on its instance.

**U6. What the account may do** *(gate)*.

- The base set (0009 Y4). This RFD grants nothing; a grant follows R1 and Y11.
- Pooled characters only; no personal character is bound to it.
- RFD 0013 E2's limits; 0007 D19's one pooled character at a time; 0012 W8's takeover.
- No account, pass, allowlist change, DID binding or submission (0011 K5; no courier exists).

**U7. Telling it apart** *(gate)*. The ledger marks it `anchor = "local"`, `for = "project-sessions"`; public records name only the identifier (I1). Reports and issues call it a project account, never his or "the owner". In the world every door shows every session alike (0012 F1); asked, a project session answers truly what it is (0013 L2).

**U8. Building and the first walk** *(engine)*.

- *Code.* One `server` pull request on the front door's branch, `Gates:` naming RFD 0023 and saying no fact moves (I18). It carries a reviewed scratch-instance profile that turns the MCP door on and leaves the porter's interface off (0012 W2; 0019 M11). It reaches `main` only when RFD 0022, or its successor, names this route among what `main` may carry. Tests: `--test-instance` refusing an unmarked existing directory and reopening a marked one; plain `serve` refusing a marked ledger or a declared account; a declared account refused without the marker, by name; a foreign snapshot refused; a `not_after` beyond 24 hours refused, and expiry capped by the server's clock; the interface, allowlist and DID binding refused with the marker; a revoked, expired, second or foreign-genesis hash refused; rotation; a removed hash revoked; no pass in any log, the configuration or the data directory.
- *Ledger.* P32 holds on a test instance (0019 M17): the second copy is on a different device. As he answered (O3), it goes on Lefford, in a separate disk image used only for agent test worlds. He mounts the share when a test runs; the session makes and attaches its own image there and touches nothing else on the share.
- *Budget.* Before the walk, `meter.py --check`, proceeding only on exit 0. One walk takes at most one hour and 100 tool calls (guesses).
- *The walk.* A project session plays one walk through the door on a scratch instance, reports it in a `server` issue naming no pass, and deletes the instance.

### The back-door question

0008 I14: "A door whose only proof is a local anchor is a back door and stays registered (fact 3)." A project pass is a local anchor's proof, carried by a pass: it shows only that whoever wrote the configuration could act as the server's user, up to a day before (I2), and nothing of who holds it (G3). Read plainly, the MCP door accepting one is a back door, needing K1's entry and his word, on every server.

So this RFD changes I14 for this case rather than read around it. The sentence keeps fact 3 true, and fact 3 does not bind a test instance. G2 asks that the front door be exercised as it will be used, not registered as something else. On a served world nothing changes: such a door would be a back door, one more reason for J1. The change narrows the reach of K1 through a term it relies on, which 0011's limits escalate as weakening a back door's tracking; this RFD is escalated for that too. It changes no fixed rule: 0011 defines a back door as a means "that is not a front door (0008 I13; 0009 Y2)", so K1's reach was always set by 0008's *(gate)* door definitions, as every gate-3 RFD that makes a door a front door will narrow it; and on a test instance "Whom they bind" already lets a branch's door run without K1's entry.

### RFD 0022

Neither needs the other; U8's code stays on the branch until 0022 or its successor names it. 0022's draft S4 permits scratch instances with "fake DIDs and passes admitted through the porter's interface". The two drafts read K5 and Z1 differently for a session's call on a scratch instance. This RFD relies on neither reading; whichever lands second resolves it, escalated.

## What this leaves open

- Project sessions in a served world (O1), which the controller plans to draft next.
- Standing test instances with project accounts: his word, and an RFD replacing U3 for them.
- Retiring the milestone's door: gate 3's RFD serving the MCP door on his world, a route to passes there, then 0011 Z3 step 7.

## Alternatives

- *An operator command, a session calling the porter's interface, or a second interface operation.* On a served world the first two are back-door tools (Z1) and no back door issues a pass (K5); on a test instance see "RFD 0022". A new operation's caller could not be a session (Z1).
- *The porter, with a local enrolment amending I6.* It rests on K5's reference following a changed I6, which is unsettled; O1 lists it.
- *The server writing the pass file itself.* The world process would then have held the clear pass, against I3: it "sees ... pass hashes".
- *Showing the pass once, for the session to save.* The pass would then sit in the session's transcript, a log G4 names; the file is narrower.
- *An account per role or session.* Accounts would multiply, each a permanent ledger record (0006 A6), for no gain in proof (G3).
- *His own pass in a session.* 0019 O2 says no by default, and he chose agents to go first.

## Open questions

**For the project owner.** O2 and O3 are answered in your words below. A bare "Approved." answers nothing further: O1 stands at its default, never as your ruling.

- **O1. Project sessions in your world.** Routes, each inside your reserve: (a) a founding RFD superseding 0011, letting K5's exception cover a project account's pass; (b) atproto identities for each agent, needing 0014 N10, 0013 E11 *(gate)*, and either your statement under fact 1b or gate 1; (c) the porter route above, if K5's reference is read to follow it; (d) widening the milestone's back door, on your word, to attach, detach and `wait` for a fact-2 account (0008 I17; 0011 K1, Z3), once its five standing exceptions close: sooner, but not the front door; (e) not yet. Your answer, whole, to the question quoted in "Why": "Yeah, 1, and then 2." The author's reading, not yours: (e) for now, so nothing is issued in your world; then a route under that question's option 2, (a) or (b); (d) not chosen. You did not choose between (a) and (b); the controller offered to draft (b) next. *Unanswered:* (e), nothing issued in your world.
- **O2. Accounts per scratch instance** (U1). *Answered:* two.
- **O3. The second ledger device** (U8; 0006 P32). *Answered:* Lefford, in a separate disk image used only for agent test worlds.

  At 19:29:39 UTC on 2026-12-08 the controller asked him, among other things, whole:

  > **O2. How many agent accounts per throwaway world?**
  > - **Two (my pick).** Two agents can meet, and an attack can check that one account can't see or act for the other. That's half of what the door needs testing for.
  > - One is the default if you say nothing. It's cheaper, but it can't test that separation.
  >
  > **O3. Where does the throwaway world's second ledger copy go?** Every world needs its ledger on a second device, and your Lefford choice covered only your own sign-in.
  > - **Lefford again (my pick),** in a separate disk image used only for agent test worlds. You'd mount the Lefford share in Finder when a test runs. The agent would make and attach its own image there, and touch nothing else on the share.
  > - The default is no tests at all until you name a device.

  He replied, whole, at 20:46:34 UTC: "2. Two.
  3. Lefford again is fine."

  The same message noted that drafting the identity route next was the controller's proposal, not his choice, and asked him to say if he would rather have the founding change. He did not answer that, so O1's (a) and (b) stay unchosen by him. His words go into the owner record with the acceptance commit.
