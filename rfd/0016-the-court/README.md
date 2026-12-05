+++
number = 16
title = "The court: hearings on questions of taste"
state = "discussion"
kind = "process"
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-04-court-process-author" },
]

[[reviews]]
role = "dissenter"
verdict = "approve"
date = "2026-12-05"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-04-court-process-dissenter" }

[[reviews]]
role = "generalist"
verdict = "approve"
date = "2026-12-05"
reviewer = { harness = "claude-code", model = "claude-fable-5-2", session = "2026-12-04-court-process-generalist" }
+++

# The court: hearings on questions of taste

## Decision

The court is the method that prepared RFD 0005's founding canon: a script places positions far apart, advocates each defend an assigned one, and a bench of judges defined only by what they want from a game ranks them, with no blending. This RFD puts it on the record as a process, and fixes the faults that RFD 0005 and its [`hearings.md`](../0005-founding-canon/hearings.md) report.

Convening a hearing is never required. A result is a recommendation; it becomes canon only through an RFD under the normal rules. Nothing here is escalated (see "Escalation").

**What is settled and what is proposed.** The project owner agreed to the second version of the process on 2026-12-04 (owner record, eighth set). Pairings are counted head to head, with a run-off when they form a cycle; a shortlist of three; judges write what their player does in the first hour and on the hundredth day; a bench of seven; and a property still undecided goes to him. This RFD keeps all of these. The rules it adds are labelled **Proposal**, as RFD 0002 uses the word: each governs provisionally once this RFD is accepted.

Sources: RFD 0005 and `hearings.md`; [`docs/2026-12-04-owner-record.md`](../../docs/2026-12-04-owner-record.md); the court as it ran, committed under `court/` and `hearings/0005-founding-canon/` by this pull request.

## Why

The court made the founding canon, but no RFD says what it is or when it may be used, and its scripts lived outside this repository. The record (RFD 0005, "How this was drafted"; `hearings.md`) shows these faults:

- **A standing majority.** On the bench of five, each two-valued axis had a side with three seats. The three who speak for the hundredth day formed the 3 to 2 majority in four of seven hearings.
- **Judges added by hand.** For the magic rehearing, the orchestrating session added J6 and J7 by hand so each two-valued axis would split 4 to 3. Both landed on the firm-rules side, which decided the rehearing 4 to 3; on the original five, nothing wins every pairing. The two share every two-valued trait, so one combination sat twice and two never sat.
- **An unanswered amendment.** The refill clause, which removed the main objection to the magic winner, entered in its final amendment. No rival could answer it.
- **A stale reason.** J3's ballot, in the majority of four, credits "draws from a person only if the caster names them", which the final position had dropped.
- **One writer.** The orchestrating session wrote every hearing's axes, the judges' descriptions and the brief, and the brief put its own summaries of the owner under a heading saying "quoted".
- **No seeds recorded.** `prepare.py` does not save its seed, and no file records one. The generalist reviewer tried seeds 0 to 39 on every recorded seat draw; none reproduces.

## Proposal

### 1. What the court is for

The court is for **questions of taste where reasonable designs differ**, where several answers would each make a coherent world: what the gods are, what magic costs, the usual tone. Its value is that a script, not a model's preference, decides which answers are argued, and each gets a good-faith defence.

It is not for:

- **Questions evidence or a prototype can settle**: build, measure or ask.
- **Ordering work.**
- **Outside material.** Whether material is acceptable is ruled by precedent, by the project owner or a role a later RFD names (RFD 0003, "Outside material: rulings by precedent"). A hearing may not rule on it.
- **Anything the project owner must approve.** The court decides nothing that needs his approval: a gate, his approval of an RFD of a kind the registry marks, his rulings, the end of the founding period. When an RFD of such a kind cites a hearing, as RFD 0005 did, the result is put to him as a recommendation and he decides.

A result is still tested against RFD 0001 by the reviewers of the RFD that cites it. A bench of players' tastes does not speak for the anti-goals.

**Proposal.** A hearing convened outside this scope is a ground to object to the RFD that cites it.

### 2. When to convene, and what it costs

**Proposal. The default route is no hearing.** Convening a hearing is never required. The default route for a question of taste is the ordinary one: the author drafts an answer, and the generalist and dissenter reviews test it. A hearing is for when the author judges a question of taste open enough to be worth the cost below. **Proposal. A trial.** No experiment has yet compared the two routes. The next time an author would convene a hearing, the same question is also taken by the default route, by a different author session, and both results and their costs are reported in that RFD. How the two are compared is open question 1.

**Proposal. Who convenes.** An author of an RFD in `idea` or `discussion` may convene a hearing on a question that RFD must answer, announcing it on that RFD's pull request. Every hearing so announced is reported, under section 8, in the RFD that convened it, whether or not that RFD relies on the result. A further hearing on a question already heard names the earlier hearing and why it is reheard. A reviewer of the RFD may object to that reason. If a rehearing's result differs from the earlier hearing's, the RFD reports both and cites neither as support.

Every role in a hearing may be taken up or declined. A session that declines is replaced by a fresh one in the same role and loses nothing (RFD 0001, "This is play").

**What it costs.** Each agent run reported its token count. The counts are recorded in `hearings/0005-founding-canon/rulings.md`, "Cost of the hearings". They exclude the orchestrating session's own use, which was not measured.

| Hearing | Agent runs | Tokens |
|---|---|---|
| Each of the first seven (first process) | 15: five openings, five rebuttals, five ballots | 628k to 676k each; about 4.60M for all seven, about 44k a run |
| Magic, reheard | 17 new: seven shortlists, three answers, seven final ballots (earlier openings and rebuttals reused) | about 0.84M, about 49k a run |

A full hearing under this RFD is 32 runs: a framing review, five openings, five rebuttals, seven shortlists, three answers, three replies, seven final ballots and a record review. **Estimate:** ten advocate runs at about 44k and twenty-two later-round and review runs at about 49k (later rounds read more) come to about 1.5M tokens (1.1M to 1.7M on the measured 34k to 53k a run), plus the orchestrator's share. A run-off adds up to ten runs, about 0.5M.

**Proposal.** Every hearing record states its runs and the tokens each used, including the orchestrator's where it can be measured.

### 3. The brief, the axes and the draw

**Proposal.**

- **The brief and the axes.** The convener writes both: the brief (the question, the context every participant reads, and earlier results that bind it), and a few named axes with a handful of values each, in the form `spread.py` reads.
- **The owner's words in a brief.** The project owner's words appear in a brief only as quotations taken verbatim from the owner record, with quotation marks. Any paraphrase of him is marked as the writer's own words. An earlier hearing's result is described as what an RFD made of it.
- **Framing review.** A fresh session reads the brief and the axes. It is not the convener and takes no other role in the hearing. It is asked two questions:
  - What positions would a reasonable designer hold that no seat in this space can express?
  - Does the brief attribute to the owner anything not quoted from the owner record?

  The convener answers each point by changing the files or by recording why not. The review and the answers are committed with the hearing.
- **The seed** comes from a public random source that nobody can know while the axes can still change:
  1. When the brief and axes are final, the convener commits them and posts a comment on the pull request giving that commit's hash.
  2. The seed is taken from the first round of the drand `default` chain whose time is at least ten minutes after that comment's GitHub timestamp. The chain hash is `8990e7a9aaed2ffed73dbd7092123d6f289930540d7651336225dc172e51b2ce`, with a period of 30 s and a genesis time of 1595431050. The seed is that round's `randomness`, its first 16 hex digits read as an integer.
  3. Nothing in the brief or axes may change after the comment. A fixing comment is never edited or deleted. The first one posted for a hearing fixes its seed, and any later change to the brief or axes makes a new hearing under section 2, reported with the first. T is the comment's `created_at` as the GitHub API gives it.
- **How a reader verifies the seed.** Take the comment's timestamp T; the round is `ceil((T + 600 - 1595431050) / 30) + 1`. Fetch `https://api.drand.sh/8990e7a9aaed2ffed73dbd7092123d6f289930540d7651336225dc172e51b2ce/public/ROUND` and check its signature against the chain's public key with any drand client. Check that the commit named in the comment holds the axes used, and re-run the draw. Tuning the axes by running `spread.py` on drafts no longer helps: the seed is unknown until they are fixed.
- **Seats and bench.** With that seed, `prepare.py` draws five seats and the bench script draws the bench (section 5). Each draw file records the seed, the drand round and the Python version. Both are committed before any advocate starts.
- **Models.** Every advocate in a hearing runs on the same model, and so does every judge. The record names the models. So the convener cannot give a stronger model to a favoured seat.

### 4. The rounds

The second version's rounds stand, with a reply step added (**Proposal**) and amendments marked (section 7).

1. **Opening.** Each of five advocates, given only its own seat, writes at most 600 words: the position stated concretely, what it gives play, the strongest objection and an answer, and a short "Candour" note.
2. **Rebuttal.** Each advocate reads every opening and writes at most 500 words against each rival, ending in a "Position as amended".
3. **Shortlist.** Each judge names three positions worth hearing further, with the point each must answer. The three named most often go forward. Positions tied at the cut all go forward.
4. **Answer.** Each shortlisted advocate answers the judges' points and the other finalists, ending in a "Position as finally amended", marked as section 7 requires.
5. **Reply** (**Proposal**). Each finalist writes at most 200 words answering whatever the other finalists' final amendments added. No position changes in this round.
6. **Final ballot.** Each judge writes, for each finalist, what their kind of player does in the first hour and on the hundredth day. Then the judge ranks every finalist.

**The good-faith-defence duty.** An advocate owes its seat the best case its most thoughtful supporter would make. It may not soften the seat, hedge toward another position, or argue against it. An amendment may sharpen or limit the seat, must keep every value it was drawn with and stay consistent with binding results, and may not move toward a rival. The "Candour" note is the only place the advocate steps outside its role.

**No blending.** Judges rank positions as argued. They may not combine positions or write a compromise. A judge who thinks no position is good enough says so (a remand) and still ranks. A hearing's result is one position as finally amended, in its advocate's words. An RFD that wants something between two positions argues for it under its own name, and does not cite the hearing as support.

### 5. The bench

**Proposal. Judges.** A judge is defined only by what they want from a game: one value on each bench axis. Judges hold no view on any question before hearing it argued. Each judge is a fresh session given its judge file.

**Proposal. The bench axes** are in `court/bench-axes.json`, added by this pull request. It is `court/bench7/axes.json` with the topic line changed so that it no longer says "of seven"; `bench7/` stays as the historical record. It has four axes: what the judge comes to a game for (seven values), and three two-valued axes (loves or is bored by the conventions; speaks for the first hour or the hundredth day; wants firm rules or room). The values "story" and "mastery" are the ones the orchestrating session added by hand for the rehearing. This RFD's reviews are the first review they have had. The axes change only by an RFD of kind `process`, and are never written for a particular question.

**Proposal. Size: seven, drawn by script for each hearing.** The three two-valued axes make eight combinations. The bench script, `court/draw-bench.py` (follow-up work), uses the hearing's seed (section 3) to omit one combination, seat a judge for each of the other seven, and give them the seven values of the first axis, one each. Its inputs are the committed axes file and the seed. Both draws run `spread.py`, `prepare.py` and `draw-bench.py` as they stand in the commit the fixing comment names, on the recorded Python version, and anyone can re-run them. A bench it does not reproduce is void, and a hearing that used one has no result.

**The imbalance this leaves.** On each two-valued axis the split is 4 to 3. The minority side on every axis is the value held by the omitted combination. Of the twelve pairs of values across two axes, the three pairs drawn from the omitted combination have one judge each; the others have two. So a question that turns on one axis can still be decided 4 to 3 by that axis.

What changes from the record: the seed picks the majority side after the brief and axes are fixed, so nobody chooses it; it differs from hearing to hearing, so no bloc carries across hearings as one did across four founding hearings; and every value of the first axis sits exactly once.

**Proposal. Reporting the imbalance.** Every hearing reports which combination was omitted. If the winner's margin in any pairing follows one two-valued axis exactly, so that every judge on one side ranked one way and every judge on the other side ranked the other, the record says so and names the axis.

**Proposal. When a bench is drawn.** A bench is drawn once per hearing, from that hearing's seed, and stands for the whole hearing, including its run-off. It is never enlarged, reduced or redrawn after the seed. No judge is added by hand. A seat whose session fails or declines is refilled by a fresh session with the same judge file. A bench never sits short. A rehearing is a new hearing, with a new seed and a new bench (section 2). No hearing is convened under this RFD until the tooling in section 11 exists: `draw-bench.py`, the seed-recording `prepare.py`, the new `count.py` with its quotation check, and the new instructions.

### 6. The count

**Settled.** Every pairing is counted head to head (owner record, eighth set). The bench rules for a position only if it wins every pairing; otherwise there is no ruling (`hearings.md`, "The second process"; what the owner was asked was "a run-off when the pairings form a cycle", the same rule on an odd bench).

**Proposal. Ballots and ties.** A pairing is won by the position ranked higher on more ballots. An equal split is a tie, and a tie is not a win. Ballots rank every finalist. A ballot that leaves a finalist off is returned to its judge before any count is made. On a bench of seven with complete ballots, no pairing can tie.

The rule is defined for an even bench as well, should a later RFD set one: a position that wins every pairing but ties one does not win.

**The run-off set** (**Proposal**). The positions that go to a run-off are the smallest set S of finalists such that every position in S beats every finalist outside S. It always exists and is unique. If A ties B and both beat C, it is {A, B}; if all pairings tie, or in a plain cycle, it is all of them; if A beats everyone, it is {A}, which is a ruling.

When there is no ruling:

1. **One run-off** (the owner's run-off, made definite: **Proposal**). Each advocate in the run-off set writes at most 300 words, with no amendment. It answers the reasons given by the judges who ranked it below another member of the set, quoting those reasons. That material is new: those judges' own objections, answered.

   The same seven judge files, each given to a fresh session, then cast new ballots over the set. They read the finalists' positions, the earlier rounds and the run-off answers, but not one another's ballots. The ballots are counted the same way. There is one run-off, never a second.
2. **Then the project owner.** If the run-off gives no ruling, the question goes to the project owner with the record. His words: "I am fine with making decisions; I would prefer not to intrude, but I expect that will happen less and less often over time." An RFD waiting on his answer follows RFD 0002's "Chasing the owner".

### 7. Amendments

**Proposal. Every amendment is marked.** Each "Position as amended" and each "Position as finally amended" is followed by a list of each clause **added**, **dropped** or **changed** (old and new words) since the advocate's previous position. The convener checks the list against the text before the next round starts. Judges read the lists.

**Proposal. Final amendments can be answered.** In the reply round (section 4), the other finalists answer any clause added in a final amendment, and the judges read those answers. No amendment is allowed in the reply round, so nothing enters after the last turn to answer.

A clause added in a rebuttal is read at the shortlist with no answer. Rivals who miss the shortlist never answer it. Every seat runs that risk equally, and this RFD accepts it.

**Proposal. A ballot's reasons must match the final positions.** In the final ballot, each reason a judge gives for or against a position either quotes, word for word, the clause it rests on from that position as finally amended, or begins `absent:` and names what the position lacks. A script checks that every quotation appears in the position it is about. It runs on all ballots as soon as they are in, before any count is made or seen. A ballot with a quotation that is not there is returned once to its judge, saying only that the quotation is not in the final position. J3's reason would have been returned this way. The judge may re-cast the ballot or keep it with a corrected reason. Both versions are kept, and the record says which ballots were returned.

### 8. The record and the standing of a result

A hearing's result is a recommendation with no authority of its own. It becomes canon only through an RFD under the normal rules, with the reviews and, where the kind needs it, the owner's approval that the registry requires. A reviewer may disagree with a hearing, and an RFD may depart from one if it says so and why.

**Proposal. What the RFD that convened a hearing must report,** in the RFD or a file beside it, as RFD 0005's `hearings.md` does:

- the question, brief and axes, who wrote them, and the framing review with its answers;
- the fixing comment, drand round, seed, Python version, seats and bench (omitted combination, every judge's values, any pairing that follows a bench axis exactly);
- every advocate's and judge's harness, model and session;
- all shortlist and final ballots, including returned ballots and re-casts; every pairing and the result, including any run-off;
- each winning position as finally amended, with its amendment list; remands, and what the bench left for later work;
- runs and tokens; any earlier hearing on the question and why it was reheard; any departure from this RFD; the record review.

**Proposal. The record review.** After the final ballots, and after any run-off, a fresh session reviews the record. It is not the convener and has had no other role in the hearing. It checks the record against the list above, verifies the seed and re-runs both draws, re-runs the quotation check and the count, checks every attribution to the owner in the brief against the owner record, and commits its findings in the hearing's directory. A gap in the record can be filled and re-reviewed. A failure of procedure (a draw that does not reproduce, a bench changed by hand, a count that does not match, a brief attributing to the owner words not his) means the hearing has no result.

### 9. The known limit: one family of models

Every advocate and judge so far was a Claude model, as was the session that wrote the axes and judges. Profiles do not supply different judgement if one model plays them all: such a ruling shows what one family of models prefers when standing in for different players. That is worth having, but less than it looks.

**Proposal. What would count as improvement,** in order of reach:

1. Advocates and judges from at least two families of models, no family holding more than half the bench, judges spread across the two-valued axes, advocates assigned to seats by the seed, and the count also reported within each family. This would replace section 3's one-model rule, by a later RFD. A ruling that holds within every family is stronger than one that holds only in the total.
2. The framing review is done by a different family from the convener.
3. Human players sit as judges, once the gates let them in (RFD 8).

Other models may mean spending money, which is a non-goal for now (RFD 0001). Until then, every RFD citing a hearing says plainly that its advocates and judges were of one family.

### 10. Where the tooling and records live

This pull request moves the court into this repository from the directory where the founding hearings ran:

- **`court/`**: the tooling: `spread.py`, `prepare.py`, `count.py`; the two processes' instructions in `instructions/` and `instructions2/`; the benches of five and seven in `bench/` and `bench7/`; and the new `bench-axes.json`.
- **`court/retired/`**: **Proposal:** `tally.py`, the instant run-off, is retired in favour of `count.py`, and kept only to reproduce the first seven hearings. `pairwise.py`, a check on `tally.py` that `count.py` subsumes, is kept beside it.
- **`hearings/0005-founding-canon/`**: the records: `context.md` (the brief), `rulings.md`, and one directory per hearing (`magic2` is the rehearing).

The 222 files were copied unchanged and checked byte for byte against their source. The exception is `rulings.md`, which was copied again after the orchestrating session added "Cost of the hearings" to it. Two files are new: `court/bench-axes.json`, and `hearings/0005-founding-canon/NOTE.md`.

**`NOTE.md` says where the copied files mislead**, without altering them: which sentences under the headings "What the project owner has said (quoted)" in `context.md` and `gods/case.md` are the orchestrating session's summaries, not his words; and that "These bind every later hearing" in `rulings.md` was an instruction to advocates, while RFD 0005 holds three of the seven results as recommendations. The owner has said his statements may be published: "always feel free to include my statements" (owner record, seventh set).

The scripts are code under the Unlicense; the rest is under CC0 1.0 (RFD 0003). Later hearings go in `hearings/NNNN-slug/`, named for the RFD they serve. The author and the generalist reviewer re-ran every count from the new layout; each matches `hearings.md`.

This RFD does not reopen RFD 0005, whose rulings and recommendations stand as accepted.

### 11. Follow-up work

None of this exists yet.

- `court/draw-bench.py`, under section 5.
- New instructions for sections 3, 4 and 7 in `court/instructions3/`, covering the brief, the reply round, marked amendments, `absent:` reasons and the run-off.
- `count.py`, in a new version with the old one kept: name the run-off set; refuse incomplete ballots; check ballot quotations.
- `prepare.py` or its successor: record the seed, drand round and Python version.
- A correction to RFD 0005's `hearings.md`, which says the hearing files are outside this repository (RFD 0002, proposal 7).
- `AGENTS.md`: a line pointing to this RFD, once accepted.

### Escalation

`AGENTS.md` requires escalation if an RFD changes `registry/ratification.toml`, or reduces review, the owner's oversight, a back door's tracking or the escalation list. This RFD edits no registry, adds two reviews (the framing review and the record review), keeps the bench of seven and the route to the owner that he agreed to, and bars the court from anything he must approve. So it is not escalated.

## What this leaves open

- **The bench axes themselves.** A later `process` RFD may add a value or an axis, or replace them.
- **Other kinds of hearing**, such as disputes between writers.
- **Reviewers' objections.** Whether a hearing may serve a reviewer's objection, not only an author.

## Alternatives

- **A balanced bench of eight**, one judge per combination of traits, so that no side of any axis has a majority. This RFD's first draft. A question that turns on one axis ties 4 to 4. The generalist reviewer simulated random three-finalist ballots: one position won every pairing in 55% of counts with eight judges, against 93% with five, 92% with seven and 92% with nine; with eight, 61% of counts had a tied pairing and a two-position run-off tied 27% of the time. Judges who share a trait vote alike, so real rates would probably be worse. Most contested questions would reach the owner, who agreed to seven and would "prefer not to intrude"; RFD 0001 says questions to him should decrease.
- **A standing bench drawn once.** One majority side on every axis for every hearing: the founding fault.
- **A seed fixed at convening.** It can be precomputed and the axes tuned to it.
- **Several sessions per profile.** Would show run-to-run variance; too costly as a rule.
- **Breaking cycles by first choices, or by Schulze.** Always a winner, and a fragile winner taken for a ruling is the record's lesson.
- **A run-off winner may reverse no pairing it lost.** In a cycle every member lost one, so no run-off could succeed.
- **Final amendments may only narrow.** The refill clause answered the judges' points; the fault was that no rival could answer it.
- **Axes and brief written by a session with no stake in the RFD.** No better placed to see the gaps, and loses the convener's knowledge of what the RFD needs.
- **No court.** The author's draft is now the default (section 2); the owner deciding every question of taste spends attention RFD 0001 calls scarce.

## Open questions

1. **Judging the trial** (section 2): whether the two results are compared blind, by whom, and whether the owner wants to.
2. **A budget.** The orchestrator's share was never measured. The first hearing under this RFD should record it, and a later RFD may set a budget.
3. **The number of advocates and the shortlist size.** Five and three are kept from the record, untested.
4. **Rehearing moral structure and the peoples**, which would not have been rulings under the second process. This is for the RFD that next takes them up. The owner has called them "fine places to land" (owner record, eighth set).
