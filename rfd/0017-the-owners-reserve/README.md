+++
number = 17
title = "The owner's reserve"
state = "discussion"
kind = "gate"
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-06-owners-reserve-author" },
]

[[reviews]]
role = "dissenter"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-06-owners-reserve-dissenter" }
verdict = "approve"
date = "2026-12-06"

[[reviews]]
role = "generalist"
verdict = "approve"
date = "2026-12-06"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-06-owners-reserve-generalist" }

[human_approval]
by = "ndouglas"
where = "Pull request #53, comment 'Approved.' from the ndouglas account at 2026-12-06T15:19:30Z (https://github.com/downdelving/rfd/pull/53#issuecomment-7459752101), confirmed by the project owner in the working session with 'Commented.'. Text approved as at commit 6690bdf. Recorded in docs/2026-12-04-owner-record.md, 'Approval of RFD 0017'."
date = "2026-12-06"
+++

# The owner's reserve

## Decision

**In short, for the project owner:**

1. Your reserve is written down (V1): money, your job, your public standing (all of atproto and the PDS), ethics and harm, legal matters, and the rules that guard them.
2. An RFD of any kind that touches it needs your approval; founding and gate RFDs still always do.
3. Your veto over every RFD stays exactly as RFD 0002 has it. Nothing here narrows it, and the founding period does not end here.
4. Your code-owner review keeps the checker, workflow, approval and identity registries, records of your words and `AGENTS.md`; by your answer to U1, it drops `/court/` and the door, role and gate registries.
5. You can approve on GitHub, as you asked.

**This RFD changes nothing in RFD 0002, opens no gate, adds no back door and changes no file outside its own directory.** If accepted, it fixes six things (V1 to V6) and adopts the rest as defaults (T1 to T7).

**What it changes, all in RFD 0014,** each by name, as a change made by this RFD; 0014's text is not edited:

- *N5* is replaced by T5, on 0014's own handoff: its O3 ("until the autonomy RFD narrows it") and its "What this leaves open" ("N5's ownership and N6's approvals file, so that narrowing is an edit of `CODEOWNERS` and the registry under his review"). So his code-owner review, which 0014 added to grants under 0009 Y11 and door entries under 0011 Z3, is withdrawn by his answer to U1; both still take his recorded words, quoted verbatim.
- *N6* is widened: "where the registry marks the kind for approval" reads "where the RFD needs his approval under T2", and the kind and marking are matched by RFD number.
- *O3*: his answer was put to him again as U1, which he has answered; T5 follows that answer, keeping the tooling.

N7 is unchanged: founding RFDs still need him, so its item 3 stands. RFD 0014's H1 to H6, RFD 0008's G1 to G6, and every other fixed rule of an accepted RFD are untouched; where one asks for his word (0008 G2, G5, G6; 0009 R1, R3; 0011 K1, K5), it still does.

**What it hands on, by name.** Narrowing his veto outside the reserve, and dropping approval from founding RFDs that fall outside it, change the meaning of committed RFD 0002 ("The owner can veto any RFD at any time"; "The founding RFDs need the owner's explicit approval"; proposal 8). Both go to the founding RFD that supersedes RFD 0002, at the latest when he declares the founding period over. Whether he then wants no veto outside the reserve, or an objection that waits for his answer, is for that RFD to put to him. Almost every founding or gate RFD is inside the reserve anyway (the vision, governance, opening to outsiders), so his wish that approval be needed "only for things inside my reserve" is already nearly true.

**Kind.** `gate`. T5 narrows N5, a *(gate)* default that states a safeguard, his review; so RFD 0008's I16 answers question 6 yes, and the "yes to 6 only" path applies: a `gate` RFD, escalated, needing his approval, without G2's exercise, adversarial review or way back, since no fact moves. It replaces N5 and N6 as RFD 0008's rule for kinds asks: of their kind, naming them here. No fact of RFD 0008 changes.

Sources: the [owner record](../../docs/2026-12-04-owner-record.md), RFDs 0001, 0002, 0008, 0009, 0011, 0014, 0015 and 0016, `court/`, `rfd-check`'s source and [`registry/ratification.toml`](../../registry/ratification.toml), read on 2026-12-06.

## How to read this

**Settled** marks what an accepted RFD or the project owner's recorded words fix. Each quotation of him is exact, with its section of the owner record and date; nothing else here is his.

**Settled, and not decided again:**

- "Autonomy, a budget, the PDS and the domain, and the scope of his veto", 2026-12-06: "I would like to start migrating in the direction of this being a more autonomous system. I think, in other words, that we're going to soon be out of the initial "founding" period, and my veto should cease to be a thing soon."
- Same section, later: "I would view the PDS and atproto as a potential resource that is available for use by the collective. Since any activities there would reflect back on me, I would like to reserve a veto in that subject area. Which connects with what we were discussing about the veto - perhaps I'll always retain a veto, but the scopes to which that veto applies will narrow. Don't spend me into the poor house, don't get me fired, don't get me shunned by the internet, don't get me remembered as a traitor to humanity for prompting the invention of the Torment Nexus, etc."
- Same reply: "We might need post-quantum cryptography for anything bordering on sensitive, and I'd prefer to avoid taking personal responsibility for sensitive information."
- The budget, same section: "But let's say we start at $1000 and see how far that takes us. I expect to need to raise that limit, so let's operate with that idea in mind." Also "I'd be careful what we hardcode and where". That it is a standing total from 2026-12-06 at API prices is the controller's reading, which he may correct.
- "Approval of RFD 0014, and answers", 2026-12-06. O3: "No, that's not really worth my time IMHO. I'm already just skimming, TBH." O4: "From this point, I believe I would only like to approve processes that could receive my veto." O5: "Yeah, we can skip that for now, but approval via DM would be good eventually."
- "What he meant on RFD 0014's O4", 2026-12-06: "04: Yes, my approval should be needed only for things inside my reserve. And I can approve those on GitHub; having a record there is less ambiguous."
- Second set of answers, 2026-12-04: on the founding period, "We should end the founding period explicitly, IMHO, at a later date. I'll know it when I see it."; on the veto, "I'll just comment on the PR or something that I veto it." That the declaration is quoted in an RFD needing his approval is RFD 0002's labelled proposal, which he approved, not his words.

**What his words do not settle.** He wrote no list. V1's headings are this RFD's reading of the words above; "stopping the project" is from the controller's reply, not his words. "My veto should cease to be a thing soon" came first; "perhaps I'll always retain a veto" came later and is hedged. This RFD narrows his veto nowhere, and records no ruling of his beyond his words.

Terms. **The reserve** is what V1 lists. **Inside** means inside the reserve by effect. **Marked** is T1's. **His recorded word** is as RFD 0002 has it: his own words, in a session or on GitHub, recorded by quotation, never on inference, silence or an agent's say-so. **Lines** are RFD 0014 N6's entries in `registry/approvals.toml`.

### The fixed ground

Only these six are fixed. Changing one takes a superseding RFD of kind `gate` or `founding`, inside the reserve.

- **V1. The reserve, by effect.** Anything the project does, says or changes is inside if it could have one of these effects, wherever it happens, the project's own repositories included, whoever does it and however it is split:
  1. *Money:* spending beyond the budget he sets, or committing his money to anything (a purchase, a subscription, a paid account or service, a contract).
  2. *His livelihood:* touching his employer, his work or his colleagues, or using their name, resources or confidential material.
  3. *His public standing:* anything that could bring him public discredit. Always inside: all of atproto and the PDS, the domain `downdelving.net`, any post, message or account outside the project's repositories, and any publication of a real person's details.
  4. *Ethics and harm:* no part of the project makes AI more dangerous, deceptive or manipulative, or harms a real person. Anything that could have either effect outside the fiction is inside. RFD 0014's H6 stands: no cryptanalysis, and no security tooling beyond the project's own needs.
  5. *Legal:* licensing and the contribution terms; the accounts and the domain in his name, the `downdelving` organisation included; sensitive or personal data, which the project does not hold (H6); anything that could expose him to a legal claim.
  6. *The guard:* RFD 0001 (the vision); RFD 0002's rules on his veto, his approval, the founding period and its proposal 4 list; this RFD; RFD 0014's H1 and H4; the approval rule and marking (T1 to T4), the paths his review keeps (T5), and the escalation list wherever sessions read it, `AGENTS.md` included; stopping the project, or deleting or transferring its repositories, organisation or domain.

  Doing again what an RFD he approved, or his recorded word, already allows is not new and does not come back to him.

- **V2. Doubt means inside.** Whether something is inside is judged by effect, first by whoever proposes it and then by every reviewer and any project session that sees it. If any of them doubts, it is inside and escalated. Only his recorded word places a doubted matter outside.
- **V3. Inside, only his word.** Nothing new inside the reserve is done except as his recorded word or an RFD he approved allows. An RFD inside it is accepted only with his recorded approval. Inside the reserve, silence is never consent, during the founding period or after it.
- **V4. His veto stays.** His veto over any RFD stands as RFD 0002 has it, and nothing here narrows it. Over the reserve it stays for as long as he does not narrow it himself, in his own recorded words, on GitHub or in a session, carried into an RFD he approves. A veto is his word only: no session vetoes for him, and RFD 0014's H4 stands.
- **V5. The guard needs him.** No change narrows the reserve, unmarks an RFD, removes a path from T5's owned list or otherwise weakens the guard without his recorded approval. An RFD that supersedes one needing his approval needs it too. A change split to avoid this is judged whole.
- **V6. The founding period does not end here.** This RFD reads none of his words as its end. Under RFD 0002 it ends only on his explicit declaration, quoted in an RFD that records his approval.

### Everything else is a default

**T1 to T7 are Proposals: defaults** that govern provisionally once this RFD is accepted. Each is marked *(process)* or *(gate)*. None is built. Whatever the mark, a replacement inside the reserve needs him (V3, V5), and one that records his answer changes only with him.

## Proposal

### 1. Marking an RFD

**T1. The `reserve` field** *(gate)*. An RFD's front matter may carry `reserve = true` or `false`.

- RFDs of kind `founding` or `gate` always count as marked. This is written into `rfd-check`, not read from the registry, and `reserve = false` on one is an error.
- An RFD of any other kind that is new on the branch must state the field; the check fails if it is absent. The template carries `reserve = true`. An existing one without the field reads as unmarked, so RFD 0016 and the other accepted `process` RFDs stay as they are.
- An author who writes `false` says why in the Decision, against each heading of V1. Every reviewer checks the marking as it checks the kind (RFD 0002, proposal 6), and the dissenter argues that it is inside. A reviewer in doubt objects, and V2 applies.
- Marking only widens: a marked `process`, `engine` or `canon` RFD needs his approval, which the registry alone would not ask. This adds to his oversight and changes no meaning of RFD 0002: a marked RFD is an escalated one, recorded in its front matter, and an escalated pull request does not merge until he answers (proposal 5). V3 says what the answer must be.

### 2. What the check enforces

**T2. Approval follows kind or marking** *(gate)*. An RFD needs his approval if the registry marks its kind for approval, or it is marked. Then:

1. *Matched by number.* Base and head are compared RFD by RFD by number, whatever the directory is called, as `rfd-check` already reads them; renaming a directory changes nothing.
2. *Stricter of base and head,* for kind and marking alike, as RFD 0014's N6 does for kind.
3. *Unmarking needs him.* A pull request that, for an RFD present on the base in any state, changes `reserve` from `true` to `false` or removes a `reserve = true` present on the base (a removal counts as unmarking), or changes its kind so that it no longer needs approval, adds a line naming the RFD and the commit. The approvals file is owned (T5), so GitHub waits for his review.
4. *Leaving needs him.* So does any pull request that moves a marked RFD, in any state, to `abandoned` or `superseded`, or sets its `superseded_by`, or that changes the file of a marked RFD whose base state is `accepted` or `committed`, except the `state` move from `accepted` to `committed` alone. Deleting an RFD already fails the check.
5. *Supersession.* An RFD whose `supersedes` names one needing approval must need it too. This closes a lighter kind superseding a heavier one (RFD 0015, question 1) for every RFD needing him.
6. *Approval recorded.* An RFD needing approval moves to `accepted` only with `[human_approval]` recorded and, once N6 is in force, its line.

**T3. What rests on review** *(process)*.

- Whether a new non-founding, non-gate RFD marked `false` is really outside. No machine judges an effect; two reviewers and V2 are the defence.
- **Rebirth.** A new RFD that takes up the matter of a marked RFD, abandoned or not, is marked. Reviewers check new `false` RFDs against marked ones, `idea` stubs such as RFD 0013 included; the check cannot.
- Pull requests in `server` and `world`. Their reviewers ask, beside RFD 0008's I16, whether the change is inside, and escalate if so or in doubt.
- Acts that are not pull requests: spending, posting, registering an account, writing to someone. The session about to act asks V1 first; if inside and not already allowed, it escalates in a pull request comment or an issue here addressed to him, and waits (V3).

**T4. The order** *(process)*. Nothing relaxes before the check enforces what replaces it.

1. `rfd-check` learns T1 and T2, with tests, in a pull request on owned paths. The registry is not edited; founding and gate need him by code as well as by registry.
2. RFD 0014's N5 and N6 are built in T5's and T2's form, in the same pull request or after it, never before.
3. `AGENTS.md` and the template are corrected, by a pull request he reviews while `AGENTS.md` is owned.

Until step 1 merges, the registry on `main` governs as today, and reviewers treat a marked RFD as escalated.

### 3. His code-owner review

**T5. On `rfd`** *(gate)*. Replaces N5's list. `CODEOWNERS` names him for `*`, so a new path is owned by default, and then leaves without owner only:

- each RFD's `README.md` (`/rfd/*/README.md`) and `/hearings/`, as N5 already releases them: text that nothing executes, the former read by the check as data and held by T2. Every other file under `/rfd/` stays owned, such as RFD 0008's `terms-1.md`, the contribution terms in force, because the check reads only `README.md` and could not enforce T2 on them; GitHub can;
- `/template/`: the check requires the field T1 needs whatever the template says;
- by his answer to U1: `/court/`; `registry/back-doors.toml` (RFD 0011); and, once they exist, `registry/roles.toml` (RFD 0009, Y10) and `registry/gates.toml` (RFD 0008, I18). Today `registry/` holds only `back-doors.toml` and `ratification.toml`.

He stays owner of everything else:

- what decides what the check runs: `.github/` (the workflow and `CODEOWNERS`, which GitHub reads from the base branch), `tools/`, `Cargo.toml`, `Cargo.lock`, `.cargo/` and `rust-toolchain*`;
- the rest of `registry/`: `approvals.toml` and `ratification.toml` are the approval mechanism; `identity.toml` names his DID (atproto, V1.3); any other new registry file is owned by default;
- `/docs/` whole, so that any record of his words is owned by where it lives, not by its filename;
- `AGENTS.md` and `CLAUDE.md`, which every session and reviewer follows;
- the root `README.md`, which states the licences (V1.5).

**Why nothing unowned can switch off his review of the rest.** `CODEOWNERS` is read from the base branch and is owned. The check runs from the pull request's tree, but all it runs is owned, and the required check is pinned to GitHub Actions, where the App cannot set statuses (RFD 0014, N1). It reads unowned text only as data, RFD front matter and the back-door registry; any lowering in front matter fails T2 without an owned line, and no registry it reads decides approval. Files beside an RFD's `README.md` are owned, since no check reads them. **Residual risk:** a new RFD wrongly marked `false` and missed by both reviewers (T3). A door, grant or gate entry merged without him, on a forged or misread quotation: RFD 0011 Z3 and RFD 0009 Y11 still require his verbatim words, checked by a fresh session against the owned owner record or his own GitHub comment, and a gate entry moves only with a gate RFD's acceptance, which needs his line (T2). `/court/` scripts run on his machine unreviewed by him; they decide hearings, not the reserve, and run only as RFD 0016 says. And until RFD 0014's switch (N7), any session can act as him on GitHub, so all of this holds by honesty, as today.

**T6. On `server` and `world`** *(gate)*. As N5: `CODEOWNERS`, `.github/`, the root Cargo and toolchain files and the deployment files stay his.

**T7. Recording the founding period's end** *(process)*. As RFD 0002 proposes: an agent quotes his declaration whole, with where and when, in an RFD that records the end and needs his approval. The owner record carries his words first, by its own reviewed pull request. That RFD is marked, as it changes when silence counts. Words that look forward ("we're going to soon be out") are not a declaration.

## What this leaves open

**Handed on, by name:**

- **To the founding RFD that supersedes RFD 0002,** at the latest with his declaration: narrowing his veto outside the reserve (none, or an objection that waits for him), and dropping approval from founding RFDs outside the reserve, with this RFD's T1, first bullet, and T2 handed to it by number for that purpose. Until then both stand as RFD 0002 has them.
- **The collective's name:** RFD 0014's N14. Its use on atproto, a handle or an App is inside (V1.3).
- **RFD 0013, residents:** unchanged; its question on lifting the no-spending non-goal is inside (money).
- **Running sessions in pods** (RFD 0014, O2): on hold while the use of his plan in pods is checked with Anthropic. Until then `approval-by-convention` stays registered.
- **Approval by Bluesky message:** his "approval via DM would be good eventually" needs H4 superseded by a founding RFD, inside the reserve. Nothing here allows it.

**Also open:** metering the budget; the length of RFD 0002's wait; RFD 0015's other questions. Later RFDs may widen the reserve freely, and narrow it only with him.

## Alternatives

- **Superseding RFD 0002 now,** with the veto and founding approval narrowed. Both reviewers showed partial change of a committed RFD is not allowed; a full restatement is larger than this needs, and his veto stays whole meanwhile. Handed on.
- **A `reserve` kind instead of a field.** Kinds are exclusive; a `process` or `canon` RFD can touch the reserve.
- **Reading founding and gate approval from the registry.** A registry edit could then unmark every founding RFD at once; T1 writes it into the check.
- **Owning only a list of paths,** new paths unowned. A new file that decides what runs would arrive without him.
- **Releasing the tooling too,** as his O3 answer read alone would. It would let an unreviewed change to the check unmark the reserve; he chose to keep it (U1).
- **Ending the founding period here.** He has not declared it (V6).

## Open questions

**For the project owner.** Each names its unanswered default, the narrower option. A bare "approved" answers none of them. An answer before your approval changes the draft; after it, a fixed rule changes only by a superseding RFD.

- **U1. Your code-owner review (T5). Answered.** Put to you, quoting your O3 answer, were four releases: (a) `AGENTS.md` and `CLAUDE.md`; (b) `/court/`; (c) the back-door, role and gate registries; (d) the tooling, which would weaken the guard. The controller suggested "release (b) and (c), keep (a) and (d)". Your reply, whole: "I agree with your suggested resolution." (owner record, "Answer on RFD 0017's U1"). T5 releases (b) and (c) and keeps (a) and (d).
- **U2. The reserve's headings (V1).** They are this RFD's reading of your words. Anything to add or drop? *Unanswered:* as drafted, with doubt meaning inside.
- **U3. Money within the budget (V1.1).** Within the figure you set, may sessions commit money to anything but model usage, such as a paid service? *Unanswered:* no; each goes to you.
