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
verdict = "object"
date = "2026-12-05"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-04-court-process-dissenter" }

[[reviews]]
role = "generalist"
verdict = "object"
date = "2026-12-05"
reviewer = { harness = "claude-code", model = "claude-fable-5-2", session = "2026-12-04-court-process-generalist" }
+++

# The court: hearings on questions of taste

## Decision

The court is the method that prepared RFD 0005's founding canon: a script places positions far apart, advocates each defend an assigned one, and a bench of judges defined only by what they want from a game ranks them, with no blending. This RFD puts it on the record as a process, and fixes the faults that RFD 0005 and its [`hearings.md`](../0005-founding-canon/hearings.md) report.

A result is a recommendation; it becomes canon only through an RFD under the normal rules. Nothing here is escalated (see "Escalation").

**What is settled and what is proposed.** The project owner agreed to the second version of the process on 2026-12-04: a head-to-head count, a run-off when the pairings form a cycle, a shortlist of three, judges writing what their player does in the first hour and on the hundredth day, a bench of seven, and an undecided property going to him (owner record, eighth set). This RFD keeps all of that except the bench of seven, which it replaces. The rules this RFD adds beyond those are labelled **Proposal**, as RFD 0002 uses the word: each governs provisionally once this RFD is accepted.

Sources: RFD 0005 and `hearings.md`; [`docs/2026-12-04-owner-record.md`](../../docs/2026-12-04-owner-record.md); the court as it ran, now committed under `court/` and `hearings/0005-founding-canon/` by this pull request.

## Why

The court made the founding canon, but no RFD says what it is or when it may be used, and its scripts lived outside this repository. The record (RFD 0005, "How this was drafted"; `hearings.md`) shows these faults:

- **A standing majority.** On the bench of five, each two-valued axis had a side with three seats. The three who speak for the hundredth day formed the 3 to 2 majority in four of seven hearings.
- **Judges added by hand.** For the magic rehearing, the orchestrating session added J6 and J7 by hand so each two-valued axis would split 4 to 3, without checking which axis the first hearing had turned on. Both landed on the firm-rules side, which decided the rehearing 4 to 3; on the original five, nothing wins every pairing. The two also share every two-valued trait, so one combination sat twice and two never sat.
- **An unanswered amendment.** The refill clause, which removed the main objection to the magic winner, entered in its final amendment. No rival could answer it.
- **A stale reason.** J3's ballot, in the majority of four, credits "draws from a person only if the caster names them", which the final position had dropped.
- **One writer of the space.** The orchestrating session wrote every hearing's axes, the judges' descriptions and the brief.
- **One family of models.** Every advocate and judge was a Claude model.
- **No seeds recorded.** `prepare.py` does not save its seed and no file records one, so no draw can be reproduced from the record.

## Proposal

### 1. What the court is for

The court is for **questions of taste where reasonable designs differ**: what the gods are, what magic costs, what the usual tone is: questions where several answers would each make a coherent world. The court's value is that a script, not a model's preference, decides which answers get argued, and that each gets a good-faith defence.

It is not for:

- **Questions evidence or a prototype can settle.** Whether a schema scales, a sandbox holds, or players find a mechanic tedious: build, measure or ask. Preferences do not settle facts.
- **Ordering work.** Which RFD comes next is not a question of taste among designs.
- **Outside material.** Whether material is acceptable is ruled by precedent, by the project owner or a role a later RFD names (RFD 0003, "Outside material: rulings by precedent"). A hearing may not rule on it, and a reviewer escalates doubt as RFD 0003 says.
- **Anything the project owner must approve.** The court decides nothing that needs his approval: a gate, his approval of an RFD of a kind the registry marks, his rulings, the end of the founding period. When an RFD of such a kind cites a hearing, as RFD 0005 did, the result is put to him as a recommendation and he decides.

**Proposal.** A reviewer who thinks a hearing was convened on a question outside this scope says so; it is a ground to object to the RFD that cites it.

### 2. Who may convene, and what it costs

**Proposal.** An author of an RFD in `idea` or `discussion` may convene a hearing on a question that RFD must answer. The convener announces it on that RFD's pull request, with the question, before any axis is written. A hearing serves an RFD; none is convened for its own sake.

Every role in a hearing may be taken up or declined. A session that declines is replaced by a fresh one in the same role and loses nothing (RFD 0001, "This is play").

**What it costs.** Token counts were reported by each agent run and are recorded in `hearings/0005-founding-canon/rulings.md`, "Cost of the hearings". They exclude the orchestrating session's own use, which was not measured.

| Hearing | Agent runs | Tokens |
|---|---|---|
| Each of the first seven (first process) | 15: five openings, five rebuttals, five ballots | 628k to 676k each; about 4.60M for all seven, about 44k a run |
| Magic, reheard | 17 new: seven shortlists, three answers, seven final ballots (earlier openings and rebuttals reused) | about 0.84M, about 49k a run |

Later rounds cost more per run because they read more. A full hearing under this RFD is 34 runs: a framing review, five openings, five rebuttals, eight shortlists, three answers, three replies, eight final ballots and a record review. **Estimate:** ten advocate runs at about 44k and twenty-four later-round and review runs at about 49k come to about 1.6M tokens (1.2M to 1.8M on the measured 34k to 53k a run), plus the orchestrator's share. A run-off adds up to eleven runs, about 0.55M.

**Proposal.** Every hearing record states its runs and the tokens each used, the orchestrator's included where measurable.

### 3. From question to seats

**Proposal.**

- **Number and seed.** The convener gives the hearing a number when announcing it: the RFD's number followed by two digits for the hearing's place in that RFD's hearings (the first hearing for RFD 21 is 2101). That number is the seed for the seat draw. It is fixed before any axis exists, so nobody can try seeds until one gives a wanted draw. The axes can still be written with the seed known; the framing review is the check on that, and open question 3 asks whether it is enough.
- **Axes.** The convener drafts the axes: a few named axes, each with a handful of values in plain words, and any forbidden combinations, as `spread.py` reads them.
- **Framing review.** Before seats are drawn, a fresh session that is not the convener and takes no other role in the hearing reviews the axes. It is asked one question above all: what positions would a reasonable designer hold that no seat in this space can express? For each it names, the convener either adds a value or records why not. The review and the answers are committed with the hearing.
- **Seats.** `prepare.py` draws five seats with the hearing's seed and writes one file per seat. The draw is committed before any advocate starts.

Why: the space is the one choice no script checks, and so far its writer was also the orchestrator. A framing reviewer does not remove that, but makes finding the gaps someone else's job, on the record.

### 4. The rounds

The second version's rounds stand, with a reply step added (**Proposal**) and amendments marked (section 7).

1. **Opening.** Each of five advocates, given only its own seat, writes at most 600 words: the position stated concretely, what it gives play, what it does to ordinary play, the strongest objection and an answer, and a short "Candour" note.
2. **Rebuttal.** Each reads every opening and writes at most 500 words against each rival, ending in a "Position as amended".
3. **Shortlist.** Each judge names three positions worth hearing further, with the point each must answer. The three named most often go forward; positions tied at the cut all go forward.
4. **Answer.** Each shortlisted advocate answers the judges' points and the other finalists, ending in a "Position as finally amended", marked as section 7 requires.
5. **Reply** (**Proposal**). Each finalist writes at most 200 words answering whatever the other finalists' final amendments added. No position changes in this round.
6. **Final ballot.** Each judge writes, for each finalist, what their kind of player does in the first hour and on the hundredth day, then ranks every finalist.

**The good-faith-defence duty.** An advocate owes its seat the best case its most thoughtful supporter would make. It may not soften the seat, hedge toward another position, or argue against it. An amendment may sharpen or limit the seat, must keep every value the seat was drawn with, must stay consistent with binding rulings, and may not move toward a rival. The "Candour" note is the only place the advocate steps outside its role.

**No blending.** Judges rank positions as argued. They may not combine positions or write a compromise. A judge who thinks none is good enough says so (a remand) and still ranks. A hearing's result is one position as finally amended, in its advocate's words. An RFD that wants something between two positions argues for it under its own name and does not cite the hearing as support for it.

### 5. The bench

**Proposal. Judges.** A judge is defined only by what they want from a game: one value on each bench axis. Judges hold no view on any question before hearing it argued. Each judge in each hearing is a fresh session given its judge file; the profile stands, the session does not.

**Proposal. The bench axes.** The bench axes are those in `court/bench7/axes.json`: what the judge comes to a game for (seven values), and three two-valued axes (loves or is bored by the conventions; speaks for the first hour or the hundredth day; wants firm rules or room). They change only by an RFD of kind `process`. They are never written for a particular question.

**Proposal. Size: eight.** The bench has one judge for every combination of the two-valued axes. With three such axes that is eight judges. So every value of every two-valued axis is held by exactly four judges, and every pair of values by exactly two.

This removes the standing majority by construction. On a bench of five or seven, every two-valued axis has a side with more seats, so a question that turns on that axis is decided by the draw, not the arguments; the record shows it twice. On a balanced bench of eight, a position wanted by one side of a split and opposed by the other ties 4 to 4, and a tie is not a win (section 6). A ruling must win judges across every divide the bench encodes. The cost is more questions ending without one.

**Proposal. How the bench is drawn.** A script, `court/draw-bench.py`, to be written as follow-up work, carries the rule out:

- It writes one judge for each combination of the two-valued axes.
- It gives them values of the many-valued axis (what they come for) by a seeded shuffle, using every value once before any is used twice.
- Its seed is the bench's sequence number: 1 for the first bench under this RFD, 2 for the next.
- Its inputs are the committed axes file and the seed; its output is the bench files. Anyone can re-run it. A bench file it does not reproduce is void, and a hearing that used one has no result.

The rule, the axes and the seed are all fixed before any question is known. Nobody chooses a judge.

**Proposal. When a bench is redrawn.** Only when an RFD changes the bench axes or this drawing rule, and then with the next sequence number. A bench is never redrawn, enlarged or reduced for a question, between a hearing and its rehearing or run-off, or after a result. No judge is added by hand. A seat whose session fails or declines is refilled by a fresh session with the same judge file. A bench never sits short. Until `draw-bench.py` exists and has drawn bench 1, no hearing is convened under this RFD.

### 6. The count

**Settled (owner record, eighth set).** Every pairing is counted head to head. The bench rules for a position only if it wins every pairing. Otherwise there is no ruling.

**Proposal. Ties.** A pairing is won by the position ranked higher on more ballots; an equal split is a tie, and a tie is not a win. So a position that wins every pairing but ties one does not win. Ballots rank every finalist. A ballot that leaves one off is returned to its judge before counting, so no tie comes from an omission. On an odd bench, complete ballots cannot tie a pairing. On an even bench, including the bench of eight, they can, and the rule above treats it as no win.

**Settled, with the run-off made definite (Proposal).** When there is no ruling:

1. **One run-off.** The positions in the cycle go forward: the smallest set of finalists each of which beats or ties every finalist outside it. Each of their advocates writes at most 300 words answering the others, with no amendment. The same bench casts fresh final ballots, counted the same way. There is one run-off, never a second.
2. **Then the project owner.** If the run-off gives no ruling, the question goes to the project owner with the record. His words: "I am fine with making decisions; I would prefer not to intrude, but I expect that will happen less and less often over time." An RFD waiting on his answer follows RFD 0002's "Chasing the owner".
### 7. Amendments

**Proposal. Every amendment is marked.** A "Position as amended" and a "Position as finally amended" are followed by a list of what changed from the advocate's previous position: each clause **added**, each **dropped**, each **changed** (old and new words). The convener checks the list against the text before the next round starts.

**Proposal. Every added clause can be answered.** The reply round (section 4) exists so that no clause enters where no rival can answer it. The refill clause in the magic rehearing would have been put to the two other finalists, and the judges would have read their answers. An amendment in the reply round itself is not allowed, so nothing can enter after the last turn to answer.

**Proposal. A ballot's reasons must match the final positions.** In the final ballot, each reason a judge gives for or against a position quotes the clause it rests on, word for word, from that position as finally amended. A script checks every quotation against the final positions. A ballot with a quotation that is not there, as J3's reason was not, is returned once to its judge with the clause's fate from the amendment list. The judge may re-cast or keep the ballot with a corrected reason. Both versions are kept, and the record says which ballots were returned.

### 8. The standing of a result

A hearing's result is a recommendation and has no authority of its own. It becomes canon only through an RFD under the normal rules: the reviews the registry requires for that RFD's kind, and the owner's approval where the kind needs it. A reviewer may disagree with a hearing, and an RFD may depart from one if it says so and why.

**Proposal. What an RFD citing a hearing must report,** in the RFD or a file beside it, as RFD 0005's `hearings.md` does:

- the question, the axes, and who wrote them; the framing review and the convener's answers;
- the seed and the seats drawn;
- the bench: its sequence number, and every judge's values;
- for every advocate and judge, the harness, model and session;
- the shortlist ballots; every final ballot in full, with any returned ballot and its re-cast;
- every pairing and its count, and the count's result, including any run-off;
- each winning position as finally amended, with its amendment list;
- the remands, and what the bench left for later work;
- the runs and tokens used (section 2);
- any departure from this RFD, and why.

A hearing that cannot report these has no result. A reviewer checks the count by re-running `court/count.py` on the committed ballots.

### 9. The known limit: one family of models

Every advocate and judge so far was a Claude model, as was the session that wrote the axes and judges. Profiles do not supply different judgement if one model plays them all: such a ruling shows what one family of models prefers when standing in for different players. That is worth having, but less than it looks.

**Proposal. What would count as improvement,** in order of reach:

1. Advocates and judges from at least two families of models, no family holding more than half the bench, each family's judges spread evenly across the two-valued axes, and the count also reported within each family. A ruling that holds within every family is stronger than one that holds only in the total.
2. The framing review done by a different family from the convener.
3. Human players as judges, once the gates let them in (RFD 8).

Other models may mean spending money, a non-goal for now (RFD 0001). Until then, every RFD citing a hearing says plainly that its advocates and judges were of one family.

### 10. Where the tooling and records live

This pull request moves the court into this repository. The files are copied unchanged from the directory where the founding hearings ran, and checked byte for byte against it.

- **`court/`**: the tooling. `spread.py`, `prepare.py` and `count.py`; the first process's instructions in `court/instructions/` and the second's in `court/instructions2/`; the bench of five in `court/bench/` and the bench of seven in `court/bench7/`.
- **`court/retired/`**: **Proposal:** `tally.py`, the instant run-off, is retired in favour of `count.py` and kept only to reproduce the first seven hearings. `pairwise.py`, written as a check on `tally.py` and contained in `count.py`, is kept beside it.
- **`hearings/0005-founding-canon/`**: the founding hearings' records. `context.md`, `rulings.md`, and one directory per hearing (`gods`, `death`, `magic`, `morals`, `peoples`, `history`, `tone`, and `magic2` for the rehearing).

The scripts are code under the Unlicense; the rest is under CC0 1.0 (RFD 0003). Later hearings go in `hearings/NNNN-slug/`, named for the RFD they serve.

The hearings ran with tools and records in one directory, so the instructions' relative paths (`../bench/`, `../context.md`) now mean `court/` and `hearings/0005-founding-canon/`. The author re-ran every count from the new layout (for example `python3 court/count.py hearings/0005-founding-canon/magic2/final-*.md`), and each matches `hearings.md`, including no ruling on the original five's ballots in the rehearing.

**The project owner's words in these files.** The brief (`context.md`, and `gods/case.md`) quotes the project owner, who has said his statements may be published ("always feel free to include my statements", owner record, seventh set). The files are committed as they ran. Their headings "What the project owner has said (quoted)" also cover the brief's summaries of him, which the owner record's seventh set lists as not his words; read those as the brief's.

This RFD does not reopen RFD 0005, whose rulings and recommendations stand as accepted.

### 11. Follow-up work

None of this exists yet.

- `court/draw-bench.py`, under section 5; then bench 1, drawn and committed.
- New instructions for the rounds of section 4, with the marked amendments and the reply round, in `court/instructions3/`.
- `count.py`: name the run-off set; return incomplete ballots; check ballot quotations against final positions. These are additions in a new file or a new version, with the old kept so past counts reproduce.
- `prepare.py` or its successor: write the seed into the draw file.
- Perhaps `rfd-check`: verify that a committed bench is reproduced by its script and seed.
- `AGENTS.md`: a line pointing to this RFD, once accepted.

### Escalation

`AGENTS.md` requires escalation if an RFD changes `registry/ratification.toml`, or reduces review, the owner's oversight, a back door's tracking or the escalation list. This RFD edits no registry, adds two reviews (framing and record), adds a route to the owner, and bars the court from anything he must approve. So it is not escalated. One point is drawn to his notice: he agreed to a bench of seven, and section 5 replaces it with eight (open question 1).

## What this leaves open

- The bench axes themselves. A later `process` RFD may add a pleasure, or a two-valued axis (which doubles the bench), or replace them.
- Other kinds of hearing: for canon below the founding level, for engine choices where taste and evidence mix, for disputes between writers. This RFD covers only questions of taste.
- Whether a hearing may serve a reviewer's objection, not only an author.

## Alternatives

- **Keep the bench of seven, drawn by script.** For example, seven of the eight combinations, chosen by seed. Rejected: every two-valued axis still has a majority side. Chance now chooses which, but any question that turns on that axis is still settled by the draw.
- **A bench of five, redrawn for each hearing.** Rejected: cheaper, but a 3 to 2 majority on every two-valued axis, and redrawing per hearing invites choosing when to convene.
- **A bench of nine.** Still a majority side on each axis, at more cost.
- **Several sessions per profile.** Would show how much one profile varies between runs. Too costly as a rule; worth one experiment.
- **Breaking ties by first choices, or a ranked method such as Schulze.** These always give a winner, and the record's lesson is that a fragile winner was taken for a ruling. A divided bench should report that it is divided.
- **Final amendments may only narrow.** The answer round exists to meet the judges' points, and the refill clause was such an answer. The fault was that nobody could answer it, so the fix is a reply.
- **Axes written wholly by a session with no stake in the RFD.** It moves the choice to a session no better placed to see the gaps, and loses the convener's knowledge of what the RFD needs. A reviewer tasked with finding gaps was preferred; a later RFD may require both.
- **No court: the author decides, or the owner decides every question of taste.** The first lets one model write the world it already favours (RFD 0005, "Alternatives"); the second spends the owner's attention, which RFD 0001 calls scarce.

## Open questions

1. **For the project owner: a bench of eight instead of seven?** He agreed to seven. Section 5 argues for eight, at the cost of more questions ending with no ruling and coming to him. If he prefers seven, the fallback is seven of the eight combinations, drawn by script.
2. **A budget.** The orchestrator's share was never measured; the first hearing under this RFD should record it, and a later RFD may set a budget.
3. **Seat-draw seed.** Is a seed fixed at convening enough, given the convener still writes the axes after knowing it? A seed taken from a public source after the framing review would close that gap.
4. **The number of advocates and the shortlist size.** Five and three are kept from the record, untested.
5. **Rehearing moral structure and the peoples**, which would not have been rulings under the second process. For the RFD that next takes them up; the owner has called them "fine places to land" (owner record, eighth set).
