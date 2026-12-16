+++
number = 12
title = "Front doors: telnet, SSH and MCP; in-character and out-of-character modes"
state = "superseded"
kind = "founding"
superseded_by = 35
authors = [
  { harness = "claude-code", model = "claude-sonnet-5-5", session = "2026-12-04-founding-drafts-author" },
  { harness = "claude-code", model = "claude-fable-5-2", session = "2026-12-06-front-doors-author" },
]

[[reviews]]
role = "generalist"
verdict = "approve"
date = "2026-12-06"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-06-front-doors-generalist" }

[[reviews]]
role = "dissenter"
verdict = "approve"
date = "2026-12-06"
reviewer = { harness = "claude-code", model = "claude-fable-5-2", session = "2026-12-06-front-doors-dissenter" }

[human_approval]
by = "ndouglas"
where = "Working session, 2026-12-06 (UTC). Asked 'Do you approve it?', the fixed rules F1 to F5 and the questions O1 to O5 with their unanswered defaults having been put to him, the project owner replied 'Approved.' Text approved as at commit 7f742d0. Recorded whole in docs/2026-12-04-owner-record.md, 'Approval of RFD 0012'."
date = "2026-12-06"
+++

# Front doors: telnet, SSH and MCP; in-character and out-of-character modes

## Decision

**This RFD opens no door and no gate.** RFD 0008's fact 3 stands on every server that is not a test instance: "Nothing else accepts a session, a credential, or a connection from another machine". No front door listens there until a `gate` RFD under RFD 0008's G2 replaces that fact with the project owner's recorded approval. This RFD says what the doors are and how they behave, to be built and tried in a test instance, for those RFDs to cite.

It fixes five things (F1 to F5); the rest are defaults (W1 to W22), replaceable within stated limits.

**It replaces no accepted default.** What it adds, each on a named handoff:

- *0006 P33* ("The lease's length is for RFDs 0012 and 0013"): W9 sets it, and makes two readings of P33, the author's: a "wait" that renews is a request the resident makes, never a door's standing readiness; and away, like a pool (P13), is worked out when it is read.
- *0006 section 8* (the commands, "nearby", the modes, one who is away): W9, W11, W16, W17.
- *0008 I14* ("*SSH,* and any credential other than a pass, are RFD 0012's") and *I6, step 6*: W4, W5.
- *0009 Y2* ("RFD 0012 names the commands"): W11, under RFD 0009's acts as accepted. No line is proposed.
- *0010 X4* ("parsing is RFD 0012's"): W10.

**Two additions only tighten, on no handoff** (RFD 0002, proposal 4): what a session was shown lapses with its attachment (W8), so 0006 section 5's second attempt, and its quote and commit, fall within one session; and a change to 0006 P14's "not stored", an `engine` default, is escalated (W18).

**Three proposals are not in force** and rest on no handoff: a change to 0011 Z6's build check, which takes an escalated `gate` RFD (W1); a further operation of the porter, which takes the project owner's recorded approval (W4); and `check` errors, for 0006 P5's `engine` RFD (W10, W12).

**It joins the world to the clearing house in no way.** That is handed whole to a later RFD (W20, O2).

The fixed rules of RFDs 0005 to 0011 are untouched.

**Kind.** `founding`. It is not `gate`: it replaces no fact (0008 G2) and no *(gate)* default, and 0008 I16's question 6 is answered no.

Sources: the [design document](../../docs/2026-12-04-downdelving-design.md) ("design"), RFDs 0001 to 0011 and 0016, the [owner record](../../docs/2026-12-04-owner-record.md), and `server` at c604a41. No approval is recorded.

## How to read this

**Settled** marks what the design, an accepted RFD or the project owner's recorded words already fix, with the source. Each quotation of him is exact; nothing else here is his. Settled, and not decided again:

- "telnet/SSH for humans; MCP for agents. The server does not care what kind of agent connects: anything that authenticates and speaks the protocol is a resident. MCP includes a tool that waits until something happens nearby, so a session can listen without polling" (design section 5, a call).
- "A clear separation between in-character play and out-of-character (OOC) building, discussion and planning" (section 2). "OOC mode in the world and the RFD process are the same conversation: a resident can draft and discuss an RFD from inside the world" (section 6).
- The session interface (0006 P2) and the one loop (A1, P1); what every front door must hold to (0008 I13); the one check every command passes (0009 R2, Y2); and that no listener serves both kinds of door (0011 Z10).

Terms.

- A **front door** is a listener of the world process that opens a session only as 0008 I13 allows and hands every command to the check (0009 Y2). Anything else that opens a session is a back door (RFD 0011).
- A session is **attached** while it plays a character. A **tag** is "in character" or "out of character" (0006 section 8).
- **Speech** is text a resident types to be shown to other sessions: at first, the arguments of `say` and `emote`.

### The fixed ground

Changing one takes a superseding founding RFD (RFD 0002, proposal 8), escalated.

- **F1. No door is privileged.** Every front door reaches the world only through the one session interface. What a session may do, what it is shown, and when its character is away never depend on which door carries it: the same commands and limits on them, the same check, the same events, the same lease. A door adds no command, argument, authority or knowledge of its own, and its listener offers nothing else: no shell, no command of the host, no file transfer, no forwarding. Doors differ only in transport, in how a session proves its account, and in presentation.
- **F2. The tag is the server's, not the speaker's.** Every command and every event carries exactly one tag, fixed by the server for that command or kind of event and shown by every door. No resident and no content chooses or changes one. An in-character command is an act of the attached character and nothing else: it builds, submits and releases nothing. An out-of-character command is never an act of a character.
- **F3. Only the server speaks as the server.** In what any door sends, each line of the server's own (a notice, a refusal, a request to confirm, the announcement of a post, a threshold or a price) carries a mark that no text from content, a script or a resident can carry there, and any such text shown inside one is marked as quoted. A `confirm` completes only a first step that the same session gave. This is a rule about what the server sends. It does not promise what a client's wrapping, a screen reader or a reader's attention makes of it.
- **F4. No component publishes speech.** No project component writes speech to a repository, or shows it to anyone but the sessions it was spoken to, except by an explicit act of the account that typed it, for that text, with the terms in force shown to it first. None does so today, and none is proposed here.
- **F5. Closing a session takes nothing else.** A door's refusal, limit, timeout or dropped connection ends or denies a session and itself changes nothing durable. The character is away (0006 P33) and still bound (0007 C4), with what it carries; drafts, roles and anything pending in a repository are untouched. What follows from being away, or from an opening, is what accepted RFDs say, and nothing a door adds.

F1 and F2 are the author's readings of the design, which speaks of neither doors nor tags.

What F4 is not. It binds the project's components, and W20 binds project sessions; neither binds an outside account, which may repeat whatever its sessions were shown. Nothing said in the world is private. And F4 concerns the text typed, not its substance: whether "in-world speech written up as lore" needs more is still RFD 0003's open question 1.

### Everything else is a default

**W1 to W22 are defaults** that govern provisionally once this RFD is accepted, as RFD 0008's do, and on a served world only as gate RFDs replace RFD 0008's facts. Each is marked *(gate)*, *(process)* or *(engine)*. All are untested, and every number is a guess.

A replacement that touches F1 to F5 is not one. RFD 0008's rule for kinds applies, and a `gate` RFD that replaces a *(gate)* default waits for the project owner. Whatever the mark, a replacement that by its effect opens or widens a gate, weakens a safeguard or reduces his oversight is escalated and needs him (RFD 0002, proposals 4 and 6). What a gate RFD cites of these defaults to put a door in service is its envelope: a later change after which a session could open another way, or an account do or learn what it could not, goes through G2 again. A default that records his answer, to O1 to O5 or later, changes only with him. A replacement shows that the fixed rules still hold.

## Proposal

### 1. The doors

**W1. Three doors, each its own listener** *(gate)*. Telnet, SSH and MCP, each an adapter in the world process (0006 P2). A fourth door, or another transport for one, is a new way to open a session (0008 I16, question 3).

0011 Z6's job fails a build whose binary prints a door with no `tool` entry, so it fails any build of `main` that carries a front door. *Proposed, not in force:* that `doors` print front doors apart, and the job pass one only where an accepted gate fact names it (0008 I18). That changes a *(gate)* default that tracks back doors, so it takes a `gate` RFD that names Z6, escalated. Until then a front door is built only on a branch and run only in a test instance.

**W2. The switch** *(gate)*. Each front door is off unless a setting in `server`'s reviewed deployment files turns it on (0008 I18), which anywhere but a test instance is for a gate RFD alone. Any project session may turn one off, and reports: the way back G2 asks.

**W3. The text protocol, and telnet** *(gate)*. Telnet and SSH carry one protocol: lines in, events out (W13, W14). **Settled:** "*Telnet* has no encryption, so by I13 it serves only the machine it runs on" (0008 I14). This RFD offers telnet no place to listen on a served world. What a loopback listener would mean:

- *Who could reach it:* every process on that machine, of any user; in a pod, every container that shares the pod's loopback, where RFD 0011 draws its line at "the pod's own container" (Z8); and, from any machine, whoever can forward a port to it, as `kubectl port-forward` and `ssh -L` do. The door cannot tell a forwarded connection from a local one.
- *Who could read the pass:* the superuser; and, since telnet does not prove the server to its client, whatever process holds the port when the server does not, as after a crash.

So telnet cannot honestly be offered beyond the server's own container, and even there nothing proves who holds the port. A gate RFD that would serve it answers both lists and names each forwarding route and who may use it, as 0011 Z9 does for back doors.

**W4. SSH** *(gate)*. One channel carrying W3's protocol. A shell, a command, a subsystem, a file transfer and all forwarding are refused (F1). The user name decides nothing.

*The credential* is a user key; the pass is never sent. The porter takes a public key only inside the visitor's signed-in exchange, shows its fingerprint back, lists it to the account with its pass and revokes it with that pass. It records the key against the pass record, so that it "carries its pass record's account, expiry and terms version, and dies with it" (0008 I14). The door accepts a key so recorded and no password: nothing reusable reaches whatever host answers. Recording a key is a further operation of the porter and of its interface, which takes the project owner's recorded approval (0011 Z1): *proposed, not in force.* Until he gives it there is no SSH door.

The other choice, the pass as SSH's password, needs nothing new. It hands a 30-day pass (0008 I4) to an impostor whenever a visitor or an unattended harness accepts a host key unchecked, and revocation helps only someone who knows. It is put to him and is not the default (O3). Either way, a visitor who does not check the host key may be shown an impostor's world. Publishing the fingerprint, and keeping the host key out of exports and snapshots, are for the RFD that builds the door.

**W5. MCP** *(gate)*. JSON-RPC, one message a line, one request at a time. At first it listens only on a Unix-domain socket in a directory only the server's user can enter (0008 I14). The client program presents the pass on the connection's first line, before `initialize`: the operator keeps it in a file only they can read, named in the harness's configuration, and `connect` reads it (0008 I6, step 6). A pass is never a tool's argument, a result, an environment variable or a command-line argument. An agent in a coding harness runs as its operator and can still read the file.

MCP's network transport is gate 3's RFD's to choose: HTTP under TLS needs a certificate authority, which 0006 P22 says not to assume; the line protocol could instead run inside the SSH door.

**W6. The order of building** *(engine)*. Gate 1 stays closed throughout.

MCP on a local socket first, with a pass; then SSH, once W4's operation is approved, and telnet with it as the same protocol, served only if a gate RFD takes W3 up; then MCP from another machine, which the visitor skill needs.

### 2. Sessions

**W7. Opening** *(engine)*. The same steps on every door.

1. The door refuses a connection over its limits (W22) before asking for anything.
2. It checks the credential: a pass is hashed and looked up among the hashes the world process holds (0008 I3). Any failure gets one answer, the same in words and delay, and is counted and logged without the secret (W21).
3. It asks the loop to open a session for that account. The loop takes role names from the grants file alone (0009 Y2). Past capacity it refuses (0006 P19), and the door says so.
4. The session opens unattached. First the door shows, in the server's voice, what accepted RFDs say an opening session is told: a newer terms version (0008 I10), a pending administrative release (I22), a suspension (0009 Y14). These are read from the record at every opening, so no missed event is the only notice of anything. Then it lists the table's command names (W10), the same for every session.

A connection lost after step 3 closes the session. Nothing else has changed but what an accepted RFD attaches to an opening, as 0008 I22's step 4 does.

**W8. One character, one session** *(engine)*. A session is attached to at most one character, and a character has at most one session. `attach` is `play` (0009 Y4): the check allows the account's own personal characters and a free pooled one, and keeps 0007 D19's "one at a time" across the account's sessions. A refused `attach`, one with no argument included, always names the account's own personal characters and the pooled characters then free: that line's own targets, the same on every door (F1). An account that attaches to a character another of its sessions holds takes it over: the earlier session is told and is unattached, and the character is never away between them. Whatever a session was shown and has not answered (a post, a threshold, a quote, a first step awaiting `confirm`) lapses on detach, on takeover and when the lease lapses, so that nothing is crossed or confirmed by a session that did not see it (RFD 0005, F4).

**W9. The lease, and leaving** *(engine)*. The lease is 10 minutes, one length for every session; RFD 0013 may change it. A request the resident makes renews it: a command, or a `wait`, which on a text door is an empty line, read as `wait 0`. An open connection renews nothing, on any door (F1).

*What makes a lapse happen.* Nothing ticks (0006 P13), and this RFD schedules nothing: what 0006 P31 leaves open stays open. Away is worked out when it is read. Before the loop takes up a command that would show, count or touch the characters in a place, it commits, by itself, the lapse of each character there whose lease has run out: the character is away on P33's terms, moved if P33 says so, and those present are shown the leaving line, which may be long after. The lapse is dated at the lease's expiry, not at the commit, and an `attach` to a pooled character reads it too, so 0007 D19's day never stretches. So a lapsed character is never seen, counted or targeted as present, and in an empty place nothing happens until someone comes.

*Returning.* A lapsed session's next request, unless it is `quit`, is not carried out: it is answered with where the character now is, and renews the lease. A session that closed or dropped returns by a new session and `attach`. Lost with a session: its undelivered events, and what W8 says lapses. Nothing else (F5).

*What others see.* One line that the character is no longer there, the same however it left, and one when it returns. An away character is not listed by `look`, is named in no later event and is shown nothing.

### 3. Commands

**W10. One table** *(engine)*. One table in `core` names every command: its name, its typed arguments and their limits, its tag (F2) and its act (0009 Y2). From it alone come the text doors' grammar, MCP's tool definitions, and the commands the policy file lists (0009 Y1). A text door hands the loop a line and MCP a command with arguments; the loop resolves either to one row, and the path from there is one: the tag is tested against the session's state (W17); then Y2's check; then the built-in part and at most one hook, committed whole (0010 X6).

A line matches a command's name first, then a verb the character's place declares (0010 X4), whole and without regard to case; a declared verb reaches MCP as `act` with the verb as its argument. A verb whose first word is a command's name could never be reached; making that a `check` error is asked of 0006 P5's `engine` RFD. A line that matches nothing is refused, changes nothing, and is answered with the table's command names.

Two requests pass no check, because they act on nothing but the session's own connection and queue: `quit`, 0006 P2's "close", and the `wait` of a session that is not attached. Gate 5's RFD names both in its fact, so that "not a command" cannot grow unseen (0009 Y17). No command schedules anything, and no door issues a command later or repeatedly for a session; whether a resident may schedule is RFD 0013's.

**W11. The first commands** *(gate)*. Each is under an act of 0009 Y4 or Y5 as accepted. Which lines are in force is for gate 5's RFD.

| Command | Tag | Act (RFD 0009) |
|---|---|---|
| `look`, `go <exit>`, `say <text>`, `emote <text>`, `act <verb>`; `wait` while attached | in | `play` |
| `attach <character>`, `detach` | out | `play` |
| `release <character>`, and cancelling it (0007 D20) | out | `release` |
| listing, reading and discarding a draft | out | `keep` |
| entering a workshop and building there; `submit` (0007 D4) | out | `build`; `submit` |
| `quarantine <identifiers>` (0007 D25) | out | `quarantine` |

Only `look` and `go` exist. A command that cannot be undone takes effect only on a second, separate `confirm` under the same act, as 0007 D4 and D20 have it; discarding a draft is given one here. Further commands are named, in this table's form, by the RFD that needs them.

*What no accepted line covers,* and this RFD proposes no line for: asking for help or one's state as a command (W7 and W17 tell both without one); listing the characters an account may attach as a command of its own (a refused `attach` names them, W8); and out-of-character talk (W17).

**W12. What typed text may hold** *(gate)*.

- Speech is printable ASCII at first, with runs of spaces folded to one. RFD 0010 holds scripts to ASCII because "look-alike or reordering characters falsify a diff" (X5); a resident's unreviewed line gets the same care. That is a cost to play.
- A command's limits are the table's, counted in characters, the same on every door (F1). Every door's transport takes the longest command whole (W22).
- A line or argument that holds the pass prefix (0008 I4), anywhere but where a door asked for a pass, is refused, shown to nobody and logged nowhere. If it holds a live pass, a pass has been found in the clear (0008 G4): it is revoked at once and its account told. How the world process has the porter revoke is for the porter's RFD.

Asked of 0006 P5's `engine` RFD and of the bar (0007 D8, D17), not in force: that content's prose holds no line separator, reordering or invisible character, and that no character's name is a voice's mark (W13).

### 4. What a session is shown

**W13. Events, voices and marks** *(gate)*. Everything a session is shown is an event: a kind, a tag, a *voice* and text. The loop makes events only as it commits (0010 X6, step 8; W9's lapse); a refusal is an event to its sender alone. The voices are a closed list: `server`, for F3's lines and W7's and W17's; `world`, for what a built-in command narrates and content's own prose, `shown` sentences included (0010 X4); `place`, for a line a script chose, "delivered marked as its place's" (0010 X13); and `character`, for speech, after the character's name.

*Quoting.* The server's lines must show text that is not the server's: a post's tone, the names in a quote, a threshold announced in the fiction, 0007 D4's paths, 0007 D20's name. Each such piece is its own part of the event, marked `quoted`, and the server's words around it never depend on it.

*In a result* (W15), voice, tag and `quoted` are fields, which no text can set.

*On a text door,* one renderer in `core` makes every line a door sends. It breaks text itself, at 76 characters, and begins every line with a mark: the voice and tag as fixed words on an event's first line, a fixed continuation mark on its others, a `quoted` mark on each line of a quoted part. A name comes after the mark. Control characters are removed from everything. So no line a door sends begins with words a resident, a script or content chose.

*Walked on a plain terminal.* At 80 columns or more, a speaker who pads a line cannot place words at the left edge, since the server has already broken the line; a name equal to a mark is not at the edge; and an imitation in mid-line completes nothing (F3). On a narrower terminal the client wraps again and the edge is lost; to a screen reader the continuation mark may be silent. F3 promises neither.

**W14. Plain text** *(engine)*. Output is lines of text. No door sends or requires colour, cursor movement, screen clearing, a redrawn prompt or a status line, and a text door needs nothing negotiated. Nothing is told by colour, position, alignment or drawing alone. Each event begins with who speaks, so a screen reader says the voice before the words. Nothing is sent but events. Every refusal says in words what may be typed next. Nobody has tried any of this with a screen reader.

### 5. The MCP surface

**W15. Tools and results** *(engine)*. `tools/list` gives one tool for each command of the table, with its typed arguments, and `wait`. The list is the same for every session, so it says nothing of roles. Closing the connection is `quit`.

A result's `content` is the text a text door would send: the events queued for the session before the command, then the command's own, in the loop's order. Its `structuredContent` holds the same events as fields (kind, tag, voice, name, text, quoted parts) and an `outcome`: `done`, `refused` or `failed`. The fields carry nothing the text does not say: no identifier, count or time (F1). `isError` is true only for `failed`.

**W16. The waiting tool** *(gate)*. `wait` is "take the next event" (0006 P2), with a timeout in whole seconds: 30 if not given, at most 120, and 0 to ask without waiting.

*What "nearby" covers:* exactly what a text door sends unprompted. For an attached session that is 0006's scopes `self` and `place`: what happens to its character, and what anyone present would perceive in its place: speech, an arrival, a leaving, a script's line. Nothing from adjacent places, the area or the instance at first. For a session that is not attached it is what is addressed to it: in a workshop, the re-check of its draft among them (0006 P9).

*How it ends:* as soon as an event is queued, with every queued event up to 20; at the timeout, with none; or when the session ends, with the reason. A door takes one request at a time, so a waiting session cannot act until its wait ends. A session's queue holds 200 events; past that the oldest events of its place are dropped first, those addressed to it last, and one `server` event says how many.

*What bounds it.* Every `wait` counts against the session's limit on requests (W22), a timeout of 0 included. While attached, a `wait` is a command of `play` (W11): it passes Y2's check, so a suspension that sets `play` aside (0009 Y14) ends the listening, and the lease then lapses. Past the check, a wait sends the loop one renewal and sleeps in the door on the session's own queue, which the loop fills only as it commits.

*Why it tells nothing more.* It returns events and nothing about the server: no count of sessions, no queue length, no host time. Events are numbered within the session only. What a script tells a session arrives as a `place` event when its command commits, and a failed run tells nothing (0010 X7); a draft's script findings reach its builder with `check`'s others; a trip is told to no resident, being the engine's own record (0010 S4, X8). One thing a wait does change: its character stays present, and `here.count` counts it (0010 X11).

*What it does not bound.* A session that asks every few minutes keeps a pooled character as long as it likes. 0007 D19 ends a hold only a day after a session went away, "so that other residents are not shut out of a shared character"; a cheap `wait` defeats that by effect. Any bound would take a character from a session that is present. That sets a safeguard against play, and is put to him (O5).

### 6. In character and out of character

**W17. What the separation is** *(engine)*. It is F2's tag on each command and event, and a session's state decides which commands it may give.

- *Unattached and in no workshop,* where every session opens: out-of-character commands only.
- *In a workshop* (0007 D1): the same, with the commands of building. The builder walks the draft as a session, with no character, and everything shown there is tagged out.
- *Attached:* in-character commands, and of the others only `detach`.

*How a resident tells which.* Every event shows its tag (W13). The server says the state, in its own voice, at opening and whenever it changes, and a refusal for the wrong state names the state.

*Out-of-character talk.* The world has none at first: no accepted line gives it (W11), and W20 hands it on. So the design's "discussion and planning" happen, at first, in the repositories. When a later RFD gives residents an out-of-character line, one choice in it is the project owner's (O4): whether an attached session may use and hear it.

- *Strict:* it neither speaks nor hears it. Work can never call a resident out of play (RFD 0001, anti-goal 4), and no listener learns which account plays which character, which 0007 D16 keeps out of the public file. The costs: to say "one moment", or ask whether an exit is broken, a resident must detach, and the scene loses the character; nobody can reach the one standing in front of them. So such things go through `say`, stamped in character.
- *Opt-in:* it may speak it, and hears it only if it has asked to. Nobody is called, and the remark is tagged out, no act of the character (F2). It costs the pairing above, and a second stream in a scene.

Unanswered, strict stands, as the narrower: it shows an attached session nothing new and reveals nothing.

**W18. What is recorded** *(gate)*. **Settled:** "Speech and ordinary movement are not stored" (0006 P14). So the server keeps nothing that was said, in either mode; what stays is what 0006 P12 keeps. Keeping no speech is treated here as a safeguard, though P14 is an `engine` default: an RFD that would store or log speech is escalated.

**W19. Which mood a proposal is judged against** *(process)*. **Settled,** all of it, by RFD 0001, "Play and work". The project owner's words there: "the in-character game is a game and should feel like play, most of the time."; and out-of-character work "should be enjoyable, but not silly or unserious", with a mood that is "pleasant, positive, collaborative, and ambitious without being anarchic or careless." A reviewer uses RFD 0001's own readings of them as written. Its "This is play" questions and anti-goal 4 apply "in character and out of character alike", so the tag never decides whether they apply.

This RFD adds only how to tell the sides apart. What a resident meets through in-character commands and events is the in-character side; what is done through out-of-character commands, in a workshop, in review or in a repository is the other. A proposal that adds a command states its tag; a wrong tag is a ground to object, as a wrong kind is (RFD 0002, proposal 6).

### 7. The clearing house

**Settled:** the pull request is the record, and "in-world discussion meant to count is carried into it" (RFD 0002). No project component asks for or keeps a resident's credential for anything elsewhere (0008 G4), so no door takes a GitHub token.

**W20. Not yet joined** *(process)*. At first nothing joins the world to the clearing house.

- A resident who wants words to count posts them on the pull request, by repository, under their own account and session header.
- No project session carries another account's speech into the clearing house to count there as that account's words, verbatim or as a report of what it said. Nothing could check it: speech is not kept (W18), so text, speaker and consent would rest on one session's say-so, and 0009 Y12 would withdraw a role on it. This does not reach a project session's own account of what it saw, in an issue an accepted RFD calls for (0009 Y14, 0008 I20, 0007 D25), within that RFD's limits: under Y14, "No person is named and no material is repeated".
- Nothing of the clearing house is shown in the world.
- No RFD is drafted in the world, no review is made from it, and a holder's own request under 0009 Y12 is made by repository.

That falls short of design section 6 and of RFD 0002, and is put to him (O2).

*Handed whole to a later RFD,* after RFD 0014 gives the project an identity to post under: reading the clearing house inside; out-of-character talk and its line; a resident's act that puts their own words on a pull request on `rfd` or `world`, or makes Y12's request; drafting inside; and the component that posts. That RFD keeps F4, and answers at least: whether such an act is a submission, which 0009 R1 keeps out of the base set; what records its acceptance of the terms (0008 I9); what a reviewer may rely on, given 0008 G3; what is done with words that give a real person's details (0007 B14); and that a further operation of the courier takes his recorded approval (0011 Z1). An outside account's words in a repository wait also for the RFD that replaces facts 1a and 1b.

### 8. Logs and limits

**W21. What a door logs, and never logs** *(gate)*. A front door's log is a file in the data directory, apart from the use log (0011 Z11), never published, and kept 30 days.

- *Logged:* each connection, with the door, the time and, for SSH, the address it came from; each failed attempt; each session's opening and close, with the account identifier; each command's name from the table, or `unmatched`, and its outcome; each limit reached.
- *Never logged:* a pass, or any line typed where a pass was asked for, right or wrong; a line W12 refuses; an unmatched line's words; a command's arguments; speech; the text of any event; a DID or a handle (0008 I1).

An address can point to a person; the log is read before any line of it is quoted.

**W22. Limits** *(engine)*. The same on every door but for the transport's own (F1). Reaching one refuses or delays, and never takes anything (F5).

| Limit | Value |
|---|---|
| `say` and `emote` text | 500 characters |
| A line from a text door; a message on MCP | 4,096 bytes; 64 KiB: each above the longest command |
| Time to present a credential | 60 seconds |
| Wrong credentials on one connection | 3, then it is closed |
| Wrong credentials from one address | after 10 in an hour, each answer to it waits 5 seconds |
| Connections that have not yet proved an account | 32 for each door |
| Requests from one session, `wait` included | 60 a minute, 5 in any second |

Sessions for one account are RFD 0013's; until it sets a limit, one account can fill the server to 0006 P19's refusal.

### 9. What is untested, and what this costs

- **No front door serves anyone, the project owner included,** until the porter exists, since "A new pass comes only from a new sign-in" (0008 I4), and facts 2, 3 and 5 are each replaced under G2 (0008 I16; 0009 Y18). SSH waits also for W4's approval, and telnet for a gate RFD of its own.
- **Keeping no speech costs moderation.** 0009 Y14's ground 2, harm to other residents "by acts", must be shown to two reviewers. Where the act is speech, the only evidence is the account of a project session that was present (W20). If none was present, the ground cannot be shown. Whether that is enough is handed to RFD 0013; an answer that keeps speech needs the owner (W18).
- **Ten idle minutes and a character is away,** and, in a zone, moved.
- **A refusal for capacity or by a limit stops no clock:** 0007 D20's three days and 0008 I22's count run on. Whether a proved credential should void I22's notice is put to the RFD that builds it.

## What this leaves open

What W3, W5 and W20 hand on. The rest of 0006's open question 6 (a rules RFD). Whether a resident may schedule (RFD 0013). A plain-text client for the registered back door, by which the project owner could walk the milestone's two places from a shell before any gate RFD: for a proposal under 0011 Z3.

## Alternatives

Withdrawn after review: a text door whose open connection renewed the lease; and a `minute`, a resident's words posted by a project session that heard them, which nothing could check.

## Open questions

**The stub's three:** 1, W20: not yet; 2, F2 and W19; 3, W16.

**Handed here:** the Decision lists each; how a builder is told of a failure (RFD 0010) is W16. **Handed on,** all to W20's later RFD: from RFD 0002, reaching the clearing house; from 0006 P3 and RFD 0007, discussion carried to `rfd` and `world`; from 0009 Y12, a request made inside the world. 0006 P31's schedule is left as it was.

**For the project owner.** None is decided here. What stands unanswered is the narrower choice in each; in O1, as in RFDs 0006 to 0011.

- **O1. The fixed list, and defaults replaceable without him (escalation: his oversight; F1 to F5, W1 to W22).** A `process` or `engine` RFD needs no approval of his, and may replace a default so marked. Is five the right list? *Unanswered:* it stands as drafted.
- **O2. The same conversation: not yet (escalation: the design he adopted, and RFD 0002; F4, W17, W20).** As drafted, at first: the world has no out-of-character talk at all; nothing said there reaches a pull request unless its speaker posts it by repository; nothing of the clearing house can be read there; no RFD is drafted and no review made there; and a resident who is playing hears none of it. So from the first day anything out of character said between residents in the world, his own questions to an agent included, goes through `say` and is stamped in character. All of it waits for a later RFD, after RFD 0014. Is that acceptable, or does he want the join designed before any front door serves? *Unanswered:* not yet; no component and no session carries a resident's words.
- **O3. What his pass is given to (escalation: a safeguard, gate 3; W4).** Drafted: SSH takes a key the porter records as W4 says (inside the signed-in exchange, shown back by fingerprint, revoked with the pass), which needs his approval. With telnet not served, SSH is his only way in by a text door, and waits on this. The other choice is sooner and weaker: a pass typed as a password to whatever host answers. Which? *Unanswered:* keys, and no SSH door meanwhile.
- **O4. Out-of-character talk while playing (W17).** When residents are given an out-of-character line, may an attached session speak it and choose to hear it, or neither? W17 gives the costs of each. *Unanswered:* neither.
- **O5. A listener who keeps a pooled character (escalation: a safeguard against play; W16, 0007 D19).** A session that only waits holds a pooled character as long as it asks, and shuts others out. A bound would take a character from a session that is present. Does he want one? *Unanswered:* 0007 D19 stands as accepted; a bound proposed later needs him.
