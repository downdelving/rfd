+++
number = 31
title = "Two limits: S4 held across a restart, and moves per account"
state = "discussion"
kind = "gate"
reserve = true
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-14-rfd0031-limits-author" },
]

[[reviews]]
role = "generalist"
verdict = "approve"
date = "2026-12-14"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-14-rfd0031-generalist-g4m1" }

[[reviews]]
role = "dissenter"
verdict = "object"
date = "2026-12-14"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-14-rfd0031-dissenter-q7m4" }
+++

# Two limits: S4 held across a restart, and moves per account

## Decision

**In short, for the project owner:**

1. *What this is.* RFD 0030 left two gaps in `say`'s rate limit (RFD 0027 S4, 10 per account a minute) to "a later RFD if S4 should cover them". This is that RFD. Both gaps came out of the S7.3 attack on `say` (`server` #94, W-1 and W-2). Neither was a breach. Each is a sharp edge.
2. *A restart.* The count of `say`s lives only in memory, so a restart wipes it. One account said 11 lines in 6 s across a kill and restart. From now on, for 60 s after the server starts, every `say` is refused, with a message saying why. Nothing is stored to do this. The cost: nobody may speak in the first minute after any start, even an account that said nothing before it. Only the operator or a crash starts the server, and play and rehearsal launch briefs must wait a minute after a start.
3. *Movement.* Moving churns a listener's 200-event queue, and S4 does not count moves. One account rotated 4 sessions and moved 214 times in under a minute, pushing 10 unheard lines out of a listener's queue. From now on an account may move its characters at most 20 times in any minute, across all its sessions. `go` counts, and so does an `attach` that puts a character into a place. Taking over one's own character, `detach` and `quit` are never counted or refused. A refused `attach` still lists the characters one may attach.
4. *The code.* `server` #102 (the hold) and #104 (the move limit). Neither keeps a new kind of record, and neither widens anything. #104 must first be revised to say what this RFD says (see M2, "The code").
5. *Cost.* No money. Your approval, since this is a `gate` RFD and adds to founding RFD 0013's per-account limits.
6. *Yours:* O-a (the number 20) and O-b (the 60 s hold, or none). A bare "Approved." takes each default.

**Kind.** `gate`. S4 is a *(gate)* default of RFD 0027, which RFD 0030 incorporates whole but for SP5. Under RFD 0008's "one rule for kinds", only a `gate` RFD that names it replaces it. This RFD names S4 and replaces it under "Proposal". So it is escalated and needs his approval (`registry/ratification.toml`; RFD 0017, T2.5).

**Marking.** `reserve = true`. Every `gate` RFD is marked (RFD 0017, T1). It also takes up the matter of RFDs 0027 and 0030, both marked, and of RFD 0013's E2, which is founding and so marked (T1, T3, "Rebirth"). Adding to founding RFD 0013's limits per account needs his approval in any case.

**E2, and the rule for kinds.** RFD 0012 W22 says "Sessions for one account are RFD 0013's", and RFD 0013's index sends "Limits per account" to E2 *(engine)*. The move limit belongs there. But under the rule for kinds a `gate` RFD may not replace an *(engine)* default, and no kind outranks another (RFD 0025 met the same bar). So this RFD does not change E2's text. It adds a new default, M2, of E2's kind of matter: a limit per account, marked *(gate)* because it guards S4's purpose. M2 reads beside E2's own limits (sessions and drafts). A later RFD on per-account limits may fold M2 into E2 with its own replacement of E2 and of M2, each by its own kind. Loosening M2 needs him whatever the mark (RFD 0008, "Five limits").

**The gates (I16).**

1. No.
2. No.
3. No. Doors, passes and how a session opens are unchanged.
4. No.
5. No. Nothing new may be done. `say`, `go` and `attach` gain refusals.
6. Yes. S4, a *(gate)* default, is changed: it now holds across a restart. A new *(gate)* default, M2, is set. Both only add refusals. No safeguard is removed, shortened, bypassed or made optional: W16's queue, its drop rule and its notice, W22's limits and W8's list of targets all stand. No fact moves, so the "yes to 6 only" path applies: escalated, without G2's exercise, adversarial review or way back. No G2 evidence is given, since no gate opens.

**What else stands.** RFD 0027 SP1 to SP5 (SP5 as RFD 0030 has it), S1 to S3 and S5 to S9; RFD 0012 F1 to F5, W8, W16 and W22; RFD 0013 L1 to L5 and E2's text; RFD 0028 PL1, and RFD 0027 S8's reading of it for `say`.

Sources, read on 2026-12-14: AGENTS.md; RFDs 0008 ("One rule for kinds", I16), 0012 (W8, W16, W22), 0013 (E2), 0017 (T1, T3), 0018, 0021 (L1), 0025, 0027 (S4, S8), 0028 (PL1) and 0030; `server` issues #94, #97 and #98; `server` pull requests #102 (head `1746fed`) and #104 (head `62627d5`), with the review posted on both, read as data. Scope and content are the controller's rulings of 2026-12-13, following that review. They are the controller's, not his.

## Why

RFD 0030, "What this leaves open": "S4 across a restart, and movement flushing speech, belong to a later RFD if S4 should cover them."

**W-1, a restart** (`server` #94, #97). S4 counts each account's `say`s in memory only. In the attack, account `a` said 8 lines, the server was killed with SIGKILL and restarted, and `a` said 3 more, 5.7 s after its first: 11 in one minute. A client cannot restart the server. Only the operator or a crash can, and no crash was found. Still, S4's "in any minute" does not survive a restart.

Carrying the count across a restart would mean writing ticks to the store. That is a new kind of record, and RFD 0028's PL1 lets exception 5 count as closed for `say` only while `say` keeps no new kind of record (RFD 0027 S8). Persisting it would end that reading and become a new ask to him, with its own crash tests. Holding all speech for one window after a start keeps S4 true without storing anything: any minute that holds a `say` from before a start ends before the first `say` after it is taken.

**W-2, movement** (`server` #94, #98). Arrivals and leavings are `place` events, and fill a listener's queue as speech does. `go` is limited only by W22, which counts per session, and an account may have 4 sessions (E2). By taking its character over in turn from each, account `a` made 214 `go`s in under a minute, about 4 times one session's limit. The listener's next take began "25 events were not kept", and all 10 earlier lines were gone. W16 worked as written, and the drop was announced. But S4's own reason, that one speaker must not "push arrivals and leavings out" of a listener's queue, is undone by the reverse: movement can push speech out, and nothing counts it.

**Why an RFD, not a fix.** Both pull requests called themselves narrowings under RFD 0022 S8.2. The review on them found that S8.2's window is spent and grants no standing licence, and that the governing rule is RFD 0008's rule for kinds: #102 changes S4 *(gate)*, and #104 adds a limit per account, E2's matter, in a founding RFD (the review, posted on `server` #102 and #104, 2026-12-14). The controller ruled for one small `gate` RFD covering both.

## Proposal

### S4, as it reads from acceptance

Replaces RFD 0027's S4 *(gate)*, as RFD 0030 incorporates it.

> **S4. Rate** *(gate)*. W22's limits stand: 5 requests in any second and 60 in any minute. On top of them, at most 10 `say` per account in any minute (O1). A `say` past that limit is refused, and nothing is said (F5).
>
> *Across a restart.* For 60 s after the world loop starts (O-b), every `say` is refused, by every account, whether or not it said anything before the start. The refusal is tagged in, says that the world has just started and nothing may be said in its first minute so that the limit holds across a restart, and says to try again in a moment. Nothing is said, nothing counts toward the limit, and nothing is renewed (F5). Only a start of the world loop is held: a content swap that keeps the loop running is not. Nothing is stored for this: the count stays in memory only (RFD 0028 PL1).

Why the extra limit (unchanged): at 60 a minute, one speaker would fill a listener's 200-event queue (W16) in about 3 minutes, and push arrivals and leavings out of it.

The hold's cost, stated so it is not a surprise: it also refuses accounts that said nothing before the restart, and it applies to every start, by the operator or a crash. A launch brief, launcher or driver script for a play session or rehearsal waits at least a minute after the server starts before any session speaks. A session refused in the hold is told why, and may say it again a minute later.

### M2. Moves per account *(gate)*

A limit per account, of RFD 0013 E2's matter, beside E2's limits on sessions and drafts. E2's text is unchanged.

> **M2. Moves per account** *(gate)*. Each account may move its characters at most 20 times in any minute (O-a), counted across all its sessions. It bounds an account, never a person (0008 I1). It is the same on every door (F1).
>
> - *Counted:* a `go` that is carried out, and an `attach` that is carried out and puts a character into a place. A move is counted only once it commits; a refused or failed one is not.
> - *Never counted, never refused by this limit:* taking over a character that another session of the same account holds (W8's takeover, which moves nothing and tells nobody); `detach`; `quit`; a session's closing or its lease lapsing; and a lapsed session's return.
> - *Past the limit,* a `go` or `attach` is refused, and nothing is done or renewed (F5). The refusal says the account may move at most 20 times in any minute and to try again in a moment. A refused `go` is tagged in. A refused `attach` keeps W8 whole: it "always names the account's own personal characters and the pooled characters then free".
> - *Nothing is stored:* the count is ticks in memory only, as S4's is. A restart forgets it; M2 needs no hold, since its purpose is a listener's queue, and a restart empties every queue.

**The arithmetic.** A listener sees at most one event per move. A `go` takes a character out of one place and into another, and a listener's character is in only one of them, so it sees a leaving or an arrival, never both. An `attach` that changes place tells one place of one arrival. A takeover tells nobody (#94, row 5). Uncounted leavings (`detach`, `quit`, a closing, a lapse) each need a character attached, and an account's sessions hold at most 4 at once (E2; W8), so in any minute they number at most the counted `attach`es plus 4.

So in any minute one account adds to a listener's queue at most about 20 moves, plus about 24 uncounted leavings, plus S4's 10 lines: at most about 54 events. The queue holds 200 (W16), so it takes one account at least about 4 minutes to fill it. That is slower than S4's own yardstick, 3 minutes at 60 a minute. And a listener that keeps waiting takes its queue at least every 120 s, W16's longest `wait`, by which one account can have added at most about 108 events, fewer than 200. Without M2 the bound was W22's per session: 4 sessions at 60 a minute, about 240 move events a minute, which filled the queue in under a minute, as #94 showed.

### The code

The code is in `server` pull requests that neither keep a new kind of record nor widen anything:

- **#102** (`server` #97), head `1746fed`: the hold. `SAY_HOLD_AT_START`, one `SAY_WINDOW` (60 s), and `Clock::began`, which a content swap does not move. Its tests: `nothing_may_be_said_in_the_first_minute_after_a_start` (10 `say`s, restart on the same store, every `say` refused at 0, 1, 30 and 59.999 s for this account and another, nobody hears anything; at 60 s exactly 10 taken and the 11th refused by S4) and `a_say_refused_in_the_hold_renews_nothing`. Their control: with the hold set to zero, both fail (the review, section 4). The front-door tests wait out the minute on the real clock.
- **#104** (`server` #98), head `62627d5`: the move limit. At that head it does not yet meet M2. It allows 10 moves, counts a takeover, and refuses a limited `attach` without W8's list. Before this RFD is put to him, #104 is revised to M2: 20 a minute, takeovers uncounted, W8's list on every refused `attach`. Its test of #94 W-2, `moves_cannot_push_unheard_speech_out_of_a_queue`, must show at the revised head that the listener keeps all 10 lines with no drop notice, and its control (no move limit) must still do all 214 `go`s, give one drop notice and leave no speech. A test must also show that a takeover past the limit succeeds and a refused `attach` names W8's targets. The pull request that accepts this RFD names #104's revised head.

Neither writes a new kind of record: #102 holds nothing, and #104 keeps ticks in memory beside S4's. A refusal writes the same `door.log` `refused` line as any refusal (W21), within W22's 60 a minute per session. So RFD 0028 PL1's reading for `say` (RFD 0027 S8) holds. #102 and #104 conflict in `crates/core/src/session.rs` and its `say` tests; whichever merges second needs a hand merge. Neither merges before this RFD is accepted.

## What this leaves open

- **Several accounts together.** S4 and M2 each bound one account. Several accounts moving or speaking at once can still fill a listener's queue faster. W16's drop notice then says so, as now.
- **A persisted window.** Carrying S4's count across a restart instead of holding speech would keep a new kind of record. That takes its own tests and a new ask to him under RFD 0028 PL1.
- **Folding M2 into E2.** A later RFD on per-account limits may move M2 into E2's text, replacing each by its own kind.
- **#94 W-3** (`look` lists nobody present), **#95 and #96.** Not this RFD's matter.
- **Coalescing arrive-and-leave pairs** in a listener's queue (#98's other suggestion). It would change W16 *(gate)*, and it is not proposed.

## Alternatives

- *Persist S4's window.* Exact, but a new kind of record; see "What this leaves open".
- *No hold* (O-b "no"). Accept #94 W-1 as a sharp edge that only the operator or a crash can reach.
- *Make S4 count moves.* One count for speech and movement would let movement spend speech's allowance, and S4's number was set for speech alone.
- *10 moves a minute,* as #104 first had it. Defensible, but tight for an agent exploring at one `go` per turn, 3 to 6 s a turn (the review, section 2).
- *Count a takeover.* It moves nothing and tells nobody, so counting it buys no protection, and risks a minute's lockout from one's own character after a reconnect.
- *Mark M2 (engine), as E2's limits are.* M2 exists to keep S4 *(gate)* meaningful, so it is marked as S4 is.

## Open questions

**For the project owner.** A bare "Approved." leaves each of these at its default, and is your ruling on neither.

- **O-a. The number of moves.** At most 20 moves per account in any minute (M2). *Default:* 20. *Why:* the play sessions in #91 and #94 made about 5 requests a minute of every kind, and an agent exploring briskly makes 10 to 20 moves a minute. At 20, one account needs about 4 minutes to fill a listener's queue, slower than S4's 3-minute yardstick. *Another number* is written into M2 and #104.
- **O-b. The hold after a start.** Refuse every `say` for 60 s after the server starts (S4)? *Default:* yes, 60 s, one S4 window. *A "no"* drops the hold, leaves S4's count wiped by a restart as an accepted edge, and closes #102 unmerged.
