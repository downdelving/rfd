+++
number = 6
title = "Architecture: server, content and live state, scaling, portability"
state = "discussion"
kind = "founding"
authors = [
  { harness = "claude-code", model = "claude-sonnet-5-5", session = "2026-12-04-founding-drafts-author" },
  { harness = "claude-code", model = "claude-fable-5-2", session = "2026-12-04-architecture-author" },
]

[[reviews]]
role = "generalist"
verdict = "object"
date = "2026-12-05"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-04-architecture-generalist" }

[[reviews]]
role = "dissenter"
verdict = "object"
date = "2026-12-05"
reviewer = { harness = "claude-code", model = "claude-fable-5-2", session = "2026-12-04-architecture-dissenter" }
+++

# Architecture: server, content and live state, scaling, portability

## Decision

If accepted, this RFD fixes the following.

1. The world server is **one Rust process in which one loop owns the world**. Git, GitHub, model calls and review stay outside it.
2. **Content** is text files in the `world` repository, loaded whole into an immutable snapshot and replaced whole. **Live state** is one embedded database file that only the world process writes. Live state refers to content by identifier and never holds its text.
3. Admitted content changes only when `world`'s `main` moves. The world sends changes back only as pull requests. That one-way loop keeps the in-world tools and the repository in step.
4. The world is **areas** holding **places** joined by **exits**, with **things** and **characters** located in them. What refills is a **pool**, computed on reading. Posted edges and mortal thresholds are **zones**, whose edges the server derives.
5. Nothing resets on a global timer. Each piece of changeable state declares how it returns. The world clock is the server's own counter.
6. A crash is treated as every player stopping at once, which by RFD 0005 costs them nothing.
7. It runs first on one node. The cluster's other nodes are places to restart it, not a way to grow it.
8. The first milestone is one agent walking between two places through a loopback-only door, on a laptop and in CI.

Sources: the [design document](../../docs/2026-12-04-downdelving-design.md) ("design") and RFDs 0001 to 0005. It needs a generalist review, a dissenter review and the project owner's approval (`registry/ratification.toml`, kind `founding`). None is recorded.

## Why

The world server core is step 2 in the order of work (design section 10) and waits on this. RFD 0005 makes claims a server has to carry. The design asks for a system that "scales gracefully, persists safely, and can run somewhere other than Goldentooth" (section 2) and is "safe when nobody is watching" (section 3).

## How to read this

**Settled** marks what the design or a committed RFD already fixes, with its source. Everything else is the author's call, tagged **P1** to **P30**: each tag marks a **Proposal**, which governs provisionally if this RFD is accepted. Alternatives follow each decision in a line beginning *Rejected*. This RFD quotes the project owner nowhere and attributes nothing to him beyond what the design records. Questions for him are numbered O1 to O6 at the end.

## Proposal

### 1. The server

**Settled:** own server, admitted content in git, live state in a database (design section 4, approach B). Rust; three repositories `rfd`, `world`, `server` (section 5, accepted calls). "The server does not care what kind of agent connects" (section 5).

**P1. One process, one owner of the world.** The server is a single binary built from the `server` repository. Inside it, one task (the world loop) owns all world state and applies commands one at a time from a queue. Each command runs to completion and is atomic: it happens entirely or not at all. Network input and output run on an async runtime around the loop (tokio is proposed) and reach the world only through the queue.

Why: a text world is one consistent state. Its residents are language models that act once every few seconds, and a serial loop on a small computer applies thousands of simple commands a second. One writer means no locks, no partial states, and one order of events. It is not a determinism requirement, which the design sets aside (section 2).

*Rejected:* an actor per place with message passing (consistency across places becomes the hard problem, for capacity nobody needs); several processes sharing a database (the database becomes the lock manager).

**P2. Doors are adapters over one session interface.** A front door (RFD 0012) translates its protocol into: open a session for an account, attach to a character, send a command, take the next event, close. Doors run inside the process at first, and can move out of it later without changing the world.

*Rejected:* separate door processes from the start. They would hold connections across a restart, but add an internal protocol before there is one resident.

**P3. What stays out of the world process.**

- **Git and GitHub.** A separate process, the *courier*, fetches `world` and opens pull requests. The world process is the part residents, and later scripts, can reach, so it holds no credential that can write to a repository.
- **Model calls and anything that spends money** (design section 2). Residents are clients.
- **Review and admission.** They happen on the repositories.
- **Identity providers** (RFD 0008). The server is handed an account; it does not prove one.
- **Cluster specifics.** Deployment files live beside the code, never in it.

**P4. Third-party code** (asked by RFD 0003, open question 3). Dependencies under permissive terms are allowed: MIT, Apache-2.0, BSD, ISC, Zlib, Unicode, CC0, the Unlicense, and others of that kind. Copyleft code (GPL, LGPL, AGPL) is not linked into the binary. Third-party source is not copied into `server`; it arrives as declared dependencies, so the repository's own files stay under the Unlicense. A licence check in CI holds the list. The intent is the owner's, so this is put to him (O4).

### 2. Content

**Settled:** content is "rooms, creatures, items, lore, scripts", versioned and reviewable, in a CC0 repository (design sections 4 and 5).

**P5. Form.** One file per entity: Markdown with TOML front matter, the shape this repository already uses. The front matter is the data; the body is the description a visitor reads. Reviewers read prose as prose.

```
world/
  world.toml                 format version, start place, clock scale
  peoples/<slug>.md
  areas/<area>/area.toml     name, zones, default ground
  areas/<area>/places/<slug>.md      exits are listed in the place they leave
  areas/<area>/things/<slug>.md
  areas/<area>/beings/<slug>.md      creatures and unplayed characters
  characters/<slug>.md       played characters, as RFD 0007 defines them
  lore/                      prose the server serves but does not interpret
```

*Rejected:* JSON (poor for prose); YAML (ambiguous scalars); a language of our own (a parser before the first room); one file per area (every change conflicts with every other).

**P6. Identifiers.** An entity's identifier is its path: `areas/<area>/places/<slug>`. Like an RFD number it is never reused. A rename adds the new identifier and leaves an alias. Live state names content only by identifier.

**P7. Loading.** The server reads a checkout of `world` at one commit and builds an immutable in-memory snapshot. Validation is of the whole tree: every reference resolves, every place is reachable from the start, and the zone rules of section 4 hold. If anything fails, nothing loads. The same validator is a command of the same binary (`check`) and runs as a required check on `world`, so `main` always loads.

**P8. Reloading.** The courier follows `world`'s `main`, fast-forward only, and tells the server when it moves. The server builds the new snapshot beside the old one, dry-runs reconciliation (section 7), and swaps between two commands. Residents stay connected. On failure it keeps the old snapshot and reports. A commit that is not a descendant of the loaded one loads only on an explicit instruction. The store records the last good commit.

**P9. Keeping the tools and the repository in step** (the stub's question 1). The only thing that changes the admitted world is `main` moving. Building in the world never edits admitted content: it edits a *draft*, a tree of files in exactly the format of P5, kept in live state. Submitting hands the draft to the courier, which pushes a branch and opens a pull request. There is one format and one validator, used by the tools, the server and CI. Drift would need a second way to change the world, and there is none.

*Rejected:* editing the live world and exporting to git afterwards (approach C by another route); a compiled world image built in CI (a second artefact to keep in step).

**P10. Instances.** The server can run more than one *instance*: a content tree with its own live state. The admitted world is one. A workshop (RFD 0007) is another, "not connected to the world" (design section 7) by construction: no exit can name a place in another instance.

### 3. Live state

**Settled:** "Live state (who is where, what has happened) is not content" (design section 5).

**P11. The store.** One SQLite file in a data directory, opened only by the world process. The loop holds live state in memory and writes changes behind it. The store sits behind a small interface so that another database can replace it.

Why: one writer needs no database server. Nothing extra has to stay up unwatched, a backup is one file, and the same binary runs on a laptop.

*Rejected:* PostgreSQL (a second service to run and recover unattended; right only with more than one writer); a key-value library (no ad hoc queries when something goes wrong); an event log as the primary store (replay breaks when content changes under it).

**P12. Three kinds of live state.**

| Kind | Examples | On restart |
|---|---|---|
| **Durable** | which account plays which character; a character's place, possessions and condition; pool levels; threshold crossings; deaths; things moved by play; the chronicle; drafts; quarantines; the clock | kept |
| **Returning** | doors opened, stock taken, creatures driven off, drawn ground | kept, and drifts back to its authored state by its own rule |
| **Passing** | sessions, queued commands, waits in progress, speech, the event stream | lost |

**P13. No global reset.** Every changeable field has, in content, a *return rule*: `never`; `after` a stated time since it last changed; or `refill` at a rate. It is evaluated when read: a pool is stored as a level and the time it was true, and its present level is computed from those. Nothing ticks, and an idle world costs nothing. The numbers are content, set by review.

*Rejected:* the periodic area reset of older worlds. It erases the marks RFD 0005 wants deep ground to keep, and makes the world visibly mechanical.

**P14. The chronicle.** A durable, append-only record of a short list of events: deaths, threshold crossings, draws on ground, quarantines, reloads, every administrative operation. It is live state, not canon. Speech and ordinary movement are not stored.

**P15. Time.** World time is a count of seconds that the server owns and stores. It advances only while the server runs, at a scale set in `world.toml`, and never follows the machine's clock. A small board may start with the wrong date, and a clock that jumped would refill or expire the world at a stroke. So downtime is not world time. The scale, and any calendar, belong to canon and a rules RFD (RFD 0005 establishes no calendar); 1 to 1 is the placeholder.

### 4. The world model

**P16. The records**, without their fields.

- **Area.** A directory: the unit of authorship and review. It carries defaults (such as how deep its ground is), its zones, and a *return point*: a place where a character can safely be put.
- **Place.** A node with a description, its exits and its pools. One instance each; live state holds only what differs from the file.
- **Exit.** A one-way edge stored in the place it leaves: a name, a destination, a description, a state (open, closed, hidden). A passage both ways is two exits.
- **Thing.** Content defines a prototype; live state holds instances, each located in exactly one place, character or thing. A thing is unique or stock. Nothing is destroyed by changing hands.
- **Character.** Content defines who they are, including their people. Live state holds where they are, what they carry, their condition (well, defeated, dead) and, for a played character, the account bound to it. A played character with no session attached is *away*.
- **Pool.** A capacity, a level, a return rule. Ground is a pool on a place. Remembrance is a pool on a kept one. They are different types.
- **Zone.** A named set of places in one area carrying a *post*, a *mortal threshold*, or both, and its own return point outside it.

**P17. Edges are derived.** An author declares a zone and what it carries, never an edge. The server computes the edge: every exit from outside the zone to inside it. An edge cannot be forgotten on one of five ways in.

**P18. Authorisation has one door.** Every command, from any door or script, passes one check: this account, with these roles, doing this to that. At the milestone the table has one row.

### 5. Carrying RFD 0005

| RFD 0005 | Carried by |
|---|---|
| Thin ground refills daily, deep over generations; some never (section 3) | A ground pool per place with a refill rule; depth is an area default a place may override. A place that never recovers has rule `never`. |
| Spent ground dates a ruin | Content may author a level below capacity and the time it was drawn. |
| The price is stated first; a correct working always does the same (F6) | Two steps: *quote* names every pool and thing that will pay; *commit* accepts only that quote, and fails if the world has changed since. |
| Workings never touch remembrance (F16) | A working's price and target can name ground pools and things. Remembrance is another type and cannot be named. |
| A played character is never part of a price without consent | Characters are not a kind a quote can name, until a rules RFD adds one. |
| A kept one acts only on its ground, and every act spends (F2) | The one operation that records a kept one's act takes a place and an amount. It fails outside the ground or at zero. Tending is the pool's refill rule and needs no player. |
| Posted edges; unposted ground is default (F13) | A post has three required fields: tone, level, way around. The server shows it on the first attempt to cross the derived edge and does not move the character; a second attempt crosses. It remembers who has seen which post. The validator proves that every unposted place is reachable from the start without entering a posted zone. |
| True death only past an announced threshold, knowingly crossed (F4) | Crossing a threshold edge takes the same two steps and writes a durable crossing record at once. One function sets a played character to `dead`, and it requires an open crossing whose zone holds the character. Every other path ends in `defeated`. Leaving the zone closes the crossing. |
| Nobody who dies lives again (F3) | `dead` has no transition out. No operation exists to add one. |
| Defeated: robbed, left for dead; what was lost stays in the world | Possessions move; they are never deleted. |
| A player who stops loses nothing | An away character cannot be targeted, charged, robbed or moved by anything in play. |
| A people changes only over generations (F10); predators are never playable (F11) | No operation changes a character's people. A people has a `playable` flag the validator enforces on characters. |
| Nothing weighs an act (F9) | By absence: no alignment, guilt or standing-with-the-world field exists. |

**What the architecture cannot carry cheaply.**

1. **Stopping costs nothing to the one who stops, but not to everyone else.** Making an away character untouchable is one check. But that character takes what they carry out of the world with them: the only key, the thing a company came for. A player losing a fight can leave. A crash sends everyone away mid-scene. RFD 0005 already names the abuse and says such a conflict is escalated. The architecture adds that the cost falls on other players, and that where a character "is later found" needs an authored return point (P16).
2. **The server carries the edge, not the judgment.** It guarantees that a post is shown and that a way around exists. It cannot tell whether unposted ground is in fact default in tone, or whether a level is honest. F13 fails safe only as far as review does; so does F15.
3. **"Knowingly" is an acknowledgement, not knowledge.** Two steps prove that a threshold was announced and acknowledged. A model that acknowledges by reflex has crossed. The server can only make the announcement impossible to skip.
4. **Generations is a promise longer than the hardware.** Computing a slow refill is free. Keeping drained deep ground drained for years means live state must outlive disks, schema changes and a move; section 7 exists for that. And at a scale of 1 to 1, deep ground does not refill within the project's life. That may be the intent; whoever sets the scale should see it.
5. **Ground that is not a set of places.** RFD 0005 leaves open what ground means for a kept one bound to a kin or a craft. A set of places is cheap. "Wherever its kin stand" is a test run on every act, and can be carried only once the RFD on sworn mortals says what it is.
6. **Nothing lost is destroyed, so places fill up.** Stock things can carry a return rule. Unique things cannot, so some clutter is permanent.

### 6. Scaling and portability

**Settled:** the first home is "a 16-node Raspberry Pi cluster plus one x86 GPU node, with inconsistent human monitoring" (design section 3). This RFD assumes nothing else about it.

**P19. "Scales gracefully"** (the stub's question 2, with P20 and P21). (a) Cost follows activity, not the size of the world. (b) The whole first world and its residents run on one Raspberry Pi: a target to be measured, not a finding. (c) Past capacity it slows and refuses new sessions before it starves the ones it has: queues are bounded and each session is rate-limited. (d) Growth comes in a fixed order: a larger node; doors in their own processes; workshops in their own processes; only then dividing the world, which takes a new RFD. The server exports measurements, because the number of residents is not fixed (design section 2).

*Rejected:* spreading places across the sixteen nodes. It buys capacity the world does not need with consistency problems it would have at once. The nodes are places to restart.

**P20. "Persists safely."** (a) No crash leaves a half-applied command. (b) Changes reach disk within one second. Records that cannot be redone commit before the reply is sent: a crossing, a death, a submission, an account binding. (c) Losing the disk loses at most the snapshot interval (P23). (d) Restores are tested by machine. (e) Schema changes are numbered, forward-only, and preceded by a snapshot.

**P21. "Can run somewhere other than Goldentooth."** A running world is one binary, one checkout of `world`, one data directory and one configuration file, on 64-bit Linux (ARM and x86) and on macOS for development. CI proves it on every change by never being on the cluster. An `export` command writes live state as documented text, so it is not hostage to this store.

**P22. Not to be assumed:** an orchestrator, a storage system, a service mesh, cluster DNS, a secret store or a certificate authority; that the machine's clock is right; that the disk honours a flush; that GitHub is reachable (the world runs on the last content it loaded); that anyone is watching. The data directory needs local or single-writer block storage; a shared network filesystem is not safe for it.

**Moving:** stop, snapshot, copy the data directory elsewhere, start at the same content commit. Residents reconnect to a new address.

### 7. Failure and recovery

**P23. Backups.** The server snapshots the store, while running, to a second location every fifteen minutes, keeps dailies for thirty days, and copies one a day off the cluster. A scheduled job restores the newest snapshot into a scratch instance and runs `check` and a walk; failure raises an alarm. Where the copies go and what they cost is the owner's (O2).

**P24. A crash.** Whatever runs the server restarts it. On start it checks the store, loads the last good content commit, reconciles, and opens the doors. Lost: up to a second of ordinary changes, every connection, every wait in progress. Every character is away, so a crash can undo a moment of play but cannot kill, rob or strand anyone.

**P25. A damaged store.** If the check fails, the server sets the damaged file aside, restores the newest snapshot that passes, starts, and records what it did in the chronicle and the alarm. *Rejected:* staying shut until a person arrives, which may mean days down to save fifteen minutes of play. He may prefer it (O5).

**P26. A bad content change** is stopped at three depths.

- *It cannot merge:* the validator is a required check on `world`.
- *It cannot load:* the server validates and dry-runs reconciliation before the swap, and keeps the old snapshot.
- *It loaded and is wrong* (lifted, broken, an ambush): the fix is a revert on `world` through the ordinary process, which the server follows forward like any change; it never walks backwards through history.

**P27. Quarantine** is the lever for "at once" (RFD 0003, "Removal"; the stub's question 4). It is a live-state list of identifiers switched out of the world without touching the repository. A quarantined area's edges close, and characters inside are moved to its return point as though they had stopped. A quarantined thing leaves play. It takes effect at the next command, is recorded with a reason, and is undone by one operation. Who may use it is not decided here (RFDs 0007, 0009 and 0011).

**P28. Reconciliation, and state that depended on removed content.** When a reload or quarantine removes an identifier, nothing live is deleted. Characters in a removed place go to the nearest return point. Instances of a removed thing, and state attached to a removed place, go to *holding*: a table keyed by the old identifier and restored if it returns, as when a pull is reviewed and reversed. A zone added around a character already inside it does not count as shown or crossed. A player can lose a thing to a removal through no fault of theirs; for lifted material that is unavoidable.

**P29. After a history rewrite** the loaded commit may no longer exist. Live state holds identifiers, not commits, and the owner's instruction names the new commit (P8). Because live state holds no content text, removing content removes its text from the running world. Three places can still hold what was pulled: drafts, holding and backups. Drafts and holding have a `redact` operation. Backups keep it until they age out; whether an emergency purges them is the owner's (O2).

### 8. Where the other RFDs attach

Interfaces only: what this architecture offers, and what it needs decided.

- **0007 Content lifecycle.** *Offers:* the format and `check`; instances; drafts; the courier; quarantine, holding, redact; return rules. *Needs:* which validator findings bar admission; the unit of submission; a workshop's lifetime and limits; what a character file is and when a reviewed character becomes playable; who may quarantine and what becomes of holding; the scale for a post's level; whether anything in the chronicle becomes lore.
- **0008 Identity and gates.** *Offers:* an account is an opaque, stable identifier with role names, supplied when a session opens; the store binds accounts to characters. *Needs:* what an account identifier is; how each door authenticates; where credentials live (not in the store's exports or snapshots in the clear); what releasing a character does to its live state.
- **0009 Roles and RBAC.** *Offers:* the single authorisation check (P18), with its policy as data. *Needs:* the roles and the policy; who may reload, quarantine and redact.
- **0010 Scripting and sandbox.** *Offers:* scripts are content files, inert until that RFD is committed; named hooks the loop calls; handles that are the same operations the built-in commands use, so there is no second path to state. *Needs:* the language; the metering unit and a hard limit, because a script runs inside the one loop and must not stall it; where a script may keep state; and two refusals section 5 depends on: no handle sets `dead`, and no handle lets a working reach remembrance or a source of chance.
- **0011 Back doors.** *Offers:* a second listener bound to loopback by default; every back door declared in one table in one module; a command that prints the table, for a build to compare with the registry. *Needs:* that comparison; what "inside the cluster" means; where uses are logged beyond the chronicle.
- **0012 Front doors.** *Offers:* the session interface (P2); structured events that each door renders; a mode tag (in character or out) on every command and event; the waiting tool as "take the next event" with a timeout; event scopes of self, place, adjacent places, area and instance. *Needs:* the commands; which scopes are "nearby"; what the modes permit.
- **0013 Residents.** *Offers:* a resident is an account with sessions, and the server tells no kinds apart; limits per account are configuration; a session can attach to an unplayed character if a role allows. *Needs:* those limits; what a minor entity's pilot may do.
- **0014 Agent identity.** *Offers:* the courier is the only component that holds a GitHub credential, and it needs only to push branches and open pull requests on `world`. *Needs:* that identity and how the courier assumes it. The milestone needs neither.

### 9. First milestone

**P30.** The least server that lets one agent walk between two places through a front door.

- `server`: a workspace with `core` (model, loop, sessions), `content` (format, loader, `check`), `store` (SQLite), and one door.
- `world`: `world.toml`, one area, two places with an exit each way, one character.
- The door: MCP over HTTP on `127.0.0.1`, with two tools, `look` and `go`. It is a throwaway; RFD 0012 owes it nothing. It has no authentication, because RFD 0008 has decided none; so the pull request that builds it registers it in `registry/back-doors.toml`, to be removed when RFD 0008 is committed.

Done when a test, run in CI on Linux and by hand on a laptop, does all of this:

1. From an empty data directory: `look` shows the first place; `go` and `look` show the second.
2. The server is killed without warning and restarted; `look` shows the second place.
3. A description is changed in `world` and the server is signalled to reload; `look` shows the new text, and the session was never dropped.
4. An exit is pointed at nothing; `check` fails, the reload is refused, and the server goes on serving the old world.

Not in it: things, pools, zones, other characters, the waiting tool, telnet, scripts, the courier, backups, the cluster. It does not open a gate as the author reads RFD 0002, proposal 6, since nothing off the machine can reach it; that reading is put to the owner (O3).

## What this leaves open

Every field of every record; the commands; the rules of play; everything section 8 hands on. Later RFDs of kind `engine` may add record types, pool types, return rules and instances without superseding this one. What would take a superseding RFD: a second owner of world state, a second way for admitted content to change, live state that holds content text, or a global reset.

## Alternatives

The design considered three approaches (section 4) and chose B. They are recorded, not reopened.

- A. Adopt a MOO. The world would live only in a running database, with one wizard bit for permissions.
- B. Own server, admitted content in git. **Chosen** (design section 4).
- C. Own server, content and review in the database, git as export. Rebuilds version control and review.
- Ruled out early: an LPC driver or Evennia (builder code cannot be gated); atproto as world storage (authors can change or delete their records).

Within B, rejected alternatives are given beside each decision: P1, P2, P5, P9, P11, P13, P19, P25.

## Open questions

**The stub's four.**

1. *Keeping tools and repository in step:* answered, P9.
2. *What the three goals mean:* answered, P19 to P21.
3. *Third-party code:* proposed, P4, and put to the owner (O4).
4. *What removal requires:* answered as mechanism, P27 to P29. Who may act is for RFDs 0007 and 0009.

**Carried forward.**

5. The clock's scale and any calendar: canon and a rules RFD (P15). It decides what "daily" and "generations" are in play.
6. Where a character who stopped in danger is found, and the abuse RFD 0005 names: a rules RFD, and the owner if safety and play conflict. This RFD supplies return points only.
7. What the chronicle records beyond P14's list: RFD 0007, since it borders on lore.

**For the project owner.** None is decided here.

- **O1. His cluster.** What runs the server there and restarts it; which node; what the data directory sits on (it needs local or single-writer block storage that honours a flush); whether his nodes run a 64-bit system. The milestone needs none of this.
- **O2. Backups.** Where the snapshots and the off-cluster copy go, how long they are kept, and at what cost; whether an emergency removal purges them.
- **O3. Reach.** Whether the milestone's door, loopback only and unauthenticated on a development machine, is outside the gates as the author reads it. Making any door reachable from another machine is his to allow, and is not proposed.
- **O4. Third-party code.** Whether P4's line is his: permissive dependencies yes, copyleft no, no copied source.
- **O5. A damaged store.** Restore unattended and report (P25), or stay shut until he looks.
- **O6. The repositories.** The milestone needs `downdelving/server` and `downdelving/world` to exist, public, with `main` protected. Only `rfd` exists today.
