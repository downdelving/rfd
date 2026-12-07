+++
number = 19
title = "The porter"
state = "accepted"
kind = "gate"
reserve = true
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-07-porter-author" },
]

[[reviews]]
role = "generalist"
verdict = "approve"
date = "2026-12-07"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-07-porter-generalist" }

[[reviews]]
role = "dissenter"
verdict = "approve"
date = "2026-12-07"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-07-porter-dissenter" }

[human_approval]
by = "ndouglas"
where = "Pull request #66, review with state 'Approved' from the ndouglas account at 2026-12-07T16:22:45Z (https://github.com/downdelving/rfd/pull/66#pullrequestreview-6225103020), on commit 38f385f, confirmed by the project owner in the working session with 'Approved.'. Text approved as at commit 38f385f. Recorded in docs/2026-12-04-owner-record.md, 'Approval of RFD 0019'."
date = "2026-12-07"
+++

# The porter

## Decision

**In short, for the project owner:**

1. The porter is a separate program on your machine. It answers your browser on `127.0.0.1` only, and is off unless a test instance's deployment files turn it on. Nothing is hosted, and nothing touches `downdelving.net`, DNS or a PDS (M10, M11, O5).
2. You sign in at your own provider (Bluesky) with the `atproto` scope alone. The porter checks who you are and asks Bluesky to end the session it created, which Bluesky's metadata offers. It then drops the tokens and their key, and shows you a pass once, in the page that finished the sign-in (M1, M8).
3. No session should start your sign-in, see your tokens, hold your pass or touch the porter's socket. Until the porter runs as a user no session shares, this rests on honesty. A session that ignored it could make a pass for your account (M5, M16, M18).
4. Your approval of this RFD also approves, by name, operations beyond what RFD 0011 Z1 gives the porter: the interface's `passes`, `revoke` and `revoke-pass`, the pages `/passes` and `/revoke`, the latter with no sign-in; and the allowlist snapshot, which a session's script writes and the porter and server re-read on every call, a watched file in 0011's terms (M9, M11, M12).
5. Whether Bluesky accepts a local-only client is untested. If it refuses, nothing is hosted until you decide (O1).
6. A pass a session finds is revoked by presenting it, as the account's own act and not a tool; you may rule otherwise (O6). Revoking all of an account's passes is a tool, and is not proposed (O4).
7. This RFD opens no gate.

**Kind.** `gate`. It replaces one *(gate)* default by name: 0008 I4's "It stores the hash, the account, the terms version accepted and an expiry". Under this RFD the server stores them, written at the porter's request (M2, M14). It also reads 0011 Z1, a *(gate)* default, in M9, M12 and O6. So 0008 I16's question 6 is yes. No fact moves, so I16's "yes to 6 only" path applies: escalated, his approval, and no G2 exercise, adversarial review or way back. The other five questions are no, because the interface serves only a test instance (M11). It answers two handoffs: 0012 W12 (M14) and 0011 Z15 (M14, O4, O6).

**Marking.** `reserve = true`. That is required of a `gate` RFD, and it holds on its own grounds:

- V1.3: all of atproto, his DID first.
- V1.6: M5 and M15 keep RFD 0014's H1.
- V1.5: the ledger keeps DIDs permanently.
- RFD 0017 T3: it takes up RFD 0008's matter.

**What it needs from him:**

- his approval;
- his statement, in the owner record, that a named DID is his, before it is listed (0008 I5, fact 1b).

Each of O1 to O6 has a default.

It changes no accepted RFD's text. As 0008's limits ask: 0005's fixed rules, 0006 A1 to A6 and 0007 C1 to C5 still hold. A5 holds because nothing in the world process reads a repository or holds a credential. Sources: the [design document](../../docs/2026-12-04-downdelving-design.md); RFDs 0006, 0008, 0009 and 0011 to 0018; the [owner record](../../docs/2026-12-04-owner-record.md); `server` at 988324a; the [atproto OAuth specification](https://atproto.com/specs/oauth) ("the specification"); and Bluesky's authorization-server metadata, read 2026-12-07.

## Why

No front door serves anyone, the owner included, until the porter exists (0008 I4; 0012, section 9).

**Settled:** 0008 I1 to I6 and G4; 0011 Z1, K1 to K5 and Z15; 0012 W2, W5, W7, W12 and W21; 0006 P11 and P32; 0014 H1, H6, N7 and N12.

Two of his recorded words bear on this, quoted whole:

- On 0008's O8 (owner record, "Approval of RFD 0008, and two answers", 2026-12-05): "Yes, but I will need to retain some ability to access this for administrative purposes, I would think. Even if that's kubectl shelling into the pod or something. Sound reasonable?" He did not answer O8's second part, on where an internet-facing listener would run.
- On his account (owner record, "Approval of RFD 0014, and answers", 2026-12-06): "a. Downdelving PDS. My own account is on Bluesky, and I believe I'll keep it there."

`downdelving.net` is registered in his hands (owner record). Neither quotation speaks to the porter.

## Proposal

### The fixed ground

Each of these is true under every default below. Changing one takes a superseding `gate` RFD.

- **M1. Nothing from a provider is kept.** No token, authorization code or DPoP private key outlives the exchange. None is written to disk, a log, a page or the interface. No password or app password is asked for (0008 G4).
- **M2. The porter holds no pass and no durable record.** A pass is in the clear only in the one response that shows it. Bindings, acceptances and pass records live only in the server's ledger and store.
- **M3. The server enforces what it is asked.** The interface's operations are M11's four, with a further one only as 0011 Z1 allows. The server itself refuses any DID that the merged allowlist does not back (M12). No operation returns a DID or a pass.
- **M4. Fail closed.** No pass is shown if any of these fails: the allowlist cannot be read, the allowlist is stale, the ledger cannot be written, or the interface is off.
- **M5. No session reaches his identity.** No project session does any of these where a real provider is used or his DID is listed:
  - enters a sign-in at a porter;
  - drives or reads a browser on its pages or his provider's;
  - connects to the porter's socket;
  - reads the porter's memory or data.

  This keeps RFD 0014's H1. While any session can run as the porter's user, it rests on honesty (M18).

### Everything else is a default

**M6 to M18 are defaults,** each marked *(gate)* or *(engine)*. All are untested; every number is a guess.

### 1. The process

**M6. One binary** *(engine)*. The porter is `downdelving-porter`, crate `porter` in `server`. It links neither the world loop nor the store (0008 I3; 0006 P3). Its configuration is in `server`'s reviewed deployment files (0008 I18).

**M7. What it holds** *(engine)*.

- *In memory, for at most 10 minutes, with a limit of 16 of each kind at once:*
  - each sign-in in progress: `state`, PKCE verifier, DPoP key pair and nonce, issuer, and the typed DID;
  - each *browser session* (M9).
- *Its process:* the porter sets no core dumps, and zeroes secrets after use.
- *On disk:* only `<porter data>/porter.log`, mode 0600, kept 30 days.
  - It records: each sign-in begun, completed or refused, with a refusal's class (`not-listed` among them, with nothing else); the allowlist commit read; each interface call's operation, outcome and account identifier.
  - It never holds: a token, code, key, cookie, pass, hash, DID, handle or address (0012 W21).

**M8. Sign-in** *(gate)*. This carries out 0008 I6, steps 3 and 4.

1. The visitor types their DID. Before any outbound call, the porter refuses a DID that is not a `did:plc` or not listed (M12), and says only that it is not listed (I6, step 4). Handles are not taken, so none needs verifying, and none decides anything (0008 I2).
2. The porter resolves the DID at the PLC directory, then its PDS, then that PDS's authorization server. It fetches over HTTPS only, and refuses loopback and private addresses ("Security Considerations").
3. It sends a pushed authorization request, with `scope=atproto` alone, PKCE `S256` and DPoP ("Authorization Requests"; "Demonstrating Proof of Possession (DPoP)"). "A client may include only the `atproto` scope if they only need account authentication" ("Authorization Scopes").
4. *At `/callback`:*
   - it refuses unless `state` names a live sign-in, and uses each `state` once;
   - it refuses unless `iss` equals that sign-in's issuer;
   - it exchanges the code, and refuses a response whose `scope` lacks `atproto`.
5. *The identity check* ("Identity Authentication"). It refuses unless `sub` equals the typed DID, and the issuer that answered is that DID's PDS's authorization server.
6. *Ending the session.* If the issuer's metadata advertises a `revocation_endpoint`, the porter revokes the refresh token there. Bluesky's does: `https://bsky.social/oauth/revoke`. It then drops the tokens and the DPoP key. A failed or missing revocation is logged by class, and the sign-in goes on. The specification makes no endpoint mandatory, and the tokens are useless without the key they are bound to. Where none is revoked, his provider may list the session for up to two weeks ("Tokens and Session Lifetime").

Beyond these calls, the porter touches no atproto endpoint or repository.

**M9. Its pages** *(gate)*. The visitor opens `http://127.0.0.1:<port>/`.

- `/` shows the terms and the warning (M13) and takes the DID.
- `/callback` shows the new pass, in its own response. There is no redirect and no separate pass page. It also sets a *browser session*:
  - a cookie of 256 random bits, `HttpOnly`, `SameSite=Strict`, never a pass and not derived from one;
  - held in memory for 10 minutes;
  - good only for `/passes` and the renewal choice (M14).
- `/passes` lists and revokes that account's passes, while its browser session lives.
- `/revoke` takes a pass and revokes it, with no sign-in (M14, O6).

*Request checks:*

- Every request whose `Host` is not exactly `127.0.0.1:<port>` is refused, against DNS rebinding.
- Every POST needs a matching `Origin` and a form token from the page that holds the form.
- Every response is `no-store`, loads nothing from another origin, and puts no pass in a URL, redirect, cookie or log.
- Refusals at one step are answered alike; not being listed has its own answer (M8, step 1).
- Beginning a sign-in, and `/revoke`, are each limited to 10 a minute.

*The author's reading, which his approval would settle.* By 0011 Z1's definition, these pages are no front door, no operator command and no internal interface. They are I3, I4 and I6's own mechanism, which K5 excepts ("beyond the enrolment and passes that 0008 I3 and I6 give the porter"). Revocation is I4's ("An account may revoke its passes"), which Z1 does not name. So this RFD lists it for his approval (Decision, item 4).

### 2. Where it runs

**M10. Local only** *(gate)*.

The porter listens on `127.0.0.1:<port>` alone, reaches the server only by M11, accepts no connection from another machine, opens no world session, and calls out only as M8 says.

*The client.* The specification's general rule is a `client_id` that is "a fully-qualified web URL", with metadata "on the public web" ("Client ID Metadata Document"). It makes "a special exception ... for clients with `client_id` having origin `http://localhost` (with no port number specified)". Redirects then go to `127.0.0.1`, "port numbers are not matched", and the client "works as a public client" ("Localhost Client Development"). But "Authorization Servers are encouraged to support this exception - including in production environments - but it is optional." Whether Bluesky accepts localhost clients is untested (O1).

The porter's `client_id` is `http://localhost?redirect_uri=http%3A%2F%2F127.0.0.1%3A<port>%2Fcallback&scope=atproto`, a public client with no key. The identity check is the client's own, so I6 is not weakened.

*What a hosted client would need from him,* not proposed:

a DNS record at the registrar for a name on `downdelving.net`; a host serving the metadata over HTTPS, with a TLS certificate; a callback on that origin; a choice of public or confidential client (H6); and his recorded word for each (RFD 0017, V1.3, V1.5, V3). A callback reachable from another machine also needs a gate 3 RFD.

### 3. The interface

**M11. The porter's requests to the server** *(gate)*. This is 0011 Z1's interface "porter".

*Off by default,* as 0012 W2 does for front doors. The server opens the socket only if a setting in `server`'s reviewed deployment files turns it on. Until gate RFDs replace 0008's facts 2, 3 and 5, that setting is turned on only for a test instance (0008 I15). Any project session may turn it off, and reports. So no served world can enrol a DID, and fact 2 holds.

*The socket and its log.* The socket is `<data>/porter/porter.sock`, mode 0600, in a 0700 directory, owned by the server's user. The porter runs as that user. Requests are JSON, one a line. Each call and its outcome is logged without DIDs, passes or hashes (W21).

| Operation | Carries | Does |
|---|---|---|
| `admit` | DID; terms version accepted, or none; pass hash | Refuses a DID the server's own read of the allowlist does not back (M12). Finds the account bound to the DID, or on a first enrolment with an acceptance makes one (0008 I1, I6 step 5). Writes one ledger entry: the binding if new, any acceptance, and the pass record, with an expiry the server sets. Replies with the account identifier, the expiry and the pass's terms version. |
| `passes` | DID | Lists the account's live passes: issued, expiry, terms version, and an 8-character tag. |
| `revoke` | DID; tags, or `all` | Revokes the passes named. |
| `revoke-pass` | pass hash | Revokes it if live. Replies the same either way. |

*Printing it.* `doors` prints `[[interface]] name = "porter"`, `rfd = 19`. `rfd-check doors` fails until this RFD is accepted (Z6). Printing the setting needs `rfd-check`'s format to carry one; that change is to owned tooling, for his review. Meanwhile a reviewer checks the deployment files by hand (I18).

**M12. The allowlist** *(gate)*. `registry/allowlist.toml` is created by its first entry's pull request. Each `[[entry]]` holds:

- `did`;
- `quote`: his statement that the DID is his, whole;
- `where` and `when`, in the owner record (I5; fact 1b).

*How the merged state is read.* Neither the porter nor the world process runs or links git (0006 P3).

- *Taking a snapshot.* A project session, or he, runs a reviewed script in `server`. It fetches `rfd` and, only if the fetch succeeds, writes a *snapshot* into `<data>/allowlist/`. That is outside `<data>/porter/`, and is not the porter's data under M5. It writes into a new directory and renames it into place in one step. The snapshot holds three things: the allowlist file and the terms file, from `origin/main`; that commit's id; and the time of the fetch.
- *Reading it.* The porter reads the snapshot at every sign-in (M8, step 1), and the server at every `admit`. Neither needs a restart or a signal.
- *Failing closed.* Both fail closed (M4) in any of these cases:
  - the snapshot cannot be read, or a file in it is missing or does not parse;
  - its files name different commits;
  - it has no terms file for the configured version;
  - its fetch time is more than 24 hours old.

  A fetch that brings nothing new still renews the fetch time.
- *On a served world,* reading on every call must first be squared with 0011 Z1's rule on configuration read at start. That is for the gate RFD that serves one.

*Removal* (I5) takes effect at the next snapshot, and at most 24 hours after the last one. A removal's pull request is not complete until a project session has taken a snapshot on each machine running a porter, and posted the commit the snapshot records.

*Not proved:* the server's user can fake the snapshot.

**M13. Terms and the warning** *(gate)*. The terms are read from M12's snapshot. The terms version is set in the configuration, which a reviewer checks against `AGENTS.md` (0008 I7). Page `/` shows:

- the terms in full;
- point 4's operator warning, verbatim and set apart;
- the content ceiling (RFD 0005, F15);
- what is recorded, and that it is permanent.

On a test instance, it also says that that instance's records do not carry over to a served world, where he would enrol again. The page comes first at every renewal (0008 I6, I10, I11). At renewal the visitor either accepts the version in force or renews under the one already accepted (I10, step 4).

### 4. Passes

**M14. Issuing, expiring and revoking** *(gate)*. I4's numbers stand.

- *Issuing.* A pass is `ddpass1_` followed by 256 random bits from the operating system, in base32. The porter hashes it with SHA-256, an upstream implementation (H6), and calls `admit`. Only if `admit` succeeds does `/callback` show the pass. The record names the hash function. The server sets the expiry, 30 days, by its own clock.
- *Renewal* is a new sign-in (I6, steps 2 to 6). The `/callback` page lists the account's other live passes, with "revoke these" ticked by default.
- *Revocation by the account.* By `/passes`, while its browser session lives. Or by anyone presenting a pass at `/revoke`, since holding the pass is what proves the account at a door (0008 I13).
- *Revocation by the world process* (W12's handoff). It holds the pass records, so it needs no porter. A pass it finds in a line or a draft, it revokes in its own ledger and store, and it tells the account at its next opening (W7, step 4).
- *A pass a project session finds* (0008 G4, which requires revoking "at once"). The session revokes it at `/revoke`, as the account's act (O6). Revoking all of an account's passes, without presenting them, is Z15's tool. That needs his word under K1 to K5, and is not proposed (O4).
- *Records.* Bindings, acceptances, passes and revocations are ledger records (0006 P32). The live-pass table is rebuilt from the ledger at every start, so a restore never revives a revoked pass.

### 5. His own sign-in

**M15. Keeping his credentials and pass out of session reach** *(gate)*. He may enrol first, with his own DID (0014 N12; fact 1b).

- *His password* is typed only at his provider, in his browser.
- *His tokens and DPoP key* live only in the porter's memory, for one exchange, and the provider session is ended (M8, step 6).
- *His pass* is shown only in the browser that completed the sign-in, and is given to no session or agent harness. A pass is arguably no credential that H1 lists (0009 Y16; 0011 K5). This default treats his as one, the narrower reading (O2).
- *Sessions* are bound by M5.

### 6. Building it

**M16. What still rests on honesty** *(gate)*. While any session can run as the porter's and server's user on their machine, nothing but M5 stops it doing these things:

- connecting to the socket and calling `admit` for any listed DID, his included, with a hash of its own;
- reading the porter's memory;
- driving his browser.

Today that is true of every session on his machine; RFD 0014's N7 does not by itself change it. So no enforcement is claimed until the porter and server run as a user no session shares.

**M17. Order of work in `server`** *(engine)*. Each step is its own pull request, `Gates: none`, `Terms: 1`.

1. *The ledger* (0006 P32), with M14's record types. P32 holds on a test instance too: the second copy is on a different device.
   - Tests: the chained checksum; refusal when either copy fails; replay; a gap keeps the server shut.
2. *The live-pass table and lookup.*
   - Tests: expired, revoked and unknown hashes are refused; a revocation survives a restore.
3. *The interface* (M11), merged after this RFD's acceptance.
   - Tests: each operation; off unless set; an unlisted or stale allowlist refused by the server; a refused ledger write gives no pass; no reply holds a DID or hash; the socket's modes.
4. *The porter*, on an upstream atproto OAuth library under P4's licences. Its DPoP key type goes into `registry/identity.toml` (0014 N2). Tests run against a fake authorization server and PLC directory:
   - a full enrolment;
   - each refusal of M8;
   - a replayed or unknown `state`, and a wrong `iss`;
   - revocation called when advertised;
   - the `Host`, `Origin` and form-token refusals;
   - the snapshot script, and its atomic rename; each refusal of a malformed or inconsistent snapshot; a removal taking effect at the next snapshot; a fetch with nothing new renewing the fetch time; a stale snapshot closing;
   - no token, code, pass or DID appears in the log, the data directory or any response but `/callback`;
   - nothing listens beyond loopback.
5. *His exercise,* on a test instance on his machine, once his DID is listed, starting with a fresh snapshot, and with the ledger's second copy on a second device such as an external drive (P32): the first real test of O1. He does it himself (M5). It is reported in an issue naming no DID.

**M18. What is not proved** *(engine)*. 0008 I2's "What a DID does not prove" applies, and M16's list. Also:

- the porter cannot tell whose browser it serves;
- any local process or web page can use up the global limits, locking him out a while;
- the consent screen names a generic "localhost" client, which any local program can also present;
- the browser-session cookie is not isolated by port (`SameSite` ignores ports), so another local server his browser visits could, for 10 minutes, list and revoke his passes;
- the server's clock decides expiry (0006 P22).

## What this leaves open

Handed on by name:

- SSH keys and the SSH door (0012 W4, O3);
- telnet (W3);
- outsiders and commitment entries (0008 I5, O6);
- the PDS and the bridge (0014 N10, N13);
- public exposure (gate 3);
- passes for project sessions' accounts (O3);
- Z15's account-wide revocation tool (O4);
- `rfd-check` printing an interface's setting (M11).

## Alternatives

- **A hosted client now:** inside his reserve; needs DNS, a host and TLS (O1).
- **Proving a DID by a record in its repository** (0008): not atproto OAuth.
- **Pass records kept by the porter:** two stores, and no revocation by the world process alone.
- **Reading the allowlist only at start:** removals wait on a restart (I5).

## Open questions

**For the project owner.** Each has an unanswered default: the narrower choice, except O6, as it says. A bare "Approved." answers none of them.

- **O1. If Bluesky refuses a local-only client (M10).** The options:
  - (a) a hosted `client_id`, with M10's list from you, plus a gate 3 RFD if it is reachable from outside;
  - (b) moving your account (you said "I believe I'll keep it there");
  - (c) the record-in-repository alternative, by a gate RFD.

  Note that the consent screen will show "localhost". *Unanswered:* nothing is hosted, and the porter waits.
- **O2. Your pass and agents (M15).** Should it go to a session you run, as any operator's does (0008 I6, step 6)? *Unanswered:* no; yours alone.
- **O3. Passes for project sessions' accounts.** RFD 0013 E1 expects them, "proved by passes". But passes come only from a sign-in, and one DID has one account (0008 I2, I4). This is a gap between accepted RFDs; closing it takes a `gate` RFD. *Unanswered:* none are issued, and sessions keep the milestone's door.
- **O4. Z15's tool to revoke all of an account's passes.** *Unanswered:* not proposed now. It comes with the first gate RFD that serves a door, as part of that RFD's way back.
- **O5. Where the porter runs later (0008 O8, second part).** *Unanswered:* on your machine, on loopback, beside a test instance.
- **O6. Is a session's `/revoke` a tool?** One reading: a bearer's revocation is the account's own act (0008 I4, I13), which G4 requires at once. On that reading it is not a back-door tool, and K2 does not apply. The other reading: it is Z15's tool, so it needs its own entry. K2 then bars it from loopback, and a found pass could not be revoked until the tool exists. *Unanswered:* the account's act, as M14 has it. This is not the narrower choice; it is the wider reading of Z15, chosen as the safer default because the narrower reading leaves G4, a fixed rule, unmet.
