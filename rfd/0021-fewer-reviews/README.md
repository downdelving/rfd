+++
number = 21
title = "Fewer reviews for the owner"
state = "superseded"
kind = "gate"
reserve = true
superseded_by = 34
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-07-fewer-reviews-author" },
]

[[reviews]]
role = "generalist"
verdict = "approve"
date = "2026-12-07"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-07-fewer-reviews-generalist" }

[[reviews]]
role = "dissenter"
verdict = "approve"
date = "2026-12-07"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-07-fewer-reviews-dissenter" }

[human_approval]
by = "ndouglas"
where = "Pull request #75, review with state 'Approved' from the ndouglas account at 2026-12-07T22:38:24Z (https://github.com/downdelving/rfd/pull/75#pullrequestreview-6230867448), on commit 93b889b, confirmed by the project owner in the working session with 'K, approved. 3 days is fine.'. Text approved as at commit 93b889b. Recorded in docs/2026-12-04-owner-record.md, 'Approval of RFD 0021'."
date = "2026-12-07"
+++

# Fewer reviews for the owner

## Decision

**In short, for the project owner.**

1. *One review per RFD that needs your approval (L1).*
   - *Leaves:* the second pull request that accepts an RFD, and your second review.
   - *Stays:* your approval in your own words, in a session or a comment, given on the text with your answers already written in; one approving review on the final head, which carries the record and the approvals line; your confirmation of that review in a session. Any later push dismisses the review.
   - *Rests on honesty:* until the switch, that the review is yours, as today.
   - *Rests on a reading:* RFD 0018's "Recording approval" says the record is written "only then", after your approval in your own words. L1 reads that as after your words, not after your review. Approving this RFD settles that reading.
   - *What changes for you:* answer first; say "approved" once the answers are in; click Approve only on the acceptance commit; then confirm in the session.
2. *The tooling: withdrawn.* Your review of `tools/` and the Cargo files stays exactly as T5 has it. Every module of `rfd-check` decides what is marked, what needs a line, which RFDs are read at all, or what `doors` accepts. Any unowned path lets code you have not reviewed run on your machine while your credentials are readable there (RFD 0014, H1). "Alternatives" says why.
3. *Your words (L2 to L6).*
   - *Leaves:* entries of your words in a new file, `docs/owner-words-unreviewed.md`. They are checked by a fresh session against the session transcript, and merge after three days' notice (O1).
   - *Stays:* the owner record. So does every entry that holds your approval, an answer, a veto or its withdrawal, a confirmation that a comment is yours, a declaration, or anything inside your reserve or in doubt (E3).
   - *Rests on reviewers:* that the checker asks V1 of each entry and keeps those out.
   - *Rests on a reading:* publishing entries without your review rests on this RFD's reading of your "always feel free to include my statements", said of the reviewed owner record. Approving this RFD settles that reading.
   - *Rests on honesty:* the transcript itself, which any session on your machine can write. A misquotation can stand for three days unless you see the notice; approving this RFD accepts that risk. Your words in "Fewer reviews" asked for a draft and accepted nothing.
   - Your veto and correction stand at any time, by your words alone (E4).

**Kind.** `gate`. L2 replaces part of RFD 0017's T5, a *(gate)* default, which RFD 0008's rule for kinds allows only to a `gate` RFD naming it. Under RFD 0008's I16, question 6 is yes (his review, a safeguard, narrows), and 1 to 5 are no; the "yes to 6 only" path applies, as for RFDs 0017 and 0020. It supersedes no founding RFD and changes no founding text, so it is not `founding`.

**Marking.** `reserve = true`, as every `gate` RFD (T1). It holds on its own grounds too: it narrows T5 and changes how approval is recorded, both in the guard (V1.6; RFD 0018, M4), and it reduces his oversight (RFD 0018, proposal 4).

**What it changes, by name.** RFD 0017's T5: its bullet keeping "`/docs/` whole, so that any record of his words is owned by where it lives", which gains L2's one exception. RFD 0018's M4 requires his approval for this, and its J3 asked him about it. `AGENTS.md` is corrected by a pull request he reviews (L7). L1 changes no RFD's text. RFD 0018's "Recording approval", RFD 0014's N6 and RFD 0017's T2 stand as written. RFD 0020's Q1 stands at its default.

**Before it is put to him.** #74, which adds the owner-record section quoted below, merges first.

Sources, read 2026-12-07: RFDs 0007, 0008, 0009, 0011, 0014, 0017, 0018, 0020; `AGENTS.md`; `CODEOWNERS`; the workflow and ruleset; `rfd-check`; the owner record; #66, #67, #69, #70.

## How to read this

Each quotation of him is exact; nothing else here is his.

**Settled, and not decided again.** The owner record's section "Fewer reviews (2026-12-07)" records three replies from the working session on 2026-12-07, each whole. First: "K, great. Looking forward to reviewing fewer of these :)". The controller then offered to draft such RFDs only if he asked. He replied: "no no no, feel free to suggest things to take off my plate. Let's continue." The controller proposed three changes, recommending 1 and 2 and calling 3 "maybe", since his review is the main guard against his being misquoted. He replied: "Yeah, please do. And include #3 TBH. If y'all get rowdy I'll just cancel my Claude subscription 🤷‍♂️"

Also settled: his O3 answer, "No, that's not really worth my time IMHO. I'm already just skimming, TBH." ("Approval of RFD 0014, and answers"); his U1 answer, "I agree with your suggested resolution." ("Answer on RFD 0017's U1"), which kept the tooling his; and, asked whether statements of his quoted to the hearings could be added to the public record, "always feel free to include my statements" ("Seventh set").

**What his words do not settle.** They ask for a draft of all three changes and decide nothing in it. "always feel free to include my statements" was said of adding hearing quotations to the owner record, which he reviews. That it allows publishing entries he does not review is this RFD's reading, never his word; his approval would settle it. His last sentence names his own backstop. This RFD neither relies on it nor reads it as a waiver.

## Why

Every RFD needing his approval takes two of his reviews, of the RFD and of the pull request accepting it (#69 and #70; #66 and #67). Every record of his words waits for him too, often only to say what he said.

## Proposal

### The fixed ground

Only these five are fixed. Changing one takes a superseding `gate` RFD with his approval.

- **E1. Nothing is recorded as his that he did not give.** `[human_approval]` and its approvals line are written only once his approval exists in his own words. An entry quotes only words found in his own message.
- **E2. His approval is on the exact text.** An RFD needing his approval is accepted only with his approving review on the head that merges, carrying the record, and his confirmation of it in a session. Dismissal of stale approvals on push stays on.
- **E3. Unreviewed words are never his permission.** No entry merged without his review is cited as, or may hold:
  - his approval, or his answer to an open question;
  - a veto or objection of his, or its lifting or withdrawal;
  - confirmation that a comment is his;
  - any declaration, the founding period's end included;
  - his word for anything inside the reserve, or touching his employer, work, colleagues or standing (V1.2, V1.3), or doubted (V2).

  Those go into the owner record, by a pull request he reviews.
- **E4. His veto and correction stand.** At any time his words alone stop a pull request under this RFD, and correct or remove an entry. No review, check or argument upholds an entry he disputes.
- **E5. Nothing leaves before what replaces it is in place.** `CODEOWNERS` changes last, by a pull request he reviews (L7).

### Defaults

L1 to L7 are defaults. They govern provisionally once this RFD is accepted. None is built.

#### Change 1: one review

**L1. Accepting on the RFD's own pull request** *(gate)*.

1. *Put to him.* The text is final at a commit, P. Both reviews are recorded and no blocking point stands. The author puts it to him: what it does, P, and each open question with its default. It asks for his answers first.
2. *His answers.* Any answer, wherever given, his review's body included, is written in at a commit P′. The author shows him the diff from P to P′. With no answers, P′ is P.
3. *His approval,* in his own words, in a session or a comment, on P′. If he approved together with his answers, his words cover P with those answers, and his review in step 5 is what covers P′ as written; the record says so.
4. *The acceptance commit,* A, on P′, changes only these: `state = "accepted"`; `[human_approval]`; a line in `registry/approvals.toml` naming P′; and an owner-record section quoting his words whole, if given in a session. The approvals file is owned, so GitHub requires his review.
5. *His review and confirmation.* He submits one approving review on the head. He then confirms in a session that he gave it, as `AGENTS.md`'s practice asks today.
6. *Merge.* A non-author checks: the review is on the head; P′ is an ancestor of the head; the RFD's file, the line and the owner-record section are unchanged since A; and anything else since A came only from merging `main`. It also checks that his confirming words for that review exist. It then merges with a merge commit, never squash or rebase, so that P′ is in `main`'s history. The merge commit's message records the last review's link and time and his confirming words, whole.

**What `[human_approval]` says.** It is written before the review exists, so it states only what has happened, and the condition GitHub sets on merging. It cannot name A, the commit that holds it. Its shape, with placeholders:

```toml
[human_approval]
by = "ndouglas"
where = "His words in the working session on <date>, whole: '<his words>' (owner record, 'Approval of RFD <NNNN>'), on the text as at commit <P′> [or: on the text as at <P> with his answers, which <P′> writes in]. Recorded by the acceptance commit of pull request #<N>, which merges only with an approving review from the ndouglas account on its head, confirmed by him in a session; the merge commit records both (RFD 0021, L1)."
date = "<the date of his words>"
```

**`main` moving.** The ruleset requires the branch to be up to date with `main`, and any push dismisses his review. So:

- the branch is updated only by merging `main` into it, never by rebase, which would orphan P′;
- the author merges `main` in just before A, and asks for his review only when no other pull request of his is waiting to merge;
- if `main` moves anyway, the author merges it in, and he approves the new head once more, with nothing of the RFD changed, and confirms that review in a session too.

**Before A.** A review he gives before A counts as his approval only with his words, as today. A then dismisses it, and he approves A.

**`rfd-check`.** No change needed. A new RFD may first appear as `accepted`, and `discussion` to `accepted` is allowed in the pull request that carries the text. The line is required in the pull request's own diff, and nothing requires a separate pull request (`history.rs`, `reserve.rs`). Today's two-pull-request route stays allowed.

#### Change 3: his words

**L2. A separate file** *(gate)*. A new file, `docs/owner-words-unreviewed.md`, leaves his code-owner review. The rest of `/docs/` stays his, the owner record included. So the record that RFD 0009's Y11, RFD 0011's Z3 and T5's residual-risk paragraph check quotations against stays owned by path. Their text needs no change. The file opens by saying what it is: his words, checked by a session, not reviewed by him, never his permission (E3). Publishing them rests on this RFD's reading of "always feel free to include my statements" (see "How to read this"), not on his word.

**L3. The check** *(process)*.

- *Who.* A fresh project session that neither wrote the entry nor was the session in which he spoke.
- *Session words.* The pull request names only the Claude Code session id and the UTC time of his message; the checker finds that session's main transcript file on his machine. The message must be in that main file, never a subagent's transcript, whose first user message is an agent's prompt. It must have `type` `"user"`, be neither a tool result nor `isMeta`, and have `isSidechain` false. The quotation must match it character for character, whole.
- *Reading.* The checker reads only that message and the agent's message just before it, and quotes nothing else from the transcript, anywhere.
- *The entry's other statements.* It confirms that the account of what was put to him is fair, that nothing outside the quotation is presented as his, and that the entry says what it does not decide.
- *V1.* It asks V1 of the entry and E3's list. Anything inside, or in doubt, goes to the owner record with his review. The standing clause may leave little for this route; that is the safe side.
- *Words on GitHub.* The comment or review by the `ndouglas` account, by its link. The account is shared until the switch, so such words count only once he confirms them in a session.
- *Not this route:* words that a checker cannot read this way.
- *Append only.* The pull request only adds an entry, or changes one only by L5.
- *The result:* a comment with its session header.

The check catches mistakes, not dishonesty. Any session on his machine can write the transcript, and pasted text looks like typed text.

**L4. Notice** *(process)*. Once the check passes, the author posts a comment addressed to him, quoting the entry. It also raises the entry in its next session with him. If the author's session is gone, the controller of his next working session raises it. After three days (O1) with no word of his against it, a non-author merges.

**Why this is outside V3.** V3 forbids silence as consent inside the reserve. E3 and L3 keep entries to words that touch nothing in V1. That publishing them is allowed at all is this RFD's reading of the "Seventh set", not his word. A misquotation can still stand for up to three days if he misses the notice. That is a mistake about words outside the reserve, which L5 corrects. His approval of this RFD would accept that risk; his words asking for the draft did not.

**L5. Veto and correction** *(process)*. Before the merge, his word against an entry stops it. After the merge, an entry he disputes is not cited from the moment he says so. A pull request then adds his correction, quoted whole, and marks the disputed entry "disputed by him", naming where. Or it removes the entry, if he asks. It needs only L3's check that the words are his, and no notice.

**L6. What an entry may be cited for** *(gate)*. An entry may be cited, quoted whole with its section, as context or as a reason, such as the reason for an RFD. An RFD that quotes one and that he approves does not make the entry reviewed.

#### Rollout

**L7. The order** *(gate)*. Each step follows the one before:

1. This RFD is accepted by today's two-pull-request route, since L1 does not govern until then.
2. *A session's pull request, his to review:*
   - `AGENTS.md` gains L1 and L3 to L6;
   - the template's comment on `[human_approval]` points to L1;
   - `docs/owner-words-unreviewed.md` is created, with its opening note.
3. *A session's pull request, his to review, last:* `CODEOWNERS` gains `/docs/owner-words-unreviewed.md` without owner. Before asking him, a session that wrote none of it reads GitHub's `codeowners/errors` for the branch and posts the result.

L1 needs no step but the first. Until step 3 merges, every record of his words stays his.

## What this leaves open

- **The tooling,** after the switch (RFD 0014, N7). Once no session can read his credentials, a later `gate` RFD might release named modules, but never any `Cargo.toml`, `build.rs`, `lib.rs` or test.
- **The review alone as his approval,** with the record written before he speaks. RFD 0018 is founding (M1), so this needs a founding RFD superseding it.
- **A CI check that the file is only appended to.** That would be his change to `.github/`.

## Alternatives

- **Releasing `tools/` but a few owned files** (this RFD's first draft). Both reviewers showed that unowned files can switch off owned tests (`autotests = false` in `tools/rfd-check/Cargo.toml`), swap out an owned module (`#[path]` in `lib.rs`), or run code at build time (`build.rs`) without touching `Cargo.lock`. `meta.rs`, `scan.rs`, `base.rs`, `run.rs`, `ratify.rs`, `history.rs`, `doors.rs` and `exposed.rs` each decide the reserve or `doors`. Nothing useful is left to release safely before the switch, and RFD 0020's Q1 goes with it.
- **Moving the owner record itself out of his review,** as the controller first proposed. Y11, Z3 and T5's residual-risk paragraph rest on that record being his. A new file keeps that by path.

## Open questions

**For the project owner.** A bare "approved" answers no question; each stands at its default, never as your ruling. An answer before your approval is written in. After it, a change needs a superseding RFD.

- **O1. The notice (L4). Answered.** Should an entry merge after 24 hours, instead of three days? *Unanswered:* three days, as for a release on `world` (RFD 0007, D20). Your reply, whole: "K, approved. 3 days is fine." (owner record, "Approval of RFD 0021"). L4 keeps three days.
