+++
number = 25
title = "Project-session passes on a served world"
state = "superseded"
kind = "founding"
reserve = true
supersedes = [11]
superseded_by = 26
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-08-routeb-author" },
]

[[reviews]]
role = "generalist"
verdict = "approve"
date = "2026-12-09"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-08-served-world-generalist-g7k2" }

[[reviews]]
role = "dissenter"
verdict = "approve"
date = "2026-12-09"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-08-routeb-dissenter-k7q" }

[human_approval]
by = "ndouglas"
where = "His words in the working session on 2026-12-09 at 16:27:43Z, whole: 'Approved.' (owner record, 'Route B, and approval of RFD 0025 (2026-12-08 to 2026-12-09)'), on the text as at commit 53dd9f2, which already held his answers to O5 to O8. Recorded by the acceptance commit of pull request #86, which merges only with an approving review from the ndouglas account on its head, confirmed by him in a session; the merge commit records both (RFD 0021, L1)."
date = "2026-12-09"
+++

# Project-session passes on a served world

## Decision

**In short, for the project owner:**

1. *What this is.* Route B, which you picked: a founding change to RFD 0011's K5 so that project sessions may hold passes for your real world, made from its reviewed configuration, under fixed limits. This RFD supersedes RFD 0011, keeping all of it but K5, which it restates, and adding three fixed rules, K6 to K8.
2. *Accepting it alone issues nothing.* Three things still stand in the way, each needing a `gate` RFD and your approval: RFD 0023's J1 ("never on a served world"); the *(gate)* defaults that make a pass come only from a sign-in, make a door or configuration key that issues one a back door, and keep a served world's configuration and a pass's lifetime in reviewed deployment files (0008 I4, I14, I18; 0011 Z1, Z2; 0019 M14); and fact 3, which keeps every front door off your world until gate 3's RFD. This RFD proposes that gate 3's RFD carry all of it (O5), so route B costs you two RFDs: this one and that one.
3. *What stays forbidden.* No pass for you or any of your DIDs except by your own sign-in at the porter. No project account bound to a DID, listed, holding a role or a personal character, or doing any account, pass or allowlist operation (K6).
4. *Your reserve.* Off by default; on only by your recorded word, each time; off by any session at once (K7). Capped play, counted against your budget (Z20). Nothing public, nothing on atproto. Anyone can tell a project account from a player in the records, and no outsider opens a session while agents may play without having been told so (K8).
5. *What it rests on.* Honesty, until the switch (RFD 0014, N7): every session runs as your user and could break these rules.

**Kind.** `founding`. It supersedes RFD 0011, which is `founding` (RFD 0018, proposal 8), and changes its fixed K5. So it needs two reviews and his approval (`registry/ratification.toml`; RFD 0017, T2.5).

**Marking.** `reserve = true`, as every `founding` RFD (RFD 0017, T1). It takes up the matter of RFDs 0008, 0011, 0019 and 0023, all marked (T3), and says what identities project sessions hold in his world (V1.6, by way of 0014 H1).

**Gates.** Under 0008 I16, questions 1 to 5 are no: after this RFD alone no fact is false, since J1, J5, Z1, Z2, I4, I14, I18 and fact 3 still stop any project pass on a served world. Question 6 is yes: K5 is a safeguard, and this RFD makes an exception to it. So, as I16 requires, it waits for a `gate` RFD: K5's added clause, and what K6 permits, take effect only when the `gate` RFD in "What must come next" is accepted. Judged whole with the gate RFD it needs (RFD 0017, V5), route B moves fact 3 only, under G2, by gate 3's RFD. Accounts under K6 are fact 2's kind (see "Readings").

**What it supersedes, and how.** RFD 0011, whole. 0011 is 36 KB, so this RFD carries it over by reference, not restated as 0018 did 0002: *RFD 0011's text as at commit `46093b9`, `rfd/0011-back-doors/README.md`, is part of this RFD. Its "How to read this" and "Proposal" govern as written, except that K5 is replaced by the K5 below, K6 to K8 and Z17 to Z20 are added, and every "K1 to K5" there, the five limits and "Only these five are fixed" included, reads as "K1 to K8". Its Decision and "Why" are history, its answer of no to I16's question 6 among them.* Its defaults keep their marks; its recorded answers stay his; its O1 to O4 keep their numbers, so this RFD's questions start at O5. From acceptance, a reference to RFD 0011 in an accepted RFD or `AGENTS.md` reads as one to this RFD. Until then it names 0011 in its text only. The pull request accepting it adds `supersedes = [11]`, sets RFD 0011 `superseded` with `superseded_by = 25`, and adds his approvals lines for both (RFD 0017, T2.4).

**RFD 0023: must it be superseded? Yes, but not by this RFD.** 0023 is `committed`, so it changes only by supersession (RFD 0018, proposal 7). Its J1 forbids any project account or pass on a served world, and its J5 one beside the porter's interface, an allowlist or a DID binding, which his world will have. Both are fixed ground of a `gate` RFD, which "Changing one takes a superseding `gate` RFD, escalated". This RFD is `founding` and cannot be that, and 0008's rule for kinds also bars it from replacing 0023's *(gate)* U2. So a `gate` RFD superseding 0023 is needed, and needs his approval and his approvals line for 0023 (T2.4, T2.5). J6 survives: K6 restates it as founding ground, so no `gate` RFD can drop it.

Sources, read 2026-12-08: RFDs 0008, 0011, 0012, 0013, 0017, 0018, 0019, 0021, 0023; the closed draft RFD 0024 and its reviews (`rfd` #84); the draft RFD 0022 (#82); `server` issues 54 to 57; the [owner record](../../docs/2026-12-04-owner-record.md); `AGENTS.md`.

## Why

Today agents reach his world only through the milestone's back door, with `look` and `go`. RFD 0023 lets them play throwaway worlds through the MCP front door. Every route into his persistent world except widening the back door needs gate 3's RFD; route B also needs a way to give project sessions passes there, which K5 forbids: "On a served world a project session does none of these with operator access either, except to create a local account in the server's configuration as 0008's fact 2 has it", "these" including issuing a pass.

The routes A to E and their costs are in the closed draft RFD 0024 ("The routes"; `rfd` #84), whose reviewers approved its analysis. Its dissenter's re-read noted that "B probably needs a separate `gate` RFD for I14, as 0023 was"; this RFD takes that up (O5).

In the working session on 2026-12-08, the controller sent him this, whole, at 21:16:44 UTC:

> Both reviewers now approve RFD 0024 (rfd PR #84). Its main question is yours: **how should agents get into your real world?**
>
> | Route | What it costs you | Public? |
> |---|---|---|
> | **A. Agent identities on a PDS at downdelving.net** (the one I proposed) | A public server under your domain, an email for each agent, and you signing each agent in every 30 days. Outside the project, each would in effect be your account. | Yes, permanently |
> | **B. A founding change to the rule that keeps passes off your real world (K5)** | Two reviews. It weakens a founding rule meant to stop passes being made outside the porter, so agents' passes would come from the config, as on test worlds. | No |
> | **C. Agents enrolled at your porter** | Reviews, and perhaps you signing in each pass. It rests on a reading of the porter rules that RFD 0023 left open. | No |
> | **D. Widen the old back door** | Your word, once its exceptions close. It's not the authenticated door. | No |
> | **E. Not yet** | Nothing | No |
>
> **My recommendation, and the author's: drop A.** Its gain is small, and it's the route most exposed to your reserve: reputation, and perhaps your job. Bluesky's own AI agent was blocked by about 125,000 users in March 2026. **Pick B**, drafted after agents have walked the test worlds under 0023, since every route except D needs that test evidence first.
>
> Your answer goes into RFD 0024 word for word. If you pick anything but A, the PDS questions fall away.
>
> Meanwhile, building RFD 0023 has started on `server`. Two Opus implementers are running: one adds tests on `main`, the other builds the store side on a branch off the front door.

He replied, whole, at 21:54:36 UTC: "Yeah, B sounds like the best bet."

That chose this route to draft. It is not his approval of this text, which did not exist, nor an answer to any question here. "Two reviews" in the question undercounted: route B needs his approval of this RFD and of the `gate` RFD it needs. His words go into the owner record with the acceptance commit (RFD 0021, L1 step 4).

His reserve, in his words (owner record, "Autonomy, a budget, the PDS and the domain, and the scope of his veto"): "Don't spend me into the poor house, don't get me fired, don't get me shunned by the internet, don't get me remembered as a traitor to humanity for prompting the invention of the Torment Nexus, etc." See "His reserve" below.

## What the test walks show

RFD 0023's walks ran on `front-door/mcp` at `0b61f5a`, on scratch instances, as project accounts.

**Shown, on a scratch instance:**

- *The configuration route works end to end* (`server` #54): a marked account record, a pass file of mode 0600, no pass printed, and play through `connect --pass-file`, with D19's hold and W8's takeover.
- *The server's checks hold against same-user tampering* (#56, 28 attempts, none broken): rotated, withdrawn, over-long, foreign and cross-account passes refused; a forged, correctly chained DID binding and a 70-year pass record refused at ledger replay.
- *One account cannot see or act for the other* (#57): no attach, detach, takeover or hold crosses accounts, and no reply names another account. A pass in a tool's argument is caught.
- *J3:* no pass in any log, ledger, configuration or transcript searched (#54).

**Not shown,** quoting the walks:

- "Nothing about a served or standing world" (#56): no porter, allowlist, DID account or real player beside a project account.
- "Same-user secrecy is not shown" (#54); "A *within-24h* forged pass record would be honoured" (#56). Every guarantee is against accident, not a session of his user that means harm (0019 M16).
- Expiry or revocation in mid-session; the real-pass W12 revocation end to end (#57).
- L2 in play: "The session was never asked in-world what it was" (#54). And the door's closing text tells a project session "A new pass comes only from a new sign-in", which is false for it (#55): an L2 fault (0013) to fix before any served world.
- Long play, cost: about ten minutes, no other characters, and "The meter was not checked by this session" (#54).

The walks are evidence for gate 3's RFD under G2, not a substitute.

## Readings, escalated (RFD 0017, V2)

- *Fact 2's "for his use".* Project sessions are his: started by him or on his instruction, on his machines and plans (RFD 0008, "Terms"; 0013 E1). 0013 E1 already expects them to play "through accounts created under 0008's fact 2, proved by passes". So a K6 account is for his use, and fact 2 stays true. Approving this RFD settles that reading.
- *K5 and the porter (route C).* Whether K5's reference to I6 follows a changed I6 stays open (0023); nothing here relies on it.

## Proposal

### The fixed ground

RFD 0011's K1 to K4 stand as written. K5 is replaced; K6 to K8 are added. Changing any takes a superseding founding RFD, escalated.

- **K5. No exception to a fixed rule, and never his word.** Nothing is done through a back door that a fixed rule of an accepted RFD forbids. So none admits content or changes what is admitted (0007 C1; 0006 A3), submits a draft (0007 C2), releases a character (C4), undoes a permanent record (0006 A6), grants a role (0009 R1), moves anything between accounts, or opens a session as an account anchored to a DID (0008 G6). None creates an account, issues a pass or changes the allowlist. On a served world a project session does none of these with operator access either, except to create a local account in the server's configuration as 0008's fact 2 has it, and to make a project account and its pass as K6 to K8 allow. An internal interface (Z1) does none of them either, beyond the enrolment and passes that 0008 I3 and I6 give the porter. And no use of a back door, and nothing done under a project account, whoever makes it, is the project owner's word: his approvals, instructions and rulings are his recorded words (RFD 0002; 0009 R3), which a tool may cite and never supplies.

  *What changed:* the words "and to make a project account and its pass as K6 to K8 allow", and "and nothing done under a project account". Whether the configuration key that declares a pass is an operator command or a back door stays Z1's, a *(gate)* default: until a `gate` RFD lists it among Z1's operator commands, it is a back door, and K5's "None ... issues a pass" forbids it.

- **K6. What a project pass on a served world may be, and never be.**
  1. *Source.* It is made only from the configuration the server reads at start, from a hash that a project session or he wrote in the world's pass file (Z18); never by the porter, a back door, an interface operation or a tool. The pass is in the clear only in the bearer's file, outside the data directory and every repository (0008 G4).
  2. *Accounts.* It belongs to a *project account*: local, declared in that configuration, recorded in the ledger as `for = "project-sessions"`. At most two on one world without his recorded word.
  3. *Lifetime.* It expires at most 7 days after issue by the server's clock; one account holds at most one live pass. Removing its hash and restarting revokes it; so does the world process on finding it in the clear (0019 M14).
  4. *Never his.* No project session creates, writes or causes a pass or pass record for any DID the owner record states is his, or for an account bound to one or created for him, by any means but his own sign-in at the porter (0023 J6). A project account is never bound to a DID, never listed, never given his pass, and never his account (0019 M15).
  5. *No more than play.* A project account holds no role and no personal character, and does no account, pass, allowlist, binding or release operation.

- **K7. Off by default, his to turn on, anyone's to turn off.** The server makes no project account or pass on a served world unless a setting in `server`'s reviewed deployment files turns it on (0008 I18). While it is off, the server starts and makes no project pass; at that start it revokes every live project pass, whatever the pass file declares. It is turned on only on his recorded word, each time it goes from off to on; his words go into the owner record by their own reviewed pull request before the pull request that sets it quotes them. He or any project session may turn it off at once, without asking, by removing the setting and restarting, even while others play (as 0012 W2's switch), and reports it in an issue. Turning it off releases no character and deletes nothing (0008 I20).

- **K8. Told apart, and telling truly.**
  1. *In the records.* Every ledger record of a project account carries `for = "project-sessions"`; a door's log names its label; reports and issues call it a project account, never his or "the owner".
  2. *In the world.* Every door shows every session alike (0012 F1). Asked out of character, a project session says truly that it is an AI agent run by the project (0013 L2). None claims to be the project owner or another real person, in character or out, or claims out of character to be a human. Playing a character of any kin is not such a claim (0013 L2; RFD 0005).
  3. *Before outsiders.* No outsider opens a session in a world while K7's setting is on unless they were told, at enrolment or since and before that session, that AI agents run by the project may play there (0019 M13; 0008 I11).
  4. *Nothing outside.* Nothing under this route is posted, registered or made outside the project's repositories and his machines: no atproto account, PDS, handle or use of `downdelving.net`.

### Everything else is a default

Z17 to Z20 govern provisionally once this RFD is accepted, but are inert until the `gate` RFD in "What must come next" is accepted. 0008's rule for kinds and 0011's five limits apply. All are untested on a served world; every number is a guess.

**Z17. Accounts and setting** *(gate)*. Two project accounts, `a` and `b` (O6), as on scratch instances (0023 U1). At first start with K7's setting on, the server writes each one's ledger record: a random identifier (0008 I1), `anchor = "local"`, `for = "project-sessions"`, the label and the terms version in force (I9). A label removed from the setting has its pass revoked at the next start; its record stays (0006 A6).

**Z18. Making, rotating and revoking** *(gate)*. As 0023 U3 and U4, on the served world:

- A reviewed script in `server` writes the pass to `<world root>/pass/<label>.pass`, mode 0600 in a 0700 directory, beside the data directory, never in it, and its hash and `not_after`, 24 hours on (O7), to the world's pass file, `<data>/project-passes.toml`, mode 0600. It prints neither. The cap is in reviewed code and deployment files; each pass's `not_after` under it is the world's data, once the `gate` RFD says so (item 3 of "What must come next").
- The server issues it at start, capping expiry by its own clock, and revokes the account's other live pass. It refuses a revoked, expired or over-long declaration by name.
- Rotation is the script and a restart. No session restarts his world for rotation while a session of an account that is not a project account is open; K7's off-switch and revoking a leaked pass at once (0008 G4) do not wait.

**Z19. What a project account may do** *(gate)*. The base set (0009 Y4) under the policy, through the MCP door; pooled characters only (0007 D19, one at a time); 0013 E2's limits; 0012 W8's takeover. No submission through the account; project sessions submit to `world` by pull request, as now.

**Z20. Cost** *(process)*. A stretch of play is a project session's work, launched as 0013 L4 allows, never by a timer or loop. It starts only after `meter.py --check` exits 0, stops at exit 1 or 2, and lasts at most one hour and 100 tool calls, `wait` included. At most four stretches a day on one world, across both accounts. Model usage counts against his budget (0013 E5); nothing else is spent. Raising a cap is spending, so needs him whatever this mark (RFD 0017, V3).

### What must come next

One `gate` RFD, escalated and approved by him, before any project pass exists on a served world. By default it is gate 3's RFD for the MCP door on his world (O5). It must:

1. supersede RFD 0023, keeping J2 to J4 and its scratch-instance rules, narrowing J1 and J5 so that a served world may hold K6's accounts while K7's setting is on, and keeping J6 as K6 item 4 restates it;
2. replace, for project passes on a served world, 0008 I4's "A new pass comes only from a new sign-in" and its 30 days, 0019 M14's issuing and O3's default, and 0023 U2's refusal of plain `serve`;
3. replace 0011 Z1 so that K6's configuration key is an operator command; replace Z2's configuration clause and 0008 I18 so that a project session may write project-pass hashes and each pass's `not_after` to the pass file of Z18 on a served world, the cap staying in reviewed files; and narrow 0008 I14 so that the MCP door accepting a project pass on a served world is a front door, as 0023 did on test instances;
4. replace fact 3 under G2, with an adversarial review of the door serving a served world's data directory beside a DID-bound account, the gaps in "What the test walks show" closed or named, and #55's false text fixed;
5. say how K7's setting is printed by `doors` or checked by hand.

### His reserve

Each clause of his, and what answers it:

- *"Don't spend me into the poor house."* Z20's caps and the meter; 0013 L4 (nothing launches itself); nothing hosted, bought or registered (K8 item 4).
- *"Don't get me fired."* Nothing leaves his machine but reports in the project's repositories; no outside account or employer resource (K8 item 4).
- *"Don't get me shunned by the internet."* No atproto identity, PDS or bot under his domain, the exposure 0024 found worst. Players are told agents may play before they do (K8 item 3); agents never claim to be him or out of character to be human (K8, K6).
- *"Don't get me remembered as a traitor to humanity for prompting the invention of the Torment Nexus."* Agents get labelled seats in a game on his machine, nothing more: no role, no identity outside, no self-launching, truthful when asked (0013 L2 to L4), and an off-switch any session may pull (K7).

What it costs him: this RFD's review and the `gate` RFD's; turning the setting on, each time; permanent ledger records of two accounts in his world (0006 A6); model usage within Z20.

## What this leaves open

- The `gate` RFD above, and gate 3's RFD whatever it carries.
- A reload path that issues a pass without a restart: a new operator command, his word (Z1; 0008 I17).
- Enforcement beyond honesty, after the switch and a separate server user (0019 M16; 0011 O4).

## Alternatives

- *Routes A, C, D and E* (RFD 0024, "The routes"; 0023 O1). A is public and permanent under his domain; C rests on an unsettled reading and perhaps his sign-in per pass; D is not the authenticated door; E is where things stand. He chose B.
- *A `gate` RFD alone, reading K5 narrowly.* K5 names served worlds outright; that would weaken a founding rule without the founding process.
- *30-day passes, as for him.* A leaked project pass would last as long as his.

## Open questions

**For the project owner.** RFD 0011's O1 to O4, and their defaults, still stand as 0011 left them; this RFD answers none of them. O5 to O8 are answered in your words below. Those answers are not approval of this RFD: "All seems good." is not recorded as approval.

- **O5. Which `gate` RFD follows?** Gate 3's RFD for the MCP door on your world carries all of "What must come next", so route B needs two approvals of yours. *Answered:* as the default.
- **O6. Project accounts on your world** (Z17). Two, as on test worlds. *Answered:* as the default.
- **O7. A project pass's lifetime** (Z18). 24 hours, so a restart before each day's play, under K6's 7-day cap. *Answered:* as the default.
- **O8. A visible mark in the world** for agents' characters. None (0012 F1); records mark them, they answer truly when asked, and outsiders are told before entering (K8). *Answered:* none.

  In the working session, at 04:37:36 UTC on 2026-12-09, the controller asked him, among other things, whole:

  > - **O5: how many approvals route B costs you.** A second RFD has to follow this one before any agent enters your world. Default: that second RFD is the one that turns the MCP door on in your world, so route B needs two approvals from you in total.
  > - **O6: project accounts on your world.** Default: two, as on the test worlds.
  > - **O7: how long a pass lasts.** Default: 24 hours, with a restart before each day's play. The hard cap is 7 days.
  > - **O8: a visible in-world mark on agents' characters.** Default: none. The records mark agents, they answer truthfully when asked, and players are told before entering that agents may play.

  He (`by = "ndouglas"`) replied, whole, at 12:45:47 UTC: "05. Okay, that's fine.
  06. That works for me.
  07. That's fine.
  08. None; agents are the default.

  All seems good."

  His words go into the owner record with the acceptance commit (RFD 0021, L1 step 4).

  *The author's reading, not his and not a rule:* "agents are the default" may mean he expects agents to be most of who plays. It changes nothing in K8: outsiders are still told before a session that agents may play (K8 item 3), and nothing here rests on that phrase.
