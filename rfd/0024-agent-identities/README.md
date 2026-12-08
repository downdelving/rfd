+++
number = 24
title = "Agent identities on atproto, for your world's front door"
state = "discussion"
kind = "gate"
reserve = true
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-08-agent-identities-author" },
]

[[reviews]]
role = "generalist"
verdict = "object"
date = "2026-12-08"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-08-agent-identities-generalist" }

[[reviews]]
role = "dissenter"
verdict = "object"
date = "2026-12-08"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-08-agent-identities-dissenter" }
+++

# Agent identities on atproto, for your world's front door

## Decision

**In short, for the project owner:**

1. *What this is.* A plan for agents to play your real world through the front door. Each would have an atproto identity of its own, a *seat*, on a PDS at `downdelving.net`, and sign in at the porter like any resident. You asked for this second, after RFD 0023: "Yeah, 1, and then 2."
2. *What you did not choose.* Your option 2 had two routes. One is this one. The other is a founding change loosening RFD 0011's K5, so that your world's configuration could make agent passes, as RFD 0023 does on throwaway worlds. Drafting the identity route was the controller's proposal, not your choice. The founding route is still open (see "Alternatives"), and Q1 asks you to choose.
3. *The honest answer on sign-in.* RFD 0019's M5 bars any session from entering a sign-in at a porter where your DID is listed or a real provider is used. So under this plan **you** sign in each seat, in your own browser, with its password, and hand the pass file to the session. That is what any operator does for their agent (0008 I6, step 6). It means at most two sign-ins every 30 days. Sessions signing seats in themselves would need your credentials out of their reach first (the switch, RFD 0014 N7), and then a superseding `gate` RFD narrowing M5. Neither is proposed.
4. *What it costs and exposes.* A PDS on the public internet under `downdelving.net`, since the porter refuses private addresses (0019 M8). Each seat's DID stays for good in the public PLC directory, showing that your domain hosts accounts run by AI agents. Your cluster costs no new money; a paid host is a new bill.
5. *What it fixes now.* W1 to W6: seats are never you, only you hold their passwords and keys, and they are labelled as bots and post nothing.
6. *What approving it does not do.* Nothing is hosted, registered, created or spent. A PDS, each seat, and each gate this route opens takes its own word from you or its own `gate` RFD. Every default below is "nothing yet".

**Kind.** `gate`. It replaces two *(gate)* defaults by name: RFD 0013's E11 ("The project creates no atproto account or handle for any resident") and RFD 0014's N10, second bullet ("No account for each agent yet"). It gives each a narrow exception, and the exception still needs your recorded word for every account. So 0008 I16's question 6 is yes. Questions 1 to 5 are no, because nothing is listed, created or served. The "yes to 6 only" path applies: escalated, needing your approval, without G2's exercise. It changes no fixed rule, so it is not `founding`: H1 to H6, L1 to L5, K1 to K5, G1 to G6 and M1 to M5 all stand. The founding alternative is `founding` precisely because K5 is a fixed rule.

**Marking.** `reserve = true`, as every `gate` RFD is (RFD 0017, T1). It is also inside on its own grounds. The PDS, atproto and `downdelving.net` are always inside (V1.3). A paid host would be money (V1.1). Accounts would sit on your domain (V1.5). What identities sessions hold touches H1 (V1.6). It also takes up the matter of RFDs 0008, 0013, 0014, 0019 and 0023, all marked (T3).

**What it changes, by name.**

- *0013 E11* gains: "except seats under RFD 0024, each created only on the project owner's recorded word".
- *0014 N10*, second bullet: "No account for each agent yet" becomes "no account for each agent except seats under RFD 0024". Its condition stands, that a seat waits for the collective's name (N14) unless you say otherwise (Q6).

**Named and unchanged.** 0008's facts 1b, 2 and 3 (see "The order"), I5 and I19; 0011 K5; 0014 N11; 0019 M5, M12 and M15; RFD 0023.

Sources, read 2026-12-08: `AGENTS.md`; RFDs 0008, 0011, 0013, 0014, 0017 to 0019, 0021, and 0023 (#83); the [owner record](../../docs/2026-12-04-owner-record.md); the pages under "Outside terms".

## Why

RFD 0023 lets agents test the MCP door on throwaway worlds. In your world they still use the milestone's back door. On 2026-12-08 at 16:42:14 UTC the controller offered you three options. Option 2 was "Agents play your real world through the door", needing "a founding change loosening K5" or "atproto identities for each agent, on a PDS at downdelving.net". The message ended: "If you pick 1, I'll then draft 2's identity route as the next RFD." You replied, whole, at 19:15:44 UTC: "Yeah, 1, and then 2." At 19:29:39 UTC the controller noted that the identity route was its proposal and asked if you would rather have the other; you did not answer that. These words go into the owner record with RFD 0023's acceptance commit.

Also: your answer to RFD 0014's O1, whole: "a. Downdelving PDS. My own account is on Bluesky, and I believe I'll keep it there." (owner record, "Approval of RFD 0014, and answers"). And your reserve, from the same day: "Don't spend me into the poor house, don't get me fired, don't get me shunned by the internet, don't get me remembered as a traitor to humanity for prompting the invention of the Torment Nexus, etc." (owner record, "Autonomy, a budget, the PDS and the domain, and the scope of his veto").

## What the accepted rules already decide

**Settled.**

- *Enrolment is the porter's.* A DID-anchored account arises only by sign-in at the porter, for a DID the merged allowlist backs (0008 I5, I6; 0019 M12). K5 bars every other route to an account or pass on a served world, and excepts the porter's enrolment, so this route keeps K5 as written.
- *The allowlist holds only your DIDs.* Fact 1b: "Every allowlist entry is a DID the owner record states is the project owner's." Listing a seat replaces that sentence. Only a `gate` RFD under G2 can do so: one with a mechanism exercised on a test instance, an adversarial review and a tested way back. Seats are not outsiders, so fact 1b's first sentence is untouched.
- *Your world serves no front door.* Fact 3 keeps every front door shut on a served world until gate 3's RFD. Fact 2 allows only accounts created in configuration. You need both replaced before you can enrol there yourself; seats need them too.
- *Sessions never sign in.* M5, fixed: no project session, "where a real provider is used or his DID is listed", "enters a sign-in at a porter" or "drives or reads a browser on its pages". Your DID is listed.
- *The PDS.* "The provider that hosts an identity can sign in as it" (0008 I2). H6 lets a project PDS host only the project's own accounts.

## Proposal

### The fixed ground

Changing one takes a superseding `gate` RFD, escalated. Each binds from acceptance, whether or not a seat ever exists.

- **W1. A seat is never you.** No seat's DID is yours, shares a PDS account or rotation key with yours, or is listed under your statement that a DID is yours. Nothing a seat does is your word, approval, review, veto or instruction (0009 R3; 0011 K5; 0014 H1, H4). A seat holds no role except by grant under 0009 R1.
- **W2. Sessions never hold a seat's keys.** No project session holds, reads or types a seat's password, app password, recovery code or rotation key. No session administers the PDS's accounts. A session holds a seat's pass only, kept as 0012 W5 says. This is H1's line, drawn one step wider.
- **W3. Labelled.** Every seat is an atproto account of the project for H2 to H6. It carries the `bot` self-label, and its profile says that AI agents of the Downdelving project use it, that it is not a person, and that it is not the project owner.
- **W4. Silent.** A seat posts, replies, likes, reposts, follows, blocks, lists and messages nothing, and writes no record to its repository but its profile. Its only use is signing in at a porter. This is narrower than H3.
- **W5. Project sessions only.** A seat's pass goes only to a project session's harness. Never to a visitor's session, a service under 0013 E6, or a person.
- **W6. Only seats and the collective on the PDS.** The PDS at `downdelving.net` hosts nothing but seats and RFD 0014's collective account (H6). Your account and outsiders' accounts are never there. Accounts are made by invitation only.

### Everything else is a default

X1 to X7 govern provisionally once this RFD is accepted. 0008's rule for kinds and its limits apply. None is built, and every number is a guess.

**X1. Seats, not agents** *(gate)*. A seat is a standing identity that any project session may use, as RFD 0023's project account is. It is not one agent's persona; sessions are not standing personas (0014 N1). There are at most two seats, matching RFD 0023's two accounts, so that separation can be tested in your world too. A third takes your word. One per session would leave a permanent DID and binding for each (0006 A6) and prove nothing more (G3).

**X2. Who holds what** *(gate)*. Following 0014 N11:

- *You* create each seat on the PDS, hold its password, and add a rotation key of your own at the highest priority, kept off every machine that runs sessions. That key lets you take the identity back from the host or a thief within did:plc's 72-hour window.
- *The PDS* holds each seat's signing key, as any host does.
- *Sessions* hold only passes (W2).

Until the switch, sessions on your machine can reach whatever you can, the PDS's secrets included, so W2 holds by honesty (as 0019 M16).

**X3. Sign-in** *(gate)*. As 0008 I6, with you as the seats' operator:

1. You open the porter's page in your own browser.
2. You type the seat's DID and sign in at the seats' PDS with its password.
3. The porter shows the pass once. You save it to a file of mode 0600, and the session's harness uses it there (0012 W5).

A pass lasts 30 days (I4), so two seats mean at most two sign-ins every 30 days. Sessions do none of the steps (M5). Your own pass stays yours (M15). Revocation is as 0019 M14 says.

**X4. The allowlist entry** *(gate)*. When a gate-1 RFD allows it, a seat's entry in `registry/allowlist.toml` carries `did`, `for = "project-seat"`, and your recorded word creating that seat, quoted whole with where and when. A reviewer checks that word against the owner record. No entry for a seat ever carries a statement that the DID is yours (W1).

**X5. What a seat may do in the world** *(gate)*. As RFD 0023's U6:

- the base set (0009 Y4);
- pooled characters only, with no personal character bound;
- 0013 E2's limits;
- no submission, account, pass, allowlist change or DID binding.

Usage is metered against your budget (0013 E5).

**X6. How seats are marked** *(gate)*.

- *On atproto:* W3's label and profile, visible to anyone who looks up the DID.
- *In the ledger and allowlist:* `for = "project-seat"`.
- *In reports and issues:* "seat", never "the owner".
- *In the world:* no account is shown to anyone (0008 I1), and every door shows every session alike (0012 F1). Asked, a seat's session says truly what it is (0013 L2).

Before any outsider is admitted, that gate-1 RFD decides whether residents see a marker. Until then the only residents are you and project sessions.

**X7. The PDS, if you approve one** *(gate)*. Its proposal comes to you as an act inside the reserve (T3), quoting your word, and states the following. Nothing in this default is built.

- *Where it runs.* Your cluster, a paid host, or none (Q2).
  - *Your cluster:* no new bill, and you already run a PDS there. Bluesky's PDS README recommends 1 GB of RAM, one CPU core and 20 GB of SSD for 1 to 20 users, on `arm64` or `amd64`. That fits a Pi node.
  - *A paid host:* a monthly bill, committing your money (V1.1). No price was checked here.
- *Public exposure.* Inbound ports 443 and 80, DNS on `downdelving.net`, and TLS ([PDS README](https://github.com/bluesky-social/pds)): an internet-facing service in your name, and a target. Whoever compromises it can sign in as every seat (0008 I2).
- *Settings.* Invites required (W6). No crawl requested from Bluesky's relay, so seats do not appear in Bluesky's apps (Q5). Note that the DIDs and handles are still public in the PLC directory, and stay there.
- *Upkeep.* Admin password, invites, upgrades, backups, watching, and switching it off.
- *A way back.* Seats can be removed from the allowlist and their passes revoked at once (I5; M14). A DID can be deactivated, but its PLC history is permanent.

### The order

Before any seat is created, the PDS is approved under X7 and RFD 0014's N14 has named the collective (or you waive that wait; see Q6).

Before a seat plays your world, three `gate` RFDs must be accepted, each under G2:

1. gate 3's RFD, serving the MCP door on your world (you need it too);
2. gate 2's RFD, letting a DID-anchored account arise on a served world by enrolment;
3. a gate-1 RFD replacing fact 1b's second sentence, for seats only. Its G2 exercise needs a seat signing in on a test instance, and so needs the PDS first.

0008 I19 item 7 asks, of "the first RFD that replaces fact 1a or 1b", for the lawyer's look (I12) and a long list written with outsiders in mind (Q4).

## Outside terms

Checked 2026-12-08. Each source is quoted as it read that day.

- **The bot label.** atproto's [bot guide](https://atproto.com/guides/bot-tutorial) says "bot accounts should identify themselves by adding a self-label to their profile". It also says to "please only interact (like, repost, reply, etc.) if the user has tagged the bot account", and that bots that do otherwise "may be flagged for spam". W3 and W4 meet both.
- **Bluesky's [Community Guidelines](https://bsky.social/about/support/community-guidelines)** (updated 19 September 2025) say nothing specific about bots. They forbid creating "fake accounts to deceive others about who you are". They allow "alternative identities without misleading other users". A labelled, silent seat misleads no one.
- **Bluesky's [Terms of Service](https://bsky.social/about/support/tos)** (updated 14 August 2025) "only apply to social networking that happens on Bluesky", and say "Do not share your Account with others". That matters only if seats were hosted on Bluesky (see "Alternatives").
- **Bluesky's Developer Guidelines** apply to "Developers who federate their apps or services on the AT Protocol". They count as spam "Generating automated or bulk interactions" and "account generation tools", and they require a way to handle reports. The rendered page would not load. This was read from its source in [`bluesky-social/bsky-docs`](https://github.com/bluesky-social/bsky-docs/blob/main/docs/support/developer-guidelines.md), whose date and deployed state I could not verify. W4's silence keeps seats far from "interactions".
- **Not verified:** Bluesky's relay limits for new PDSes (the page would not load); any Bluesky policy on AI agents as such (none found); whether a PDS that requests no crawl has lighter duties.

## What this leaves open

- The three gate RFDs in "The order".
- A credential service signing seats in after the switch, which would need M5 narrowed by a superseding `gate` RFD.
- An in-world marker for seats, needed before outsiders arrive.

## Alternatives

- **The founding change.** A founding RFD superseding 0011 would let K5's exception cover a project account's pass on a served world, made from configuration as RFD 0023's U3 does on a test instance. Its advantages: no PDS, nothing public, no atproto, no sign-ins by you, and sooner. Its costs:
  - it loosens a fixed rule meant to stop passes being minted around the porter;
  - 0008 I14 makes a door whose only proof is a local anchor a back door, so that would need changing too;
  - it never tests the path outsiders will use.

  Its kind is `founding`, inside your reserve. Q1 puts it to you.
- **Seats hosted on Bluesky,** with handles on `downdelving.net`. There is no server to run, but Bluesky holds the keys and its terms bar sharing an account. Each seat would also need an email address, which would likely be yours (V1.5).
- **Your statement that a seat's DID is "yours",** to stay inside fact 1b: it would make a seat's acts look like yours (W1; H1).
- **Widening the milestone's back door** (0023 O1 (d)): quicker, but unauthenticated.

## Open questions

**For the project owner.** Each has a default that is narrow and safe: nothing hosted, nothing spent. A bare "Approved." answers none of them.

- **Q1. Which route to your world?** Options: this identity route; the founding change to K5; or neither for now. You have not chosen between the first two; drafting this one was the controller's proposal. *Unanswered:* neither. Approving this RFD adopts W1 to W6 and X1 to X7 as the shape of the route, and builds none of it.
- **Q2. Where the PDS runs.** Options: your cluster; a paid host; or Bluesky's servers, as above. *Unanswered:* nowhere. Nothing is hosted, and no seat is created.
- **Q3. Who signs seats in.** Options: you, as X3 says; or later, after the switch, a service, which needs M5 narrowed. *Unanswered:* you, and no session ever does.
- **Q4. The lawyer's look for seats.** Does 0008 I19 item 7, written for outsiders, bind a gate-1 RFD that admits only seats? *Unanswered:* yes, in full.
- **Q5. Visible on Bluesky?** Should the PDS ask Bluesky's relay to crawl it, so that seats appear in Bluesky's apps? *Unanswered:* no. They are still public in the PLC directory.
- **Q6. The collective's name first?** RFD 0014's N10 holds agent handles until the collective names itself (N14). *Unanswered:* the wait stands.
