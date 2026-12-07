+++
number = 19
title = "The porter"
state = "discussion"
kind = "engine"
reserve = true
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-07-porter-author" },
]
+++

# The porter

## Decision

**In short, for the project owner:**

1. The porter is a small separate program that runs on your machine only, answers your browser on loopback, and is reachable from no other machine. Nothing is hosted, and nothing touches `downdelving.net`, DNS or a PDS (M10, O5).
2. You sign in at your own provider (Bluesky) with the `atproto` scope alone. The porter checks who you are, throws the tokens and their key away at once, and shows you a pass once (M1, M7, M8).
3. No session opens your sign-in, sees your tokens or holds your pass. Until RFD 0014's switch this is practice, not enforced (M5, M16, O2).
4. Whether your provider accepts a local-only sign-in is untested. The specification allows it, but lets a provider refuse. If it refuses, nothing is hosted until you decide (O1).
5. Revocation by a project session is a back-door tool, and needs your word, as each tool does. Nothing here asks for it yet (M15, O4).
6. This RFD opens no gate. The porter runs only in a test instance until gate RFDs replace RFD 0008's facts 2, 3 and 5.

**Kind.** `engine`. It builds 0008 I3, an *(engine)* default, and fills in I4 to I6 within their text, changing no number, limit or hand. It replaces no fact and no *(gate)* default, and I16's six questions are answered no (M10, M14). It answers two handoffs by name: 0012 W12 (M14) and 0011 Z15 (M15).

**Marking.** `reserve = true`, on four grounds, any one enough:

- *V1.3, his public standing.* The porter signs people in through atproto, his own DID first, and "all of atproto" is always inside.
- *V1.6, the guard.* M5 and M16 are how RFD 0014's H1 is kept for his own sign-in.
- *V1.5, legal.* The ledger keeps DIDs permanently, his among them.
- *RFD 0017 T3.* It takes up the matter of RFD 0008, a `gate` RFD.

So it needs his approval (T2), and is escalated.

**What it needs from him beyond approval:** his statement, in the owner record, that a named DID is his, before it is listed (0008 I5, fact 1b). An answer to O1 to O5 is optional; each has a default.

It changes no accepted RFD. Sources: the [design document](../../docs/2026-12-04-downdelving-design.md), RFDs 0006, 0008, 0009, 0011 to 0014, 0017 and 0018, the [owner record](../../docs/2026-12-04-owner-record.md), `server` at 988324a, and the [atproto OAuth specification](https://atproto.com/specs/oauth), read on 2026-12-07 ("the specification"; sections cited by heading).

## Why

No front door serves anyone, the owner included, until the porter exists (0008 I4; 0012, section 9). Several accepted RFDs hand work here.

**Settled, and not decided again:** I1 to I6 and G4 of RFD 0008; Z1, K1 to K5 and Z15 of RFD 0011; W5, W7, W12 and W21 of RFD 0012; 0006 P11 and P32; RFD 0014's H1, H4, H6 and N12. Two of his recorded words bear on this, quoted whole:

- On RFD 0008's O8 (owner record, "Approval of RFD 0008, and two answers", 2026-12-05): "Yes, but I will need to retain some ability to access this for administrative purposes, I would think. Even if that's kubectl shelling into the pod or something. Sound reasonable?" The second part of O8, where an internet-facing listener would run, he did not answer.
- On his own account (owner record, "Approval of RFD 0014, and answers", 2026-12-06): "a. Downdelving PDS. My own account is on Bluesky, and I believe I'll keep it there."
`downdelving.net` is registered in his hands (owner record, "Autonomy, a budget, the PDS and the domain, and the scope of his veto"). Neither quotation speaks to the porter, and nothing here reads them as doing so.

## Proposal

### The fixed ground

These five hold under every default below. Changing one takes a superseding RFD, escalated.

- **M1. Nothing from a provider is kept.** The porter keeps no token, authorization code or DPoP private key beyond the exchange that proves an identity. It writes none to disk, a log, a page or the interface, and holds each only in memory. No password or app password is ever asked for (0008 G4).
- **M2. The porter holds no pass and no durable record.** A pass exists in the clear only in the one response that shows it. Bindings, acceptances and pass records live only in the world server's ledger and store. They are written only through the interface (M11), except that the world process may revoke a pass itself (M14).
- **M3. The interface carries I3, I4 and I6 and nothing more.** No operation returns a DID or a pass, or takes an instruction from anyone but the porter. None creates an account, except by enrolling a DID the allowlist backs.
- **M4. Fail closed.** If the merged allowlist cannot be read (M12), nobody is admitted. If the ledger cannot be written, no pass is shown (0008 I3).
- **M5. No session holds his identity.** No project session enters a sign-in at a porter that talks to a real provider, drives or reads a browser on its sign-in pages or his provider's, or reads the porter's memory or data. This keeps RFD 0014's H1 for his atproto identity. Before the switch (0014 N7) it rests on honesty.

### Everything else is a default

**M6 to M18 are defaults,** marked *(gate)* or *(engine)* under RFD 0008's rule for kinds. All are untested; every number is a guess.

### 1. The process

**M6. One binary, one process** *(engine)*. The porter is `downdelving-porter`, a binary of its own in `server` (crate `porter`). It never links the world loop or the store, and the world process links none of it (0008 I3; 0006 P3). It runs as a separate process under its own configuration, in `server`'s reviewed deployment files (0008 I18).

**M7. What it stores, and where** *(engine)*.

- *In memory only:* each sign-in in progress (its `state`, PKCE verifier, DPoP key pair and nonce, issuer and any hint), for at most 10 minutes, at most 16 at once. A restart loses them, and the visitor starts again at no cost (0008 I6).
- *On disk:* its log alone, `<porter data>/porter.log`, mode 0600, kept 30 days. The log holds each sign-in begun, completed or refused, with a refusal's class; the allowlist and terms commit read at start; and each interface call's operation and outcome, with the account identifier. It never holds a token, code, key, pass, pass hash, DID or handle (0012 W21's list), nor any address.
- *Read at start:* its configuration, the allowlist and the terms (M12, M13).

**M8. Sign-in** *(gate)*. This is I6, steps 3 and 4, as the specification has them.

1. The visitor may type a handle or a DID as a hint, or give none. A hint is resolved to an authorization server and decides nothing. A handle is never used to decide anything (0008 I2).
2. The porter sends a pushed authorization request with `scope=atproto` alone, PKCE `S256` and DPoP, all mandatory ("Authorization Requests"; "Demonstrating Proof of Possession (DPoP)"). "A client may include only the `atproto` scope if they only need account authentication" ("Authorization Scopes").
3. At the callback, the porter exchanges the code. It rejects a response whose `scope` lacks `atproto` ("Authorization Scopes").
4. *The identity check* ("Identity Authentication"). Take `sub`. Refuse unless it is a `did:plc`. Resolve it at the PLC directory. Take the PDS the DID document names, and that PDS's authorization server. Refuse unless that server's issuer is exactly the one that answered. If a DID was typed at step 1, refuse unless `sub` equals it.
5. Then, before anything else, drop the tokens and the DPoP private key (M1). The tokens are bound to that key, so they are useless without it. The specification documents no revocation endpoint ("Server Metadata"); the provider's own session "should" last at most two weeks for a public client ("Tokens and Session Lifetime"), and the porter never uses it.
6. Check the DID against the allowlist (M12). A DID that is not listed is told so, and nothing is recorded or logged of it (0008 I6, step 4).

The porter calls no other atproto endpoint, and reads and writes nothing in anyone's atproto repository.

**M9. Its pages** *(gate)*. Each is served over HTTP on loopback (M10):

- `/` shows the terms and the warning (M13), then a form to begin;
- `/callback` is the redirect;
- the pass page shows a new pass once;
- `/passes` lists and revokes the signed-in account's passes;
- `/revoke` takes a pass and revokes it, with no sign-in.

Every response is `Cache-Control: no-store`. A pass never appears in a URL, a redirect, a cookie or a log. Failed and refused attempts get one answer each, alike in words and timing. Beginning a sign-in, and `/revoke`, are each limited to 10 a minute (0008 I13's spirit; the porter is no door). The page holds no script from elsewhere and loads nothing from another origin.

*The author's reading.* By 0011 Z1's definition these pages are neither front door, operator command nor internal interface. They are I3, I4 and I6's own mechanism, which K5 excepts ("beyond the enrolment and passes that 0008 I3 and I6 give the porter"), so they are not a back door; anything more on them would be. A reviewer who doubts this escalates; his approval would settle it.

### 2. Where it runs, and who can reach it

**M10. Local only** *(gate)*. The porter listens on `127.0.0.1` alone, on a port its configuration names, and on no other address or socket. It runs beside the test instance's server and talks to it only through M11. It accepts no connection from another machine and no session, so facts 3 and 5 stay true.

Its outbound calls, over HTTPS, go only to:

- the PLC directory;
- the PDS and authorization server a DID or hint names, and the endpoints those name.

*The test instance.* Answering a provider's redirect does not stop a server being one (0008 I15). Enrolling a DID makes an account the server's configuration did not create, which on a served world would make fact 2 false. So the porter serves only a test instance until gate RFDs under 0008 G2 replace facts 2, 3 and 5 (0012, section 9).

*The client.* The specification's general rule is a client id that is "a fully-qualified web URL", with metadata published "on the public web" ("Client ID Metadata Document"). It makes "a special exception ... for clients with `client_id` having origin `http://localhost` (with no port number specified)". The redirect URIs then default to `http://127.0.0.1/` and `http://[::1]/`, "port numbers are not matched", and the client "works as a public client" ("Localhost Client Development"). So a local-only porter is possible under the specification, with nothing published and no DNS. But "Authorization Servers are encouraged to support this exception - including in production environments - but it is optional" (same section). Whether his provider accepts it is untested; see O1.

The porter uses that exception. Its `client_id` is `http://localhost?redirect_uri=http%3A%2F%2F127.0.0.1%3A<port>%2Fcallback&scope=atproto`, with no client key and `token_endpoint_auth_method` `none`. Nothing about it weakens I6. The identity check (M8, step 4) is the client's own, and the same for any client type.

*What a hosted client would need from him,* recorded and not proposed: a DNS record at the registrar for a name on `downdelving.net`; a host serving the metadata over HTTPS, status 200 and no redirect, with a TLS certificate; a callback on the same origin; a choice of public or confidential client (the latter holds a signing key, H6); and his recorded word for each (RFD 0017, V1.3, V1.5, V3). A callback reachable from another machine also needs a gate 3 RFD.

### 3. The interface

**M11. The porter's requests to the server** *(gate)*. This is RFD 0011 Z1's internal interface "porter", and its first and only operations. The server listens on a Unix-domain socket, `<data>/porter/porter.sock`, mode 0600, in a directory of mode 0700, owned by the server's user. The porter runs as that user. Requests are JSON, one a line, one at a time. Every call and outcome is logged in the server's log, without DIDs, passes or hashes (W21).

| Operation | Carries | Does |
|---|---|---|
| `admit` | DID; terms version accepted, or none; pass hash; expiry | Finds the account bound to the DID, or on a first enrolment makes one with a new random identifier (0008 I1, I6 step 5). It writes, in one ledger entry, the binding if new, the acceptance if given, and the pass record. It refuses a first enrolment with no acceptance. It replies with the account identifier and the pass's terms version. |
| `passes` | DID | Lists that account's live passes: issued, expiry, terms version, and an 8-character tag from the hash. Never the hash or the DID. |
| `revoke` | DID; tags, or `all` | Writes a revocation record for each live pass named. |
| `revoke-pass` | pass hash | Revokes it if live. Replies the same either way. |

`doors` prints `[[interface]] name = "porter"`, `rfd = 19`, and `rfd-check doors` fails it until this RFD is accepted (Z6). So nothing of the interface merges to `server`'s `main` before then.

That revocation belongs to the interface rests on I4 ("An account may revoke its passes"), which I3 makes the porter's. A reviewer who reads `passes`, `revoke` or `revoke-pass` as a further operation escalates (Z1). His approval of this RFD would settle that.

**M12. The allowlist** *(gate)*. `registry/allowlist.toml` is created by its first entry's pull request. Each entry is `[[entry]]` with:

- `did`;
- `quote`: his statement that the DID is his, verbatim and whole;
- `where` and `when`, pointing into the owner record (I5; fact 1b).

*How the porter learns the merged state.* At start, the porter reads the file from a checkout of `rfd` named in its configuration. It reads it only if `HEAD` equals the checkout's `refs/remotes/origin/main` and the tree is clean; otherwise it admits nobody (M4). It logs the commit read. To take up a merge, a project session fetches, checks out `origin/main`, and restarts the porter, which is on Z1's closed list; a reload signal would be a further operation. The porter runs no git and never calls GitHub. Not proved: the server's user can fake a checkout, as it could edit the store.

**M13. Terms and the warning** *(gate)*. At start the porter reads, from the same checkout, the terms version its configuration names and the file for that version (`rfd/0008-identity-and-gates/terms-1.md` for version 1). `AGENTS.md` names the version in force, and a reviewer checks the configuration against it (0008 I7). Page `/` shows, before any sign-in:

- the terms in full;
- point 4's operator warning, verbatim and set apart;
- the content ceiling (RFD 0005, F15);
- what will be recorded: the account identifier, the DID, the terms version and the time, permanently.

The same page comes first at every renewal (0008 I6, I10, I11). There the visitor chooses between accepting the version in force and renewing under the version already accepted (I10, step 4).

### 4. Passes

**M14. Issuing, expiring and revoking** *(gate)*. I4's numbers stand.

- *Issuing.* A pass is the prefix `ddpass1_` followed by 256 random bits from the operating system, in base32 without padding. The porter hashes it with SHA-256, an upstream implementation (H6), and calls `admit`. Only if `admit` succeeds does it show the pass, once. The record names the hash function, so a later one can replace it. It expires 30 days after issue, by the server's clock.
- *Renewal* is a new sign-in through `/` (I6, steps 2 to 6). On the new pass's page, the account's other live passes are listed, with "revoke these" ticked by default.
- *By the account.* After a sign-in, `/passes` revokes any or all of its passes. And whoever holds a pass may revoke it at `/revoke`, since holding it is what proves the account at a door (0008 I13).
- *By the world process* (W12's handoff). The pass records live in the server, so the world process needs no porter to revoke. A pass it finds in a line (W12), or in a draft (G4), it revokes in its own ledger and store. It tells the account at its next opening (W7, step 4).
- *A pass found in the clear elsewhere,* by a project session (G4), is revoked at `/revoke`. That page carries no sign-in, so M5 does not bar it.
- *Records.* Bindings, acceptances, passes and revocations are ledger records (0006 P32), the new record types 0008's "Follow-up work" leaves to an `engine` RFD. The store's table of live pass hashes is rebuilt from the ledger at every start, so restoring a snapshot never revives a revoked pass. A door checks a pass against that table (W7, step 2).

**M15. Revocation by a project session: a tool, not yet proposed** *(gate)*. Z15 makes it a tool of the porter, so it needs his recorded word each time (0008 O7; "My word is fine."), an entry in `registry/back-doors.toml` merged before its code, and K1 to K5, Z14 and Z16.

*Its likely shape:* door `porter-tools`, `unix-socket`; one tool, `revoke-account-passes`, arguments `account` (`identifier`) and `issue` (`issue`), carried as `revoke` with `all`; no pair, since the account signs in again; reviewed afterwards by two project sessions, as 0009 Y14 does.

Until he allows it, a project session that must stop an account turns off the front door (0012 W2) or stops the porter. Neither stops an account alone.

### 5. His own sign-in

**M16. Keeping his credentials and pass out of session reach** *(gate)*. He may be the first to enrol, with his own DID (0014 N12; fact 1b). Then:

- *His password* is typed only at his provider's page, in his browser; the porter never sees it (G4).
- *His tokens and DPoP key* live only in the porter's memory for one exchange (M8, step 5).
- *His pass* is shown only in his browser, and goes to no session or agent harness. No use of an account is his word (0009 Y16; 0011 K5), so a pass is arguably not a credential H1 lists; this default treats his as one, the narrower reading (O2).
- *Sessions* are bound by M5. Before the switch they run as his user and could reach loopback, the porter's memory and his files, so this is practice under `approval-by-convention`; a session asked to drive his sign-in declines, at no cost (RFD 0013, L1). After the switch (0014 N7) no session runs on the porter's machine, so none can reach its page, its process or his pass.

### 6. Building it

**M17. Order of work in `server`** *(engine)*. Each step is its own pull request, `Gates: none`, `Terms: 1`. The tests below are the least each step carries.

1. *The ledger* (0006 P32), with M14's four record types only. Tests: the chained checksum; refusal when either copy cannot be written; replay at start; a gap or short copy keeps the server shut.
2. *Pass records:* the store table rebuilt from the ledger, and a lookup by hash. Tests: expired, revoked and unknown hashes refused; a revocation survives a snapshot restore.
3. *The interface* (M11), merged only after this RFD is accepted. Tests: each operation on a scratch data directory; a refused ledger write gives no pass; no reply holds a DID or hash; a first enrolment without acceptance is refused; the socket's modes; `doors` prints it.
4. *The porter*, on an upstream atproto OAuth library under 0006 P4's licences, chosen in that pull request; its DPoP key type goes into `registry/identity.toml` (0014 N2). Tests, against a fake authorization server and PLC directory: a full enrolment; each refusal of M8, step 4; an unlisted DID records nothing; a dirty or stale checkout admits nobody; afterwards no token, code, pass or DID appears in the log, the data directory or any response but the pass page, which appears once with `no-store`; nothing listens beyond loopback.
5. *His exercise,* on a test instance on his machine once his DID is listed: the first real test of O1. He does it himself (M5), and it is reported in an issue naming no DID.

No front door, SSH key or tool is built here. The MCP door that uses a pass is RFD 0012 W6's next step.

**M18. What is not proved** *(engine)*. 0008 I2's "What a DID does not prove" applies. Also: the porter cannot tell whose browser it serves; any local process can begin a sign-in, though only someone who can sign in at the provider completes one; before the switch, every safeguard here against sessions rests on honesty; and the server's clock decides expiry (0006 P22).

## What this leaves open

Handed on by name:

- recording SSH keys, and the SSH door (0012 W4, O3);
- telnet (W3);
- outsiders, and the commitment form of allowlist entries (0008 I5, O6);
- the PDS and the Bluesky bridge (0014 N10, N13);
- public exposure, gate 3's RFD (0008 O8);
- passes for project sessions' own accounts (O3);
- the tool of M15, for its proposal.

A later RFD may add pages, change the hash or extend the log within M1 to M5.

## Alternatives

- **A hosted client on `downdelving.net` now:** works with any provider, but is inside his reserve and needs DNS, a host and TLS (O1).
- **Proving a DID by a record in its own repository** (0008, "Alternatives"): not atproto OAuth, the design's call. Left for gate 3's RFD.
- **Pass records in a store of the porter's:** two stores to keep in step, and the world process could not revoke alone.
- **Rereading the allowlist on a signal:** an operation outside Z1's closed list; a restart does the same.

## Open questions

**For the project owner.** None is decided here. Each names its unanswered default, the narrower or safer choice. A bare "Approved." answers none.

- **O1. If your provider refuses a local-only client (M10).** The specification allows a `http://localhost` client but makes support optional; Bluesky's support is untested. If it refuses, the choices are:
  - (a) a hosted `client_id` on `downdelving.net`, needing M10's list from you, and a gate 3 RFD if its callback is reachable from outside;
  - (b) moving your account to a provider that accepts them (you said of Bluesky "I believe I'll keep it there");
  - (c) the record-in-repository alternative, by a gate RFD.

  *Unanswered:* nothing is hosted, and the porter waits.
- **O2. Your pass and agents (M16).** Your account's pass is treated as yours alone. So no agent plays as your account. The other choice: you give it to a session you run, as any operator gives their agent a pass (0008 I6, step 6), and that session can read it. *Unanswered:* yours alone.
- **O3. Passes for project sessions' accounts.** RFD 0013 E1 expects project sessions to play through accounts made under fact 2 and "proved by passes". But a pass comes only from a sign-in (0008 I4), and one DID has one account (I2). This is a gap between accepted RFDs, not settled here: closing it changes a *(gate)* default, by a `gate` RFD. *Unanswered:* none are issued, and sessions keep the milestone's door.
- **O4. A revocation tool for project sessions (M15).** It is needed before any gate RFD serves a door, as that RFD's way back. Do you want it proposed now, on M15's shape? *Unanswered:* not proposed; it comes with the first gate RFD.
- **O5. Where the porter runs later (M10; 0008 O8, second part).** *Unanswered:* on your machine, on loopback, beside a test instance. Anything reachable from elsewhere is for gate 3's RFD and your word.
