+++
number = 21
title = "Fewer reviews for the owner"
state = "discussion"
kind = "gate"
reserve = true
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-07-fewer-reviews-author" },
]
+++

# Fewer reviews for the owner

## Decision

**In short, for the project owner.**

1. *One review per RFD that needs your approval (L1).*
   - *Leaves:* the second pull request that accepts an RFD, and your second review.
   - *Stays:* your approval in your own words, in a session or a comment, as now; then one approving review on the pull request's final head, which carries the record, the approvals line and the owner-record section. A later push dismisses it.
   - *Rests on honesty:* until the switch, that the review on the head is yours, as today.
   - *What changes for you:* say "approved" in the session or a comment; click Approve only once the acceptance commit is there.
2. *The tooling (L2, L3).*
   - *Leaves:* most of `rfd-check`'s source, other new files under `tools/`, and the two `Cargo.toml` files. Two fresh sessions review these instead.
   - *Stays:* the checker's tests and test data, `reserve.rs` and `approvals.rs`, `Cargo.lock` (unless O2), `.github/`, `AGENTS.md`, `CLAUDE.md` and `registry/` as T5 has it; and any change to what is marked, what needs a line or what `doors` accepts, or that lets the check pass what it now fails (E3).
   - *Rests on reviewers:* spotting a change that keeps your tests green yet weakens the reserve, or that does something on your machine when a session runs the check.
3. *Your words (L4 to L8).*
   - *Leaves:* entries of your words in a new file, `docs/owner-words-unreviewed.md`. A fresh session checks each against the session transcript; it merges after three days' notice (O1).
   - *Stays:* the owner record itself, and every quotation cited as your approval, an answer to an open question, or your word for anything inside the reserve (E4).
   - *Rests on honesty:* the transcript and the check. Your veto and correction stand at any time, by your words alone (E5).

**Kind.** `gate`. L2 and L4 replace part of RFD 0017's T5, a *(gate)* default, which RFD 0008's rule for kinds allows only to a `gate` RFD naming it. Under RFD 0008's I16, question 6 is yes (a safeguard, his review, is narrowed) and 1 to 5 are no; the "yes to 6 only" path applies, as for RFDs 0017 and 0020. It supersedes no founding RFD and changes no founding RFD's text, so it is not `founding`.

**Marking.** `reserve = true`, as every `gate` RFD (T1). It holds on its own grounds too: it narrows T5 and changes how approval is recorded, both in the guard (V1.6; RFD 0018, M4), and it reduces his oversight (RFD 0018, proposal 4).

**What it changes, by name.** In RFD 0017's T5: the owned list, as L2 and L4 say; and its paragraph "Why nothing unowned can switch off his review of the rest", whose "all it runs is owned" no longer holds, replaced by L3's residual risk. This is the change RFD 0018 names for its J3 ("narrowing T5's paths (J3) changes RFD 0017"). `AGENTS.md` is corrected by a pull request he reviews (L9). Nothing else in an accepted RFD changes. L1 changes no RFD's text. RFD 0018's "Recording approval", RFD 0014's N6 and RFD 0017's T2 stand as written, and RFD 0020's Q1 stands at its default unless O2 is answered.

Sources, read 2026-12-07: RFDs 0008, 0009, 0011, 0014, 0017, 0018 and 0020; `AGENTS.md`; `CODEOWNERS`; the workflow; `rfd-check`; the owner record; #66, #67, #69, #70.

## How to read this

Each quotation of him is exact; nothing else here is his.

**Settled, and not decided again.** The owner record's section "Fewer reviews (2026-12-07)" records three replies from the working session on 2026-12-07, each whole. First: "K, great. Looking forward to reviewing fewer of these :)". The controller then offered to draft such RFDs only if he asked. He replied: "no no no, feel free to suggest things to take off my plate. Let's continue." The controller proposed these three changes, recommending 1 and 2 and calling 3 "maybe", since his review is the main guard against his being misquoted. He replied: "Yeah, please do. And include #3 TBH. If y'all get rowdy I'll just cancel my Claude subscription 🤷‍♂️"

Also settled: his O3 answer, "No, that's not really worth my time IMHO. I'm already just skimming, TBH." ("Approval of RFD 0014, and answers"); and his U1 answer, "I agree with your suggested resolution." ("Answer on RFD 0017's U1"), which kept the tooling with him.

**What his words do not settle.** They ask for a draft of all three changes and decide nothing in it. U1 kept the tooling his; only his approval of this RFD would change that. His last sentence names his own backstop. This RFD neither relies on it nor reads it as a waiver.

## Why

Every RFD needing his approval takes two of his reviews, of the RFD and of the pull request accepting it (#69 and #70; #66 and #67). Every change to the checker, and every record of his words, waits for him too.

## Proposal

### The fixed ground

Only these six are fixed. Changing one takes a superseding `gate` RFD with his approval.

- **E1. Nothing is recorded as his that he did not give.** `[human_approval]` and its approvals line are written only once his approval exists in his own words, as RFD 0018's "Recording approval" requires. An entry quotes only words found in his own message.
- **E2. His approval is on the exact text.** An RFD needing his approval is accepted only with his approving review on the pull request's head, which carries the record. Dismissal of stale approvals on push stays on. Anything pushed after his review needs his review again.
- **E3. The reserve's rules in the checker stay his.** A change to `tools/` or the Cargo files that changes what is marked, what needs an approvals line or what `doors` accepts, or that lets the check pass anything it now fails, does not merge without his approving review. In doubt, it does not (V2).
- **E4. Unreviewed words are never his approval or permission.** No entry merged without his review is cited as his approval, as his answer to an open question, or as his recorded word for anything inside the reserve. Only the owner record and his own words on GitHub serve for those.
- **E5. His veto and correction stand.** At any time his words alone stop a pull request under this RFD, and correct or remove an entry. No review, check or argument upholds an entry he disputes.
- **E6. Nothing leaves before what replaces it is in place.** `CODEOWNERS` changes last, by a pull request he reviews (L9).

### Defaults

L1 to L9 are defaults. They govern provisionally once this RFD is accepted. None is built.

#### Change 1: one review

**L1. Accepting on the RFD's own pull request** *(gate)*.

1. *Put to him.* The text is final at a commit, P. Both reviews are recorded and no blocking point stands. The author puts it to him: what it does, the commit P, and each open question with its default. It asks for his approval in his own words, in a session or a comment on the pull request, not yet by a review.
2. *His answers.* Any answer he gives is written in, at a commit P′. His approval covers P with those answers. With no answers, P′ is P.
3. *The acceptance commit,* A, on P′, changes only these: `state = "accepted"`; `[human_approval]`; a line in `registry/approvals.toml` naming P′; and an owner-record section quoting his words whole, if he gave them in a session. The approvals file is owned, so GitHub requires his review.
4. *His review.* He submits one approving review on A.
5. *Merge.* A non-author checks that the review is on the head and that the head differs from P′ by A alone. It then merges with a merge commit, so that P′ stays in `main`'s history.

**What `[human_approval]` says** before the review exists. It states only what has already happened, and the condition GitHub sets on merging. Its shape, with placeholders:

```toml
[human_approval]
by = "ndouglas"
where = "His words in the working session on <date>, whole: '<his words>' (owner record, 'Approval of RFD <NNNN>'). Text approved as at commit <P′>, which writes in his answers. Recorded by commit <A> of pull request #<N>, which merges only with an approving review from the ndouglas account on its head (RFD 0021, L1)."
date = "<the date of his words>"
```

It never says the review happened. The record reaches `main` only if it was given, and the pull request shows it. Nothing follows after the merge, and nothing needs his review again.

**The awkward cases.**

- *He approves by a review before A.* That review is his approval on GitHub, recorded by its link. A then dismisses it, and he approves A. That is two clicks on one pull request, still one pull request fewer.
- *He answers a question or asks for a change in his review of A,* in its body or beside it. That is not taken as approval. The author writes the answer in, makes A again on the new text commit, and asks again. An approval always follows the last answer.
- *Any other push after his review.* GitHub dismisses it, and he is asked again.

**`rfd-check`.** No change needed. A new RFD may first appear as `accepted`, and `discussion` to `accepted` is allowed in the pull request that carries the text. The line is required in the pull request's own diff, and nothing requires a separate pull request (`history.rs`, `reserve.rs`). The two-pull-request route stays allowed.

#### Change 2: the tooling

**L2. Code owners for the tooling** *(gate)*. In `rfd`'s `CODEOWNERS`, after T5's lines:

```
/Cargo.toml
/tools/
/tools/rfd-check/src/reserve.rs           @ndouglas
/tools/rfd-check/src/approvals.rs         @ndouglas
/tools/rfd-check/tests/*.rs               @ndouglas
/tools/rfd-check/tests/data/              @ndouglas
```

The last line that matches wins. So `tools/` and both `Cargo.toml` files leave, but these stay his: T1's and T2's modules; every test file of `rfd-check`, now or later, with its data. A new crate's own `tests/` is not his unless it tests the reserve; then it goes in an owned file (E3). `/Cargo.lock`, `.cargo/` and `rust-toolchain*` stay his under `*` (O2). Adding a dependency changes `Cargo.lock`, which the workflow's `--locked` forces, so it still reaches him.

Every unowned change to the checker must keep his tests passing: the required `rfd-check` job runs `cargo test --workspace --locked` from the owned workflow. A change that alters tested behaviour of the reserve therefore touches an owned test, and goes to him.

**L3. The review** *(process)*. A pull request on `rfd` that changes `tools/` or a `Cargo.toml`, and touches no owned path, states in its description `Reserve: none`, or names what it touches. Two fresh sessions review it, a generalist and a dissenter, neither its author. Each answers, as labelled points:

1. Does it change what is marked, what needs a line or what `doors` accepts, or let the check pass anything it now fails? The reviewer reads the diff, runs the tests, and runs the old and new check on `main`.
2. Does it make any owned test weaker in effect? For example, by special-casing a number, date, path, environment variable or the test harness, or by skipping a check outside the cases the tests build.
3. Does the code read anything outside the repository and `git`, use the network or the environment, or run any program but `git`?
4. RFD 0008's I16 and RFD 0017's V1, as for any pull request.

A yes, or doubt, on any of these escalates it. A comment addressed to him says why, and it merges only after his approving review, which GitHub does not enforce here. Otherwise a non-author merges once both approve.

**Residual risk.** A change built to keep his tests green while weakening the reserve, missed by both reviewers. Code that he did not review runs in every session's check on his machine, where his credentials stay readable until the switch (RFD 0014, H1, N7). It also runs in `server`'s `doors` job, which builds `rfd-check`. Question 3 is the only guard against that. Until the switch, all of this holds by honesty.

#### Change 3: his words

**L4. A separate file** *(gate)*. A new file, `docs/owner-words-unreviewed.md`, leaves his code-owner review. The rest of `/docs/` stays his, the owner record included. So the record that RFD 0009's Y11, RFD 0011's Z3 and T5's residual-risk paragraph check quotations against stays owned by path, and their text needs no change. The file opens by saying what it is: his words, checked by a session, not reviewed by him, and never his approval or permission (E4).

**L5. The check** *(process)*.

- *Who.* A fresh project session that neither wrote the entry nor was the session in which he spoke.
- *Against what.*
  - *Session words:* the session's transcript on his machine, the JSONL file Claude Code keeps for it. The pull request names the session and the UTC time of his message. The checker confirms that the message is one he typed, not tool output or an injected reminder, and that the quotation matches it character for character, whole.
  - *The entry's other statements:* the checker reads the agent's message before his, and confirms that the entry's account of what was put to him is fair, that nothing outside the quotation is presented as his, and that the entry says what it does not decide.
  - *Words on GitHub:* the comment or review by the `ndouglas` account, by its link.
- *Privacy.* It quotes nothing else from the transcript, anywhere.
- *Not this route:* words given anywhere a checker cannot read them. They go to the owner record, with his review.
- *Append only.* The checker confirms that the pull request only adds an entry, or changes one only by L7.
- *The result:* a comment with its session header.

**L6. Notice** *(process)*. Once the check passes, the author posts a comment addressed to him, quoting the entry, and raises it in its next session with him. After three days (O1) with no word of his against it, a non-author merges.

**L7. Veto and correction** *(process)*. Before the merge, his word against an entry stops it. After the merge, an entry he disputes is not cited from the moment he says so. A pull request then adds his correction, quoted whole, and marks the disputed entry "disputed by him", naming where; or it removes the entry, if he asks. It needs only L5's check that the words are his, and no notice.

**L8. What an entry may be cited for** *(gate)*. An entry may be cited, quoted whole with its section, as context or as a reason, such as the reason for an RFD. An RFD that quotes one and is approved by him does not make the entry reviewed. E4 lists what an entry is never cited for: approvals, answers to open questions, and his word for anything inside the reserve (doors under Z3, grants under Y11, tools under RFD 0008's I17, money, the founding period's end under T7, anything on atproto). Those words go into the owner record by a pull request he reviews, or by the acceptance commit of L1.

#### Rollout

**L9. The order** *(gate)*. Each step follows the one before:

1. This RFD is accepted. Its own acceptance may take L1's route, which, on this RFD's reading, no rule forbids today.
2. *A session's pull request, his to review:* `AGENTS.md` gains L1, L3 and L5 to L8; the template's comment on `[human_approval]` points to L1; and `docs/owner-words-unreviewed.md` is created with its opening note.
3. *A session's pull request, his to review, last:* `CODEOWNERS` gains L2's lines and `/docs/owner-words-unreviewed.md` without owner. Before asking him, a session that wrote none of it reads GitHub's `codeowners/errors` for the branch and posts the result. It also lists, for every path under `tools/` and `docs/`, whether it would be owned.

Change 1 needs no step but the first. Until step 3 merges, the tooling and every record of his words stay his.

## What this leaves open

- **The review alone as his approval,** with the record written before he is asked. RFD 0018's "Recording approval" allows the record only after his words, and RFD 0018 is founding (M1). So that route needs a founding RFD superseding RFD 0018.
- **A check that the file is only appended to,** and a CI job reading L3's `Reserve:` line. Each is his change to `.github/`.
- **The switch** (RFD 0014, N7), after which his review cannot be given by a session.

## Alternatives

- **Moving the owner record itself out of his review,** as first proposed. RFD 0009's Y11, RFD 0011's Z3 and T5's residual-risk paragraph rest on that record being his. A new file keeps that by path, and so changes no founding RFD.
- **Releasing all of `tools/`, tests included.** Then an unreviewed change could unmark the reserve (RFD 0017, "Alternatives"); his tests are the cheapest mechanical fence.
- **Keeping every reserve-related module his** (`ratify.rs`, `history.rs`, `base.rs`, `doors.rs`). Nearly every change touches one, so almost nothing would leave; E3, his tests and L3 cover them.

## Open questions

**For the project owner.** A bare "approved" answers neither question; each stands at its default, never as your ruling. An answer before your approval is written in; after it, it needs a superseding RFD.

- **O1. The notice (L6).** Should an entry merge after 24 hours instead of three days? *Unanswered:* three days, as `world`'s release waits (RFD 0007, D14).
- **O2. `rfd`'s `Cargo.lock`.** This is RFD 0020's Q1. Should advisory updates to `rfd`'s `Cargo.lock` leave your review, under RFD 0020's class and check, reviewed as L3 says? A yes would also need RFD 0020's lockfile check built on `rfd`. *Unanswered:* no. `Cargo.lock` stays yours, and RFD 0020 applies to `server` only.
