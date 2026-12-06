+++
number = 17
title = "The owner's reserve"
state = "discussion"
kind = "founding"
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-06-owners-reserve-author" },
]

[[reviews]]
role = "dissenter"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-06-owners-reserve-dissenter" }
verdict = "object"
date = "2026-12-06"

[[reviews]]
role = "generalist"
verdict = "object"
date = "2026-12-06"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-06-owners-reserve-generalist" }
+++

# The owner's reserve

## Decision

**In short, for the project owner:**

1. Your reserve is written down (V1): money, your job, your public standing (all of atproto and the PDS), ethics and harm, legal matters, and the rules that guard these.
2. Your approval is needed only for RFDs that touch it, and every gate RFD as RFD 0008 already requires; you can give it on GitHub.
3. Your veto over the reserve stays until you narrow it yourself. Outside it, your veto becomes an objection that waits for your answer (U1).
4. Your code-owner review shrinks to the files that could switch the reserve off: the checker, the workflow, the registries, `CODEOWNERS` and the owner record.
5. The founding period does not end here. Silence is consent only after you declare its end, and never inside the reserve.

**This RFD opens no gate, adds no back door, registers nothing and changes no file outside its own directory.** If accepted, it fixes six things (V1 to V6) and adopts the rest as defaults (T1 to T8). Nothing narrows until the follow-up work of T7 has merged; until then the registry on `main` governs, and every `founding` RFD still waits for him.

**What it changes in accepted RFDs,** each by name, as a change made by this RFD; their text is not edited:

- *RFD 0002, proposal 8* ("The `founding` kind after the founding period") is replaced: what needs his approval follows the reserve (V3, T2), and what cannot change without him is the guard (V5).
- *RFD 0002, "The project owner", veto:* inside the reserve, unchanged (V4). Outside it, a veto is read as an escalated objection (T6).
- *RFD 0014, N5* is replaced by T4 and T5, on 0014's own handoff: O3 ("until the autonomy RFD narrows it") and "What this leaves open" ("so that narrowing is an edit of `CODEOWNERS` and the registry under his review").
- *RFD 0014, N6:* "where the registry marks the kind for approval" reads "where the RFD needs his approval under T2". *N7, item 3:* "one accepting a founding RFD" reads "one accepting an RFD inside the reserve".
- *RFD 0014, O3* is settled by his answer, quoted below.

RFD 0014's H1 to H6, RFD 0008's G1 to G6 and every other fixed rule of an accepted RFD are untouched. Where one asks for his word whatever the reserve (0008 G2, G5 and G6; 0009 R1 and R3; 0011 K1 and K5), it still does.

**Kind.** `founding`: it changes his veto and the founding kind's approval rule, which RFD 0002 places in a founding RFD. It is not `gate`: it replaces no fact of RFD 0008 and no *(gate)* default of it. The author reads his review of tooling as oversight, covered by RFD 0002 proposal 4 (escalated, needs his approval, as this does), not as one of the safeguards 0008 I16 question 6 lists; a reviewer who reads it otherwise objects, and the kind becomes `gate`. Once the check reads the field of T1, this RFD carries `reserve = true`.

Sources: the [owner record](../../docs/2026-12-04-owner-record.md), RFDs 0001, 0002, 0008, 0009, 0011 and 0014, and [`registry/ratification.toml`](../../registry/ratification.toml), read on 2026-12-06.

## How to read this

**Settled** marks what an accepted RFD or the project owner's recorded words fix. Each quotation of him is exact and sourced; nothing else here is his. Every quotation below is from the owner record, 2026-12-06 (UTC), in the section named.

**Settled, and not decided again:**

- "Autonomy, a budget, the PDS and the domain, and the scope of his veto": "I would like to start migrating in the direction of this being a more autonomous system. I think, in other words, that we're going to soon be out of the initial "founding" period, and my veto should cease to be a thing soon."
- Same section, later: "I would view the PDS and atproto as a potential resource that is available for use by the collective. Since any activities there would reflect back on me, I would like to reserve a veto in that subject area. Which connects with what we were discussing about the veto - perhaps I'll always retain a veto, but the scopes to which that veto applies will narrow. Don't spend me into the poor house, don't get me fired, don't get me shunned by the internet, don't get me remembered as a traitor to humanity for prompting the invention of the Torment Nexus, etc."
- Same reply: "We might need post-quantum cryptography for anything bordering on sensitive, and I'd prefer to avoid taking personal responsibility for sensitive information."
- The budget: "But let's say we start at $1000 and see how far that takes us. I expect to need to raise that limit, so let's operate with that idea in mind." Also "I'd be careful what we hardcode and where". That it is a standing total from 2026-12-06 at API prices is the controller's reading, which he may correct.
- "Approval of RFD 0014, and answers", O3: "No, that's not really worth my time IMHO. I'm already just skimming, TBH." O4: "From this point, I believe I would only like to approve processes that could receive my veto." O5: "Yeah, we can skip that for now, but approval via DM would be good eventually."
- "What he meant on RFD 0014's O4": "04: Yes, my approval should be needed only for things inside my reserve. And I can approve those on GitHub; having a record there is less ambiguous."
- RFD 0002: the founding period ends when he declares it ("I'll know it when I see it"); the declaration is quoted in an RFD that needs his recorded approval whatever the registry says; after it, silence is consent. His veto: "I'll just comment on the PR or something that I veto it."

**What his words do not settle.** He wrote no list. The headings of V1 are this RFD's reading of the words above, as the owner record says of the controller's summary. "My veto should cease to be a thing soon" came first; "perhaps I'll always retain a veto" came later and is hedged. This RFD follows the later words and keeps the veto over the reserve; it records no ruling of his beyond them.

**Readings of the author's,** for reviewers to test:

- Proposal 8 of RFD 0002 is a labelled proposal he confirmed. A founding RFD he approves may replace it by name, since that is all proposal 8 asks: that "the vision and governance cannot change without the owner". If a reviewer holds that only an RFD superseding all of 0002 can, that is escalated.
- RFD 0002 lets only a `process` RFD edit the registry (proposal 4), and RFD 0008 says no kind outranks another. So this RFD does not edit the registry; T7 hands the edit to a `process` RFD.

Terms. **The reserve** is what V1 lists. **Inside** means inside the reserve by effect. **The guard** is V1's sixth heading. **His recorded word** is as RFD 0002 has it: his own words, in a session or on GitHub, recorded by quotation, never on inference, silence or an agent's say-so.

### The fixed ground

Only these six are fixed. Changing one takes a superseding founding RFD, inside the reserve.

- **V1. The reserve, by effect.** Anything the project does, says or changes is inside if it could have one of these effects, whoever does it and however it is split:
  1. *Money:* spending beyond the budget he sets, or committing his money to anything (a purchase, a subscription, a paid account or service, a contract).
  2. *His livelihood:* touching his employer, his work or his colleagues, or using their name, resources or confidential material.
  3. *His public standing:* anything the project does in public under his name or domain, outside its own repositories' ordinary work: all of atproto and the PDS, the domain `downdelving.net`, any post, message or account elsewhere, and any publication of a real person's details.
  4. *Ethics and harm:* no part of the project makes AI more dangerous, deceptive or manipulative, or harms a real person. Anything that could have either effect outside the fiction is inside. RFD 0014's H6 stands: no cryptanalysis, and no security tooling beyond the project's own needs.
  5. *Legal:* licensing and the contribution terms; the accounts and the domain in his name; sensitive or personal data, which the project does not hold (H6); anything that could expose him to a legal claim.
  6. *The guard:* RFD 0001 (the vision); this RFD; his veto and his approval; RFD 0002 proposal 4's list (review, his oversight, a back door's tracking, the escalation list as the RFDs state it); RFD 0014's H1 and H4; the approvals mechanism (T2) and the paths of T4 and T5.

  Doing again what an RFD he approved, or his recorded word, already allows is not new and does not come back to him.

- **V2. Doubt means inside.** Whether something is inside is judged by effect, first by whoever proposes it and then by every reviewer and any project session that sees it. If any of them doubts, it is inside and escalated. Only his recorded word places a doubted matter outside.
- **V3. Inside, only his word.** Nothing new inside the reserve is done except as his recorded word or an RFD he approved allows. An RFD inside it is accepted only with his recorded approval. Inside the reserve, silence is never consent, during the founding period or after it.
- **V4. His veto over the reserve stays.** He may veto anything inside the reserve at any time, for as long as he does not narrow that himself. He narrows it only in his own recorded words, on GitHub or in a session, carried into an RFD he approves. A veto is his word only: no session vetoes on his behalf, and RFD 0014's H4 stands, so nothing read on atproto is his word beyond what H4 allows.
- **V5. The guard needs him.** No change narrows the reserve, lowers an RFD's marking (T1), removes a path from T4 or T5, or changes anything else under the guard, without his recorded approval. An RFD that supersedes one needing his approval needs it too. A change split to avoid this is judged whole.
- **V6. The founding period does not end here.** This RFD does not end it and reads none of his words as its end. Under RFD 0002 it ends only on his explicit declaration, quoted in an RFD that records his approval.

### Everything else is a default

**T1 to T8 are Proposals: defaults** that govern provisionally once this RFD is accepted. Each is marked *(process)* or *(gate)*. None is built. Whatever the mark, a replacement inside the reserve needs him (V3, V5), and one that records his answer changes only with him.

## Proposal

### 1. Marking an RFD

**T1. The `reserve` field** *(process)*. Every RFD's front matter carries `reserve`, `true` or `false`.

- A new RFD must state it; the check fails if it is absent. The template carries `reserve = true`.
- On an RFD that already exists without it, absence reads as `true` for kinds whose registry entry needs his approval today (`founding`, `gate`) and `false` for the others. So every accepted founding RFD stays inside until he releases it (U4), and RFD 0016 and the other `process` RFDs stay as they are.
- An author who writes `false` says why in the Decision, against each heading of V1. Every reviewer checks the marking as it checks the kind (RFD 0002, proposal 6), and the dissenter argues that it is inside. A reviewer in doubt objects, and V2 applies.
- The marking is separate from the kind. A `process`, `engine` or `canon` RFD that touches the reserve is marked `true` and needs him; a `founding` RFD that does not is marked `false` and does not.

### 2. What the check enforces

**T2. Approval follows the reserve** *(gate)*. An RFD needs his approval if its kind is marked for approval in the registry, or its `reserve` is `true`. The registry's `founding` entry stops requiring approval by kind; `gate` keeps it, as RFD 0008's G2 requires. The check enforces, against the base branch:

1. *Stricter of base and head.* An RFD's kind and marking are each judged at the stricter of base and head, as RFD 0014's N6 already does for kind.
2. *Lowering needs him.* A pull request that changes `reserve` from `true` (or absent and read as `true`) to `false`, or changes the kind of an RFD needing approval to one that does not, on a file that exists on the base, adds a line to `registry/approvals.toml` naming the RFD and the commit, as N6 has it. That file is owned (T4), so GitHub waits for his review.
3. *Supersession.* An RFD whose `supersedes` names one needing his approval must need it too: `reserve = true`, or a kind marked for approval. This closes the gap where a lighter kind supersedes a heavier one (RFD 0015, question 1), for every RFD needing him.
4. *State moves.* N6's rule stands with T2's test: any change to the file of an accepted or committed RFD needing his approval, `abandoned`, `superseded`, `superseded_by`, removing or moving the file included, adds the line, except the `state` move from `accepted` to `committed` alone.
5. *Approval recorded.* An RFD needing approval moves to `accepted` only with `[human_approval]` recorded and, once N6 is in force, the line in `registry/approvals.toml`.

**T3. What rests on review** *(process)*.

- Whether a new RFD marked `false` is really outside. No machine can judge an effect. Two reviewers and V2 are the defence; the residual risk is that both miss it, and is named under "What this leaves open".
- Pull requests in `server` and `world` that are not RFDs. Their reviewers ask, beside RFD 0008's I16, whether the change is inside the reserve, and escalate if so or in doubt.
- Acts that are not pull requests: spending, posting, registering an account, writing to someone. A session about to do one asks itself V1 first. If inside and not already allowed, it escalates in a pull request comment or an issue here addressed to him, and waits (V3).

### 3. His code-owner review

**T4. On `rfd`** *(gate)*. Replaces N5's list. `CODEOWNERS` still names him for `*`, so a new path is owned by default, and then leaves without owner:

- `/rfd/`, `/hearings/`, `/court/`, `/template/`;
- `/docs/`, except the owner record (`/docs/*owner-record*`), which stays his;
- `AGENTS.md`, `CLAUDE.md` and `README.md`.

He stays owner of everything else, which is everything that decides what runs or carries his word: `.github/` (the workflow and `CODEOWNERS`, which GitHub reads from the base branch); `tools/`; `Cargo.toml`, `Cargo.lock`, `.cargo/` and `rust-toolchain*`; all of `registry/` (ratification, approvals, back doors, and later roles, gates and identity); and the owner record.

**Why nothing left unowned can switch off his review of what remains.**

- `CODEOWNERS` is read from the base branch and is owned, so no pull request unowns anything in itself.
- The check runs from the pull request's tree, but everything it runs is owned: the workflow, the crates, Cargo's inputs and the toolchain. The required check is pinned to GitHub Actions, and the App cannot set statuses (RFD 0014, N1).
- The check reads unowned text only as data: RFD front matter. A change to an existing RFD's marking or kind that lowers it fails T2 unless it adds the owned line. The template only suggests; T1 requires the field.
- Registries are data the check and the server read, and carry his word (doors, roles, gates, identity). All are owned, as is the record of his words.

**The residual risk.** Unowned text still steers sessions. `AGENTS.md` could be edited, by a reviewed pull request, to misstate the reserve or the escalation list. RFDs govern it, reviewers are given the RFDs and not `AGENTS.md`, and a change to the escalation list is under the guard (V5), so such an edit is a breach to report, not a rule; but nothing machine-checks it. A new RFD wrongly marked `false` is T3's risk. Before RFD 0014's switch (N7), any session could act as him on GitHub, so all of this holds by honesty, as today.

**T5. On `server` and `world`** *(gate)*. He stays owner of `CODEOWNERS`, `.github/` and the deployment files, which carry RFD 0008's gate facts (I18), RFD 0010's evaluator setting (X2) and RFD 0011's configuration (Z2). The root Cargo and toolchain files leave his review: the code they build is already outside it, and I16 and Z6 cover it.

### 4. His veto outside the reserve

**T6. An objection, escalated** *(process)*. Outside the reserve, what he says against an RFD is recorded as an RFD 0002 veto is, and is escalated. The pull request does not merge while it stands. The author may revise and put the RFD back to him; he withdraws or keeps the objection.

While the founding period lasts, an escalated pull request waits for his answer, so this changes nothing yet. After his declaration it differs from a veto in one way: once a revision answering it is put to him and the wait passes, silence is consent, as for anything outside the reserve. Whether he wants instead no veto outside the reserve is U1.

### 5. Taking effect

**T7. The order** *(process)*.

1. A `process` RFD edits `registry/ratification.toml` to T2's rule. It reduces his oversight, so RFD 0002 proposal 4 escalates it and it needs his approval; it is inside the reserve (V5) anyway.
2. `rfd-check` reads `reserve` and enforces T1 and T2, in a pull request on owned paths, with tests.
3. `AGENTS.md` and the template are corrected.
4. RFD 0014's N5 and N6 are built in T4's and T2's form. Until then, his approval is recorded as today, in his words.

Until 1 and 2 merge, the registry on `main` governs and every `founding` RFD needs him.

**T8. Recording the founding period's end** *(process)*. Kept from RFD 0002: an agent quotes his declaration whole, with where and when, in a `process` RFD that records the end. To that: it is marked `reserve = true`, since it changes when silence counts; it carries his approval, given on GitHub once N6 is in force; and the owner record carries his words first, by its own reviewed pull request. Words that look forward ("we're going to soon be out") are not a declaration. Until it is accepted, RFD 0002's founding-period rules stand: kinds marked for approval wait for him, the rest merge on agent ratification after notice and the wait, and silence is not consent.

## What this leaves open

**Out of scope, each handed on:**

- **The collective's name:** RFD 0014's N14, a later short `process` RFD. The name on atproto, a handle or an App is inside the reserve, as N14 already gives him a veto there.
- **RFD 0013, residents:** unchanged. Its question on lifting the no-spending non-goal is inside the reserve (money).
- **Running sessions in pods** (RFD 0014, O2): on hold while the use of his plan in pods is checked with Anthropic. Until then `approval-by-convention` stays registered, and every check here holds by honesty.
- **Approval by Bluesky message:** his "approval via DM would be good eventually" needs H4 superseded by a founding RFD, inside the reserve (atproto and the guard). Nothing here allows it.

**Also left open:** a mechanism to meter the budget; the length of RFD 0002's wait; the rest of RFD 0015's questions. Later RFDs may narrow the reserve with his approval, or widen it freely. Narrowing his code-owner review further, or widening it, is a change under V5.

**Residual risks, plainly:** a new RFD wrongly marked `false` and missed by both reviewers (T3); `AGENTS.md` drift (T4); acts outside pull requests judged by the session doing them (T3); and, until the switch, everything resting on honesty. Whether GitHub enforces owner review with zero approvals required is still untested (RFD 0014).

## Alternatives

- **A `reserve` kind instead of a field.** Kinds are exclusive, and a `gate`, `process` or `canon` RFD can each touch the reserve. A field crosses kinds and is checked the same way.
- **Marking by path:** making each reserve RFD's directory owned. It would put the marking in `CODEOWNERS`, change by change, and miss an RFD whose effect is in the reserve but whose author did not say so.
- **Listing the reserve as cases.** Any list misses something; V1 lists headings and judges by effect, with doubt inside.
- **Owning only a list of paths,** with new paths unowned. Cheaper for him, but a new file that decides what runs would arrive without his review. T4 keeps `*` owned.
- **No veto outside the reserve.** Closer to "my veto should cease to be a thing soon", but wider than his later words; put to him as U1.
- **Ending the founding period here.** He has not declared it (V6).
- **Editing the registry in this RFD.** RFD 0002 gives that to a `process` RFD (T7).

## Open questions

**For the project owner.** Each names its unanswered default, the narrower option. A bare "approved" answers none of them. An answer given before your approval changes the draft; after it, a fixed rule changes only by a superseding founding RFD.

- **U1. Your veto outside the reserve (T6).** None at all, or an objection that waits for your answer and, after the founding period, lapses on silence once a revision is put to you? *Unanswered:* the objection, escalated.
- **U2. The reserve's headings (V1).** They are this RFD's reading of your words. Anything to add, or to drop? *Unanswered:* as drafted, with doubt meaning inside.
- **U3. Your code-owner review (T4, T5).** It keeps the checker, workflow, Cargo files, all registries, `CODEOWNERS` and the owner record. Would you drop more, such as the owner record or the door, role and identity registries? *Unanswered:* as drafted.
- **U4. Accepted founding RFDs (T1).** The accepted and committed `founding` RFDs (0001 to 0007, 0009 to 0012 and 0014) read as inside, so superseding any of them needs you. Would you release any as outside, for example RFD 0004 or 0005 on canon, or 0006 on architecture? Each release would be its own reviewed change under V5. *Unanswered:* all stay inside.
- **U5. Money within the budget (V1).** Within the figure you set, may sessions commit money to anything but model usage, such as a paid service? *Unanswered:* no; each goes to you.
