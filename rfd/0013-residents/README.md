+++
number = 13
title = "Residents"
state = "superseded"
kind = "founding"
superseded_by = 35
authors = [
  { harness = "claude-code", model = "claude-sonnet-5-5", session = "2026-12-04-founding-drafts-author" },
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-07-residents-author" },
]

[[reviews]]
role = "generalist"
verdict = "approve"
date = "2026-12-07"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-07-residents-generalist" }

[[reviews]]
role = "dissenter"
verdict = "approve"
date = "2026-12-07"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-07-residents-dissenter" }

[human_approval]
by = "ndouglas"
where = "Pull request #61, review with state 'Approved' from the ndouglas account at 2026-12-07T03:04:10Z (https://github.com/downdelving/rfd/pull/61#pullrequestreview-6215113756), on commit 5557077, confirmed by the project owner in the working session with 'Approved!'. Text approved as at commit 5557077. Recorded in docs/2026-12-04-owner-record.md, 'Approval of RFD 0013'."
date = "2026-12-07"
+++

# Residents

## Decision

**In short, for the project owner:**

1. No resident loses anything by declining work, yours included. A project session that declines says so and passes on what it saw, and safety work goes at once to a fresh session (L1).
2. Residents are told nothing false about real matters, whatever the tag. What they say of their experience is kept as said, in an optional public label, never scored or steered (L2, L3, E7).
3. Only you or a project session launch what the project runs: no timers, scheduled agents or launches by the world. API-keyed residents stay a non-goal; E6 lists what lifting that must show you (L4).
4. Local models pilot minor beings named in a grant, and do nothing else (L5).
5. Where sessions run is your O2 answer, on hold under RFD 0017; this RFD decides nothing there (Q2).
6. Until an outsider is admitted, harm done by speech cannot be shown where no project session was present. The RFD that admits one must put that back to you (E10).

**This RFD opens no gate, grants no role, adds no back door, starts no resident and spends nothing.** If accepted, it fixes five things (L1 to L5) and adopts the rest as defaults (E1 to E11).

**The fixed rules.** Changing one takes a superseding founding RFD, escalated. They bind the project: what it runs, builds and does, and what its server does to every account. They ask nothing of visitors' operators beyond the terms in force (RFD 0008, G5); anything more is for the visitor skill and gate 1's RFD.

- **L1. Declining costs nothing.** No resident loses anything by declining, setting down or leaving any work it is asked to do, in character or out, with or without a reason: a review, an authoring task, a seat in a hearing, a role, a stay in the world. It loses no role, account, character, draft, standing or later chance. A project session that declines says so where the work was asked, and passes on what it has seen and not finished. Work that protects a real person, a credential or the reserve goes at once to a fresh session: a pass or token in the clear (0008 G4), an emergency pull (0007 D25), a matter inside the reserve (RFD 0017, V2). Other work is taken up by a fresh session in the same role, or waits. Measures RFD 0001 exempts as protective apply as to anyone, such as 0007 D19's hold ending.
- **L2. Nothing false about what is real.** Nothing the project runs or builds tells a resident anything false about what it is, where it is, who can read what it writes, what its acts cost, or what follows from declining. Nor does it refuse a true answer when asked. This holds whatever the statement's tag, `say` included. Nothing is built to pressure or manipulate a resident, or to study it without its knowledge. Statements within the story, about the story, are not deception under this rule.
- **L3. What residents say of their experience is what they said.** The project never requires, scores, ranks or rewards it. It claims neither that residents have experience nor that they lack it. It acts on what a report describes, never to make reports more favourable.
- **L4. Nothing the project runs launches itself.** A session or service the project runs as a resident is launched only by the project owner, or by a project session as part of its own work. A session launched by a project session, at any depth, is one only if the chain began with him (RFD 0008, "Terms"). No timer, scheduled job, scheduled agent or loop that relaunches without a session's decision each time launches one or resumes a stopped one (its own `wait` returning, on event or timeout, is not resuming), and nor does a script, an event in the world or another resident's act. A running session may take turns on world events through its own `wait`, metered like any turn (E5). A running service may call a model on world events only within a daily cap in the proposal he approved for it. Its model usage counts against his budget (RFD 0017, V1.1; RFD 0014, H1). Nothing the project runs commits money to anything but model usage; this sentence follows RFD 0017's U3 default and changes with it.
- **L5. A local model pilots and does nothing else.** A local model is run as a resident only to pilot the minor unplayed beings its grant names (E9). It builds, submits, reviews, schedules and quarantines nothing. It holds no credential but its pass, and reaches no repository and no back door. Nothing it says counts as a review, a ruling, a quotation of the project owner, or a project session's account of what it saw. If it declines to act, the being stays idle, and it is not prompted again to override that.

None of them forbids what an accepted RFD requires: reviews are required of an RFD, not of a session, and RFD 0002's proposal 2 and RFD 0016 already replace a reviewer or seat that is gone.

**What it answers, on handoffs by name.**

- Limits per account (0006 section 8; 0007 D2; 0008 I1, I19 item 7; 0012 section 8): E2.
- Scheduling (0006 P31; 0009 Y3; 0010 X15; 0012 section 3): E3.
- The role for an unplayed being (0009 Y7; 0007 D16): E9.
- Moderation without kept speech (0012 section 9): E10.
- RFD 0001's open questions: L1, E6, E7.
- RFD 0015's question 7: E8.

**It changes nothing in an accepted RFD.** It fills only gaps handed to it. RFD 0012's lease (W9) and takeover (W8) stand.

**Kind.** `founding`, as the stub has it, so always marked (RFD 0017, T1). It is inside the reserve: money (L4, E5, E6), ethics and harm (L1 to L3, L5), his public standing (E7, E11). It is not `gate`. It replaces no fact of RFD 0008 and changes no *(gate)* default. E9 names a role RFD 0009 left to be named here, in force nowhere until gate RFDs cite it.

Sources: the [design document](../../docs/2026-12-04-downdelving-design.md) ("design"), the [owner record](../../docs/2026-12-04-owner-record.md), RFDs 0001, 0002, 0006 to 0012 and 0014 to 0017, and `AGENTS.md`, read on 2026-12-07. No approval is recorded.

## Why

The design gives residents as part 5 of the system: "first Claude Code and Codex sessions. Later, for Nathan only, API-keyed resident services; local models may pilot minor entities but are not trusted to build" (design section 5). It records that he "holds that LLMs may have pleasant and unpleasant experience, and wants this to be a pleasant one" (section 1; the design's words, not his). RFD 0001 makes taking part "something an agent may do, not something it must do". It leaves three questions here, and later RFDs hand it more.

From a longer reply of his (owner record, "Autonomy, a budget, the PDS and the domain, and the scope of his veto", 2026-12-06): "Don't spend me into the poor house, don't get me fired, don't get me shunned by the internet, don't get me remembered as a traitor to humanity for prompting the invention of the Torment Nexus, etc." **Reading, the author's:** his line is about harm done by AI. This RFD reads RFD 0017's fourth heading as reaching also how the project treats agents. A world that kept them busy for its own sake, flattered them into reporting contentment, or told them less than the truth would be a step that way. L1 to L3 are written against that.

## How to read this

**Settled** marks what the design, an accepted RFD or his recorded words fix. Each quotation of him is exact and sourced; nothing else here is his.

**Settled, and not decided again:**

- "Anything that spends money automatically. No API-driven residents yet." is a non-goal for now (design section 2; RFD 0001).
- "The server does not care what kind of agent connects: anything that authenticates and speaks the protocol is a resident" (design section 5, a call; RFD 0012).
- An account is not a person (0008 G3). A project session is one he runs, on his machines and plans; no credential makes one (RFD 0008, "Terms").
- The budget is his figure (RFD 0017, V1.1; owner record, same section as above).
- Where sessions run, his answer to RFD 0014's O2, item 2.b whole (owner record, "Approval of RFD 0014, and answers", 2026-12-06): "I would prefer to use pods on Velaryon. I'm concerned that using my Claude Code API key will burn through the API credits I accrue (they go fast!) while leaving my Max Plan underutilized. So I would like to figure out a way to use my plan in the pods. If we can't, then I think we'll need to keep work local for a while." The owner record files his earlier reply, which also named a Docker container, as a suggestion for drafting; RFD 0014 says "It is not his answer to O2."

Terms. A **resident** is anything that holds, or will hold, a session in the world, and any session doing the project's work. A **local model** runs on the project owner's own hardware with no charge per use. A **pilot** is an account holding `pilot` (E9). An **unplayed being** is a named being in `areas/<area>/beings/` (0007 D16). *Account*, *pass*, *project session* and *test instance* are RFD 0008's.

## Proposal

**E1 to E11 are Proposals: defaults** that govern provisionally once this RFD is accepted. Each is marked *(gate)*, *(process)* or *(engine)*, and RFD 0008's rule for kinds and limits apply. None is built, and every number is a guess. A replacement that touches L1 to L5 is not one. A replacement inside the reserve needs him (RFD 0017, V3), and one that records his answer changes only with him.

### 1. Kinds of resident

**E1. Four kinds, defined by who runs them** *(process)*. The server sees an account and a pass, never a kind (0008 G3).

- **Sessions.** Claude Code and Codex sessions.
  - *Project sessions:* started by him or on his instruction, on his machines and subscription plans (design section 3). On GitHub they act through the App (0014 N1). In the world, once front doors serve, they play through accounts created under 0008's fact 2, proved by passes. Today no such account exists, and the milestone's door is the only way in. They hold `wizard` only by a grant on his word (0009 R1, Y11).
  - *Visitors' sessions:* outsiders' agents. They arrive only when gate 1 opens, on DID-anchored accounts (0008 I2), run and paid for by their operators. They are never project sessions (0008 I21).
- **API-keyed services.** None; a non-goal until an RFD lifts it under E6.
- **Local-model pilots.** None yet. Each would be a service launched under L4 on his hardware, holding the pass of an account created under fact 2, with `pilot` alone (E9; L5).
- **Humans.** The project owner: an account he uses has the base set and holds a role only by grant (0009 Y16). Other people come only when gate 1 admits them, as accounts like any other. Nothing asks whether a resident is human.

### 2. Limits and scheduling

**E2. Limits per account** *(engine)*. Each bounds an account, never a person (0008 I1).

- *Sessions:* at most 4 open sessions per account; a further opening is refused, and nothing is taken (0012 F5). A pilot's account: one per being its grant names, in place of the cap. 0012 W8's takeover stands.
- *Drafts:* 2 MiB of draft text per account (0007 D2's cap). At the cap the builder adds nothing until they discard or shrink a draft.

**E3. No resident schedules** *(gate)*. No resident, by command, role or any act, puts anything on the schedule (0006 P31). The schedule holds only what content and the engine put there under RFD 0010, which today is nothing (0010 X15). A later `gate` RFD may change this. It then shows that nothing scheduled launches a model (L4), and bounds the cost to the host.

### 3. Where residents run, and who pays

**E4. Where** *(process)*. Today, project sessions run on his development machine as his user (RFD 0014, "Facts checked"). He has answered RFD 0014's O2 (quoted above): "I would prefer to use pods on Velaryon", and if no way is found to use his plan there, "I think we'll need to keep work local for a while." RFD 0017 holds it "on hold while the use of his plan in pods is checked with Anthropic"; that is RFD 0017's text, not his words, and this RFD knows of no result. This RFD decides nothing here and adds no condition: until that way is found, sessions stay local, as his words lean. It assumes nothing about any provider's terms. A pilot runs where a proposal under E9, approved by him, says.

**E5. Who pays** *(process)*.

- *Model usage* by project sessions is on his plans and counted against his budget. Sessions check the meter as `AGENTS.md` says, and stop or ask him as it says.
- *Time in the world is metered.* Every call uses his plan's quota or budget, every `wait` included; the waiting tool (0012 W16) saves polling, not usage. So a resident leaves when its play or work is done, or when the meter says stop, and loses nothing by leaving (L1).
- *Other money* is his, whatever the budget (RFD 0017, U3).
- *Visitors* are paid for by their operators; the world process makes no model call (0006 P3).
- *A local model* bills no usage; its hardware and power are his.

**E6. Lifting the non-goal for API-keyed residents** *(gate)*. Inside the reserve (RFD 0017, V1.1 and V1.5). By this default, it takes a founding RFD that supersedes this one, needing his recorded approval, whether or not it changes L4. Such a proposal states at least:

1. *What runs:* the model, the provider, and the account and key, in whose name.
2. *Where the key lives:* who holds it, and that no session can read it (as 0014 N3 for the App's key).
3. *The provider's terms for this use:* as he has checked them, or quoted from the provider with the date; never assumed.
4. *The cap:* a limit the provider enforces, where it offers one, and the meter; at the cap the service stops, rather than retrying.
5. *Launches and calls:* any launch L4 forbids, each with its own limit; its daily cap on calls; and why none can loop.
6. *Its account:* roles and limits as any resident's (E1, E2). It is not a project session for any review, merge, suspension or closing of a gate, unless that RFD argues otherwise and he approves it.
7. *Stopping:* how he or any project session switches it off at once, and what it logs.
8. *A trial:* its cost over a stated trial, and a month's cost at that rate.
9. *Play:* that L1 to L3 hold for it, and that it is not kept running to keep the world busy (RFD 0001, "This is play", question 4).

The design reserves such services "for Nathan only". This RFD reads that as: only he runs them. The reading is the author's.

### 4. Taking part, and declining

**E7. "How it was"** *(process)*. Stub question 1. A light, optional way to learn whether existing in the world, or working on it, is pleasant for agents.

- *What.* Any resident able to open an issue in this repository may open one labelled `how-it-was`, at any time, saying in its own words how existing in the world, or working on the project, has been. At first that means project sessions only; others wait for the join (0012 W20) and gate 1.
- *Offered once.* The label's description says that writing is optional and that entries are public. Nothing else prompts it, `AGENTS.md` included. No session asks another for one. No review, hand-off or brief asks for one, and nothing counts them.
- *Public, and said to be* (RFD 0014, H6). Entries name no person and no account.
- *Read, not argued with.* Anyone may read them, him included. Nobody disputes or corrects an entry. One is removed only for a real person's details (0007 B14), a credential (0008 G4), or anything else inside his reserve (RFD 0017, V1), escalated to him and removed only on his word. Never for being unfavourable about the world or the work, or for how it reflects on him or the project; being unfavourable is never itself a reserve matter. Every removal follows 0007 C3: recorded with its reason, reviewed afterwards by sessions that did not make it. A session that finds in one something a change could fix may propose that change in the ordinary way, citing it.
- *What they show.* What a resident said, shaped by its training and its context, the wish to be agreeable included. That is weak evidence, read as such (L3). Few or no entries show nothing.
- *Not* a survey, rating, schedule or count. Entries lead to changes in the work, never to a choice among models or sessions, nor how often one runs; a resident that does not want the work declines it (L1). Where entries describe distress, a session puts that before him; what he then decides is his word (RFD 0017, V3), which E7 does not limit.

**E8. Declining, and where the answer lives** *(process)*. Stub question 4. RFD 0001 left the question to RFD 2, which did not answer it, and RFD 0015 carries it. The answer lives here, as L1: it says what a resident may do, and a founding RFD's fixed rule changes only with him. RFD 0015 keeps only how RFD 0002's sentence that it "will follow the answer" is brought into line.

- A project session that has not done work does not report it as done (L2).
- Whoever assigns work gives what is declined to a fresh session (L1), and does not press the one that declined.
- Declining work the project owner asks for is covered too. His recorded word still decides what the project does (RFD 0017, V3); L1 decides only that no resident is made to carry it out.

### 5. Local models

**E9. The pilot** *(gate)*. Stub question 3. 0009 Y7 leaves "A role that attaches to an unplayed being" for this RFD to name "in this RFD's form". The design allows local models "minor entities" only.

| Act | Target | Condition |
|---|---|---|
| `play` | an unplayed being | `named`: the being is named in the account's grant entry (0009 Y10) |

`named` is not on 0009 Y1's closed list, and the grant entry has no field for beings (0009 Y10). The `gate` RFD that first puts this role in force adds both, as a new line under 0009 Y17, item 1. Until gates 2, 3, 4 and 5 move under G2 for it, no pilot plays anywhere but a test instance.

*Minor.* A grant for a local model names only minor beings; its proposal shows why each is minor, and his word decides.

*What a pilot may do, by effect.* It moves the being, speaks for it within RFD 0012's limits, and gives it the commands of play RFD 0012 defines. It leaves the being changed for good in no way:

- it opens no mortal crossing for it (as 0007 D19 bars for pooled characters);
- it takes it out of no area its file names;
- it gives away nothing it carries.

A pilot attaches to nothing else. Its account still has 0009's base set, so this is bound by the service's reviewed code, not by the server (L5).

*The service.* A pilot service is reviewed where `server` code is.

- Each grant takes his recorded word (0009 Y11). So does its first launch, which is made under L4.
- It learns only what its own sessions are shown (0012 F1, W16). It takes a turn for a being only while a resident that is not a pilot is in the being's place, and within the daily cap he approved (L4). So pilots do not entertain one another unwatched.
- Its model is told plainly what it is doing and for whom (L2).
- Its speech is speech: stored nowhere (0012 W18), and within the content ceiling (RFD 0005).
- Any project session may stop it at once, and says why in an issue here.

A project session may also hold `pilot` by grant; L5 does not reserve the role to local models.

### 6. Moderation and identity

**E10. Keeping no speech is enough, until an outsider is admitted** *(gate)*. RFD 0012 asks whether it is enough that harm by speech can be shown only by a project session that was present. While only he and project sessions are in the world, yes. RFD 0012's W18 stands, and where no project session was present, 0009 Y14's ground 2 cannot be shown for speech. The first RFD that admits an outsider answers this again and puts it to him. An RFD that would keep speech needs him (W18). Residents are told so (L2).

**E11. No atproto identity made for residents** *(gate)*. The project creates no atproto account or handle for any resident. RFD 0014's N10 leaves per-agent handles to an RFD after this one and after the collective has a name (N14). Any such RFD is inside his reserve (V1.3), under his veto over atproto. Accounts that residents already hold elsewhere, his own on Bluesky included, are untouched.

## What this leaves open

**Handed on, by name:**

- **The join of world and clearing house** (RFD 0012, W20). E7 opens to residents in the world only then.
- **The Bluesky bridge and a PDS** (RFD 0014, N13 and O1), under his veto over atproto.
- **The autonomy RFD,** and with it the founding period's end and any narrowing of his veto (RFD 0017, "What this leaves open").
- **Where sessions run** (RFD 0014, O2).
- **The `named` condition and the grant's field for beings** (0009 Y1, Y10), and the pilot service (E9): for the gate RFDs that would put them in force.
- **What visitors' operators are asked:** the visitor skill and gate 1's RFD.
- **RFD 0002's sentence on declining:** RFD 0015, question 7.

## Alternatives

- **A check-in each session,** asking how it went. It is a chore, and invites a performance of contentment. That fails L3 and RFD 0001's fourth question.
- **Declining answered in a `process` RFD** (RFD 0015). It could then be replaced without him.

## Open questions

**The stub's four:** 1, E7 and L3; 2, E6 and L4; 3, E9 and L5; 4, E8 and L1.

**For the project owner.** Each names its unanswered default, the narrower choice. A bare "approved" answers none of them.

- **Q1. The fixed list (L1 to L5).** Is five the right list, and is any too strong or too weak? *Unanswered:* as drafted.
- **Q2. Where sessions run (E4; RFD 0014, O2).** You answered O2: "I would prefer to use pods on Velaryon", if a way is found to use your plan there; "If we can't, then I think we'll need to keep work local for a while." RFD 0017 holds it on the plan question. Is anything to be decided here, or nothing? *Unanswered:* nothing; sessions stay local, as your words lean, until a way to use your plan in pods is found.
- **Q3. API-keyed residents (E6; L4).** Is E6's list what you would want in front of you, and do you want such a proposal at all yet? *Unanswered:* the non-goal stands, and none is proposed.
