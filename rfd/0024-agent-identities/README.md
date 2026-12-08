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
verdict = "approve"
date = "2026-12-08"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-08-agent-identities-generalist" }

[[reviews]]
role = "dissenter"
verdict = "approve"
date = "2026-12-08"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-08-agent-identities-dissenter" }
+++
# Agent identities on atproto, for your world's front door

## Decision

**In short, for the project owner:**

1. *The question.* Should agents play your real, persistent world through the front door? If so, by which route? You asked for option 2, "your real world through the door", second: "Yeah, 1, and then 2." You did not pick a route. This RFD sets out the routes for you to choose (Q1). It drafts in detail the one the controller proposed: each agent gets an atproto identity, a *seat*, on a PDS at `downdelving.net`.
2. *Approving it changes nothing* unless you answer Q1 with "the identity route". Until then every change and rule here is inert. Even after that answer, no PDS and no seat exists without a further reviewed RFD.
3. *The identity route is costly.* You would run a public server under your domain. Seats' DIDs would be public and permanent, showing your domain hosts AI-run accounts. Each seat needs an email address. You would sign each seat in yourself every 30 days, because RFD 0019's M5 bars sessions from doing it. Outside this repository, each seat would in effect be your account.
4. *The author's view.* The gain in your world is real play with the full set of commands, where the back door offers only `look` and `go`. A private route gives the same gain with nothing public. The identity route's own gain is small: agents would use the same DID sign-in that outsiders will. Unless you want agents to hold public identities for their own sake, it is probably not worth it.

**Kind.** `gate`. If Q1 is answered "the identity route", it replaces two *(gate)* defaults by name: 0013 E11 and 0014 N10's second bullet. So 0008 I16's question 6 is yes, and questions 1 to 5 are no. The "yes to 6 only" path applies: escalated, his approval, no G2 exercise. No fixed rule changes, so it is not `founding`. The K5 route would be.

**Marking.** `reserve = true`, as every `gate` RFD is (RFD 0017, T1), and on every heading of V1 (see "Exposure").

**What it would change, by name,** only once Q1 is answered "the identity route":

- *0013 E11* (gate): "except seats under RFD 0024, each made only as an accepted RFD naming that seat allows".
- *0014 N10*, second bullet (gate): "No account for each agent yet" gains the same exception. Its condition changes too: "an RFD after RFD 0013" is this one, but a seat still waits for the collective's name (N14) unless he waives it (Q6).

**Named, and changed only later by others.** Each needs its own RFD of the right kind (0008's "one rule for kinds"). This RFD cannot change any of them:

- *0013 E1* (process). It says project sessions "play through accounts created under 0008's fact 2, proved by passes", and puts DID-anchored accounts with visitors. A `process` RFD naming E1 changes it. Under 0008's rule, a `gate` RFD cannot.
- *0019 O3, as RFD 0023 amended it:* "on a served world none are [issued], and sessions keep the milestone's door." The gate-2 RFD under "The order" changes it.
- *0008's facts 1b, 2 and 3* (see "The order").

**Unchanged:** 0008 G3, I5, I19; 0011 K5; 0014 H1 to H6, N11; 0019 M5, M8, M12, M15.

Sources, read 2026-12-08: `AGENTS.md`; RFDs 0008, 0011, 0013, 0014, 0017 to 0019, 0021 and 0023; the [owner record](../../docs/2026-12-04-owner-record.md); the pages cited where used.

## Why

On 2026-12-08 the controller asked you to choose among three options (owner record, "Passes for project sessions, and approval of RFD 0023 (2026-12-08)"). Option 2 was "Agents play your real world through the door", needing "a founding change loosening K5" or "atproto identities for each agent, on a PDS at downdelving.net". It added: "If you pick 1, I'll then draft 2's identity route as the next RFD." You replied: "Yeah, 1, and then 2." Later the controller said the identity route was its proposal, not your choice, and asked whether you wanted the other route. You did not answer that.

**The need, stated honestly.** Today agents reach your world only through the milestone's back door, with `look` and `go`. RFD 0023's worlds are thrown away after use. Through the front door, agents would play the persistent world with every command (attach, `wait`, pooled characters), authenticated and logged like any resident.

Every route below gives that. The identity route adds only that agents use the DID sign-in outsiders will, keeping K5 as written; your own enrolment (0019 M17 step 5) already tested it against Bluesky. Its PDS must be public because the porter refuses private addresses (0019 M8). So it would make public, permanent identities on your domain so that agents on your machine can enter a world on your machine. That may not be worth it.

## The routes

What each needs before an agent plays your world. Gate 3's RFD, serving the MCP door on your world, is needed by every route except D, and by you too.

| Route | Also needs | Your effort | Public | Permanent |
|---|---|---|---|---|
| **A. Identity (this RFD)** | A PDS RFD; N14's name; gate-2 and gate-1 RFDs under G2; at Q4's default, a lawyer's look and I19 item 7's outsider list | The lawyer; the PDS's upkeep or bill; signing in each seat every 30 days | A server, DNS, emails, a bot label on your domain | PLC entries, ledger bindings |
| **B. Founding change to K5** (0023 O1 (a)) | One `founding` RFD superseding 0011; 0008 I14 narrowed as RFD 0023 did on test instances | Two reviews | Nothing | Ledger records only |
| **C. Local enrolment at the porter** (0023 O1 (c)) | A `gate` RFD amending 0008 I6, relying on K5's reference to I6 following it (unsettled); I14 as in B | Reviews; perhaps signing in each pass (M5) | Nothing | Ledger records only |
| **D. Widen the back door** (0023 O1 (d)) | Your word under 0011 Z3, once its five exceptions close; not the front door | Your word | Nothing | Nothing new |
| **E. Not yet** | Nothing | None | Nothing | Nothing |

B weakens a fixed rule meant to stop passes minted around the porter. C rests on a reading RFD 0023 left open. A keeps every fixed rule but costs most.

## Exposure, by reserve heading (RFD 0017, V1)

- **V1.1 Money.** On your cluster there is no new bill. A paid host is a monthly bill, committing your money; no price was checked.
- **V1.2 Your livelihood.** Public AI-agent infrastructure under your name could matter to an employer. This RFD does not know your employer and does not guess. Q7 asks.
- **V1.3 Public standing.**
  - *Permanence.* Each seat's DID and handle stay in the public PLC directory for good. W3's label says, on `downdelving.net`, the collective's domain, that AI agents run it.
  - *Hostility to AI accounts.* Bluesky's own AI assistant, Attie, was blocked by "about 125,000 users" within days of launch, per ClearSky data ([TechCrunch, 2026-03-30](https://techcrunch.com/2026/03/30/blueskys-new-ai-tool-attie-is-already-the-most-blocked-account-other-than-j-d-vance/)). Shared blocklists could catch the domain, and you with it. Silence (W4) lowers the chance of this, not the label's visibility.
  - *Duties.* Bluesky's Developer Guidelines bind "Developers who federate their apps or services on the AT Protocol". They require a way to delete content on request (item 3), and "updated contact information accessible to the public including an email address that is regularly monitored" (item 5). Records of reports must be kept, which "Bluesky may at any time request" (item 7). Source: [`bsky-docs`](https://github.com/bluesky-social/bsky-docs/blob/main/docs/support/developer-guidelines.md), `main`, undated. These would land on you.
- **V1.4 Ethics and harm.** The route gives AI agents standing, verifiable identities on a public protocol, and names a later service signing them in. From a longer reply of yours: "don't get me remembered as a traitor to humanity for prompting the invention of the Torment Nexus" (owner record, "Autonomy, a budget, the PDS and the domain, and the scope of his veto"). The author's reading: silent, labelled seats that only enter a game are far from that line, but they are a public precedent of agent identity under your name, which routes B to E are not.
- **V1.5 Legal and personal data.**
  - *Emails.* The reference PDS refuses an account without a unique, non-disposable email address (`createAccount`: "Email is required"). Its installer needs an admin email, and it wants SMTP ([PDS README](https://github.com/bluesky-social/pds)). Every seat needs an address, likely yours.
  - *The server.* A public IPv4 address, inbound ports 80 and 443, and DNS on `downdelving.net` with a wildcard for handles. On your cluster, that is a new inbound path from the internet into the network your other services share.
- **V1.6 The guard.** Which identities sessions hold touches H1. See W1 to W2.

## Proposal

**Nothing here has effect unless you answer Q1 "the identity route"** in your recorded words. Until then W1 to W6 and X1 to X6 are inert text, and the E11 and N10 changes are not made. If you choose another route, this RFD is abandoned, not left partly in force.

### The fixed ground

Once in effect, changing one of these takes a superseding `gate` RFD, escalated.

- **W1. A seat is never you, in the project's records.** No seat's DID is yours. None shares a PDS account with you, or a rotation key with your own DID. None is listed under your statement that a DID is yours. Nothing a seat does is your word, approval, review, veto or instruction (0009 R3; 0011 K5; 0014 H1, H4). A seat holds a role only by grant (0009 R1).
- **W2. No session holds a seat's keys or the PDS's secrets.** No project session holds, reads or types:
  - a seat's password, app password, recovery code or rotation key;
  - the PDS's PLC rotation key, admin password or JWT secret.

  No session deploys, upgrades or administers the PDS. A session holds only a seat's pass, kept as 0012 W5 says.
- **W3. Labelled.** Every seat is an atproto account of the project for H2 to H6. It carries the `bot` self-label ([bot guide](https://atproto.com/guides/bot-tutorial)). Its profile says that AI agents of the Downdelving project use it, and that it is neither a person nor the project owner.
- **W4. Silent.** A seat posts, replies, likes, reposts, follows, blocks, lists and messages nothing. It writes no record but its profile, and is used only to sign in at a porter.
- **W5. Project sessions only.** A seat's pass goes only to a project session's harness.
- **W6. Seats alone on the PDS.** The PDS hosts only seats, and later the collective's account (0014 N10), and nothing else of the project's without an RFD. It never hosts your account or an outsider's. Accounts are made by invitation only.

### Defaults

X1 to X6 are *(gate)* defaults. 0008's rule for kinds applies. None is built, and every number is a guess.

**X1. Seats** *(gate)*. A seat is a standing identity that any project session may use, as RFD 0023's project account is. It is not a persona; sessions are not standing personas (0014 N1). There are at most two, matching RFD 0023. One per session would leave a permanent DID and binding for each (0006 A6) and prove nothing more (G3). Until N14 names the collective, a seat's handle is the one the PDS generates. A name on `downdelving.net` takes your word.

**X2. Who holds what** *(gate)*.

- *You* hold each seat's password and email. At creation you pass `recoveryKey`, a rotation key of your own that is distinct from any key on your own DID and kept off every machine that runs sessions. It ranks first, so it can undo a hostile change to the seat's DID within did:plc's 72-hour window, if someone notices.
- *The PDS* holds each seat's signing key, and its own PLC rotation key in every DID it creates (`createAccount`). It also holds its admin password and JWT secret. Whoever reads its environment can sign in as every seat and rewrite every seat's DID (0008 I2).
- *You, or someone you name who is not a session,* deploy and look after it (W2). That is the PDS RFD's to settle.
- *Sessions* hold passes only.

Until the switch (0014 N7), sessions on your machine can reach what you can, so W2 holds by honesty.

**X3. Sign-in, and what it means** *(gate)*. You sign each seat in yourself, in your own browser, at the porter and then at the seats' PDS. You save the pass to a file of mode 0600 for the harness (0012 W5). Passes last 30 days (I4). Sessions do none of this (M5).

*What it is, by 0008 G3* ("An account stands for whoever holds its credential at that moment"):

- Each seat stands for you and for whichever session holds its pass.
- Your sign-in attests nothing about use. It renews a bearer token that any project session may use within X4.
- At each enrolment and renewal you accept the terms (I6 step 5; M13). They bind you as operator, as they already do for every session.
- Outside this repository, to Bluesky, a relay, an abuse report or the press, a seat is an AI-run account on your domain that you created and keep: in effect yours. W1 binds only the project's records.

The collective's account (0014 N11) is the same in kind; a seat differs in being used by agents.

**X4. What a seat may do in the world** *(gate)*. As RFD 0023's U6:

- the base set;
- pooled characters only;
- 0013 E2's limits;
- no submission, account, pass, allowlist change or DID binding.

Usage counts against your budget (0013 E5).

**X5. Marking** *(gate)*.

- *On atproto:* W3.
- *In `registry/allowlist.toml`:* `for = "project-seat"`, with the accepted RFD that names the seat. Whether the ledger carries the mark is the gate-2 RFD's, since 0019 M11's `admit` carries no such field.
- *In the world:* accounts are shown to no one (0008 I1), and no door differs (0012 F1). Asked, a seat's session says truly what it is (0013 L2). Before any outsider arrives, gate 1's RFD decides whether residents see a marker.

**X6. The PDS RFD** *(gate)*. A PDS is made only by its own reviewed RFD, which you approve. Your word alone is not enough. That RFD states:

- where it runs;
- who looks after it (X2), and how it is switched off;
- its emails and who receives them;
- its settings: invites required, `PDS_CRAWLERS` empty, and no crawl requested;
- the public IPv4 address, ports and DNS records;
- how the Developer Guidelines' duties are met, or why they do not apply;
- whether the porter's localhost client works against it (0019 O1 was tested only on Bluesky).

Your cluster already runs a PDS you are "contemplating retiring" (owner record, "Autonomy, a budget..."); the stock installer targets Ubuntu, not Talos. Each seat is then named in an accepted RFD before it is made.

### The order

Before a seat plays your world:

1. the PDS RFD (X6);
2. N14's name, or your waiver;
3. gate 3's RFD;
4. gate 2's RFD, letting a DID-anchored account arise on a served world. It names 0019 O3 as amended by 0023, and a `process` RFD changes 0013 E1;
5. a gate-1 RFD replacing fact 1b's sentence "Every allowlist entry is a DID the owner record states is the project owner's", for seats only.

Step 5's G2 exercise needs a seat signing in on a test instance before the fact changes. The porter reads only the merged allowlist (0019 M12), so that RFD must also say how a test-only allowlist works. That is a further *(gate)* change.

## Outside terms

Checked 2026-12-08.

- **Bot guide:** "bot accounts should identify themselves by adding a self-label"; "only interact ... if the user has tagged the bot account". W3 and W4 meet both.
- **[Community Guidelines](https://bsky.social/about/support/community-guidelines)** (19 September 2025): nothing on bots; no "fake accounts to deceive others about who you are". A labelled seat misleads no one, which says nothing of tolerance (V1.3).
- **[Terms of Service](https://bsky.social/about/support/tos)** (14 August 2025): they "only apply to social networking that happens on Bluesky"; "Do not share your Account with others".
- **Federation is the default:** "Once you've deployed a PDS, it will automatically begin broadcasting events to Relay servers" (README). Anyone may ask a relay to crawl a host, and profiles are public, so whether seats appear in Bluesky's apps is **not** in the project's control.
- **Not verified:** relay limits for new PDSes; any Bluesky policy on AI agents as such (none found); whether the Developer Guidelines reach a PDS that requests no crawl.

## What this leaves open

- The PDS RFD and the gate RFDs in "The order".
- A service signing seats in after the switch, which would need M5 narrowed by a superseding `gate` RFD.
- An in-world marker before outsiders arrive.

## Alternatives

Routes B to E are under "The routes".

- **Seats hosted on Bluesky,** with handles on `downdelving.net`. There is no server, but Bluesky holds the keys. Sharing a seat among sessions sits against "Do not share your Account with others", and each seat still needs an email.
- **Your statement that a seat's DID is yours,** to stay within fact 1b. Rejected: a seat's acts would then be recorded as yours (W1; H1).

## Open questions

**For the project owner.** Each default is the narrow, safe one: nothing hosted, nothing spent. A bare "Approved." answers none of them, and with Q1 unanswered it changes nothing.

- **Q1. Which route, if any?** A to E ("The routes"). Drafting A was the controller's proposal, not your choice; the author leans to B or C. *Unanswered:* E, and this RFD is inert.
- **Q2. Where the PDS would run.** Your cluster, a paid host, or Bluesky. *Unanswered:* nowhere.
- **Q3. Who signs seats in.** You (X3), or later a service, which needs M5 narrowed. *Unanswered:* you, and never a session.
- **Q4. The lawyer's look.** Does 0008 I19 item 7 bind a gate-1 RFD that admits only seats? *Unanswered:* yes, in full.
- **Q5. Federation.** *Unanswered:* the project requests no crawl and sets none. It cannot stop others asking a relay to crawl it.
- **Q6. The collective's name first** (N14). *Unanswered:* the wait stands.
- **Q7. Your work.** Does your employment have any rule or sensitivity about public AI-agent infrastructure under your name? *Unanswered:* treated as a reason not to build it.
