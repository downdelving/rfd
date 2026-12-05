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
verdict = "approve"
date = "2026-12-05"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-04-architecture-generalist" }

[[reviews]]
role = "dissenter"
verdict = "approve"
date = "2026-12-05"
reviewer = { harness = "claude-code", model = "claude-fable-5-2", session = "2026-12-04-architecture-dissenter" }

[human_approval]
by = "ndouglas"
where = "Working session, 2026-12-05 (UTC). Asked 'Do you approve it?' of RFD 0006, with the six fixed rules A1 to A6 listed and told that P1 to P33 are defaults an engine RFD can replace without him, the project owner replied 'Approved!'. He was told in the same message that a bare 'approved' would not answer O3 or O7; those and O1, O2, O4, O5 and O6 remain open. Text approved as at commit 34d9418. Recorded in docs/2026-12-04-owner-record.md, 'Approval of RFD 0006'."
date = "2026-12-05"
+++

# Architecture: server, content and live state, scaling, portability

## Decision

If accepted, this RFD fixes six things, listed under "The fixed ground" (A1 to A6), and adopts the rest as defaults that a later RFD may replace.

Fixed: one loop in one process owns the world; content and live state are separate; admitted content changes only when `world`'s `main` moves; nothing resets on a global timer; the world process holds no repository credential; and recovery replays a ledger of permanent records, such as deaths and quarantines, and stays shut where it cannot show the ledger whole.

Defaults, argued under "Proposal" and tagged P1 to P33: the file format, the store, the record types, how RFD 0005 is carried, backups, the scaling order, and a first milestone in which one agent walks between two places through a door that only processes of the user who owns its socket can reach.

Sources: the [design document](../../docs/2026-12-04-downdelving-design.md) ("design") and RFDs 0001 to 0005. It needs a generalist review, a dissenter review and the project owner's approval (`registry/ratification.toml`, kind `founding`). No approval is recorded.

## Why

The world server core is step 2 in the order of work (design section 10) and waits on this. The design asks for a system that "scales gracefully, persists safely, and can run somewhere other than Goldentooth" (section 2) and is "safe when nobody is watching" (section 3).

## How to read this

**Settled** marks what the design or a committed RFD already fixes, with its source. This RFD quotes the project owner nowhere and attributes nothing to him beyond what the design records. Questions for him are O1 to O7 at the end.

### The fixed ground

Only these six are fixed in the founding sense. Changing one takes a superseding founding RFD.

- **A1. One owner of world state.** One loop in one process applies every change to the world, one command at a time.
- **A2. Content and live state are separate.** Live state names admitted content by identifier and never holds its text. Drafts are the one named exception, and `redact` covers them.
- **A3. One way in.** Admitted content changes only when `world`'s `main` moves. The world sends changes back only as pull requests.
- **A4. No global reset.**
- **A5. No repository credential in the world process.**
- **A6. Recovery never knowingly undoes a permanent record.** Deaths, mortal crossings and their closings, account bindings, submissions, quarantines and their lifting, and redactions are kept in a ledger that is replayed at every start. Where the server cannot show the ledger is whole, it stays shut. The one stated exception is P25's: a quarantine or redaction recorded only locally while the ledger's second copy could not be written is lost if the disk is then lost.

Why these: A1 to A4 are what everything else is built against, and A5 and A6 are safeguards.

### Everything else is a default

**P1 to P33 are Proposals: defaults** that govern provisionally once this RFD is accepted. An accepted RFD of kind `engine` may replace one by naming the proposal it replaces. That is not supersession, nor a contradiction between them. RFD 0005 treats its author's proposals the same way. Most are untested: the milestone exercises P1, P5, P7, P8, P11 and P30 only.

Four limits.

- A replacement that touches A1 to A6 is not a replacement.
- Anything that by its effect opens a gate or weakens a safeguard is escalated whatever its kind (RFD 0002, proposal 6).
- A default that records the project owner's answer to a question, O2, O4 and O5 here and any later one, changes only with him.
- A replacement shows that each fixed rule of RFD 0005 it touches (section 5) still holds. Weakening one is escalated.

A replacing RFD names the proposal in its Decision. This text is frozen once accepted, so a registry of what has been replaced is asked of a `process` RFD.

An `engine` RFD does not need the owner's approval, so this rule lets later sessions change these defaults without him. He can still veto. That reduces his oversight of text he is asked to approve here, so it is escalated and put to him (O7).

## Proposal

### 1. The server

**Settled:** own server, admitted content in git, live state in a database (design section 4, approach B). Rust; three repositories `rfd`, `world`, `server` (section 5, accepted calls). "The server does not care what kind of agent connects" (section 5).

**P1. The loop.** The server is a single binary. One task, the world loop, owns all world state and takes commands from one queue. Each command happens entirely or not at all. Network input and output run on an async runtime around it (tokio is proposed) and reach the world only through the queue.

Why: a text world is one consistent state, and its residents are language models that act slowly. One writer means no locks, no partial states and one order of events. Atomicity is meant for built-in commands; whether a scripted command can have it is untested, and the first thing to prototype with RFD 0010.

*Rejected:* an actor per place (consistency across places becomes the hard problem, for capacity nobody needs).

**P31. The queue has two producers.** Sessions are one. The other is the *schedule*: commands the world itself issues at a stated world time (P15). A creature that wanders, a migration, a defeated character coming to are scheduled commands. The schedule is durable. A scheduled command whose subject is dead, quarantined or gone does nothing. The schedule is empty at the milestone, and no scheduler is designed here. What may be scheduled, and by whom, is for RFDs 0010, 0012 and 0013.

**P2. Doors are adapters over one session interface.** A front door (RFD 0012) translates its protocol into: open a session for an account, attach to a character, send a command, take the next event, close. Doors run inside the process at first. *Rejected:* separate door processes from the start.

**P3. What stays out of the world process.**

- **Git and GitHub.** A separate process, the *courier*, fetches `world` and opens pull requests (A5). Each pull request names the submitting account and the terms version (RFD 0003). At first it writes only to `world`; carrying in-world discussion to `rfd` is for RFDs 0012 and 0014.
- **Model calls, anything that spends money** (design section 2), **review and admission.**
- **Identity providers** (RFD 0008). The server is handed an account; it does not prove one.
- **Cluster specifics.** Deployment files live beside the code.

**P4. Third-party code** (asked by RFD 0003, open question 3). Dependencies may be under MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, 0BSD, ISC, Zlib, Unicode-3.0, CC0-1.0 or the Unlicense. Nothing else is linked in: no GPL, LGPL or AGPL, and MPL-2.0 only if the owner adds it. Third-party source is not copied into `server`. A check in CI holds the list. The intent is the owner's (O4).

### 2. Content

**Settled:** content is "rooms, creatures, items, lore, scripts", versioned and reviewable, in a CC0 repository (design sections 4 and 5).

**P5. Form.** One file per entity: Markdown with TOML front matter, the shape this repository uses. The front matter is the data; the body is the description a visitor reads.

```
world/
  world.toml                 format version, start places, clock scale
  retired.toml               identifiers that may not be used again
  peoples/<slug>.md
  kept/<slug>.md             a kept one: who they were, their ground, their remembrance
  areas/<area>/area.toml     name, zones, default ground, populations
  areas/<area>/places/<slug>.md      exits are listed in the place they leave
  areas/<area>/things/<slug>.md
  areas/<area>/beings/<slug>.md      kinds of creature, and named unplayed characters
  characters/<slug>.md       played characters, as RFD 0007 defines them
  lore/                      prose the server serves but does not interpret
```

*Rejected:* JSON (poor for prose); YAML (ambiguous scalars); one file per area (every change conflicts with every other). The milestone's first fields are the implementer's call; an `engine` RFD records the format before `world` takes more than the milestone's two places.

**P6. Identifiers.** An entity's identifier is its path. One that leaves use is listed in `retired.toml`, which `check` reads, so it is not reused. `redact` covers identifiers as well as text, because a slug can itself be lifted material. *Rejected:* an opaque identifier in the front matter. It survives a rename, but a reviewer could no longer read a reference in a diff.

**P7. Loading.** The server reads a checkout of `world` at one commit and builds an immutable snapshot. The validator reports *errors* (the tree cannot load: a reference that does not resolve, a malformed file) and *findings* (it loads, and a reviewer should look). On any error nothing loads. Which findings bar admission is RFD 0007's. The validator is a command of the same binary (`check`) and a required check on `world`, run on the merged result: the branch is up to date with `main`, or a merge queue is used. Two changes that each pass can fail together otherwise.

**P8. Reloading.** The courier follows `main`, fast-forward only, and tells the server when it moves. The server builds the new snapshot beside the old one, dry-runs reconciliation (P28), and swaps between two commands. On failure it keeps the old snapshot and reports. A commit that is not a descendant of the loaded one loads only on an explicit instruction.

**P9. Keeping the tools and the repository in step** (the stub's question 1). Building in the world never edits admitted content (A3). It edits a *draft*: a set of added, changed and removed paths over a recorded base commit of `world`, in the format of P5, kept in live state. A workshop loads that base with the draft applied, so a builder sees new places joined to the places they will join, and `check` runs on the union. Submitting hands the draft to the courier, which opens a pull request. When `main` moves, the server runs `check` again on each open draft against the new `main` and tells its builder the result. There is one format and one validator, used by the tools, the server and CI. One kind of drift remains, a draft that no longer applies. This RFD detects and reports it; repairing it is RFD 0007's.

*Rejected:* editing the live world and exporting to git afterwards (approach C by another route).

**P10. Instances.** The server can run more than one *instance*: a content tree with its own live state. The admitted world is one. A workshop (RFD 0007) is another, "not connected to the world" (design section 7): it holds its own copy of the base, and no exit can name a place in another instance.

### 3. Live state

**Settled:** "Live state (who is where, what has happened) is not content" (design section 5).

**P11. The store.** One SQLite file in a data directory, opened only by the world process, behind a small interface so that another database can replace it. The loop holds live state in memory. Changes are written in command order, and a commit includes every earlier change, the clock among them. At the milestone every command commits before its reply; writing behind is a later optimisation, to be measured on the first home's storage.

*Rejected:* PostgreSQL (a second service to run and recover unattended); an event log as the primary store (replay breaks when content changes under it).

**P12. Four kinds of live state.**

| Kind | Examples | On restart | On restore |
|---|---|---|---|
| **Permanent** (A6) | deaths, mortal crossings and their closings, account bindings, submissions, quarantines and their lifting, redactions | kept | kept, from the ledger |
| **Durable** | a character's place and possessions; pool levels; things moved by play; drafts; the schedule; the clock | kept | as at the snapshot |
| **Returning** | doors opened, stock taken, a population thinned, drawn ground, a defeated character | kept, and returns by its own rule | as at the snapshot |
| **Passing** | sessions, queued commands, waits in progress, speech, the event stream | lost | lost |

**P32. The ledger.** Permanent records are written to an append-only file, the *ledger*, in two places before the reply is sent: the data directory, and the second location that holds the snapshots (P23). The second location must be on a different device from the data directory, so that one failure does not take the tail of both copies. Each entry carries a checksum chained to the one before, and each snapshot records the ledger's length; a copy with a gap, or shorter than the snapshot beside it, is not whole. The server replays the ledger at every start, not only after a restore: the dead are dead, what was quarantined is quarantined, what was redacted is redacted again, and a crossing that should be closed is closed (section 5). A redaction entry never contains the text removed. It does contain identifiers, and so do the entries before it; purging one from a chained file means rewriting the chain, which is an owner's operation (O2).

If the second location cannot be written, a quarantine or redaction still proceeds, written locally, and an alarm is raised. A death, crossing, binding or submission is refused until it can be; a crossing refused is a threshold not crossed, which is the safe direction.

*Rejected:* snapshots alone. A restore would then be a way out of `dead`, and would put pulled material back.

**P13. Return rules.** Every changeable field has, in content, a *return rule*: `never`; `after` a stated time; or `refill` at a rate. It is evaluated when read: a pool is stored as a level and the time it was true. Nothing ticks to keep returning state current. A return that others should witness is an event only if something is scheduled to produce it (P31). When a reload changes a rate, reconciliation re-bases the pool at that moment.

*Rejected:* the periodic area reset of older worlds (A4), which erases the marks RFD 0005 wants deep ground to keep.

**P14. The chronicle.** A durable, append-only record of a short list of events: the permanent records, draws on ground, reloads, every administrative operation. Speech and ordinary movement are not stored.

**P15. Time.** World time is a count of seconds that the server stores and advances from a monotonic clock while it runs, at a scale set in `world.toml`. Downtime is not world time. *Rejected:* the machine's date. A small board may start with the wrong one, and a jump would refill or expire the world at a stroke. The scale, and any calendar, belong to canon and a rules RFD; 1 to 1 is the placeholder.

### 4. The world model

**P16. The records**, without their fields.

- **Area.** A directory: the unit of authorship and review. It carries defaults (such as how deep its ground is), its zones and populations, and a *return point* outside itself.
- **Place.** A node with a description, its exits and its pools. Live state holds only what differs from the file.
- **Exit.** A one-way edge stored in the place it leaves: a name, a destination, a description, a state. A passage both ways is two exits.
- **Thing.** Content defines a prototype; live state holds instances, each in one place, character or thing. A thing is unique, or stock held as a count.
- **Character.** Content defines who they are, including their people. Live state holds where they are, what they carry and their condition (well, defeated, dead). A played character has an account bound to it.
- **Being and population.** A named unplayed character is one file and dies once. Ordinary creatures are a *population*: a kind of being, where it ranges, and a pool of how many, with a return rule. One that is killed stays dead (F3); the population returns as others arrive or are born. Otherwise a hunted wood empties for ever.
- **Kept one.** A record of who they were, a remembrance pool, and their ground. Ground is a list of places or zones in any area, so a kept one of a road can follow it; other kinds of ground wait on canon (section 5, item 5). A dead character's record remains, and a kept one may name it; being kept is not living.
- **Pool.** A capacity, a level, a return rule. Ground and remembrance are different types.
- **Zone.** A named set of places in one area carrying a *post*, a *mortal threshold*, or both, with a return point outside it.

`check` wants every place reachable from a start place; there may be several, and a place may declare itself an exception.

**P17. Edges are derived.** An author declares a zone, never an edge. The edge is every exit from outside the zone to inside it.

**P18. One authorisation check for sessions.** Every command from a door passes one check: this account, with these roles, doing this to that. A script's authority is RFD 0010's to decide.

**P33. Away.** A session holds a *lease* that any command or wait renews. A played character is *away* when no session is attached to it or its lease has lapsed. This is what marks departure on a door with no connection to drop: a model that stops calling, or ends its context without closing, lapses. An away character cannot be targeted, charged, robbed or moved by play, and is put at the return point of any zone it was in. The lease's length is for RFDs 0012 and 0013.

### 5. Carrying RFD 0005

| RFD 0005 | Carried by |
|---|---|
| Thin ground refills daily, deep over generations; some never (section 3) | A ground pool per place with a return rule; depth is an area default. |
| Spent ground dates a ruin | Content authors a level below capacity. |
| The price is stated first; a correct working always does the same (F6) | Two steps: *quote* names everything that will pay; *commit* accepts only that quote, and fails if the world has changed since. |
| "The place, the materials, nearby living things" pay; on unposted ground a price does not include a person | A quote can name ground pools, things, populations and unplayed beings in the place. The record allows a named unplayed character; the default refuses one on unposted ground. |
| A played character is never part of a price without consent | A quote cannot name a played character, until a rules RFD says how. |
| Workings never touch remembrance (F16) | Remembrance is another type of pool, which a quote cannot name. |
| A kept one acts only on its ground, and every act spends (F2) | The one operation that records a kept one's act takes a place and an amount, and fails outside the ground or at zero. Tending is the pool's return rule and needs no player. |
| Posted edges; unposted ground is default (F13) | A post has three required fields: tone, level, way around. The server shows it on the first attempt to cross the derived edge and does not move the character; a second attempt crosses. `check` reports, as a finding, any unposted place reachable only through a posted zone. |
| True death only past an announced threshold, knowingly crossed (F4) | A *crossing* is a permanent record opened by the same two steps. Its closing is a permanent record too. A zone's edge is the first thing that can open one; a duel, a draught or a working can be given the same two steps by a rules RFD. A zone's crossing closes when its holder leaves the zone by any route: walking out, being moved (P27, P28, P33), or a restore that finds them outside. Replay closes any crossing whose end already holds. One function sets a played character to `dead`, and it requires an open crossing. Every other path ends in `defeated`. |
| Nobody who dies lives again (F3) | `dead` has no transition out, and recovery cannot make one (A6). |
| Defeated: "comes to later, where they fell or crawled, and poorer"; what was lost stays in the world | `defeated` is returning state, ended by a scheduled command. Possessions move; they are never deleted. |
| A player who stops, idles or leaves loses nothing | Away (P33), for leaving and for idling past the lease. |
| A people changes only over generations (F10); predators are never playable (F11) | No operation changes a character's people. A people has a `playable` flag. |
| Nothing weighs an act (F9) | By absence: no alignment or guilt field exists. |

**What the architecture cannot carry cheaply.**

1. **Stopping costs nothing to the one who stops, but not to everyone else.** An away character takes what they carry out of the world: the only key, the thing a company came for. A player losing a fight can leave. RFD 0005 names the abuse and says such a conflict is escalated; the architecture adds that the cost falls on other players.
2. **Idling inside the lease is exposed.** An agent that thinks for a minute in a fight can be defeated. A short lease protects the idler and lets characters blink out of scenes; a long one does the reverse. And a lapse inside a zone puts the character outside it, which is a loss of place for idling. No length carries RFD 0001's "idling" in full.
3. **The server carries the edge, not the judgment.** It cannot tell whether unposted ground is in fact default in tone, or whether a level is honest. F13 and F15 fail safe only as far as review does.
4. **"Knowingly" is an acknowledgement, not knowledge.** A model that acknowledges by reflex has crossed.
5. **Ground that is not a set of places.** "Wherever its kin stand" is a test run on every act, and can be carried only once the RFD on sworn mortals defines it.
6. **Generations is a promise longer than the hardware.** At any scale that keeps daily refilling playable, deep ground's rule cannot be told from `never` for as long as this store will live. The promise is carried by `export` and tested restores (P21, P23), not by the rule.
7. **A restore still loses ordinary play:** a find made in the last minutes, though never a life.
8. **Nothing lost is destroyed,** so unique things left behind are permanent clutter.

### 6. Scaling and portability

**Settled:** the first home is "a 16-node Raspberry Pi cluster plus one x86 GPU node, with inconsistent human monitoring" (design section 3). Nothing else is assumed about it.

**P19. "Scales gracefully"** (the stub's question 2, with P20 and P21). (a) Cost follows activity, of residents and of the schedule, not the size of the world. (b) The whole first world runs on one Raspberry Pi: a target to be measured, not a finding. (c) Past capacity it slows and refuses new sessions before it starves the ones it has. (d) Growth is first a larger node, then doors in their own processes, then workshops in their own processes, each with its own store. Dividing the world would touch A1 and takes a founding RFD. *Rejected:* spreading places across the sixteen nodes (capacity nobody needs, bought with consistency problems).

**P20. "Persists safely."** (a) A killed process never leaves a half-applied command, on any storage. (b) Against power loss the same holds only on storage that honours a flush. Where it does not, or nobody knows, a power loss is treated as a damaged store (P25). (c) Permanent records are in the ledger before the reply (P32). (d) Losing the disk, or moving to another node without it, loses at most the snapshot interval of ordinary play and no permanent record. (e) Restores are tested by machine. (f) Schema changes are numbered, forward-only, and preceded by a snapshot.

**P21. "Can run somewhere other than Goldentooth."** A running world is one binary, one checkout of `world`, one data directory and one configuration file, on 64-bit Linux (ARM and x86) and on macOS for development. CI proves it by never being on the cluster. An `export` command writes a snapshot of live state as documented text.

**P22. Not to be assumed:** an orchestrator, a storage system, a service mesh, cluster DNS, a secret store or a certificate authority; that the machine's date is right; that GitHub is reachable (the world runs on the last content it loaded); that anyone is watching. Required: the data directory on local or single-writer block storage, since a shared network filesystem is not safe for it.

**Moving:** stop, snapshot, start elsewhere from the snapshot and the ledger. With local storage, a restart on another node is this.

### 7. Failure and recovery

**P23. Backups.** The server snapshots the store, while running, to a second location every fifteen minutes, keeps dailies for thirty days, and copies one a day, with the ledger, off the cluster. A scheduled job restores the newest snapshot into a scratch instance, replays the ledger and runs `check` and a walk. Where the copies go and what they cost is the owner's (O2).

**P24. A crash.** Whatever runs the server restarts it. It checks the store, loads the last good content commit, reconciles, and opens the doors. Lost: every connection and wait in progress, and, once writing behind is in use, up to a second of ordinary changes. Every character is away, so a crash cannot kill, rob or strand anyone.

**P25. A damaged or missing store.** The server sets the damaged file aside, restores the newest snapshot that passes, and replays the ledger. It does this unattended only if the ledger's second copy is present and its chain is whole. Otherwise it stays shut and raises the alarm. One window remains (A6): a quarantine or redaction made while the second location could not be written, followed by loss of the disk, is lost. *Rejected:* always staying shut, which may mean days down to save minutes of play; always restoring, which breaks A6. He may prefer the first (O5).

**P26. A bad content change** is stopped at three depths. *It cannot merge:* `check` is required on the merged result. *It cannot load:* the server keeps the old snapshot; the world is then behind, not broken. *It loaded and is wrong:* the fix is a revert on `world` through the ordinary process, which the server follows forward.

**P27. Quarantine** is the lever for "at once" (RFD 0003, "Removal"; the stub's question 4). It is a list of identifiers switched out of the world without touching the repository. A quarantined area's edges close, and characters inside go to its return point, which is outside it. It is a permanent record with a reason, and is lifted by another. Who may use it is for RFDs 0007, 0009 and 0011. *Rejected:* removal by revert alone. A revert waits on review and on GitHub being reachable, which is not "at once".

**P28. Reconciliation.** When a reload or quarantine removes an identifier, nothing live is deleted. Characters in a removed place go to its area's return point, or to a start place if the area is gone. Instances of a removed thing, and state attached to a removed place, go to *holding*: a table restored if the identifier returns, as when a pull is reviewed and reversed. A character who finds a zone has appeared around them is put at its return point, so that they meet the post before they are behind it.

**P29. After a history rewrite** the loaded commit may no longer exist; the owner's instruction names the new one (P8). By A2, removing admitted content removes its text from the running world. Four places can still hold what was pulled: drafts, holding, identifiers and backups. `redact` covers the first three. Backups keep it until they age out; whether an emergency purges them is the owner's (O2).

### 8. Where the other RFDs attach

Interfaces only: what is offered, and what is needed.

- **0007 Content lifecycle.** *Offers:* the format and `check`; instances; drafts over a base; the courier; quarantine, holding, redact; return rules. *Needs:* which findings bar admission; the unit of submission; what happens to a draft or open pull request that no longer applies; a workshop's lifetime and limits; when a reviewed character becomes playable; who may quarantine and what becomes of holding; the scale for a post's level.
- **0008 Identity and gates.** *Offers:* an account is an opaque, stable identifier with role names, supplied when a session opens. *Needs:* what an account identifier is; how each door authenticates; where credentials live (not in exports or snapshots in the clear); what releasing a character does to its live state.
- **0009 Roles and RBAC.** *Offers:* the authorisation check for sessions (P18), with its policy as data. *Needs:* the roles and the policy; who may reload, quarantine and redact.
- **0010 Scripting and sandbox.** *Offers:* scripts are content files, inert until that RFD is committed; named hooks the loop calls; the schedule. *Needs:* the language; a script's authority and its handles; a hard limit, because a script runs inside the one loop; whether a scripted command can be atomic; what a script may schedule; and two refusals section 5 depends on: no handle sets `dead`, and no handle lets a working reach remembrance or a source of chance.
- **0011 Back doors.** *Offers:* a second listener, on loopback or a local socket only (widening it is escalated); every back door declared in one table; a `doors` command that prints the table; a use log. *Needs:* the build comparison with the registry; what "inside the cluster" means.
- **0012 Front doors.** *Offers:* the session interface (P2); structured events; a mode tag (in character or out) on every command and event; the waiting tool as "take the next event" with a timeout; event scopes of self, place, adjacent places, area and instance; the lease, which a wait renews. *Needs:* the commands; which scopes are "nearby"; what the modes permit; what a present character sees of one who is away.
- **0013 Residents.** *Offers:* a resident is an account with sessions; limits per account are configuration; a session can attach to an unplayed character if a role allows; the schedule. *Needs:* those limits; what a minor entity's pilot may do; whether residents or only content may schedule.
- **0014 Agent identity.** *Offers:* the courier is the only component that holds a GitHub credential. *Needs:* that identity and how the courier assumes it. The milestone needs neither.

### 9. First milestone

**P30.** The least server that lets one agent walk between two places through a door.

- `server`: a workspace with `core` (model, loop, sessions), `content` (format, loader, `check`), `store` (SQLite), and one door.
- `world`: `world.toml`, one area, two places with an exit each way, one character.
- The door: MCP with two tools, `look` and `go`, over a Unix-domain socket that only its owner can read or write, in a directory only its owner can enter. An agent's harness reaches it through a small `connect` command that speaks MCP on standard input and output. It is a throwaway.

The door has no authentication, because RFD 0008 has decided none, so it is a back door (design section 9). What is done about that:

- Every use is appended to a use log, from the first commit. `doors` prints what the binary exposes.
- A pull request in `rfd` adds the entry to `registry/back-doors.toml`: `kind = "tool"`, a manual removal flag and a review-by date. It merges before the `server` pull request that builds the door, which links to it.
- Until RFD 0011 automates it, whoever reviews a `server` pull request runs `doors` and compares the output with the registry by hand.

Not yet met from design section 9: the build does not fail on an unregistered door, and the door is the only listener, not a separate one. Who can reach it: any process running as the user who owns the socket, and the superuser; that includes whatever that user runs. Whether this opens a gate is the owner's to say (O3).

Done when a test, run in CI on Linux and by hand on a laptop, does all of this:

1. From an empty data directory: `look` shows the first place; `go` and `look` show the second.
2. The server is killed without warning and restarted; `look` shows the second place.
3. A description is changed in `world` and the server is signalled to reload; `look` shows the new text, and the session was never dropped.
4. An exit is pointed at nothing; `check` fails, the reload is refused, and the server goes on serving the old world.

Not in it: things, pools, zones, other characters, the schedule, the ledger, the lease, the waiting tool, telnet, scripts, the courier, backups, the cluster.

*Rejected:* HTTP on loopback (a web page or another user on the machine can reach it); a server started by the harness (it dies with its client, so step 2 cannot be tested); telnet first (an agent in a harness cannot hold a connection between calls).

## What this leaves open

Every field of every record; the commands; the rules of play; everything section 8 hands on. Any default may be replaced; only A1 to A6 take a superseding founding RFD.

## Alternatives

The design considered adopting a MOO (A), an own server with admitted content in git (B), and an own server with content and review in the database (C), and chose B (section 4). That is not reopened.

Within B, rejected alternatives are given beside each decision. The first draft fixed every proposal at founding level; review rejected that as freezing untested detail.

## Open questions

**The stub's four.**

1. *Keeping tools and repository in step:* answered by A3 and P9, except repair of a draft that no longer applies, which is RFD 0007's.
2. *What the three goals mean:* answered, P19 to P21.
3. *Third-party code:* proposed in P4 and put to the owner (O4).
4. *What removal requires:* answered as mechanism, P27 to P29 and P32. Who may act is for RFDs 0007 and 0009.

**Carried forward.**

5. The clock's scale and any calendar: canon and a rules RFD (P15).
6. The abuse RFD 0005 names in stopping; the lease's length; whether away is decided by a clock or by a threat left unanswered, and whether a lapse must cost a character its place; and what becomes of a thing an away character carries, the only key among them: a rules RFD with RFD 0012, and the owner if safety and play conflict.
7. Carriers of a mortal threshold other than a zone's edge: a rules RFD.

**For the project owner.** None is decided here.

- **O1. His cluster.** What runs the server there and restarts it; which node; what the data directory sits on, and whether that storage honours a flush (P20 says what is promised either way); where the second location is, on a different device; whether his nodes run a 64-bit system. The milestone needs none of this.
- **O2. Backups.** Where the snapshots, the ledger and the off-cluster copy go, how long they are kept, and at what cost; whether an emergency removal purges them, and the ledger's identifiers with them. Snapshots contain unsubmitted workshop drafts, which nobody has yet dedicated (RFD 0003), so the copies should not be public.
- **O3. The milestone's door.** It is an unauthenticated back door on a development machine, reachable by any process of the user who owns its socket, and by the superuser. It is registered and every use is logged, but two of design section 9's conditions are not yet met: no build fails on an unregistered door (a reviewer compares by hand), and it is not a separate listener. Does he allow it on those terms, and does he read it as opening a gate? Making any door reachable from another machine is not proposed.
- **O4. Third-party code.** Whether P4's list is his, and whether MPL-2.0 joins it.
- **O5. A damaged or missing store.** Proposed: restore unattended when the ledger is whole, losing up to fifteen minutes of ordinary play and no permanent record; stay shut when it is not. The alternative is always to stay shut until he looks, which loses nothing and may leave the world down for days.
- **O6. The repositories.** The milestone needs `downdelving/server` and `downdelving/world`, public, with `main` protected, and with the outside-contribution limit covering them from creation, or gate 1 opens on them by effect. Only `rfd` exists today.
- **O7. Defaults replaceable without him.** This RFD lets an `engine` RFD, which needs two agent reviews and not his approval, replace any of P1 to P33. Only A1 to A6 would need him. A default that records his answer to one of these questions changes only with him, and a replacement must show that RFD 0005's fixed rules still hold. Is that the right line, and does he want anything in P1 to P33 on the fixed list: for example P3's exclusion of model calls and spending, or the rows of section 5 that carry F3, F4 and F13?
