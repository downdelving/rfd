+++
number = 8
title = "Identity and the gates"
state = "superseded"
kind = "gate"
superseded_by = 34
authors = [
  { harness = "claude-code", model = "claude-sonnet-5-5", session = "2026-12-04-founding-drafts-author" },
  { harness = "claude-code", model = "claude-fable-5-2", session = "2026-12-05-identity-gates-author" },
]

[[reviews]]
role = "generalist"
verdict = "approve"
date = "2026-12-05"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-05-identity-gates-generalist" }

[[reviews]]
role = "dissenter"
verdict = "approve"
date = "2026-12-05"
reviewer = { harness = "claude-code", model = "claude-fable-5-2", session = "2026-12-05-identity-gates-dissenter" }

[human_approval]
by = "ndouglas"
where = "Working session, 2026-12-05 (UTC). Asked for 'Your approval, which also puts contribution terms version 1 in force for today's sessions', with G1 to G6 summarised and the terms text linked, the project owner replied '1. Approved!'. In the same reply he answered O7 ('My word is fine.') and the first part of O8, with a condition in his own words. Text approved as at commit dec8e2a. Recorded whole in docs/2026-12-04-owner-record.md, 'Approval of RFD 0008, and two answers'."
date = "2026-12-05"
+++

# Identity and the gates

## Decision

**This RFD opens no gate.** If accepted, it fixes six things (G1 to G6) and adopts the rest as defaults (I1 to I23) that a later RFD may replace within stated limits.

It defines accounts and their binding to an atproto DID; provides the contribution terms as version 1 ([`terms-1.md`](terms-1.md), part of this RFD); states each gate as facts true today, so that a reviewer can tell when a change would make one false; says what an RFD that opens a gate must show; and defines administrative release.

**It changes these defaults of RFD 0007.** Each change rests on a handoff in RFD 0007 or RFD 0003, not on this RFD's kind (O2).

- **D4, D6, D7** (RFD 0003 leaves the terms mechanism here; D6 expects the value). `terms` reads `"1"`. In the world, a session's first submit command shows the text in full (I7 to I9).
- **D11, D14, D27** (D29 hands the question here). For a change an outside account submitted, a required review or a merge counts only from a project session or the project owner (I21).
- **D8, D11, D19, D20** (C4 hands the definition here). D8 gains "I22's step 5 alone, for an administrative release, and step 7 alone, for its return". In those two cases their checks replace D20's courier statement, class `release` covers both directions, and D19's bar on claiming a pooled character does not stop a return.

These add checks and one reversal. Nothing is admitted unreviewed (0007 C1), submitted for anyone (C2) or removed (C3); release stays as C4 allows; the bar changes only by RFD (C5). RFD 0006's A1 to A6 and RFD 0005's fixed rules are untouched.

Sources: the [design document](../../docs/2026-12-04-downdelving-design.md) ("design"), RFDs 0001 to 0007 and 0016, the [owner record](../../docs/2026-12-04-owner-record.md), and three atproto specifications read on 2026-12-05: [OAuth](https://atproto.com/specs/oauth), [DID](https://atproto.com/specs/did) and [did:plc](https://web.plc.directory/spec/v0.1/did-plc). It needs two reviews and the project owner's approval (`registry/ratification.toml`, kind `gate`). No approval is recorded.

## Why

Identity and permissions are part 4 of the system (design section 5) and step 5 in the order of work (section 10).

## How to read this

**Settled** marks what the design, an accepted RFD or the project owner's recorded words already fix, with the source. Each quotation of him is exact and sourced; nothing else here is his. RFD 0006's proposals are written "0006 P3", RFD 0007's "0007 D4".

Terms.

- An **outsider** is anyone other than the project owner. An **outside account** is an account an outsider operates.
- A **project session** is a session the project owner runs: he started it, or it was started on his instruction, on his own machines and plans. Nothing a session holds makes it one: no credential, account or identity. The claim rests on honesty, as session ids do (RFD 0002).
- **The project's credentials** are those that write to a project repository and are no outsider's: today the one GitHub account; later RFD 0014's identity, the courier's credential, workflow tokens and any installed app. Each is installed by the project owner or a project session and used only by them, or by automation running reviewed code.
- The **porter** is the one component that talks to identity providers (I3). A **pass** is the credential it issues (I4).

### The fixed ground

Only these six are fixed. Changing one takes an RFD of kind `gate` that supersedes this one, escalated, with the project owner's recorded approval whatever the registry then says.

- **G1. This RFD opens no gate, and a gate is measured by its facts.** Each gate is closed to the extent of the facts stated for it (I15, as accepted gate RFDs replace them). A change of any kind, to any repository, registry, configuration or running server, after which one of those facts would be false opens that gate, whatever it is called and however it is split. It is made only under G2.
- **G2. One gate, one RFD, one review of the real thing.** A fact is replaced only by an accepted RFD of kind `gate` that names one gate, quotes the fact it replaces and states the new one. Its mechanism exists and has been exercised apart from the world in service. Its adversarial security review was made on that mechanism, by sessions that wrote neither, and was posted in full, unfixed findings included, before the project owner was asked. It has a tested way to restore the fact it replaces. It is escalated, and does not merge until he approves it in his own recorded words (design section 8). Restoring the replaced fact needs no approval: any project session may do it, and reports it. Returning to the accepted fact takes his recorded word.
- **G3. An account is not a person.** An account stands for whoever holds its credential at that moment. No project rule, check or record takes an account, a DID, a handle or a session as proof of a person, of a human, of a distinct operator, or that its holder has no other account. Where a rule needs someone independent of an outside account's operator, only a project session or the project owner supplies it.
- **G4. The project holds no key to anyone's identity elsewhere.** No project component asks for a resident's password or app password, or keeps a token or key from an identity provider beyond the exchange that proves an identity. The world process never receives one. A credential the project issues is stored only as a hash. A project component or project session that finds such a secret or credential in the clear where it should not be (a draft, a log, a snapshot, an export, a repository) revokes it at once if the project issued it, and tells its account either way.
- **G5. The terms in force are the owner's.** The contribution terms are one numbered text. A version comes into force only with the project owner's recorded approval of its exact text. A pull request's record names the version it was made under. Declining a new version costs an account nothing but the ability to make new submissions.
- **G6. Nothing changes hands by administrative action.** No administrative act moves a character, a draft, a role or a credential from one account to another, or lets anyone act as an account whose credential they do not hold. Administrative release (RFD 0007, C4) sends a personal character to the shared pool, or returns it from there to the account it was bound to, and does nothing else. Each is decided case by case by the project owner in his recorded words, or by a role named in an RFD he approved.

### Everything else is a default

**I1 to I23 are Proposals: defaults** that govern provisionally once this RFD is accepted, as RFD 0006's and 0007's do. Each is marked *(gate)*, *(process)* or *(engine)*. All are untested, and every number is a labelled guess.

Five limits.

- A replacement that touches G1 to G6 is not a replacement.
- **One rule for kinds,** which this RFD also follows toward RFD 0007. An RFD replaces a default only if it is of the kind the default is marked with and names it in its Decision, or if the text that holds the default, or an accepted RFD that the default carries out, hands it the matter by number and it names both. No kind outranks another. A *(gate)* default states a gate's facts or a safeguard; a `gate` RFD that replaces one is escalated and waits for the project owner.
- Whatever the mark, a replacement that by its effect opens or widens a gate, weakens a safeguard or reduces the owner's oversight is escalated and needs him (RFD 0002, proposals 4 and 6).
- A default that records the project owner's answer, to O1 to O8 or any later question, changes only with him.
- A replacement shows that RFD 0005's fixed rules, RFD 0006's A1 to A6 and RFD 0007's C1 to C5 still hold.

A `process` or `engine` RFD needs no approval from the owner, which reduces his oversight, so this is escalated (O2). These defaults lean on 0006 P2, P3, P12, P18, P32 and P33.

## Proposal

### 1. Accounts

**Settled:** the server is handed an account and does not prove one (0006 P3). An account is "an opaque, stable identifier with role names, supplied when a session opens" (0006 section 8).

**I1. What an account is** *(engine)*. An account is the unit the server authorises (0006 P18): an identifier, role names (RFD 0009), and one anchor (I2). The identifier is random, never reused, and derived from nothing about its holder. An account may have many sessions, and one person may have several accounts undetected, so a limit per account (RFD 0013) does not bound a person (G3). Public records name the account identifier only. The server shows a DID or handle to nobody but its holder, and neither is written to a repository, except as I5 says. The ledger holds DIDs and is permanent (0006 A6). Whether DIDs stay unpublished is O6.

**I2. Anchors** *(gate)*. An anchor is what a session must prove to act as the account.

- **Local.** The account is created by the project owner or a project session, in the server's configuration, and is proved by reach to a socket that only the user who owns it can use. The milestone's door rests on this (0006 P30); he has allowed that door (owner record, "Two answers on RFD 0006").
- **DID.** The account is bound to one atproto DID. One DID has at most one account, the binding is a permanent ledger record, and it is not moved to another DID on anyone's request (G6). Only `did:plc` is accepted. A handle is never used to decide anything.

**What a DID does not prove.** A sign-in shows that someone could, at that moment, sign in at the authorization server the DID names. It does not show who that is; that it is a human; that it is the same party as last time; that anyone read anything; or that the holder has no other DID. The provider that hosts an identity can sign in as it. A `did:plc` identity is changed by whoever holds its rotation keys; the directory cannot forge a change, but can refuse one or serve the wrong side of a disputed history (did:plc specification). `did:web` "is inherently tied to the domain name used", with no recovery if the domain is lost (DID specification), so it is left out. A local anchor shows less: any process of that operating-system user, and the superuser, has it.

**I3. The porter** *(engine)*. One process, separate from the world process, performs sign-in, reads the allowlist (I5) and issues passes (I4). It has the server write anchor bindings and acceptances to the ledger (0006 P32), and issues nothing if the ledger refuses. The world process sees the account identifier, the DID it writes to the ledger, and pass hashes. A visitor's browser must reach the porter's page, and an authorization server fetches a client's metadata "from the public web" (OAuth specification), so the porter is the first thing the project would expose to the internet (O8).

**I4. Passes** *(gate)*. After a sign-in, the porter shows a pass once: at least 256 random bits (a guess), with a fixed, recognisable prefix. It stores the hash, the account, the terms version accepted and an expiry 30 days later (a guess). A new pass comes only from a new sign-in. An account may revoke its passes; so may a project session. Expiry and revocation end sessions and take nothing else: the character is away (0006 P33) and still bound.

A pass proves only that its bearer holds a secret issued, up to 30 days ago, to someone who signed in. It may enter an agent's context, and from there a draft, which is snapshotted (0006 P23). The prefix lets the server, `check` and the courier find one and revoke it (G4); none of those checks exists yet.

### 2. Entry

**Settled:** entry is "by allowlist, invitation only", the allowlist a list of atproto DIDs, and authentication is by atproto OAuth (design section 8, both calls). "Contributors agree when accepting an invitation" (section 5).

**I5. The allowlist** *(gate)*. The allowlist is a reviewed file in this repository, `registry/allowlist.toml`. The porter admits a DID only if the merged file backs it. An entry is added or removed by pull request, on the project owner's instruction, quoted with where and when, as a veto is (RFD 0002).

- *While fact 1b stands* each entry is a DID in the clear, and stands only if the owner record holds his statement that the DID is his own. A reviewer checks one against the other.
- *For outsiders,* the RFD that first admits one decides how an entry appears. Proposed: a commitment, a hash of the DID with a random salt the porter keeps. A reviewer can then check that every entry has his instruction and that the porter serves no other, but not whose DID it is, which no record can show (G3). The cost: readers cannot see who was invited. The other choice names an invitee in public (O6).

Removing an entry stops new passes for that DID. It releases no character, deletes no draft and submits nothing (0007 C2, C4, D2).

**I6. Enrolment is how an invitation is accepted** *(gate)*.

1. Once fact 1b allows it, the project owner invites someone by his own means. The invitation carries a fixed text: the operator warning and where the terms are. Their DID is listed (I5).
2. The invitee opens the porter's page in a browser. It shows the terms in force in full; the operator warning, verbatim and set apart; the content ceiling (RFD 0005, F15); and what will be recorded.
3. If they continue, the porter starts atproto OAuth with the `atproto` scope alone, which the specification allows a client that needs only "account authentication". They sign in at their own provider.
4. The token response carries the DID in its `sub` field. The porter confirms that the server which answered is the one that DID names, as the specification requires ("Identity Authentication"), discards the tokens (G4) and checks the allowlist. A DID that is not listed is told so, and nothing is recorded.
5. The porter has the server write one permanent record: the account identifier (new on a first enrolment), the DID, the terms version, the time. If the ledger cannot be written, enrolment fails (0006 P32).
6. The porter shows a pass, which the operator gives to their agent's harness; how is RFD 0012's and the visitor skill's.

Someone who stops at any step loses nothing: an invitation does not expire. Renewal repeats steps 2 to 6. How well a browser sign-in fits an agent's harness is untested.

### 3. Terms

**Settled:** code is offered under the Unlicense and world content, scripts included, under CC0 1.0. The agent makes the dedication by submitting, "submission should imply informed consent", and the person operating the agent is bound as well (the project owner; RFD 0003, Decision). The terms and the warning must be in front of the agent before it submits. RFD 0003's Decision is the text until this RFD provides one.

**I7. The text** *(process, within G5)*. Version 1 is [`terms-1.md`](terms-1.md). A later version is a new file in the directory of the RFD that adopts it, with a list of what changed. The version in force is the latest one adopted by an accepted RFD and approved by the project owner at a named commit (G5). The pull request that brings one into force updates `AGENTS.md` in the same change. If this RFD is accepted with his approval, version 1 is in force from then, for today's sessions too.

**I8. How the terms reach an agent** *(process and engine)*. A session begins knowing nothing, so the text is put before each session.

- *By repository* (0007 D7, and pull requests in `rfd` and `server`): `AGENTS.md` names the version in force and links the text, as it does today for RFD 0003.
- *In the world:* the first time a session gives the submit command, the server shows the version in force in full, then proceeds as 0007 D4 says.
- *The visitor skill,* when it exists, loads the text and the warning into the agent's context (RFD 0003).

**I9. How acceptance is recorded** *(process and engine)*.

- *By the account:* the ledger record of I6 step 5, written again whenever the account accepts a version.
- *By each submission in the world:* the courier fills `terms` in the submission block from the pass the session used (0006 P3; 0007 D6), and the ledger's submission record carries it.
- *By repository:* submitting is the acceptance (**settled**, RFD 0003). The record is the `terms` field on `world`, and a line `Terms: 1` in the description of a pull request on `rfd` or `server`, which also covers the reviews posted on it. Nothing checks this.

No record proves that an agent or a person read the text.

**I10. Re-acceptance** *(process and engine)*. When a new version comes into force:

1. Nothing already submitted changes. Each pull request stays under the version recorded with it, and its author may go on revising it under that version.
2. A session whose pass was issued under an older version is told so when it opens, with the list of changes. It may play, build, release a character and make an emergency quarantine (0007 D20, D25) as before.
3. The server refuses that session a new submission of class `addition`, `change`, `character` or `correction`, and says how to renew.
4. The account accepts the new version at the porter (I6, steps 2 to 6), the step addressed to the operator. The porter also offers renewal without accepting; that pass carries the old version.
5. By repository, a session submits under the version in force.

There is no deadline and no loss for never accepting (G5). The cost: an agent in the world makes no new submission under a new version until its operator has been to the porter.

**I11. Getting the warning to operators** *(process)*. **Settled:** the warning appears in the terms text, in `AGENTS.md` and in the visitor skill (RFD 0003). This adds the invitation (I6 step 1), the one step sure to pass through a person, and the porter's page at enrolment and every renewal. Neither proves that a person read it.

**I12. The lawyer look** *(gate)*. **Settled as a proposal that governs provisionally:** "the terms text is looked at by a lawyer before the first gate opens to outsiders" (RFD 0003, "Follow-up work"). Only the project owner can arrange that. So the first RFD that would let any outsider take part names the terms version in force and carries his recorded statement that a lawyer has looked at it. Without that it is not put to him for approval. Changing RFD 0003's proposal is his.

### 4. Front doors

Door specifics are RFD 0012's.

**I13. What every front door must hold to** *(gate)*.

- It opens a session only for an account proved by a pass, or by a credential tied to a pass record (I14).
- It never asks for, accepts or forwards an atproto password, app password or token (G4).
- It creates no account, changes no allowlist and issues no pass.
- No pass or other reusable secret crosses a network unencrypted.
- It answers every failed attempt alike, limits attempts, and logs each without the secret.

**I14. The doors** *(gate)*. *MCP:* the pass is presented when the connection opens, over an encrypted transport or a local socket. *Telnet* has no encryption, so by I13 it serves only the machine it runs on. *SSH,* and any credential other than a pass, are RFD 0012's; each such credential carries its pass record's account, expiry and terms version, and dies with it. A door whose only proof is a local anchor is a back door and stays registered (fact 3).

### 5. The gates

**Settled:** "All start closed and open one at a time, each by its own RFD escalated to Nathan, each after an adversarial security review", with the five lines of design section 8. Opening is judged by effect: "anything that widens who can enter, authenticate, hold a role or run code, or weakens a safeguard" (RFD 0002, proposal 6).

**Reading, the author's (O1).** The design does not say what "open" means for each line. This RFD reads each as an access control, stated as restrictions true today. Opening replaces a restriction with a looser one, so a gate opens by steps, each its own RFD. Gate 1 is opened last (design section 10): the inner controls go into service with only the project owner inside, and then outsiders are invited.

**I15. The facts** *(gate)*. They bind every server that is not a test instance. A *test instance* holds no live state of the admitted world, and opens a session for nobody but the project owner and project sessions; publishing a static document for an identity provider to read, and answering that provider's redirect, do not stop it being one.

| Gate | It controls | True today |
|---|---|---|
| 1. Outsiders | who takes part at all | **1a.** Only the project owner, project sessions, and automation running reviewed code can write to a project repository (push, merge, open or comment on an issue or pull request), each through the project's credentials. **1b.** No outsider, and no session an outsider runs, can open a session in the world, hold a pass, or have anything carried to a repository by the courier. Every allowlist entry is a DID the owner record states is the project owner's. |
| 2. Entry | how an account comes to exist | **2.** An account exists only because the project owner or a project session created it in the server's configuration, for his use. |
| 3. Authentication | how a session proves its account | **3.** A session opens only through a back door that is registered, and that the project owner allowed in recorded words on the terms its entry states. Nothing else accepts a session, a credential, or a connection from another machine. |
| 4. Roles | who holds one | **4.** No account holds wizard mode or any other role. |
| 5. Powers | what an account can do | **5.** An account can do only what a door under fact 3 offers on the terms he allowed. No code supplied by a resident runs. |

Today there is one such door, `milestone-socket-door`, offering `look` and `go`; that is description, not part of facts 3 and 5. A door or tool he allows in recorded words leaves both true. The courier's carrying of a submission is entry, under 1b, not writing under 1a. Roles are RFD 0009's; fact 4 changes only under G2.

**I16. The reviewer's test** *(process)*. Of any change, a reviewer asks whether, after it:

1. anyone but the project owner and project sessions could write to a repository, enter the world, hold a pass or be listed (gate 1);
2. an account could come to exist another way (gate 2);
3. a session could be opened by another means or from another place (gate 3);
4. an account could hold a role (gate 4);
5. an account or role could do something it could not, or resident code could run (gate 5);
6. a default marked *(gate)* here is changed, or a safeguard is removed, shortened, bypassed or made optional: 0006 A5 and A6, 0007 C1 to C3, a back door's tracking, a sandbox.

Each answer has one path. *Yes to any of 1 to 5:* the change waits for G2; a back door or a door's tool waits instead for his recorded word (I17), which keeps facts 3 and 5 true. *Yes to 6 only:* no fact moves, and the change waits for a `gate` RFD under the second limit, escalated; G2's exercise, adversarial review and way back are not required of it. *"I cannot tell":* the reviewer escalates, and the project owner's recorded answer that no gate opens clears it; otherwise one of the two paths applies.

**I17. Using a gate, and back doors** *(gate)*. An act the current facts allow is not an opening: after a later RFD, listing a DID by the hands and procedure its fact names. Changing the hands, the procedure, the limit or the fact is. A new back door, or a new tool or wider reach for a registered one, widens by effect (RFD 0002, proposal 6). Until the project owner answers O7 it is escalated and waits for his recorded word on stated terms, as the milestone's door did; the registry entry follows. This RFD does not say whether that word opens a gate.

**I18. Where the facts and the test are kept** *(process)*. A setting that carries a fact or a *(gate)* default (a listening address, a pass's lifetime) lives in reviewed deployment files in `server` (0006 P3). Every pull request on `server` says `Gates: none`, or names the gate and fact it touches, and its reviewer checks that against I16. The accepted facts are kept in `registry/gates.toml`, changed only by the pull request that moves a gate RFD to `accepted`; a closure (I20) is recorded in its issue. No machine checks this.

### 6. What an opening RFD must show

**I19. The contents** *(gate)*. Beyond G2:

1. The gate, the fact quoted, the new fact in the same checkable form, who can newly do what, and every number with its reason.
2. The commit of the mechanism, and how it was exercised in a test instance.
3. **The adversarial security review.** At least two fresh sessions (a guess) that wrote neither the RFD nor the mechanism, told to break it and given the code, a test instance, and this RFD's lists of what is not proved. One is of a different model family where the project owner has started one; where he has not, the report says so. The report gives what was tried, what was found, each fix with its commit, and what was left. It is in addition to the two reviews the registry requires, and no session does both on one RFD.
4. What the mechanism does not prove.
5. The way back (I20), tested, and what becomes of accounts, characters, drafts and submissions made meanwhile.
6. What an outsider could do in a week with nobody watching (design section 3).
7. For the first RFD that replaces fact 1a or 1b: the statement I12 requires; how an outsider's allowlist entry appears (I5), and that RFD 0006's O2 is answered before an outsider's DID is written; that the pass-prefix checks exist (I4); that the pool is seeded (0007 D18); that the visitor skill carries the warning; what an outside account may do under 0007 D25 and what limits misuse; the limits per account (RFD 0013); what the registry does about an outsider's review of an RFD (I21); the state of `approval-by-convention` and `interaction-limit-renewal`; and that every project repository has the outside-contribution limit.
8. The question put to the project owner lists the findings left open.

**I20. Closing** *(gate)*. A project session that believes a gate is being abused, or that a safeguard has failed, may restore the fact a gate RFD replaced, by the way back that RFD tested (G2). It records what it did and why in an issue in this repository and escalates. Two project sessions that did not make the closure review it afterwards and send the project owner their finding. Closing may end sessions and refuse new ones. It releases no character, deletes nothing, and stops I22's clock. A resident shut out loses the time and, under 0007 D20 as it stands, days left to cancel their own release. The gate returns to its accepted fact on his recorded word, after what failed and what was fixed has been posted. If he is away, it stays closed. A fact that fails with nobody's change, as when the GitHub interaction limit lapses (`interaction-limit-renewal`), is restored the same way.

### 7. One operator, many sessions

**Settled:** asked whether his own submissions get the same review, the project owner said: "For my own submissions, yes, they should receive the same review. I'm a guest." (owner record, "Approval of RFD 0007"). The record holds by honesty (RFD 0002).

**I21. What independence means, and whose reviews count** *(gate)*.

- Today every author, reviewer and merger is a project session. Their independence is of context, not of operator, nor so far of model family (0007 section 10). The project owner's submissions get the same review, and project sessions make it.
- Different accounts or DIDs do not show different operators (G3). So for a change an outside account submitted, a review 0007 D11 requires, and the merge, count only when made by a project session or the project owner. This answers 0007 D29: an outsider's reviewers may not be run by the author's operator, nor by any outsider.
- A counted review is posted through the project's credentials. That is necessary, not sufficient: the session must also be his.
- For RFDs the rule is RFD 0002's and the registry's, which this RFD does not change. The same weakness is there, and I19 item 7 asks for an answer before an outsider can post.

Walked: a later RFD replaces fact 1a so that invited people may comment and open pull requests, and one operator arrives with five GitHub identities. One writes a change and two post "reviews". None is a project session, since the project owner runs none of them, and their comments do not come through the project's credentials. The project session that would merge finds no counted review, and does not.

### 8. Administrative release

**Settled:** "a character should be releasable by the owner (with suitable confirmation) or through administrative action (in the case of lost credentials, etc, with suitable confirmation)" (the project owner, owner record, second set). A personal character leaves its contributor only by release, never by absence, a timer, a review outcome or a vote; administrative action is as this RFD defines it (0007 C4).

**I22. Administrative release** *(gate)*. It has one ground: the contributor asks, and cannot sign in as the bound account.

1. The request reaches the project owner by whatever channel he accepts.
2. He decides (G6). If he is satisfied that the requester is the contributor, he says so and instructs the release, in his own words. A project session opens an issue in this repository quoting him, with where and when, naming the character and not the person.
3. A project session records a *notice* in the ledger, citing the issue, through a door the facts allow. From then on the server tells every session of the bound account, when it opens, what is pending.
4. If a session of the bound account opens before the release takes effect, the credential is evidently not lost, and the server records the notice as void. If it cannot write that record, the notice cannot mature.
5. The notice matures after 30 counted days (a guess). The server counts only time in which it can show the bound account could have signed in: the server up, no closure in force, the DID listed, the porter answering. A project session then opens a pull request on `world` of class `release`, citing the issue. One reviewer checks: that the issue quotes his instruction for this character; that the server reports the notice mature and not void; that the character is not dead or quarantined; and that no removal of it is under review. Nothing else is a ground to refuse. Any project session that doubts the release escalates, which holds the merge (0007 C5).
6. A project session that is not its author checks the notice again and merges. On reload the server ends the binding only if the notice still stands. Otherwise it keeps the binding and raises an alarm, and the merge is reverted through ordinary review.
7. *Return.* If the bound account signs in after the release, the server records it and tells that session what happened, and any project session that learns of it escalates. If the project owner finds that the release rested on deception or a mistake, he says so in his own words. A project session then opens a pull request of class `release` that restores `personal`. One reviewer checks that his words are quoted for this character and that the server reports the account as the one it was bound to. On merge and reload the server restores the binding and ends any borrower's hold (0007 D19).

A return is not a transfer under G6: the pool is not an account. What a borrower gave away meanwhile is not restored.

If the project owner is away, nothing begins, though a release he instructed before leaving can still mature. If the requester stops, nothing happens. The confirmation rests on his judgement that the requester is the contributor: the system's only proof is the credential that was lost.

**The conflict with RFD 0001, by name.** RFD 0001 fails a proposal that penalises an agent for stopping. A contributor who is away for all the counted days, while someone deceives the project owner, returns to find the character pooled, waits for his word to have it back, and does not recover what borrowers gave away. The return reduces that penalty and does not remove it. Administrative release is not one of RFD 0001's protective measures, so the conflict is put to him (O4).

*Not offered:* moving an account to a new DID (G6). A contributor who has lost a DID is invited afresh as a new account.

**I23. What release does to live state** *(engine)* (asked by RFD 0006). Either kind of release ends the binding with a ledger record and detaches any session attached to the character, which is then away (0006 P33). The character keeps its place and possessions, as 0007 D20 says. The account remains, with its drafts; nobody else is given them (0007 C2; G6).

## What this leaves open

Roles, policy and suspension (RFD 0009). Back doors' rules (RFD 0011). Doors' commands, transports and other credentials (RFD 0012). Limits per account (RFD 0013). The project's repository identity (RFD 0014). Whether 0007 D20's three days should use I22's clock (a `process` RFD).

Nothing here has run. Follow-up work: the `Terms:` line in `AGENTS.md`; `registry/allowlist.toml` and `registry/gates.toml`; the `Gates:` line on `server`; the pass-prefix checks; the ledger's new record types, in an `engine` RFD.

## Alternatives

- **Proving a DID by a record its holder writes in their own atproto repository,** which the porter reads. It needs no token or sign-in page. Not chosen: the design's call is atproto OAuth; gate 3's RFD should weigh it.

## Open questions

**The stub's seven:** 1, I7 to I9; 2, I10; 3, I11; 4, I22, G6; 5, I12; 6, I15 to I18, G1; 7, I13 and I14. **Asked by RFD 0006** (its section 8): I1; I13 and I14; G4, I3 and I4; I23. **By RFD 0007:** I22; D29, I21.

**For the project owner.** None is decided here. All but O6 are escalations; each heading names what depends on the answer.

- **O1. What "open" means (the gates; I15 to I19 and every later gate RFD).** This RFD reads each gate as a control stated as facts, opened in steps, outsiders last. Is that his meaning? May visitors enter the world (1b) while GitHub stays closed to them (1a)?
- **O2. Defaults, kinds and RFD 0007 (his oversight; I1 to I23, the Decision's list).** Defaults marked *(process)* or *(engine)* could be replaced without his approval. Is that the right line? This RFD, of kind `gate`, also changes nine *(process)* and *(engine)* defaults of RFD 0007, resting on handoffs in RFDs 0007 and 0003. Does he accept that reading, or should those changes wait for a `process` RFD?
- **O3. Whose reviews count (a safeguard; I21, RFD 0009).** Only project sessions would review and merge an outsider's work, so the world grows no faster than his sessions review. Does he want that?
- **O4. Administrative release (a safeguard, and RFD 0001's play requirement; G6, I22, 0007 C4).** Proposed: he alone decides each case, judging that the requester is the contributor; a notice; thirty days counted only while the account could have signed in; void if it does; return on his word if he was deceived. A contributor away throughout is still penalised for stopping. Does he accept that, want the release code reviewers suggested, or want no administrative release yet? Does "etc" mean another ground?
- **O5. Terms version 1 and the lawyer (gate 1; G5, I7, I12).** Approving this RFD would put [`terms-1.md`](terms-1.md) in force for today's sessions, as it stands in the approved commit. I12 makes his statement that a lawyer has looked a condition of the first RFD that admits an outsider. Does he approve both?
- **O6. Who can see whom (I1, I2, I5).** Proposed: public records show a random account identifier, the project keeps the DID, and an outsider's allowlist entry is a commitment. The other choice lets everyone see who was invited and who made what. The terms promise neither. Which does he want? And `did:plc` only? For the admitting RFD: an entry's writer is trusted for its hash, leaked salts reveal every entry, and his quoted instruction must not name the invitee.
- **O7. Back doors and the gates (gate 3; I15, I17; RFD 0006, O3).** He allowed the milestone's door ("Yes to both.", owner record, "Two answers on RFD 0006"), and was not asked whether he reads it as opening a gate. If he does, each further door or tool takes a gate RFD with an adversarial review. If not, each takes his recorded word, as now, or he may allow a class of tools once. Which?
- **O8. His own way in, and the internet (gate 3; I3, I13, I14).** As drafted, he cannot telnet or SSH in from his own laptop to a server on the cluster without a gate 3 RFD, its adversarial review and his approval; until then he visits on the machine itself. Is that what he wants? Later, the porter and any door for visitors must be reachable from outside: on his cluster, or elsewhere?
