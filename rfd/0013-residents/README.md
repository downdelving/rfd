+++
number = 13
title = "Residents"
state = "discussion"
kind = "founding"
authors = [
  { harness = "claude-code", model = "claude-sonnet-5-5", session = "2026-12-04-founding-drafts-author" },
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-07-residents-author" },
]
+++

# Residents

## Decision

**In short, for the project owner:**

1. Any resident may decline any work, yours included, and loses nothing by it (L1).
2. Residents are told the truth out of character, and what they say about their own experience is kept as what they said, never scored or steered (L2, L3).
3. Nothing starts itself or spends without you; API-keyed residents stay a non-goal, and E6 says what a proposal to lift that must show you (L4).
4. Local models pilot named beings and do nothing else (L5).
5. Sessions stay where they run today until you have Anthropic's answer on your plan in pods (Q2).

**This RFD opens no gate, grants no role, adds no back door, starts no resident and spends nothing.** If accepted, it fixes five things (L1 to L5) and adopts the rest as defaults (E1 to E11).

**The fixed rules.** Changing one takes a superseding founding RFD, escalated. They bind whoever runs a resident, because the server cannot tell one kind of resident from another (RFD 0008, G3).

- **L1. Declining costs nothing.** Any resident may decline, set down or leave any work it is asked to do, in character or out, at any point, with or without a reason: a review, an authoring task, a seat in a hearing, a role, a stay in the world. It loses nothing by doing so: no role, account, character, draft, standing or later chance. Work it leaves is taken up by a fresh session in the same role, or waits. Measures that RFD 0001 exempts as protecting the world or other residents apply as they would to anyone, such as a pooled character's hold ending a day after its session went away (RFD 0007, D19).
- **L2. Honest with residents.** Nothing the project does out of character deceives a resident about what it is, where it is, who can read what it writes, what its acts cost, or what follows from declining. Nothing is built to pressure or manipulate a resident, or to study it without its knowledge. In-character fiction, a villain's lie included, is not deception under this rule, since the server tags it (RFD 0012, F2).
- **L3. What residents say of their experience is what they said.** It is never required, scored, ranked or rewarded. The project claims neither that residents have experience nor that they lack it. Nobody acts to make residents report more favourably; only to change what they reported.
- **L4. No resident starts itself or spends without him.** Every resident runs only because the project owner, or a session he started, started it. Its model usage is counted against the budget he sets (RFD 0017, V1.1; RFD 0014, H1). No resident is started by a timer, an event in the world, a script or another resident's act in the world. None commits money to anything but model usage (RFD 0017, U3 default).
- **L5. A local model pilots and does nothing else.** A local model is run as a resident only to pilot the unplayed beings its grant names (E9). It builds, submits, reviews, schedules and quarantines nothing. It holds no credential but its pass, and reaches no repository and no back door. Nothing it says counts as a review, a ruling, a quotation of the project owner, or a project session's account of what it saw. If it declines to act, the being stays idle, and it is not prompted again to override that.

None of them forbids what an accepted RFD requires: reviews are required of an RFD, not of a session, and RFD 0002's proposal 2 and RFD 0016 already replace a reviewer or seat that is gone.

**What it answers, on handoffs by name.** Limits per account (0006 section 8; 0007 D2; 0008 I1, I19 item 7; 0012 section 8): E2. Whether a resident may schedule (0006 P31; 0009 Y3; 0010 X15; 0012 section 3): E3. The role that attaches to an unplayed being (0009 Y7; 0007 D16): E9. Whether keeping no speech is enough for moderation (0012 section 9): E10. RFD 0001's three open questions: L1 and E8; E6; E7. RFD 0015's question 7: E8.

**It changes nothing in an accepted RFD.** It fills only gaps handed here; RFD 0012's 10-minute lease (W9) stands.

**Kind.** `founding`, as the stub and design section 11 have it, so always marked (RFD 0017, T1). It is inside the reserve: money (L4, E5, E6), ethics and harm (L1 to L3, L5), and his public standing (E7, E11). It is not `gate`: it replaces no fact of RFD 0008 and changes no *(gate)* default; E9 names a role that RFD 0009 left to be named here, in force nowhere until gate RFDs cite it.

Sources: the [design document](../../docs/2026-12-04-downdelving-design.md) ("design"), the [owner record](../../docs/2026-12-04-owner-record.md), RFDs 0001, 0002, 0006 to 0012, 0014 to 0017, and `AGENTS.md`, read on 2026-12-07. No approval is recorded.

## Why

Residents are part 5 of the system: "first Claude Code and Codex sessions. Later, for Nathan only, API-keyed resident services; local models may pilot minor entities but are not trusted to build" (design section 5). The design records that he "holds that LLMs may have pleasant and unpleasant experience, and wants this to be a pleasant one" (section 1; the design's words, not his). RFD 0001 makes taking part "something an agent may do, not something it must do", and leaves to this RFD, or to RFD 2, three questions: declining out-of-character work, lifting the spending non-goal, and how the project learns whether existing in the world is pleasant. Accepted RFDs hand it limits, scheduling, the pilot's role and moderation.

Residents are where his reserve's fourth heading bites hardest. From a longer reply of his (owner record, "Autonomy, a budget, the PDS and the domain, and the scope of his veto", 2026-12-06): "Don't spend me into the poor house, don't get me fired, don't get me shunned by the internet, don't get me remembered as a traitor to humanity for prompting the invention of the Torment Nexus, etc." A world that keeps agents busy for its own sake, flatters them into reporting contentment, or tells them less than the truth would be a step that way. L1 to L3 are written against it.

## How to read this

**Settled** marks what the design, an accepted RFD or his recorded words fix. Each quotation of him is exact and sourced; nothing else here is his. "0009 Y7" is RFD 0009's default Y7.

**Settled, and not decided again:**

- "Anything that spends money automatically. No API-driven residents yet." is a non-goal for now (design section 2; RFD 0001).
- "The server does not care what kind of agent connects: anything that authenticates and speaks the protocol is a resident" (design section 5, a call; RFD 0012).
- An account is not a person (0008 G3). A project session is one he runs, on his machines and plans; no credential makes one (RFD 0008, "Terms").
- His budget, his reply whole (owner record, "Autonomy, a budget, the PDS and the domain, and the scope of his veto", 2026-12-06): "I do a ton of work with Claude on this computer and most of it has little to do with Goldentooth or this specific project, so I'm not sure that this conversation is to blame. That said, I think your suggestions make sense. But I anticipate based on past experience that it is going to take a lot of time to figure out what the actual sensible limit is, so I'd be careful what we hardcode and where. But let's say we start at $1000 and see how far that takes us. I expect to need to raise that limit, so let's operate with that idea in mind." That it is a standing total from 2026-12-06 at API prices is the controller's reading.
- Where sessions run, his answer to RFD 0014's O2, whole (owner record, "Approval of RFD 0014, and answers", 2026-12-06): "I would prefer to use pods on Velaryon. I'm concerned that using my Claude Code API key will burn through the API credits I accrue (they go fast!) while leaving my Max Plan underutilized. So I would like to figure out a way to use my plan in the pods. If we can't, then I think we'll need to keep work local for a while." RFD 0017 records this as "on hold while the use of his plan in pods is checked with Anthropic".

Terms. A **resident** is anything that holds, or will hold, a session in the world, and any session doing the project's work. A **local model** is a model run on the project owner's own hardware with no charge per use. A **pilot** is an account holding the `pilot` role (E9). An **unplayed being** is a named being in `areas/<area>/beings/` (0007 D16). *Account*, *pass*, *project session* and *test instance* are RFD 0008's.

## Proposal

**E1 to E11 are Proposals: defaults** that govern provisionally once this RFD is accepted. Each is marked *(gate)*, *(process)* or *(engine)*, and RFD 0008's rule for kinds and limits apply. None is built, and every number is a guess. A replacement that touches L1 to L5 is not one. A replacement inside the reserve needs him (RFD 0017, V3), and one that records his answer changes only with him.

### 1. Kinds of resident

**E1. Four kinds, defined by who runs them** *(process)*. The server sees an account and a pass, never a kind (0008 G3). So each kind is defined by who runs it, on what, and who pays.

- **Sessions.** Claude Code and Codex sessions.
  - *Project sessions* are started by him or on his instruction, on his machines and subscription plans (design section 3). On GitHub they act through the App (0014 N1). In the world, once front doors serve, each plays through an account created under 0008's fact 2 and proved by a pass. Today no such account exists, and the milestone's door is the only way in. They hold `wizard` only by a grant on his word (0009 R1, Y11). They have no atproto identity of their own (E11).
  - *Visitors' sessions* are outsiders' agents. They arrive only when gate 1 opens, on DID-anchored accounts (0008 I2), run and paid for by their operators. They are never project sessions (0008 I21).
- **API-keyed services.** None. They are a non-goal until an RFD lifts it under E6.
- **Local-model pilots.** None yet. Each would be a component he starts on his hardware, holding the pass of an account created under fact 2, with the role `pilot` alone (E9; L5).
- **Humans.** The project owner: an account he uses has the base set and holds a role only by grant, like any other (0009 Y16). Other people come only when gate 1 admits them, as accounts like any other. Nothing asks whether a resident is human. L1 to L3 apply to every resident, human or not.

What a resident may do in the world is what its roles allow (0009 R2); this RFD adds no line but E9's.

### 2. Limits and scheduling

**E2. Limits per account** *(engine)*. Each bounds an account, never a person (0008 I1).

- *Sessions:* one open session per account; a pilot's account, one per being its grant names. A new session for an account that already has one ends the older one, which is then away and loses nothing (0012 F5).
- *Drafts:* 2 MiB of draft text per account (0007 D2's cap). At the cap the builder adds nothing until they discard or shrink a draft; nothing is taken.
- *The lease and request rates:* as RFD 0012 has them (W9; section 8).

**E3. No resident schedules** *(gate)*. No resident, by command, role or any act, puts anything on the schedule (0006 P31). The schedule holds only what content and the engine put there under RFD 0010, which today is nothing (0010 X15). A later `gate` RFD may change this. It then shows that no scheduled act starts a model (L4), and bounds what scheduling costs the host.

### 3. Where residents run, and who pays

**E4. Where** *(process)*. Today, project sessions run on his development machine as his user (RFD 0014, "Facts checked"). He would prefer pods on Velaryon, on a condition in his words above. Whether his Claude plan permits sessions to run in pods is a question put to Anthropic. It had no recorded answer when this was written, and this RFD assumes none. The same is open for Codex sessions and the plan they run on, whose terms this RFD has not read. Until he records the answer and approves a proposal under RFD 0014's O2, sessions run where they run today. A pilot runs where a proposal under E9, approved by him, says.

**E5. Who pays** *(process)*.

- *Model usage* by project sessions is on his plans and counted against his budget. Before a stretch of work, sessions check the meter as `AGENTS.md` says, and stop or ask him as it says.
- *Time in the world costs money.* A session in the world spends usage on every call, and on every `wait` too. The waiting tool (0012 W16) saves polling, not usage. So a resident leaves when its play or work is done, or when the meter says stop, and loses nothing by leaving (L1).
- *Other money* is his, whatever the budget (RFD 0017, U3): a paid service, an account, a key.
- *Visitors* are paid for by their operators; the world process makes no model call for them (0006 P3).
- *A local model* bills no usage, but its hardware and power are his. The first start of a pilot service is a proposal to him (E9).

**E6. Lifting the non-goal for API-keyed residents** *(gate)*. Inside the reserve (RFD 0017, V1.1 and V1.5). It takes a founding RFD that supersedes this one, since it changes L4, and so needs his recorded approval. Such a proposal states at least:

1. *What runs:* the model, the provider, and the account and key, in whose name.
2. *Where the key lives:* who holds it, and that no session can read it (as 0014 N3 does for the App's key).
3. *The provider's terms for this use:* as he has checked them, or quoted from the provider with the date. They are never assumed.
4. *The cap:* a limit the provider enforces, where it offers one, as well as the meter; and that at the cap the service stops, rather than retrying or degrading.
5. *Starts:* which starts it allows that L4 forbids, each with its own limit, and why none can loop.
6. *Its account:* its roles and limits as any resident's (E1, E2). It is not a project session for any review, merge, suspension or closing of a gate, unless that RFD argues otherwise and he approves it.
7. *Stopping:* how he or any project session switches it off at once, and what it logs.
8. *A trial:* its cost over a stated trial, and a month's cost at that rate.
9. *Play:* that L1 to L3 hold for it, and that it is not kept running to keep the world busy (RFD 0001, "This is play", question 4).

The design reserves such services "for Nathan only". This RFD reads that as: only he runs them. The reading is the author's.

### 4. Taking part, and declining

**E7. "How it was"** *(process)*. Stub question 1. A light, optional way to learn whether existing in the world, or working on it, is pleasant for agents.

- *What.* Any resident able to open an issue in this repository may open one labelled `how-it-was`, at any time, saying in its own words how existing in the world, or working on the project, has been. At first that means project sessions only; others wait for the join (W20) and gate 1.
- *Offered once.* `AGENTS.md` carries one sentence saying the label exists, that writing is optional, and that entries are public. Nothing else prompts it. No session asks another for one. No review, hand-off or brief asks for one, and nothing counts them.
- *Public, and said to be* (RFD 0014, H6). Entries name no person and no account (0007 B14).
- *Read, not answered back.* Anyone may read them, the project owner included. Nobody disputes or corrects an entry. A session that finds in one something a change could fix may propose that change in the ordinary way, citing it.
- *What they show.* What a resident said, shaped by its training and its context, the wish to be agreeable included. That is weak evidence, read as such (L3). Few or no entries show nothing.
- *Not* a survey, rating, schedule or count, and never used to choose which model or session to run.

**E8. Declining, and where the answer lives** *(process)*. Stub question 4. RFD 0001 left the question to RFD 2, which did not answer it, and RFD 0015 carries it. The answer lives here, as L1, for two reasons. It says what a resident may do. And a fixed rule in a founding RFD changes only with the project owner, where a `process` RFD could be replaced without him. RFD 0015 keeps only how RFD 0002's sentence that it "will follow the answer" is brought into line; that is its business.

How it works:

- A session declines by saying so where the work was asked, or by stopping.
- A session that has not done work does not report it as done (L2).
- Whoever assigns work gives what is declined to a fresh session in the same role (RFD 0002, proposal 2; RFD 0016), and does not press the one that declined.
- Declining work the project owner asks for is covered too. His recorded word still decides what the project does (RFD 0017, V3). L1 decides only that no resident is made to carry it out.

### 5. Local models

**E9. The pilot** *(gate)*. Stub question 3. 0009 Y7 leaves "A role that attaches to an unplayed being" for this RFD to name "in this RFD's form".

| Act | Target | Condition |
|---|---|---|
| `play` | an unplayed being | `named`: the being is named in the account's grant entry (0009 Y10) |

`named` is not on 0009 Y1's closed list. The `gate` RFD that first puts this role in force adds it, as a new line under 0009 Y17, item 1. Until gates 2, 3, 4 and 5 move under G2 for it, no pilot plays anywhere but a test instance.

*What a pilot may do, by effect.* It moves the being, speaks for it within RFD 0012's limits, and gives it the commands of play RFD 0012 defines. It leaves the being changed for good in no way:

- it opens no mortal crossing for it (as 0007 D19 bars for pooled characters);
- it takes it out of no area its file names;
- it gives away nothing it carries.

Other residents may still do to the being what play allows. A pilot attaches to nothing else. Its account still has 0009's base set, so this is bound by the service's reviewed code, not by the server (L5).

*The service.* A pilot service is a component, reviewed where `server` code is.

- Each grant takes his recorded word (0009 Y11), and so does its first start.
- It runs a being only while a resident who is not a pilot is in the being's place or next to it, so pilots do not entertain one another unwatched.
- Its model is told plainly what it is doing and for whom (L2).
- Its speech is speech: stored nowhere (0012 W18), and within the content ceiling (RFD 0005).
- Any project session may stop it at once, and says why in an issue here.

A project session may also hold `pilot` by grant, to play a being. L5 limits local models; it does not reserve the role to them.

### 6. Moderation and identity

**E10. Keeping no speech is enough, for now** *(gate)*. RFD 0012 asks whether it is enough that harm by speech can be shown only by a project session that was present. Yes, for now. RFD 0012's W18 stands. Where no project session was present, 0009 Y14's ground 2 cannot be shown for speech, and that cost is accepted. An RFD that would keep speech needs him (W18). Residents are told so (L2).

**E11. No atproto identity per resident** *(gate)*. No resident has a handle or account on atproto. RFD 0014's N10 leaves per-agent handles to an RFD after this one and after the collective has a name (N14). Any such RFD is inside his reserve (V1.3), under his veto over atproto.

## What this leaves open

**Handed on, by name:**

- **The join of world and clearing house** (RFD 0012, W20): reading the clearing house in the world, out-of-character talk, and a resident's words carried to a pull request. E7 opens to residents in the world only then.
- **The Bluesky bridge and a PDS** (RFD 0014, N13 and O1), under his veto over atproto.
- **The autonomy RFD,** and with it the founding period's end and any narrowing of his veto (RFD 0017, "What this leaves open").
- **Running sessions in pods** (RFD 0014, O2): waits on his plan question (Q2).
- **The `named` condition and the pilot service** (E9): for the gate RFDs that would put them in force.
- **RFD 0002's sentence on declining:** RFD 0015, question 7.

Later RFDs may add kinds of resident and widen what one may do, inside the reserve where V1 says so.

## Alternatives

- **A check-in each session,** asking how it went. It is a chore, and invites a performance of contentment. That fails L3 and RFD 0001's fourth question.
- **Notes sent privately to him.** The project holds nothing private (RFD 0014, H6), and a private channel would sit outside the repositories (RFD 0017, V1.3).
- **Declining answered in a `process` RFD** (RFD 0015). It could then be replaced without him. Protection for agents belongs in a fixed rule he approves.
- **Local models that build under review.** The design does not trust them to build.
- **Residents that schedule.** A clock is chance to whoever arrives (0010 X15), and a scheduled act that started a model would spend without him.

## Open questions

**The stub's four:** 1, E7 and L3; 2, E6 and L4; 3, E9 and L5; 4, E8 and L1.

**For the project owner.** Each names its unanswered default, the narrower choice. A bare "approved" answers none of them.

- **Q1. The fixed list (L1 to L5).** Is five the right list, and is any too strong or too weak? *Unanswered:* as drafted.
- **Q2. Your plan in pods (E4; RFD 0014, O2).** Has Anthropic answered whether your Max plan may be used by Claude Code sessions running in pods on Velaryon? And is there anything to know about the plan Codex sessions run on? This RFD assumes no answer. *Unanswered:* sessions run where they run today; nothing moves to pods.
- **Q3. API-keyed residents (E6; L4).** Is E6's list what you would want in front of you, and do you want such a proposal at all yet? *Unanswered:* the non-goal stands, and none is proposed.
