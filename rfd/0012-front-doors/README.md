+++
number = 12
title = "Front doors: telnet, SSH and MCP; in-character and out-of-character modes"
state = "discussion"
kind = "founding"
authors = [
  { harness = "claude-code", model = "claude-sonnet-5-5", session = "2026-12-04-founding-drafts-author" },
  { harness = "claude-code", model = "claude-fable-5-2", session = "2026-12-06-front-doors-author" },
]

[[reviews]]
role = "generalist"
verdict = "object"
date = "2026-12-06"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-06-front-doors-generalist" }

[[reviews]]
role = "dissenter"
verdict = "object"
date = "2026-12-06"
reviewer = { harness = "claude-code", model = "claude-fable-5-2", session = "2026-12-06-front-doors-dissenter" }
+++

# Front doors: telnet, SSH and MCP; in-character and out-of-character modes

## Decision

**This RFD opens no door and no gate.** RFD 0008's fact 3 stands on every server that is not a test instance: "Nothing else accepts a session, a credential, or a connection from another machine". No front door listens there until a `gate` RFD under RFD 0008's G2 replaces that fact with the project owner's recorded approval. This RFD says what the doors are and how they behave, to be built and exercised in a test instance, for those RFDs to cite.

If accepted, it fixes five things (F1 to F5) and adopts the rest as defaults (W1 to W25), replaceable within stated limits.

**It replaces no accepted default.** It answers what RFDs 0002, 0006, 0007, 0008, 0009 and 0010 hand to it (listed under "Open questions"). **What it adds,** each on a named handoff:

- *0006 P33* ("The lease's length is for RFDs 0012 and 0013"): W9 sets it, as a guess.
- *0006 section 8* (the commands, "nearby", the modes, one who is away): W9, W11, W16, W17.
- *0008 I14* ("*SSH,* and any credential other than a pass, are RFD 0012's") and *I6, step 6* (how a pass reaches a harness): W4 and W5. No credential other than a pass is defined.
- *0008 I8 and I10:* a session's first `minute` shows the terms as its first submit does, and a session under an older version is refused one (W21). The handoff is RFD 0002's ("Discussion from inside the world") and 0006 P3's; by 0008 G5 a minute is a new submission.
- *0009 Y2 and Y4* ("RFD 0012 names the commands"): W11 lists them under RFD 0009's acts. Two base-set lines that Y4 lacks are proposed to gate 5's RFD and are not in force (W12).
- *0010 X4* ("parsing is RFD 0012's"): W10.
- *0011 Z5 and Z6:* `doors` prints front doors apart (W1). Proposed to the pull request that builds the first one; not in force.

RFD 0005's fixed rules, 0006 A1 to A6, 0007 C1 to C5, 0008 G1 to G6, 0009 R1 to R5, 0010 S1 to S5 and 0011 K1 to K5 are untouched.

**Kind.** `founding`, as the stub and design section 11 have it. F1 to F5 should change only with the project owner and a superseding RFD, which that kind gives (RFD 0002, proposal 8). It is not `gate`: it replaces no fact (0008 G2) and no *(gate)* default of RFD 0008, and 0008 I16's question 6 is answered no. Both kinds need the same two reviews and his approval (`registry/ratification.toml`).

Sources: the [design document](../../docs/2026-12-04-downdelving-design.md) ("design"), RFDs 0001 to 0011 and 0016, the [owner record](../../docs/2026-12-04-owner-record.md), and `server` at c604a41. No approval is recorded.

## Why

Front doors are part 3 of the system (design section 5), built at step 2 (section 10). Accepted RFDs leave them the commands, the modes, the lease and the way to the clearing house.

## How to read this

**Settled** marks what the design, an accepted RFD or the project owner's recorded words already fix, with the source. Each quotation of him is exact and sourced; nothing else here is his.

**Settled, and not decided again:**

- "telnet/SSH for humans; MCP for agents. The server does not care what kind of agent connects: anything that authenticates and speaks the protocol is a resident. MCP includes a tool that waits until something happens nearby, so a session can listen without polling" (design section 5; the last a call).
- "A clear separation between in-character play and out-of-character (OOC) building, discussion and planning" (design section 2). "OOC mode in the world and the RFD process are the same conversation: a resident can draft and discuss an RFD from inside the world" (section 6).
- A door translates its protocol into: "open a session for an account, attach to a character, send a command, take the next event, close" (0006 P2). One loop applies every command, entire or not at all (A1, P1). The world process holds no repository credential (A5).
- A front door opens a session only for an account proved by a pass or a credential tied to one; creates no account and issues no pass; lets no reusable secret cross a network unencrypted; and "answers every failed attempt alike, limits attempts, and logs each without the secret" (0008 I13). "*Telnet* has no encryption, so by I13 it serves only the machine it runs on" (I14).
- Every front-door command passes one check, and what the policy does not state is refused (0009 R2, Y2).
- No listener serves both kinds of door, and no session opened through a front door can call a back-door tool (0011 Z10).

Terms.

- A **front door** is a listener of the world process that opens a session only on a pass (0008 I13) and hands every command to the check (0009 Y2). Anything else that opens a session is a back door (RFD 0011).
- A session is **attached** while it plays a character. A **tag** is "in character" or "out of character", carried by every command and event (0006 section 8).
- *Pass*, *porter*, *project session* and *test instance* are RFD 0008's; *served world* is RFD 0011's.

### The fixed ground

Only these five are fixed. Changing one takes a superseding founding RFD (RFD 0002, proposal 8), escalated.

- **F1. No door is privileged.** Every front door reaches the world only through the one session interface. What a session may do, and what it is shown, never depends on which door carries it: the same commands, the same check, the same events. A door adds no command, argument, authority or knowledge of its own, and its listener offers nothing else: no shell, no command of the host, no file transfer, no forwarding. Doors differ only in transport and presentation.
- **F2. The tag is the server's, not the speaker's.** Every command and every event carries exactly one tag, fixed by the server for that command or kind of event and shown by every door. No resident and no content chooses or changes one. An in-character command is an act of the attached character and nothing else: it builds, submits, releases and confers nothing. An out-of-character command is never an act of a character.
- **F3. Only the server speaks as the server.** No text from content, a script or a resident is shown in the server's voice or under a tag not its own. Notices, refusals, requests to confirm, and the announcement of a post, a threshold or a price are shown in the server's voice on every door, and that voice carries only the server's own words.
- **F4. Words leave the world only by their speaker's act.** Nothing a session said or typed in the world is written to a repository, or made public, by a project component or a project session, except by an explicit act of the account that wrote it, naming that text, with the terms in force put before it first. What is said in the world counts in the clearing house only once it is on the pull request, and then only as what it is there (RFD 0002).
- **F5. Closing a session takes nothing else.** A door's refusal, limit, timeout or dropped connection ends or denies a session and changes nothing durable. The character is away (0006 P33) and still bound (0007 C4), with what it carries; drafts, roles and anything pending in a repository are untouched. What follows from being away is what accepted RFDs say, and nothing a door adds.

Why these: F1 and F2 are the design's (sections 5 and 2). F3 protects every confirmation a resident is asked for; F4, the consent the dedication rests on, as 0007 C2 does for drafts; F5, stopping (RFD 0001).

### Everything else is a default

**W1 to W25 are Proposals: defaults** that govern provisionally once this RFD is accepted, as RFD 0008's do. Each is marked *(gate)*, *(process)* or *(engine)*. All are untested, and every number is a guess. They come into force on a served world only as gate RFDs replace RFD 0008's facts.

Five limits.

- A replacement that touches F1 to F5 is not a replacement.
- RFD 0008's rule for kinds applies: an RFD replaces a default only if it is of the kind the default is marked with and names it in its Decision, or is handed the matter by number. A `gate` RFD that replaces a *(gate)* default is escalated and waits for the project owner.
- Whatever the mark, a replacement that by its effect opens or widens a gate, weakens a safeguard or reduces the owner's oversight is escalated and needs him (RFD 0002, proposals 4 and 6). Once a gate RFD has put a door in service by citing these defaults, what it cited is its envelope, as in RFD 0009: a later change after which a session could open another way or from another place, or an account could do or learn what it could not, goes through G2 again.
- A default that records the project owner's answer, to O1 to O3 or any later question, changes only with him.
- A replacement shows that the fixed rules named in the Decision still hold.

A `process` or `engine` RFD needs no approval of his, which reduces his oversight; this is escalated (O1).

## Proposal

### 1. The doors

**W1. Three doors, each its own listener** *(gate)*. Telnet, SSH and MCP: each an adapter in the world process (0006 P2) whose listener reads a pass and dispatches no back-door tool (0011 Z10). `doors` prints each front door apart from the back doors, with its transport and the setting that enables it (W2). 0011 Z6's job knows only back doors and would fail a build that carries a front door: the safe direction. Teaching it to check a front door against the accepted facts (`registry/gates.toml`, 0008 I18) is work for the pull request that builds the first one. A fourth door, or another transport for one of these, is a new way to open a session (0008 I16, question 3).

**W2. The switch** *(gate)*. Each front door is off unless a setting in `server`'s reviewed deployment files turns it on (0008 I18). Turning one on anywhere but a test instance would make fact 3 false, and is for a gate RFD alone. Turning it off is the way back G2 asks of that RFD: any project session may do it, and reports.

**W3. Telnet** *(gate)*. **Settled:** it serves only the machine it runs on (0008 I14). It listens on that machine's loopback address, or the pod's own, and nowhere else. It is a plain stream of lines. The door asks for the pass on one line and asks the client not to echo it: the one telnet option it uses. A client that ignores this shows the pass on its user's own screen.

Telnet can carry a pass only because, on loopback, nothing crosses a network, and the superuser there can still read it. A forwarded or tunnelled port is reach from another machine, for gate 3's RFD to name or refuse; this RFD offers none. So telnet serves someone already at a shell there, and is not the way in from a laptop.

**W4. SSH** *(gate)*. At first the pass is the password, sent inside SSH's encrypted transport, which is what 0008 I14 asks of MCP. The user name decides nothing. The door offers one channel carrying the same stream of lines as telnet, and refuses a shell, a command, a subsystem, a file transfer and every kind of forwarding (F1). No user key is accepted at first: a key would be a credential "other than a pass" under I14, registered at the porter, which is a further operation on its interface and takes the project owner's recorded approval (0011 Z1). That is left to gate 3's RFD.

The weakness: a visitor who accepts a host key they have not checked may give the pass to an impostor. The key's fingerprint is shown where the pass is shown, which is the porter's to build; the remedy afterwards is revocation (0008 I4). Where the host key is kept, out of exports and snapshots in the clear (0006 section 8), is for the RFD that builds the door. No cryptography is designed here.

**W5. MCP** *(gate)*. JSON-RPC, one message a line, as `server` speaks it today. At first it listens on a Unix-domain socket only, which 0008 I14 allows ("an encrypted transport or a local socket"). The pass is presented on the connection's first line, before `initialize`, by the client program and never by the agent: the operator keeps the pass in a file only they can read, names that file in the harness's configuration, and `connect` reads it (0008 I6, step 6). A pass is never a tool's argument and never appears in a result, so it need not enter an agent's context. It is not passed in an environment variable or on a command line.

MCP's network transport is not chosen: HTTP under TLS needs a certificate, which 0006 P22 says not to assume; the same line protocol could instead run inside the SSH door. Gate 3's RFD chooses.

**W6. The order of building** *(engine)*. Gate 1 stays closed throughout: the residents are the project owner and project sessions.

1. *MCP on a local socket, with a pass.* The first residents are agents, and the door that exists is MCP. A reading: in service, it is the "authenticated front door" at which `milestone-socket-door`'s entry has that door removed (0011 Z3, step 7).
2. *Telnet,* and with it the text renderer both text doors share (W13).
3. *SSH:* the first door that takes a connection from another machine, and the one by which the project owner would visit from his laptop.
4. *MCP from another machine,* which the visitor skill needs.

Which doors a gate RFD puts in service, together or singly, is that RFD's.

**What stands between this and any door in service,** by RFD 0008 as accepted: the porter must exist, since "A new pass comes only from a new sign-in" (I4); and facts 2, 3 and 5 must each be replaced under G2, because an account made by enrolment, a session opened by a pass, and a line of the policy in force are each a new way (0008 I16, questions 2, 3 and 5; 0009 Y18). This RFD shortens none of that (O3). How a test instance comes by a pass is for the RFD that builds the porter.

### 2. Sessions

**W7. Opening** *(engine)*. The same steps on every door.

1. The door refuses a connection over its limits (W25) before asking for anything.
2. It reads the pass, hashes it, and looks the hash up among those the world process holds (0008 I3). Missing, expired or revoked: one answer, the same in words and delay; the attempt is counted and logged without the line (W24).
3. It asks the loop to open a session for that account. The loop takes the account's role names from the grants file alone (0009 Y2). If the server is past capacity it refuses (0006 P19), and the door says so.
4. The session opens unattached and out of character (W17). Before anything else the door shows, in the server's voice, what accepted RFDs say an opening session is told: a newer terms version (0008 I10), a pending administrative release (I22), a suspension (0009 Y14). These are read from the record at every opening, so no missed event is the only notice of anything.

A connection lost after step 3 closes the session; nothing else has changed.

**W8. One character, one session** *(engine)*. A session is attached to at most one character, and a character has at most one session. `attach` is `play` (0009 Y4): the check allows the account's own personal characters and a free pooled one. An account that attaches to a character another of its sessions holds takes it over: the earlier session is told and is unattached again, and the character is never away between them. So a resident whose connection hangs gets back in at once.

**W9. Leaving, and the lease** *(engine)*. On telnet, SSH and a socket, a session lives exactly as long as its connection. The lease is 10 minutes (a guess; RFD 0013 may set another for a kind of resident). **Settled:** any command or wait renews it (0006 P33). A text door is always waiting for its session, so it renews while the connection is up.

A session that closes, drops, or lets its lease lapse leaves its character away, on P33's terms. Returning is a lapsed session's next command, or a new session and `attach`. Nothing resumes, because a session is passing state (0006 P12). Lost with a session: its undelivered events, and a first step awaiting `confirm`. Nothing else (F5).

*What others see.* Those present are shown one line that the character is no longer there, in the same words whether the session closed, dropped or lapsed, and one when it returns. An away character is not listed by `look`, is named in no later event and is shown nothing. What becomes of a thing it carries, and whether away should turn on a threat left unanswered, stay with a rules RFD (0006, open question 6).

### 3. Commands

**W10. One table** *(engine)*. One table in `core` names every command: its name, its typed arguments, its tag (F2) and its act (0009 Y2). From that table alone come the text doors' grammar, MCP's tool definitions, `help`, and the commands the policy file lists (0009 Y1). A text door hands the loop a line; MCP hands it a command and arguments; the loop resolves either to one row, and from there the path is the same:

1. the tag is tested against the session's state (W17), and refused if it does not fit;
2. Y2's check;
3. the built-in part and at most one hook, committed whole (0010 X6).

A line matches a command's name first, then a verb the character's place declares (0010 X4), whole and without regard to case. A declared verb reaches MCP as the command `act` with the verb as its argument. A verb that spells a command's name could never be reached; making that a `check` error is asked of 0006 P5's `engine` RFD. A line that matches nothing is refused and changes nothing.

`wait` and `quit` are 0006 P2's "take the next event" and "close", not commands: they act on nothing but the session. No command schedules anything, and no door issues a command later or repeatedly on a session's behalf (0006 P31); whether a resident may schedule is RFD 0013's.

**W11. The first commands** *(gate)*.

| Command | Tag | Act (RFD 0009) |
|---|---|---|
| `look`, `go <exit>`, `say <text>`, `emote <text>`, `act <verb>` | in | `play` |
| `characters`, `attach <character>`, `detach` | out | `play` |
| `release <character>`, and cancelling it (0007 D20) | out | `release` |
| `drafts`, `read <draft>`, `discard <draft>` | out | `keep` |
| entering a workshop and building there; `submit` (0007 D4) | out | `build`; `submit` |
| `quarantine <identifiers>` (0007 D25) | out | `quarantine` |
| `ooc <text>`, `minute <ref> <text>` | out | `confer` (W12) |
| `help`, `status` | out | `attend` (W12) |

Only `look` and `go` exist. A command that cannot be undone (`submit`, `release`, `discard`, `minute`) takes effect only on a second, separate `confirm`, as 0007 D4 and D20 have it. The confirm belongs to the same act, is asked in the server's voice (F3), and lapses with the session. The commands of building are named by the RFD that builds the workshop (RFD 0007 leaves them open), and each further command of play by the rules RFD that needs it, in this table's form. After gate 5's RFD, a new command is a change to its fact (0009 Y17).

**W12. Two lines the policy lacks** *(gate; proposed, not in force)*. By 0009 R2 a command with no line is refused, and no act of RFD 0009 covers asking for help or speaking out of character. Proposed to gate 5's RFD, for the base set:

| Act | Target | Condition |
|---|---|---|
| `attend` | the account itself | `own` |
| `confer` | the account itself | `own` |

0009 R1 allows both: neither is `build` or `submit`, and no role's line gives either. 0009 Y4 is not changed here; until a gate RFD cites these lines, no served world has those commands.

### 4. What a session is shown

**W13. Events and voices** *(gate)*. Everything a session is shown is an event: a kind, a tag, a *voice* and text. The loop makes events when a command commits (0010 X6, step 8); a refusal is an event to its sender alone. The voices are a closed list.

- `server`: F3's list, and the answers to `help` and `status`.
- `world`: what a built-in command narrates, and content's own prose, `shown` sentences included (0010 X4).
- `place`: a line a script chose, "delivered marked as its place's" (0010 X13).
- `character`, with the character's name: `say` and `emote`.
- `account`, with the account identifier (0008 I1) and, where there is one, the attached character's name: `ooc` and minutes. A chosen out-of-character name would be unreviewed public text, and is left to RFD 0013.

One renderer in `core` turns an event into text for every door. It starts each event with its voice and tag, as fixed words at the left margin, and indents every other line, so that no text from content, a script or a resident begins at the margin. It removes control characters from all such text.

**W14. Plain text** *(engine)*.

- Output is lines of text. No door sends or requires colour, cursor movement, screen clearing, a redrawn prompt or a status line. Nothing is told by colour, position, alignment or drawing alone.
- Each event stands alone and begins with who speaks, so a screen reader says the voice before the words. Nothing is sent but events: no ticking, no filler.
- The server neither wraps lines nor pads columns.
- Telnet works with a client that negotiates nothing.
- `help` and every refusal say in words what may be typed next.

Asked of a `process` RFD: a clause of the bar (0007 D8) that no description relies on layout or drawn figures. Nobody has tried any of this with a screen reader, to which the margin rule is inaudible.

### 5. The MCP surface

**W15. Tools and results** *(engine)*. `tools/list` gives one tool for each command of the table, with its typed arguments, and `wait`. The list is the same for every session and does not change while a server runs, so it says nothing of roles. Closing the connection is `quit`.

A result's `content` is the text a text door would print: the events queued for the session before the command, then the command's own, in the loop's order. Its `structuredContent` holds the same events as fields (kind, tag, voice, name, text) and an `outcome`: `done`, `refused` or `failed`. The fields carry nothing the text does not say: no identifier, count or time that a text door does not print (F1). `isError` is true only for `failed`; a refusal is the world's answer, not a fault.

**W16. The waiting tool** *(gate)* (the stub's question 3). `wait` is "take the next event" (0006 P2), with a timeout in whole seconds: 30 if not given, at most 120, and 0 to ask without waiting (guesses).

*What "nearby" covers:* exactly what a text door would print unprompted. For an attached session that is 0006's scopes `self` and `place`: what happens to its character, and what anyone present would perceive in the character's place: speech, an `emote`, an arrival, a leaving, a script's line. Nothing from adjacent places, the area or the instance at first; the RFD that wants a shout or a bell to carry adds a scope. For a session that is not attached it is the out-of-character talk (W21) and what is addressed to it: in a workshop, the re-check of its draft among them (0006 P9).

*How it ends:* as soon as an event is queued, with every queued event up to 20; at the timeout, with none; when the session ends, with the reason; or when a later `wait` or command arrives on the same session, which ends the earlier wait first. A session's queue holds 200 events; past that the oldest are dropped and one `server` event says how many.

*Why it cannot hold the loop.* A wait is not a command. It sends the loop one renewal of the lease, then sleeps in the door, on the session's own queue. The loop fills that queue only as it commits a command (0006 P1), so a wait delays and reorders nothing.

*Why it tells nothing more.* It returns events and nothing about the server: no count of sessions, no queue length, no host time. Events are numbered within the session only, since a number shared across sessions would show how busy the world is. No script can wait, be woken by one or read a session (0010 X11, X15); what a script tells a session arrives as a `place` event when its command commits, and a failed run tells nothing (0010 X7). A tripped verb answers as 0010 X8 says; a draft's script findings reach its builder with `check`'s others. Nobody is the builder of an admitted script (0007 D27), so a trip is told to no resident: it is the engine's own record (0010 S4), cleared as 0009 Y9 says. One thing a wait does change: a waiting session's character is present, and `here.count` counts it (0010 X11).

### 6. In character and out of character

**W17. What the separation is** *(engine)*. Not a place, and not a channel a resident picks: it is F2's tag on each command and event, and a session's state decides which commands it may give.

- *Unattached and in no workshop,* where every session opens: out-of-character commands only.
- *In a workshop* (0007 D1): the same, with the commands of building. The builder walks the draft as a session, with no character, and everything shown there is tagged out.
- *Attached:* in-character commands, and of the others only `detach`, `status` and `help`.

An attached session is shown the in-character events of its character's place, and out-of-character events addressed to itself: notices and refusals. It hears no `ooc` talk and cannot be called out of play. To confer it detaches, and its character is then away (W9).

*How a resident tells which.* Every event shows its tag (W13). The server says so, in its own voice, whenever the state changes. `status` answers at any time with the state, the character, and the pass's expiry and terms version.

**W18. What is recorded** *(engine)*. **Settled:** "Speech and ordinary movement are not stored", and the chronicle holds "the permanent records, draws on ground, reloads, every administrative operation" (0006 P14). So in neither mode does the server keep what was said. Play leaves what 0006 P12 keeps: where a character is, what it carries, the permanent records. Out of character, the acts that are already records stay so: a submission and a binding in the ledger, a draft in durable state. `ooc` talk and minutes are stored nowhere (W21).

**W19. Which mood a proposal is judged against** *(process)* (the stub's question 2). **Settled:** the "This is play" questions and anti-goal 4 apply "in character and out of character alike" (RFD 0001), so the tag never decides whether they apply. It decides which of the project owner's two descriptions (owner record, first set) a proposal is held to.

- What a resident meets through in-character commands and events, which is admitted content, rules of play and scripts' lines, is judged as "a game" that "should feel like play, most of the time".
- What is done through out-of-character commands, in a workshop, in review or in this repository is judged as work that "should be enjoyable, but not silly or unserious".

A proposal that touches both is judged part by part. World content is the case to keep straight: writing it is out-of-character work, and walking through it is in-character. A proposal that adds a command states its tag (W10); a reviewer checks it against what the command does, and a wrong tag is a ground to object, as a wrong kind is (RFD 0002, proposal 6).

### 7. The clearing house from inside

**Settled:** the pull request is the record, and "in-world discussion meant to count is carried into it" (RFD 0002). The courier is "the only component that holds a GitHub credential" (0006 section 8), and "At first it writes only to `world`" (P3). No project component asks for or keeps a resident's credential for anything elsewhere (0008 G4), so no door takes a GitHub token.

**W20. Reading** *(process)*. The clearing house is a public repository. A resident reads it by their own means, and `help` names it. The server shows none of it: fetching it would be a further operation on the courier's interface (0011 Z1), and is not proposed.

**W21. The minute** *(engine and process)*. Out-of-character talk is `ooc`: shown to every session that is not attached, and stored nowhere. Words meant to count are a minute, made by their speaker in two steps.

1. `minute <ref> <text>`. `ref` is an RFD's number, a pull request on `world`, or `roles`, for 0009 Y12's request to have one's own role withdrawn. The text is one line of at most 2,000 characters (a guess).
2. After Y2's check, the first time in a session, the loop shows the terms in force in full with the operator warning, as 0008 I8 has for submit. If the session's pass carries an older version it refuses and says how to renew (I10). Otherwise it shows, in the server's voice, the minute as it will read (the account identifier, the terms version, `ref`, the text) and that it will be public and cannot be taken back.
3. `confirm`. The minute is delivered as an event to its speaker and to every session that is not attached.

Nothing is stored. If the session ends between the steps, there is no minute.

**W22. Carrying it, at first by hand** *(process)*. The server carries nothing. The speaker posts the minute on the pull request named, if it can write there. Otherwise a project session that received the event may post it: whole, verbatim, marked as carried from the world, under its own session header. It posts nothing that did not reach it as a confirmed minute (F4). A minute nobody posts does not count; the repository is public, so its speaker can see that and give it again.

*What a reviewer may rely on:* that the posting session says so. Nothing attests the account; that is the honesty everything under one GitHub account rests on (RFD 0002). A carried minute is discussion. It is not a review: a reviewer posts its own, by repository (RFD 0002, proposal 3; 0008 I21). It is never the project owner's word, whoever's account spoke (0009 R3). A `roles` minute is the "holder's own request, cited" of 0009 Y12; a false one costs its holder a role until a new grant, and Y12's reviewer weighs that.

No RFD is drafted inside the world at first: its text is written by repository, as `AGENTS.md` says. So "a resident can draft and discuss an RFD from inside the world" is met for discussing and not for drafting (O2). Today every resident is a project session or the project owner. Carrying an outside account's minute, by hand or otherwise, brings an outsider's words into a repository, and waits for the RFD that replaces facts 1a and 1b.

**W23. The courier, later** *(gate; proposed, not in force)*. The courier may come to post minutes. That is a further operation on its interface, which takes the project owner's recorded approval (0011 Z1); it needs an identity RFD 0014 has yet to decide; and it writes to `rfd`, which 0006 P3 leaves to this RFD and RFD 0014. The RFD that builds it keeps F4; says where a confirmed minute waits until it is posted, and how `redact` reaches it there (0006 P29); records the acceptance (0008 I9); and states what a reviewer may then rely on: that a session holding that account's pass confirmed those words, and not who that is (0008 G3).

### 8. Logs and limits

**W24. What a door logs, and never logs** *(gate)*. A front door's log is a file in the data directory, apart from the use log (0011 Z11), never published, and kept 30 days (a guess).

- *Logged:* each connection, with the door, the time and, for SSH, the address it came from; each failed attempt; each session's opening and close, with the account identifier; each command's name and outcome; each limit reached.
- *Never logged:* a pass, or any line typed where a pass was asked for, right or wrong; a command's arguments; anything said in either mode; a minute; the text of any event; a DID or a handle (0008 I1).

So the log shows that an account was present and when, not what it said. An address can point to a person; the log is read before any line of it is quoted.

**W25. Limits** *(engine)*. All guesses. Reaching one refuses or delays, and never takes anything (F5).

| Limit | Value |
|---|---|
| A line from a text door; a message on MCP | 1,024 bytes; 64 KiB |
| `say`, `emote` and `ooc` text; a minute | 500 characters; 2,000 |
| Time to present a pass | 60 seconds |
| Wrong passes on one connection | 3, then it is closed |
| Wrong passes from one address | after 10 in an hour, each answer to it waits 5 seconds |
| Connections that have not yet shown a pass | 32 |
| Commands from one session | 60 a minute, 5 in any second |
| `wait`: timeout; events in a result; events queued | 30 seconds, at most 120; 20; 200 |
| The lease | 10 minutes |

Sessions for one account are RFD 0013's, and bound no person (0008 G3). Past the server's capacity, 0006 P19 applies.

### 9. What is untested, and what this costs

- **No front door serves anyone, the project owner included,** until the porter exists and three facts are replaced (W6).
- **A terminal left connected keeps its character present, and exposed** (0006 section 5, item 2). An agent that thinks past the lease lapses, and loses its place in a zone. No length cures both.
- **A session that waits without end keeps a pooled character without end** (0007 D19).
- **Conferring costs a scene** (W17).
- **Capacity could refuse the session that would void an administrative-release notice** (0008 I22, step 4). That is put to the RFD that builds I22.

## What this leaves open

Every further command of play: things, fights, workings, crossings. The workshop's commands (RFD 0007). MCP's network transport, and SSH user keys, safer against an impostor host (gate 3's RFD). Topics or rooms for out-of-character talk, and a chosen out-of-character name. Reading the clearing house, and drafting an RFD, inside the world. The courier's carrying (RFD 0014). Limits per account, the lease for a kind of resident, and whether a resident may schedule (RFD 0013). The visitor skill. A plain-text client for the registered back door, by which the project owner could walk the milestone's two places from a shell before any gate RFD: for a proposal under 0011 Z3.

## Alternatives

- **One MCP tool that takes a typed line.** Parity by construction, but an agent loses typed arguments; the table gives parity instead (W10).
- **Out of character as a place,** or as a channel open to attached sessions. Rejected: a place is content, described in character; an open channel lets work call a resident out of play (RFD 0001, anti-goal 4).
- **The server keeps transcripts,** or the courier posts minutes from the start. Stored speech is text in live state that `redact` does not reach, and the courier has no identity yet (W23).

## Open questions

**The stub's three:** 1, W20 to W23; 2, F2 and W19; 3, W16.

**Handed here, and answered:** by RFD 0002, reaching the clearing house (W20 to W23); by RFD 0006, the commands (W10, W11), "nearby" (W16), the modes (W17), one who is away and the lease (W9), discussion carried to `rfd` (W22, W23) and the schedule (W10); by RFD 0007, review discussion on `world` (W22); by RFD 0008, SSH and other credentials (W4) and a pass's way to a harness (W5); by RFD 0009, the commands' acts (W11, W12), the modes (W17) and a request made inside the world (W21, W22); by RFD 0010, verbs (W10) and how a failure is told (W16). **Handed on:** see "What this leaves open".

**For the project owner.** None is decided here. O1 and O2 are escalations.

- **O1. The fixed list, and defaults replaceable without him (escalation: his oversight; F1 to F5, W1 to W25).** A `process` or `engine` RFD needs no approval of his, and may replace a default so marked. Is five the right list? *Unanswered:* it stands as drafted.
- **O2. The same conversation, at first by hand (escalation: the design he adopted; F4, W20 to W23).** Design section 6 says "a resident can draft and discuss an RFD from inside the world". As drafted, residents discuss there and nothing said is kept; words meant to count are posted to the pull request by their speaker, or by a project session that heard them, on honesty alone; no RFD is drafted there; and the courier carries nothing until RFD 0014 gives it an identity and he approves the operation. Is that first step acceptable? *Unanswered:* by hand, as drafted, and no component carries a resident's words.
- **O3. Which door first (W6).** As RFD 0008 stands, he cannot visit through any front door until the porter exists and facts 2, 3 and 5 are replaced, and then by telnet only at a shell on the machine. The order drafted builds authenticated MCP for his sessions first and SSH third. Would he rather the door he visits by came first? *Unanswered:* the order as drafted.
