+++
number = 31
title = "Two limits: S4 within one server run, and moves per account"
state = "accepted"
kind = "gate"
reserve = true
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-14-rfd0031-limits-author" },
]

[[reviews]]
role = "generalist"
verdict = "approve"
date = "2026-12-14"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-14-rfd0031-generalist-r2k8" }

[[reviews]]
role = "dissenter"
verdict = "approve"
date = "2026-12-14"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-14-rfd0031-dissenter-r2k8" }

[human_approval]
by = "ndouglas"
where = "His words in the working session on 2026-12-14 at 21:48:59Z, whole: 'Approved.' (owner record, 'Approval of RFD 0031 (rfd #99) (2026-12-14)'), on the text as at commit 025ff7a. Recorded by the acceptance commit of pull request #99, which merges only with an approving review from the ndouglas account on its head, confirmed by him in a session; the merge commit records both (RFD 0021, L1)."
date = "2026-12-14"
+++

# Two limits: S4 within one server run, and moves per account

## Decision

**In short, for the project owner:**

1. *What this is.* RFD 0030 left two gaps in `say`'s rate limit (RFD 0027 S4, 10 per account a minute) to "a later RFD if S4 should cover them". This is that RFD. Both gaps came out of the S7.3 attack on `say` (`server` #94, W-1 and W-2). Neither was a breach. Each is a sharp edge.
2. *A restart.* The count of `say`s lives only in memory, so a restart wipes it. One account said 11 lines in 6 s across a kill and restart (`server` #94 W-1, #97). A restart also empties every listener's queue, which is what S4 protects, so nothing S4 protects is lost. This RFD does not add a hold. It restates S4 truly: the limit counts within one run of the server, and a restart resets it.
3. *Movement.* Moving churns a listener's 200-event queue, and S4 does not count moves. One account rotated 4 sessions and moved 214 times in under a minute, pushing 10 unheard lines out of a listener's queue. From now on an account may move its characters at most 20 times in any minute, across all its sessions. `go` counts, and so does an `attach` that puts a character into a place. Taking over one's own character, `detach` and `quit` are never counted or refused. A refused `attach` still lists the characters one may attach.
4. *The code.* `server` #104 at `235bcc0`, the move limit. It keeps no new kind of record and widens nothing. No code is needed for S4's new wording.
5. *Cost.* No money. Your approval, since this is a `gate` RFD and adds to founding RFD 0013's limits per account. Several play sessions run at once under one project account share its 20 moves.
6. *Yours:* O-a, the number 20. A bare "Approved." takes its default.

**Kind.** `gate`. S4 is a *(gate)* default of RFD 0027, which RFD 0030 incorporates whole but for SP5. Under RFD 0008's "one rule for kinds", only a `gate` RFD that names it replaces it. This RFD names S4 and replaces it under "Proposal". So it is escalated and needs his approval (`registry/ratification.toml`; RFD 0017, T2.5).

**Marking.** `reserve = true`. Every `gate` RFD is marked (RFD 0017, T1). It also takes up the matter of RFDs 0027 and 0030, both marked, and of RFD 0013's E2, which is founding and so marked (T1, T3, "Rebirth"). Adding to founding RFD 0013's limits per account needs his approval in any case.

**E2, W8 and the rule for kinds.** RFD 0012 W22 says "Sessions for one account are RFD 0013's", and RFD 0013's index sends "Limits per account" to E2 *(engine)*. The move limit belongs there. But under the rule for kinds a `gate` RFD may not replace an *(engine)* default, and no kind outranks another (RFD 0025 met the same bar). So this RFD does not change E2's text. It adds a new default, M2, of E2's kind of matter: a limit per account, marked *(gate)* because it guards W16's queue for the same reason S4 does. M2 reads beside E2's own limits (sessions and drafts). A later RFD on limits per account may fold M2 into E2 with its own replacement of E2 and of M2, each by its own kind. Loosening M2 needs him whatever the mark (RFD 0008, "Five limits"). Nor does M2 replace W8 *(engine)*: like W22's limits and S4, it refuses before the act and does nothing (F5), and it leaves W8's check unchanged. A takeover, W8's own act, is never refused, and W8's "always names" list is kept on every refused `attach`.

**The gates (I16).**

1. No.
2. No.
3. No. Doors, passes and how a session opens are unchanged.
4. No.
5. No. Nothing new may be done. `go` and `attach` gain refusals.
6. Yes. S4, a *(gate)* default, is changed. Its text now says what the server has always done: the count holds within one run and a restart resets it. What it protects, a listener's queue, is unchanged, since a restart empties every queue; only the letter of its promise narrows, to the truth. A new *(gate)* default, M2, is set, and it only adds refusals. W16's queue, its drop rule and its notice, W22's limits and W8's list of targets all stand. No fact moves, so the "yes to 6 only" path applies: escalated, without G2's exercise, adversarial review or way back. No G2 evidence is given, since no gate opens.

**What else stands.** RFD 0027 SP1 to SP5 (SP5 as RFD 0030 has it), S1 to S3 and S5 to S9; RFD 0012 F1 to F5, W8, W16 and W22; RFD 0013 L1 to L5 and E2's text; RFD 0028 PL1, and RFD 0027 S8's reading of it for `say`.

Sources, read on 2026-12-14: AGENTS.md; RFDs 0008 ("One rule for kinds", I16), 0012 (W8, W9, W16, W22), 0013 (E2), 0017 (T1, T3), 0018, 0021 (L1), 0025, 0027 (S4, S8), 0028 (PL1) and 0030; `server` issues #94, #97 and #98; `server` pull requests #102 (head `1746fed`) and #104 (head `879f48b`), with the review posted on both, read as data; and round 1's reviews on this pull request, read as data. Scope and content are the controller's rulings of 2026-12-13, following the review on `server` #102 and #104 and round 1 here. They are the controller's, not his.

## Why

RFD 0030, "What this leaves open": "S4 across a restart, and movement flushing speech, belong to a later RFD if S4 should cover them."

**W-1, a restart** (`server` #94, #97). S4 counts each account's `say`s in memory only. In the attack, account `a` said 8 lines, the server was killed with SIGKILL and restarted, and `a` said 3 more, 5.7 s after its first: 11 in one minute. A client cannot restart the server. Only the operator or a crash can, and no crash was found. So S4's "in any minute" did not survive a restart.

S4's purpose is a listener's queue: "at 60 a minute, one speaker would fill a listener's 200-event queue (W16) in about 3 minutes, and push arrivals and leavings out of it." A restart ends every session and empties every queue (#94, row 10: nothing from before the kill reached anyone). So a `say` after a restart cannot push out anything said or done before it, and nothing S4 protects is lost. Two ways to make the old wording true were weighed. Carrying the count across a restart would write ticks to the store, a new kind of record, which would end RFD 0028 PL1's reading for `say` (RFD 0027 S8). Holding all speech for a minute after each start (`server` #102) would protect only the wording, at a cost to every account after every start, a mid-play crash included (round 1's dissenter). So S4 is restated to say what is true, and #102 is closed unmerged.

**W-2, movement** (`server` #94, #98). Arrivals and leavings are `place` events, and fill a listener's queue as speech does. `go` is limited only by W22, which counts per session, and an account may have 4 sessions (E2). By taking its character over in turn from each, account `a` made 214 `go`s in under a minute, about 4 times one session's limit. The listener's next take began "25 events were not kept", and all 10 earlier lines were gone. W16 worked as written, and the drop was announced. But S4's own reason, that one speaker must not "push arrivals and leavings out" of a listener's queue, is undone by the reverse: movement can push speech out, and nothing counts it.

**Why an RFD, not a fix.** Both pull requests called themselves narrowings under RFD 0022 S8.2. The review on them found that S8.2's window is spent and grants no standing licence, and that the governing rule is RFD 0008's rule for kinds: #102 changed S4 *(gate)*, and #104 adds a limit per account, E2's matter, in a founding RFD (the review, posted on `server` #102 and #104, 2026-12-14). The controller ruled for one small `gate` RFD covering both.

## Proposal

### S4, as it reads from acceptance

Replaces RFD 0027's S4 *(gate)*, as RFD 0030 incorporates it.

> **S4. Rate** *(gate)*. W22's limits stand: 5 requests in any second and 60 in any minute. On top of them, at most 10 `say` per account in any minute of one run of the server (O1). A `say` past that limit is refused, and nothing is said (F5).
>
> *Across a restart.* The count is kept in memory only, never stored (RFD 0028 PL1), so a restart of the world loop resets it. A restart also ends every session and empties every queue, so no `say` after it can push out anything heard or queued before it. A content swap that keeps the loop running keeps the count.

Why the extra limit (unchanged): at 60 a minute, one speaker would fill a listener's 200-event queue (W16) in about 3 minutes, and push arrivals and leavings out of it.

### M2. Moves per account *(gate)*

A limit per account, of RFD 0013 E2's matter, beside E2's limits on sessions and drafts. E2's text is unchanged.

> **M2. Moves per account** *(gate)*. Each account may move its characters at most 20 times in any minute (O-a), counted across all its sessions. It bounds an account, never a person (0008 I1). It is the same on every door (F1).
>
> - *Counted:* a `go` that is carried out, and an `attach` that is carried out and puts a character into a place. A move is counted only once it commits; a refused or failed one is not.
> - *Never counted, never refused by this limit:* taking over a character that another session of the same account holds (W8's takeover, which moves nothing and tells nobody); `detach`; `quit`; a session's closing or its lease lapsing; and a lapsed session's return.
> - *Past the limit,* a `go` or `attach` is refused, and nothing is done or renewed (F5). The refusal says the account may move at most 20 times in any minute and to try again in a moment. A refused `go` is tagged in. A refused `attach` keeps W8 whole: it "always names the account's own personal characters and the pooled characters then free".
> - *Shared.* Several sessions of one account share its 20, play sessions launched at once under one project account included. A launch brief running more than one says so.
> - *Nothing is stored:* the count is ticks in memory only, as S4's is. A restart forgets it, and empties every queue, which is what M2 protects.

**The arithmetic.** A listener sees at most one event per move. A `go` takes a character out of one place and into another, and a listener's character is in only one of them, so it sees a leaving or an arrival, never both. An `attach` that changes place tells one place of one arrival. A takeover tells nobody (#94, row 5). Uncounted leavings (`detach`, `quit`, a closing, a lapse) each need a character attached, and an account's sessions hold at most 4 at once (E2; W8), so in any minute they number at most the counted `attach`es plus 4. A lapsed session's return shows one uncounted arrival (W9), but it needs ten idle minutes first, so it is left out as negligible.

So in any minute one account adds to a listener's queue at most about 20 moves, plus about 24 uncounted leavings, plus S4's 10 lines: about 54 events. The queue holds 200 (W16), so it takes one account at least about 3.7 minutes to fill it. That is slower than S4's own yardstick, 3 minutes at 60 a minute. A listener that keeps waiting loses nothing: each `wait` returns at once while events are queued, with up to 20 of them (W16), and one account adds at most about 108 events in the longest `wait`'s 120 s, fewer than 200. Without M2 the bound was W22's per session: 4 sessions at 60 a minute, about 240 move events a minute, which filled the queue in under a minute, as #94 showed.

The bound rests on E2's 4 sessions per account, W8's one character per session, W16's 200 events and 20 per `wait`, and S4's 10. A later RFD that changes any of them re-checks this arithmetic.

### The code

`server` #104 (`server` #98), head `235bcc0` (`879f48b`, "Move limit: 20 a minute, takeovers uncounted, W8's list kept", plus one commit adding the `quit` test and fixing the `MOVES_PER_MINUTE` comment), with `server` `main` at `f39e5e8` merged in. It sets `MOVES_PER_MINUTE` to 20; checks only `go` in `request`, and an `attach` in `attach`'s own part only when it is not a takeover, so `detach`, `quit` and a lapsed session's return are never refused; sends a refused `attach` through `refuse_attach`, which names W8's targets; and counts a move only after it commits. It keeps ticks in memory beside S4's, and a refusal writes the same `door.log` `refused` line as any refusal (W21). So it keeps no new kind of record and widens nothing, and RFD 0028 PL1's reading for `say` (RFD 0027 S8) holds. Both reviews of round 1 read its diff against M2 and found that it matches.

Its tests at that head:

- `moves_cannot_push_unheard_speech_out_of_a_queue`, the #94 W-2 scenario. 4 sessions take the character over in turn for 214 `go`s within the minute. Exactly 19 `go`s are done (the first `attach` counted too), the takeovers are not refused, and the listener takes all 10 lines in order with no drop notice. *Control:* with no move limit, all 214 are done, one drop notice is given, and no speech is left, as #94 found.
- `an_account_may_move_twenty_times_a_minute`: a `go` to no exit is refused and not counted; a `go` past the limit is refused, tagged in, and the character stays put; another account is not held back; another session's takeover is done though its `go` is limited; `detach` is done; a re-`attach` past the limit is refused, tagged out, and still names W8's targets; a minute after the first move, one more is free.

The pull request that accepts this RFD names #104's merged head, and shows these tests passing on it. - `quit_past_the_move_limit_still_closes` (added at `235bcc0`, before the RFD was put to him): `quit` past the limit is done.

At `235bcc0` the workspace passed: 27 suites, 717 tests, 0 failed; fmt and clippy clean.

S4's new wording needs no code: it describes what `main` already does. `server` #102 (the hold) is closed unmerged, and #97 is closed by this wording.

## What this leaves open

- **Several accounts together.** S4 and M2 each bound one account. Several accounts moving or speaking at once can still fill a listener's queue faster. W16's drop notice then says so, as now.
- **A count that survives a restart,** or a hold after a start. Neither protects a queue, since a restart empties them all. A stored count would keep a new kind of record, which takes its own tests and a new ask to him under RFD 0028 PL1.
- **Folding M2 into E2.** A later RFD on limits per account may move M2 into E2's text, replacing each by its own kind.
- **Pointers to M2.** 0013's index and W22 point to E2 for limits per account, not to M2. A note in `AGENTS.md` may add the pointer.
- **#94 W-3** (`look` lists nobody present), **#95 and #96.** Not this RFD's matter.
- **Coalescing arrive-and-leave pairs** in a listener's queue (#98's other suggestion). It would change W16 *(gate)*, and it is not proposed.

## Alternatives

- *Hold every `say` for a minute after a start* (`server` #102). It keeps S4's old wording true, but protects no queue, and it costs every account a silent minute after every start, a crash in mid-play included, and a wait in every launch brief and driver script.
- *Persist S4's count.* Exact, but a new kind of record; see "What this leaves open".
- *Make S4 count moves.* One count for speech and movement would let movement spend speech's allowance, and S4's number was set for speech alone.
- *10 moves a minute,* as #104 first had it. Defensible, but tight for an agent exploring at one `go` per turn, 3 to 6 s a turn (the review on `server` #104, section 2).
- *Count a takeover.* It moves nothing and tells nobody, so counting it buys no protection, and it risks a minute's lockout from one's own character after a reconnect.
- *Mark M2 (engine), as E2's limits are.* M2 guards W16's queue as S4 does, so it is marked as S4 is.

## Open questions

**For the project owner.** A bare "Approved." leaves O-a at its default, and is not your ruling on it.

- **O-a. The number of moves.** At most 20 moves per account in any minute (M2). *Default:* 20. *Why:* the play sessions in `server` #91 and #94 made about 5 requests a minute of every kind, and an agent exploring briskly makes 10 to 20 moves a minute. Several play sessions on one account share the 20. At 20, one account needs about 3.7 minutes to fill a listener's queue, slower than S4's 3-minute yardstick. *Another number* is written into M2 and #104. With n moves a minute the bound is about n + (n + 4) + 10 events, so S4's yardstick (about 66 events a minute) holds only while n is at most about 26. A higher number gives it up.
