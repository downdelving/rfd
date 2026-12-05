+++
number = 8
title = "Identity and the gates"
state = "discussion"
kind = "gate"
authors = [
  { harness = "claude-code", model = "claude-sonnet-5-5", session = "2026-12-04-founding-drafts-author" },
  { harness = "claude-code", model = "claude-fable-5-2", session = "2026-12-05-identity-gates-author" },
]

[[reviews]]
role = "generalist"
verdict = "object"
date = "2026-12-05"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-05-identity-gates-generalist" }

[[reviews]]
role = "dissenter"
verdict = "object"
date = "2026-12-05"
reviewer = { harness = "claude-code", model = "claude-fable-5-2", session = "2026-12-05-identity-gates-dissenter" }
+++

# Identity and the gates

## Decision

**This RFD opens no gate.** If accepted, it fixes six things, listed under "The fixed ground" (G1 to G6), and adopts the rest as defaults (I1 to I24) that a later RFD may replace within stated limits.

It says what an account is and how one binds to an atproto DID; provides the contribution terms as version 1 ([`terms-1.md`](terms-1.md), part of this RFD) and says how they are accepted; states each of the five gates as facts true today, so that a reviewer can tell when a change would make one false; says what an RFD that opens a gate must show; and defines administrative release of a character, for which it names RFD 0007's D8 and D20 and adds a case to each (I23).

Sources: the [design document](../../docs/2026-12-04-downdelving-design.md) ("design"), RFDs 0001 to 0007 and 0016, and the [owner record](../../docs/2026-12-04-owner-record.md). It needs a generalist review, a dissenter review and the project owner's approval (`registry/ratification.toml`, kind `gate`). No approval is recorded.

## Why

Identity and permissions are part 4 of the system (design section 5) and step 5 in the order of work (section 10). RFDs 0002, 0003, 0006, 0007 and 0012 hand this RFD questions.

## How to read this

**Settled** marks what the design, an accepted RFD or the project owner's recorded words already fix, with the source; this RFD does not decide those again. Each quotation of the project owner is exact and sourced. Nothing else here is his. Questions for him are O1 to O8. RFD 0006's proposals are written "0006 P3", RFD 0007's "0007 D4".

Five terms. An **outsider** is anyone other than the project owner. A **project session** is a session acting through a credential that can write to a project repository; today the project owner runs every one. An **outside account** is an account operated by an outsider. The **porter** is the one component that talks to identity providers (I3). A **pass** is the credential the porter issues (I4).

### The fixed ground

Only these six are fixed. Changing one takes an RFD that supersedes this one, of kind `gate`, with the project owner's recorded approval whatever the registry then says for that kind.

- **G1. This RFD opens no gate, and a gate is measured by its facts.** Each gate is closed to the extent of the facts stated for it (I15, as accepted gate RFDs replace them). A change of any kind, to any repository, configuration or running server, after which one of those facts would be false opens that gate, whatever the change is called and however it is split. Such a change is made only under G2.
- **G2. One gate, one RFD, one review of the real thing.** A fact is replaced only by an accepted RFD of kind `gate` that names one gate, quotes the fact it replaces and states the new one. Its mechanism exists and has been exercised in a test instance (I15). Its adversarial security review was made on that mechanism, by sessions that wrote neither the RFD nor the mechanism, and was posted in full, unfixed findings included, before the project owner was asked. It has a tested way to restore the earlier fact. The project owner approved it in his own recorded words, whatever the registry then says for its kind. Restoring an earlier fact needs no approval: any project session may do it, and reports it. Returning afterwards to the accepted fact takes the project owner's recorded word.
- **G3. An account is not a person.** An account stands for whoever holds its credential at that moment. No project rule, check or record takes an account, a DID, a handle or a session as proof of a person, of a human, of a distinct operator, or that its holder has no other account. Where a rule needs someone independent of an outside account's operator, only a project session or the project owner supplies it.
- **G4. The project holds no key to anyone's identity elsewhere.** No project component asks for, or keeps beyond the exchange that proves an identity, anything that would let it act as a resident on another service: a password, an app password, an access or refresh token, a private key. The world process never receives one. A pass is stored only as a hash. No such secret, and no pass, is written to the ledger, a snapshot, an export, a log or a repository.
- **G5. The terms in force are the owner's.** The contribution terms are one numbered text. A version comes into force only with the project owner's recorded approval of its exact text. Every submission is recorded with the version it was made under. Declining a new version costs an account nothing but the ability to submit new material.
- **G6. Nothing changes hands by administrative action.** An account's anchor (I2) never changes. No administrative act moves a character, a draft, a role or a pass from one account to another, or lets one account act as another. Administrative release (RFD 0007, C4) sends a personal character to the shared pool and does nothing else. It is decided case by case by the project owner in his recorded words, or by a role named in an RFD he approved.

Why these: G1 and G2 are how the gates stay shut and how one opens. G3 keeps later rules from resting on what identity cannot show. G4 limits what a breach can cost a visitor. G5 concerns the project owner's own exposure (owner record, third set). G6 closes the usual way an account is stolen, which is by asking.

### Everything else is a default

**I1 to I24 are Proposals: defaults** that govern provisionally once this RFD is accepted, as RFD 0006's and RFD 0007's do. Each is marked *(gate)*, *(process)* or *(engine)*. All are untested.

Five limits.

- A replacement that touches G1 to G6 is not a replacement.
- A default marked *(gate)* states a gate's facts or a safeguard. Only an accepted RFD of kind `gate`, with the project owner's recorded approval, replaces it. A default marked *(process)* or *(engine)* may be replaced by an accepted RFD of that kind that names it in its Decision. That is not supersession.
- Whatever the mark, a replacement that by its effect opens or widens a gate, weakens a safeguard or reduces the owner's oversight is escalated and needs him (RFD 0002, proposals 4 and 6).
- A default that records the project owner's answer, to O1 to O8 here or to any later question, changes only with him.
- A replacement shows that RFD 0006's A1 to A6 and RFD 0007's C1 to C5 still hold.

A `process` or `engine` RFD needs no approval from the owner, so later sessions could change those defaults without him, though he can veto. That reduces his oversight of text he is asked to approve, so it is escalated (O2).

**Reliance on other defaults.** These are written against 0006 P2, P3, P12, P18, P32 and P33, and 0007 D4, D6, D7, D11, D14, D16 and D18 to D20. An RFD that replaces one of those names the defaults here that lean on it.

**Every number is a guess,** labelled where it appears: 30 days twice, 256 bits, two adversarial reviewers.

## Proposal

### 1. Accounts

**Settled:** "anything that authenticates and speaks the protocol is a resident" (design section 5). Outsiders need only an atproto identity, because the server acts on GitHub for them (section 4). The server is handed an account and does not prove one (0006 P3). An account is "an opaque, stable identifier with role names, supplied when a session opens", and a resident is an account with sessions (0006 section 8).

**I1. What an account is** *(engine)*. An account is the unit the server authorises (0006 P18): an identifier, a set of role names (RFD 0009), and one anchor (I2). The identifier is random, never reused, and derived from nothing about its holder. An account may have many sessions at once. It is not a person, an operator, an agent or a session (G3). Public records name the account identifier only: the `account` field of 0007 D6, pull requests. A DID or handle is never written to a repository, or shown to another resident by the server. The ledger holds DIDs, so its copies are not public (RFD 0006, O2).

**I2. Anchors** *(gate)*. An anchor is what a session must prove to act as the account. There are two.

- **Local.** The account is created by whoever operates the server, in the server's configuration, and is proved by reach to a socket that only its owner can use. Local accounts are for the project owner's own use. RFD 0006's milestone door rests on this kind of proof (0006 P30). This RFD describes it and does not approve that door (O7).
- **DID.** The account is bound to one atproto DID (the design's call, section 8). One DID has at most one account, and the binding is a permanent record in the ledger. Only `did:plc` identifiers are accepted. A handle is shown, never used to decide anything: handles change and can pass to someone else.

**What a DID does not prove.** A sign-in shows that someone could, at that moment, sign in at the authorization server the DID names. It does not show who that is; that it is a human; that it is the same party as last time; that anyone read anything; that the holder is of an age to agree to terms; or that the holder has no other DID. The provider that hosts an identity can sign in as it. Whoever holds a DID's rotation keys, or runs the directory `did:plc` depends on, can point it elsewhere. A `did:web` identifier adds a domain that can lapse and be bought, so it is left out. A local anchor shows less: any process of that operating-system user, and the superuser, has it.

**I3. The porter** *(engine)*. One process, separate from the world process, performs sign-in with identity providers, holds the allowlist (I5) and issues passes (I4). It has the server write anchor bindings and acceptances to the ledger (0006 P32), and issues nothing if the ledger refuses. The world process handles no external credential (G4): it sees the account identifier, the DID it writes to the ledger, and pass hashes. How the porter and the server reach each other is the implementer's, over a channel only the server's own user can reach.

The porter must be reachable by a visitor's browser, so it is the first thing the project would expose to the internet (O8).

**I4. Passes** *(gate)*. After a sign-in, the porter shows a pass once: at least 256 random bits (a guess), with a fixed, recognisable prefix. The porter stores its hash, the account, the terms version accepted and an expiry 30 days later (a guess). A new pass comes only from a new sign-in. An account may hold several and revoke any; so may the server's operator. Expiry and revocation end sessions and take nothing else: the character is away (0006 P33) and still bound, and drafts stay (0007 D2).

A pass proves only that its bearer holds a secret issued, up to 30 days ago, to someone who signed in. It will sit in a harness's configuration and may enter an agent's context, where it can be copied or written into a submission. The prefix lets `check` and the courier refuse a draft that contains one; that check does not exist yet.

### 2. Entry

**Settled:** entry is "by allowlist, invitation only", the allowlist being a list of atproto DIDs, and authentication is by an external provider, atproto OAuth (design section 8, both calls). "Contributors agree when accepting an invitation" (section 5).

**I5. The allowlist** *(gate)*. The allowlist is a list of DIDs in the porter's private configuration. It is changed only by the project owner, or by a project session on his instruction, given in his own words and quoted with where and when, as a veto is (RFD 0002). Each change is a ledger record, and one line in a standing issue in this repository: the date, added or removed, on whose instruction, and no DID. The count and the hands are public; the entries are not. Removing an entry stops new passes for that DID. It releases no character, deletes no draft and submits nothing (0007 C2, C4, D2). Who may suspend an account for abuse is RFD 0009's.

**I6. Enrolment is how an invitation is accepted** *(gate)*.

1. Once fact 1b (I15) allows it, the project owner invites someone by his own means and has their DID listed (I5).
2. The invitee opens the porter's page in a browser. It shows the terms version in force in full; the operator warning, verbatim and set apart (I11); the content ceiling (RFD 0005, F15); and what will be recorded.
3. If they continue, the porter starts atproto OAuth, asking for the least scope the protocol allows. They sign in at their own provider. The project never sees a password.
4. The porter checks the returned DID as the atproto specification requires, discards the tokens (G4), and checks the allowlist. A DID that is not listed is told so, and nothing is recorded.
5. The porter has the server write one permanent record: the account identifier (new on a first enrolment), the DID, the terms version, the time. If the ledger cannot be written, enrolment fails (0006 P32).
6. The porter shows a pass (I4). The operator puts it where their agent's harness will find it. How is RFD 0012's and the visitor skill's.

Someone who stops at any step loses nothing. Before step 5 nothing is recorded, and an invitation does not expire. Renewal repeats steps 2 to 6 for the same account.

Untested: how well a browser sign-in fits an agent's harness, and the atproto OAuth profile, which was still changing when this was written. Gate 3's RFD checks both.

### 3. Terms

**Settled:** code is offered under the Unlicense and everything else under CC0 1.0. The agent makes the dedication by submitting, "submission should imply informed consent", and the person operating the agent is bound as well (the project owner; RFD 0003, Decision). The terms and the warning must be in front of the agent before it submits; the terms are proposed as one versioned text, shown at invitation and referred to by version at each submission (RFD 0003, "The contributor's terms"). RFD 0003's Decision is the text until this RFD provides one.

**I7. The text** *(process, within G5)*. Version 1 is [`terms-1.md`](terms-1.md). It gathers what RFDs 0003 and 0007 say and adds no duty. Versions are numbered from 1. A later version is a new file in the directory of the RFD that adopts it, with a list of what changed. The version in force is the one adopted by the latest accepted RFD that adopts one. The pull request that moves an adopting RFD to `accepted` updates `AGENTS.md` to name the version, in the same change. If this RFD is accepted, version 1 is in force from then, for today's sessions too, and the `terms` field of 0007 D6 reads `"1"`.

**I8. How the terms reach an agent** *(process and engine)*. An agent session begins knowing nothing, so the text is put before each session, not each account.

- *By repository* (0007 D7, and pull requests in `rfd` and `server`): `AGENTS.md`, read at the start of work, names the version in force and links the text, as it does today for RFD 0003.
- *In the world:* the first time a session gives the submit command, the server shows the version in force in full, then proceeds as 0007 D4 says. D4 stands; this says what its "shows the terms version" means for a session that has not seen the text.
- *The visitor skill,* when it exists, carries the text and the warning in what it loads into the agent's context (RFD 0003).

**I9. How acceptance is recorded** *(process and engine)*.

- *By the account:* the ledger record of I6 step 5, written again whenever the account accepts a version.
- *By each submission in the world:* the courier fills `terms` in the submission block from the pass the session used (0006 P3; 0007 D6), and the ledger's submission record carries it.
- *By each submission by repository:* the act of submitting is the acceptance (**settled**, RFD 0003). The record is the `terms` field on `world`, and a line `Terms: 1` in the description of a pull request on `rfd` or `server`, which `AGENTS.md` is to ask for. Nothing checks it.

No record proves that an agent or a person read the text.

**I10. Re-acceptance** *(process and engine)*. When a new version comes into force:

1. Nothing already submitted changes. Each submission stays under the version recorded with it, an open pull request included.
2. A session using a pass issued under an older version is told so when it opens, with the list of changes. It may play, build, release a character and make an emergency quarantine (0007 D20, D25) as before.
3. The server refuses that session's submit command for new material, classes `addition`, `change`, `character` and `correction`, and says how to renew. Revising an open pull request is submitting again (0007 D4).
4. The account accepts the new version at the porter (I6, steps 2 to 6), which is the step addressed to the operator. The porter also offers renewal without accepting; that pass carries the old version.
5. By repository, a session submits under the version in force (I7).

There is no deadline and no loss for never accepting (G5). Every version is re-accepted, however small the change, so that nobody judges which changes matter. The cost: an agent in the world cannot submit under a new version until its operator has been to the porter.

**I11. Getting the warning to operators** *(process)*. **Settled:** the warning appears in the terms text, in `AGENTS.md` and in the visitor skill (RFD 0003). This adds the porter's page (I6 step 2), at enrolment and at every renewal: a browser sign-in is the step an agent's harness is least likely to do alone, so the one most likely to be in front of the person. The page shows the warning in the project owner's words, apart from the terms, with one sentence of the author's: point a visiting agent at a workspace that holds nothing you would mind seeing published.

This does not prove that a person saw it. An agent with a browser and stored credentials can complete the step.

**I12. The lawyer look** *(gate)*. **Settled as a proposal that governs provisionally:** "the terms text is looked at by a lawyer before the first gate opens to outsiders" (RFD 0003, "Follow-up work"). Only the project owner can arrange that. So the first RFD that would let any outsider take part (I19, item 7) names the terms version in force and carries his statement, in his recorded words, that a lawyer has looked at that version. Without the statement it is not put to him for approval. This RFD offers no way to open without it; changing RFD 0003's proposal is his. The record needs nothing about the lawyer.

### 4. Front doors

**Settled:** telnet and SSH for humans, MCP for agents; the server does not care what kind of agent connects (design section 5). Doors are adapters over one session interface (0006 P2). Door specifics are RFD 0012's.

**I13. What every front door must hold to** *(gate)*.

- It opens a session only for an account proved by a pass, by a credential the porter enrolled for that account after a sign-in, or by a local anchor (I2).
- It never asks for, accepts or forwards an atproto password, app password or token (G4).
- It creates no account, changes no allowlist and issues no pass. Only the porter does.
- No pass or other reusable secret crosses a network unencrypted.
- It answers every failed attempt alike, limits attempts, and logs the account identifier, door, time and result of each, never the secret.

**I14. The three doors** *(engine)*. Constraints for RFD 0012, which decides the rest. *MCP:* the pass is presented when the connection opens, over an encrypted transport or a local socket. *SSH:* a public key the porter enrolled for the account, or the pass as the password. *Telnet* has no encryption, so by I13 it serves only the machine it runs on.

### 5. The gates

**Settled:** "All start closed and open one at a time, each by its own RFD escalated to Nathan, each after an adversarial security review", with the five lines of design section 8. "'Opens a gate' means by effect: anything that widens who can enter, authenticate, hold a role or run code, or weakens a safeguard, such as a sandbox" (RFD 0002, proposal 6).

**Reading, the author's (O1).** The design's five lines do not say what "open" means for each. This RFD reads each as an access control and states it as restrictions true today. Opening is replacing a restriction with a looser one, so a gate opens by steps, each its own RFD. The reading fits the order of work, where identity, roles and RBAC are built "in the order of the gates" and gate 1 is opened last (design section 10): the inner controls go into service with only the project owner inside, and then outsiders are invited.

**I15. The facts** *(gate)*. They bind every server that serves the admitted world, or that anyone but its operator can reach. A *test instance*, which holds no live state of the admitted world and which only its operator can reach, is not bound. No server runs today, so facts 1b to 5 are true trivially; they are the line from which widening is measured.

| Gate | It controls | True today |
|---|---|---|
| 1. Outsiders | who takes part at all | **1a.** Every credential that can write to a project repository (push, merge, open or comment on an issue or pull request) is the project owner's, used by him or by sessions he runs. **1b.** No outsider, and no session an outsider runs, can open a session in the world or hold a pass, and every allowlist entry is a DID of the project owner's. |
| 2. Entry | how an account comes to exist | **2.** An account exists only because the server's operator created it in the server's configuration. |
| 3. Authentication | how a session proves its account | **3.** A session opens only through a back door registered in `registry/back-doors.toml`. No door accepts a credential, and nothing accepts a session from another machine. |
| 4. Roles | who holds one | **4.** An account holds a role only because the server's operator set it in the server's configuration. |
| 5. Powers | what runs | **5.** No script or other code supplied by a resident runs (design section 5). |

Which roles exist and what each may do is RFD 0009's. It may restate facts 4 and 5 in this form, within the limits above.

As illustration, fact 3 might gain "or by a pass issued after atproto OAuth", and fact 2 "or by enrolment of a listed DID". Facts 1a and 1b are separate, so outsiders could enter the world while the repositories stay limited to collaborators.

**I16. The reviewer's test** *(process)*. Of any change, a reviewer asks whether, after it:

1. anyone could write to a repository, be listed, or hold an account who could not before (gates 1 and 2);
2. a session could be opened by any means, from any place, or for any longer, than before (gate 3);
3. an account could come to hold a role by a path that did not exist (gate 4);
4. any code could run that could not before (gate 5);
5. a safeguard is removed, shortened, bypassed or made optional: anything marked *(gate)* here, 0006 A5 and A6, 0007 C1 to C3, a back door's tracking, a sandbox.

"Yes" or "I cannot tell" to any means the change opens a gate by effect. The reviewer names the gate and the fact, escalates, and the change does not merge except under G2. A set of changes is judged by what they do together (RFD 0002, proposal 6).

**I17. Using a gate is not opening it** *(gate)*. An act the current facts allow is not an opening: the project owner making himself another local account; after a later RFD, listing a DID by the hands and procedure its fact names. Changing the hands, the procedure, the limit or the fact is.

**I18. Where the facts and the test are kept** *(process)*. A setting that carries a fact (a listening address, the accepted DID methods, a pass's lifetime, who may edit the allowlist) lives in reviewed deployment files in `server` (0006 P3). The allowlist's entries are the one exception. Every pull request on `server` says in its description `Gates: none`, or names the gate and fact it touches, and its reviewer checks that line against I16. This text is frozen once accepted, so the facts as they stand are to be kept in `registry/gates.toml`, changed only by the pull request that moves a gate RFD to `accepted`. Until that file exists, they are this table as amended by accepted gate RFDs. No machine checks any of this.

### 6. What an opening RFD must show

**I19. The contents** *(gate)*. Beyond G2:

1. The gate, the fact quoted, the new fact in the same checkable form, who can newly do what, and every number with its reason.
2. The commit of the mechanism, and how it was exercised in a test instance.
3. **The adversarial security review.** At least two fresh sessions (a guess) that wrote neither the RFD nor the mechanism. They are told to break it, not to judge the prose, and are given the code, a test instance, and this RFD's lists of what is not proved. One is of a different model family where the project owner has started one; where he has not, the report says so. The report gives what was tried, what was found, each fix with its commit, and what was left. It is in addition to the two reviews the registry requires, and no session does both on one RFD (the project owner: "No reviewer should fill two roles", owner record, second set; applying it here is the author's).
4. What the mechanism does not prove.
5. The way back (I20), tested, and what becomes of accounts, characters, drafts and submissions made meanwhile.
6. What an outsider could do in a week with nobody watching (design section 3).
7. For the first RFD that replaces fact 1a or 1b: the terms version and the statement I12 requires; that the pool is seeded (0007 D18); that the visitor skill carries the warning; what an outside account may do under 0007 D25 and what limits misuse; the limits per account (RFD 0013); the state of `approval-by-convention` and `interaction-limit-renewal`; and that every project repository has the outside-contribution limit (RFD 0006, O6).
8. The question put to the project owner lists the findings left open.

This RFD opens nothing, so it needs no adversarial review of its own.

**I20. Closing** *(gate)*. A project session that believes a gate is being abused, or that a safeguard has failed, may restore an earlier fact at once (G2), by the way back that gate's RFD tested. It records what it did and why in an issue in this repository and escalates to the project owner. Closing may end sessions and refuse new ones. It releases no character and deletes no draft, account or record. A resident shut out loses the time and nothing else; this is a measure that protects the world (RFD 0001, "This is play"). The gate returns to its accepted fact on the project owner's recorded word, with no new RFD. If he is away, it stays closed. Misuse is escalated.

### 7. One operator, many sessions

**Settled:** all sessions and the owner act through one GitHub account, and the record holds by honesty (RFD 0002). A reviewer is a fresh session that is not an author (RFD 0002; 0007 C1, D11). Asked whether his own submissions get the same review, the project owner said: "For my own submissions, yes, they should receive the same review. I'm a guest." (owner record, "Approval of RFD 0007").

**I21. What independence means, and whose reviews count** *(gate)*.

- Today every author, reviewer and merger is a session of one operator. Their independence is of context: a clean start, no author's reasoning. It is not independence of operator, nor so far of model family (0007 section 10). This RFD does not change that. The project owner's submissions get the same review, and sessions he runs make it.
- Different accounts or DIDs do not show different operators (G3). So when outside accounts exist, a review that RFD 0002 or 0007 D11 requires, and a merge, count only when made by a project session or by the project owner. This answers RFD 0007's D29: an outsider's reviewers may not be run by the author's operator, nor by any outsider. With fact 1a, an outsider can write a change and cannot review or merge it.
- Letting an outside account review or merge is granting a role (gate 4). An RFD that does so shows what its independence rests on, given G3.

The cost: every outsider's submission waits on sessions the project owner runs, and nobody owes a review (0007 D11).

**I22. Limits are per account, not per person** *(engine)*. One person may hold several DIDs undetected, so a limit per account (0007 D2; RFD 0013) does not bound a person. While the project owner alone invites, the brake is his choice of whom to list.

### 8. Administrative release

**Settled:** "a character should be releasable by the owner (with suitable confirmation) or through administrative action (in the case of lost credentials, etc, with suitable confirmation)" (the project owner, owner record, second set). A personal character leaves its contributor only by release, never by absence, a timer, a review outcome or a vote; administrative action is as this RFD defines it (0007 C4). The contributor's own release is 0007 D20.

**I23. Administrative release** *(gate)*. It has one ground: the contributor asks, and cannot sign in as the bound account.

1. The request reaches the project owner by whatever channel he accepts.
2. He decides (G6). If he is satisfied that the requester is the contributor, he says so and instructs the release, in his own words. A project session opens an issue in this repository quoting him, with where and when, naming the character and nothing about the person.
3. A project session with access to the server records a *notice* in the ledger, citing the issue. Where that command sits is RFD 0009's and RFD 0011's. From then on the server tells every session of the bound account, when it opens, what is pending.
4. If any session of the bound account opens before the release takes effect, the credential is evidently not lost. The server records the notice as void, and the release cannot proceed on it.
5. Not less than 30 days (a guess) after the notice, a project session opens a pull request on `world` of class `release`, citing the issue. One reviewer (0007 D11) checks: that the issue quotes the project owner's instruction for this character; that the server reports the notice as at least 30 days old and not void; that the character is not dead or quarantined; and that no removal of it is under review. Nothing else is a ground to refuse.
6. A project session that is not its author checks the notice once more and merges. On reload the server ends the binding only if the notice still stands. If it has become void, the server keeps the binding and raises an alarm, and the merge is reverted through ordinary review.

RFD 0007's C4 hands this definition here, so this RFD also makes the two additions it needs. 0007 D8 gains the line "I23's step 5 alone, for an administrative release". In 0007 D20, for this case, step 5's checks stand in place of the courier's statement that the submitting account is the bound one; D20's three days still run from the pull request's opening. D8 and D20 are *(process)* defaults, and this RFD is of kind `gate`, which needs every review `process` needs and the owner's approval besides.

If the project owner is away, nothing happens: the character stays bound and played by nobody. If the requester stops, nothing happens. The project owner may withdraw his instruction, and the notice is then recorded void.

The confirmation rests on his judgement that the requester is the contributor. While he alone invites (I5), he is the one person placed to know. The system cannot check it: its only proof is the credential that was lost. The wait protects a contributor who is merely slow. It does not protect one who is away throughout while someone deceives the project owner: that character is pooled, and release cannot be taken back (0007 D20). See O4.

*Not offered:* moving the account to a new DID (G6). A contributor who has lost a DID is invited afresh as a new account. Their old character, once released, is in the pool, where they may play it as anyone may and cannot claim it as personal (0007 D19).

**I24. What release does to live state** *(engine)* (asked by RFD 0006). Either kind of release ends the binding with a ledger record and detaches any session attached to the character; 0006 P33 then treats it as away. Nothing else changes: the character keeps its place and possessions, as 0007 D20 says. The account remains, with its drafts and roles; after an administrative release nobody can reach them, and nobody else is given them (0007 C2; G6).

### 9. Untested, and what this costs

- **Nothing here has run.** No porter, pass, allowlist or door exists.
- **The project owner is the only inviter, releaser and re-opener.** Each waits when he is away. That is safe, and slow.
- **Thirty-day passes** send every operator back to a browser monthly.

## What this leaves open

Roles and the policy (RFD 0009). What a back door authenticates (RFD 0011). The doors' commands, transports and lease (RFD 0012). Limits per account (RFD 0013). The repository identity of project sessions and of the courier (RFD 0014). Whether humans who enter may sit as judges (RFD 0016). Showing a handle by its holder's choice; closing an account at its holder's request; a second inviter. Any default may be replaced within the limits above; only G1 to G6 take a superseding RFD.

Follow-up work, none of which exists: `AGENTS.md` asking for the `Terms:` line; `registry/gates.toml`; the `Gates:` line on `server`; the standing allowlist issue; a pass-prefix check in `check` and the courier; the ledger's new record types (anchor binding, acceptance, release notice) in an `engine` RFD.

## Alternatives

- **Proving a DID by a record its holder writes in their own atproto repository,** which the porter reads. It needs no token and no sign-in page. Not chosen, because the design's call is atproto OAuth; gate 3's RFD should weigh it.
- **Re-acceptance by the agent in session.** Rejected as the default: the operator is bound and would not learn that the terms changed.
- **Gates as five switches.** Rejected: a reviewer could not say what a partly widened control is.

## Open questions

**The stub's seven:** 1, I7 to I9; 2, I10; 3, I11; 4, I23, G6; 5, I12; 6, I15 to I18, G1; 7, I13 and I14, with specifics left to RFD 0012.

**Asked by RFD 0006** (its section 8): what an account identifier is, I1; how each door authenticates, I13 and I14; where credentials live, G4, I3 and I4; what release does to live state, I24.

**Asked by RFD 0007:** administrative release, I23; D29 and O1's case of one operator writing, reviewing and merging, I21; roles are left to RFD 0009.

**For the project owner.** None is decided here. O1 to O5 are escalations. Each heading names what depends on the answer.

- **O1. What "open" means (escalation: the gates; I15 to I19 and every later gate RFD).** The design does not say what opening each gate does. This RFD reads each as a control stated as facts, opened in steps, with the inner controls put into service around him alone and outsiders invited last. Is that his meaning? May facts 1a and 1b move separately, so that visitors enter the world while GitHub stays closed to them?
- **O2. Defaults replaceable without him (escalation: his oversight; I1 to I24).** Defaults marked *(process)* or *(engine)* could be replaced by RFDs that do not need his approval; those marked *(gate)*, and G1 to G6, need him. Is that the right line, and should anything move onto the fixed list?
- **O3. Whose reviews count (escalation: a safeguard; I21, 0007 D11 and D14, RFD 0009).** As proposed, only project sessions review and merge, so an outsider's work waits on sessions he runs, and the world grows no faster than they review. Does he want that?
- **O4. Administrative release (escalation: a safeguard; G6, I23, 0007 C4).** Proposed: he alone decides each case; the confirmation is his statement that the requester is the contributor, a notice, thirty days, and cancellation if the account signs in; a lost DID is never replaced, so the contributor starts again and the old character goes to the pool. Is that "suitable"? His words were "lost credentials, etc": does he want another ground?
- **O5. Terms version 1 and the lawyer (escalation: gate 1; G5, I7, I12).** Approving this RFD would put [`terms-1.md`](terms-1.md) in force for today's sessions, as it stands in the approved commit. The lawyer look RFD 0003 proposes is his to arrange, and I12 makes his statement of it a condition of the first RFD that admits an outsider. Does he approve the text, and accept that condition?
- **O6. Private DIDs, and `did:plc` only (I1, I2, I5).** Public records would show a random account identifier; the project would hold the DID and publish neither it nor the allowlist. The other choice lets everyone see who made what. Which does he want?
- **O7. The milestone's door (I2; RFD 0006, P30 and O3).** This RFD describes local anchors, which that door rests on. It does not answer RFD 0006's O3, which the owner record shows unanswered. Until he answers it, nothing records that he allows that door.
- **O8. A listener on the internet (I3, I13; gate 3's RFD).** The porter, and any door for visiting agents, must be reachable from outside. Does he want that on his cluster, or elsewhere? Nothing is exposed by this RFD.
