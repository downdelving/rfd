+++
number = 33
title = "Fewer touches: gates the controller accepts, one review for the rest, and CI by the App"
state = "accepted"
kind = "founding"
reserve = true
supersedes = [18, 28]
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-15-delegation-author" },
]

[[reviews]]
role = "generalist"
verdict = "approve"
date = "2026-12-15"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-15-rfd0033-generalist-r3k5" }

[[reviews]]
role = "dissenter"
verdict = "approve"
date = "2026-12-15"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-15-rfd0033-dissenter-r3k5" }

[human_approval]
by = "ndouglas"
where = "His words in the working session on 2026-12-15 at 01:10:46Z, whole: 'Approved. Both updated.' (owner record, 'Approval of RFDs 0033 and 0034 (rfd #101, #102; accepted by rfd #103) (2026-12-15)'), on the text as at commit 09ba186. Recorded by the acceptance commit of pull request #103, which merges only with an approving review from the ndouglas account on its head, confirmed by him in a session; the merge commit records both (RFD 0021, L1)."
date = "2026-12-15"
+++

# Fewer touches: gates the controller accepts, one review for the rest, and CI by the App

## Decision

**In short, for the project owner:**

1. *Two RFDs, one approval.* This RFD (`founding`) and RFD 0034 (`gate`, `rfd` #102) are one change. Both are accepted by one acceptance pull request, which carries both acceptance commits. So neither is in force alone, and you approve both with one review (RFD 0021 L1).
   - This RFD holds the fixed ground (DG1 to DG6), and changes RFDs 0018 and 0028.
   - RFD 0034 holds the working rules: D1 to D6, R1 to R3 and A1 to A3.
2. *You are involved only when you need to be.* As you asked: "ideally I would only get involved when I actually *need* to be involved". The controller may accept any `gate` RFD that DG2 does not keep yours. That is a plain handover. It includes:
   - **gates that loosen a safeguard.** RFD 0030 is an example: it narrowed what an AI play session may load, Claude Code's builtin plugins and their hooks, which are not observed. RFD 0008's rule that weakening a safeguard needs you is set aside for these, on your answer "Everything but founding";
   - **new tools on a front door,** as in RFDs 0027 and 0032;
   - **new front doors on your machines,** with G2's full evidence, as in RFD 0022;
   - **limits and launch lines,** as in RFD 0031.

   The conditions:
   - both reviewer roles approve, and each states "needs him: no";
   - every evidence step has run, with nothing broken and every weak point stated;
   - the controller never accepts an RFD it wrote or reviewed;
   - its briefs and rulings are posted on the pull request;
   - a fresh session that is not an author checks everything and merges.

   There is no waiting period and nothing you must read. Each acceptance gets one line in the handoff and the daily line. Your "no" at any time stops one that has not merged. One that has merged is reversed by a later RFD.
3. *What stays yours (DG2): the safeguards you named,* "so that I can't be driven into the poorhouse by GitHub Actions, sued into oblivion, use all my token credits, etc.". What stays yours:
   - founding RFDs, back doors among them;
   - anything that leaves the world: outside accounts, network reach, publishing, export;
   - licensing and the contribution terms;
   - real persons' details;
   - impersonating anyone;
   - anything that could expose you publicly, letting outsiders in included;
   - your identity, keys and porter;
   - the files `CODEOWNERS` keeps yours;
   - grant files;
   - the approval and escalation rules;
   - the budget and any spending;
   - anything inside your reserve (RFD 0017 V1), which these RFDs do not change;
   - anything any reviewer marks "needs him".

   **What holds it, honestly.** Only some of this is enforced by a machine.

   | Enforced by GitHub | Enforced on this machine, once F3 (RFD 0034) lands | Honesty only, not enforced |
   |---|---|---|
   | The App's permission ceiling: no workflow edits, checks, statuses, billing or organisation permissions | A Claude Code hook in this project runs `meter.py --check` before every agent or workflow is started, and refuses at the pot (exit 2) | `budget.toml` is your file, and no session may edit it, but none is stopped from doing so |
   | `CODEOWNERS`: `.github/`, grant files and `server`'s `deploy/` need your review | | The daily CI cap: only the `gh-downdelving` wrapper counts it |
   | Public repositories: GitHub's standard runners cost nothing | | A2's forbidden uses of the Actions permission |
   | The Actions spending limit, once you set it (A3) | | Every legal and reserve judgement, which reviewers make |
   | | | That the controller never accepts what it wrote: the merging session reads the controller's transcript to check it |
   | | | Your "no" in a session: the controller must post it on the pull request at once |
   | | | Until RFD 0014's switch, that a review from your account is yours |

   The honesty items are honest, not enforced.
4. *One review for what stays yours (R1).* Your one approving GitHub review on the acceptance commit is your approval. No session words come first, and no confirmation comes afterwards. **The trade:** until RFD 0014's switch, your GitHub login is readable on your machine. So the fact that a review is yours rests on sessions' honesty alone.
5. *The App runs CI (A1 to A3).* The App may start, re-run and cancel workflows. Every run on a cited commit counts, failures included. It cannot edit workflows, delete runs or logs, set checks or statuses, or touch billing.
6. *Cost and saving.*
   - *Once:* your words, one review and a confirmation for the pair (L1); one review of F1; the App settings and the spending limit (A3); one review of F2.
   - *Then,* on the record of 10 to 15 December: 0027, 0031 and 0032 could likely have been accepted without you, saving three acts each.
     - 0030 would likely still have come to you. Its carve-out leaves play sessions' plugins and hooks unobserved, so a reviewer would doubt it under your reserve (RFD 0017 V1.4, V2).
     - 0022 would have come to you. It relied on founding readings (RFD 0026 PL1), and turning its door on took your review of `server`'s deployment files.
     - Every RFD you still keep saves two acts under R1.
7. *Questions:* none left open. Your pick answers O2: yes to tools. Your later words dropped the 48-hour wait, which was O1.

**Kind.** `founding`. It supersedes two founding RFDs, 0018 and 0028 (RFD 0018, proposal 8). RFD 0021 says that the review alone as his approval needs "a founding RFD superseding" 0018. RFD 0028 says its PL1 changes only by "a superseding founding RFD". What only a `gate` RFD may change is in RFD 0034, because RFD 0008's rule for kinds says "No kind outranks another". That covers:

- RFD 0008: its limits, G2 and I17;
- RFD 0017's T2 and T5;
- RFD 0021's E1, E2 and L1;
- RFD 0014's N1 and N5;
- RFD 0022's S3.

**Together only.** One acceptance pull request, from its own branch, merges both RFD branches. It carries an acceptance commit for each, with all six approvals lines: 0033, 0018 and 0028; and 0034, 0008 and 0021. It is accepted under RFD 0021 L1, not R1, because R1 is not in force until it merges. A non-author checks four things before merging:

- the diff moves both RFDs to `accepted`;
- it sets RFDs 0018, 0028, 0008 and 0021 `superseded`;
- it adds every line;
- it has his one review on its head, and his confirmation.

GitHub's merge is atomic. If he vetoes either before it, neither is accepted. Each RFD's own branch carries only its text, so 0018's "One RFD per branch" holds. Acceptance pull requests that move several RFDs are usual: RFD 0018's moved RFD 0002.

**Marking.** `reserve = true`. Every `founding` RFD is marked (RFD 0017 T1). It also changes the approval rule and the escalation list, which are in the guard (V1.6).

**The gates (RFD 0008, I16).** Questions 1 to 5 are no for this pair: it opens nothing itself; it changes who decides. Question 6 is yes, plainly. These pass to the controller's acceptance:

- his approval of each `gate` RFD;
- G2's "until he approves it";
- RFD 0008's third limit for weakening a safeguard.

His session words and confirmation, and N1's "nothing else ... actions in particular", go too. So the pair is escalated and needs his approval.

**Supersedes RFD 0018, narrowly** (the precedent of RFD 0028 for RFD 0026). This RFD incorporates *RFD 0018's text as at commit `c403c6f`, `rfd/0018-autonomy/README.md`*, which is part of this RFD. That text governs as written, its fixed ground, J1 to J3 and his recorded answers included, except in six places:

1. In "The project owner", "Escalated, during and after", after "anything that opens a gate (design section 8; RFD 0008)", add: "except a `gate` RFD that the controller accepts under RFD 0034's D1 to D6. His approval of RFDs 0033 and 0034 answers that escalation, for that class only, and proposal 5's wait does not apply to it."
2. In "Recording approval", after "never on inference, silence or another agent's say-so", add: "On RFD 0034's R1 route, the acceptance commit carries `[human_approval]` before his review. It states only that the pull request merges with his approving review on its head. His approving review is then his approval, in his own act on GitHub."
3. In "After the founding period", after "never for founding, gate or marked RFDs", add: "A `gate` RFD accepted under RFD 0034's D1 to D6 rests on the controller's acceptance and on his approval of RFDs 0033 and 0034, never on his silence."
4. M6 reads: "**M6. Nothing new stands in for him here, but one.** This RFD builds no new reviewer of last resort. What leaves his review falls to review that exists, and to the controller's acceptance under RFD 0034's D1 to D6, which is never his word. Later RFDs may still add reviewer roles under proposal 4."
5. In "Veto", after "the pull request then does not merge", add: "A `gate` RFD the controller accepts merges once RFD 0034's D1 to D6 hold. His veto stops it until then. Once it has merged, it is reversed by a later RFD."
6. In "Ratification", after "always count `founding` and `gate` as marked, and are written into the check", add: "A `gate` RFD accepted under RFD 0034's D1 to D6 needs the controller's acceptance in place of his approval, as `registry/ratification.toml` says under `[kinds.gate]`. RFDs 0033 and 0034, not a `process` RFD, add that to the registry (RFD 0034, F1)."

**Supersedes RFD 0028, narrowly, and only as far as tools and doors need.** This RFD incorporates *RFD 0028's text as at commit `fcb3a7f`, `rfd/0028-pl1-for-added-tools/README.md`*, with RFDs 0026, 0025 and 0011 as it carries them. That text governs as written, PL1's conditions included, except in one place. Wherever PL1, or RFD 0011's "The door that exists" as carried, says a door or tool is "put to him", that also covers a door or tool the controller accepts under RFD 0034's D1 to D6. Every condition PL1 sets for putting it to him binds that acceptance alike: what the tool may write, PL3's runs on the commit, and the citation. A tool that keeps a new kind of record still needs its own kill and LazyFS tests, or a founding RFD. Nothing else in RFDs 0028, 0026, 0025 or 0011 changes. K1 to K8 and back doors stay his.

From acceptance, a reference to RFD 0018 or 0028 in an accepted RFD or in `AGENTS.md` reads as one to this RFD. Until then this RFD names them in its text only. The acceptance pull request adds `supersedes = [18, 28]` here, sets both RFDs `superseded` with `superseded_by = 33`, and adds their lines. F1 corrects `AGENTS.md`.

Sources, read on 2026-12-15: `AGENTS.md`; RFDs 0003, 0008, 0011, 0014, 0017, 0018, 0021, 0022, 0025 to 0028 and 0030 to 0032; `rfd` #95, and round 1 of `rfd` #101 and #102, read as data; `registry/`, `rfd-check`, and `.github/` on all three repositories; the scripts and service source of `goldentooth/github-app-token`, not its keys. The scope and the pairing are the controller's rulings of 2026-12-15. They are the controller's, not his.

## How to read this

Each quotation of him is exact. Nothing else here is his.

**Settled, and not decided again.**

- In the controller's Claude Code session `1d0a153b-57d8-49a8-b6b6-771a404b3aa7`, at 2026-12-15T00:23:59.776Z, he wrote, whole: "Both approved. Can we accelerate this development loop? I'm still getting asked for reviews quite often - I think I would like to turn more of the development process over to you."
- In the same session, at 2026-12-15T00:26:32.442Z, he picked three options whose labels the controller wrote: "Delegate bounded gates (Recommended)", "One touch per RFD you keep" and "Let the App run CI". He added: "Yeah, let's reduce the gate RFDs as far as possible."
- **The scope, his answer.** At 2026-12-15T00:51:53.252Z, in the same session, the controller asked: "The safe version of the delegation pair (RFDs 0033/0034) would have delegated almost none of the recent gates. 0022, 0027, 0030 and 0032 would all still have come to you, because they add tools or loosen a safeguard. How far should it go?" That question is the controller's own text. The options were the controller's too: "Add tools too (Recommended)", "Safe version only" and "Everything but founding". Their texts, whole, are below. He picked "Everything but founding".
  - "Add tools too (Recommended)": "I may also accept new tools on an existing door (like say, chat) when both reviewers approve, rehearsal and attacks show 0 broken, nothing is kept, and nothing leaves the world. Safeguard-loosening gates (like 0030's sandbox carve-out) stay yours. Would have delegated 0027/0031/0032. Reverses your earlier O7 answer, on your word."
  - "Safe version only": "Delegate only gates that weaken no safeguard and add no tool. Little is delegated; the saving is mostly one GitHub review per RFD instead of three acts, plus the App running CI."
  - "Everything but founding": "Also delegate gates that loosen a safeguard (like 0030), with both reviewers approving and your 48 h veto. Biggest saving; it sets aside RFD 0008's rule that weakening a safeguard needs you, so the reviewers will flag it against your reserve."

  The option he picked begins "Also", so it includes what "Add tools too" offered: new tools, which reverse his O7 answer. These RFDs read his pick that way (RFD 0034, O2).
- **The safeguards, his words.** At 2026-12-15T00:54:40.370Z, in the same session, he wrote, whole: "Yeah, ideally I would only get involved when I actually *need* to be involved. Honestly, you can drop the 48-hour thing, I'm not going to wander through and read PRs. I'd just rather you all did whatever you felt made sense, and we retain some safeguards so that I can't be driven into the poorhouse by GitHub Actions, sued into oblivion, use all my token credits, etc."
- "What he meant on RFD 0014's O4", 2026-12-06: "04: Yes, my approval should be needed only for things inside my reserve. And I can approve those on GitHub; having a record there is less ambiguous."
- "Approval of RFD 0008, and two answers", O7: "My word is fine." It is recorded as "each further door or tool takes his recorded word each time".

**What his words do not settle.** They are a go-ahead to draft this scope, not approval of this text. These RFDs read them three ways:

- as his answer to O2: yes to tools and doors;
- as setting aside RFD 0008's third limit for `gate` RFDs;
- as dropping the wait.

That reading is the controller's ruling, and his approval of the pair would settle it. His "etc." is not a list. DG2 makes his three examples concrete, and keeps his reserve (RFD 0017 V1 to V6), which these RFDs do not change. So it is not "everything but founding" to the letter, and anything a reviewer thinks his "etc." covers, it marks "needs him". The option text promised "your 48 h veto". His later words dropped the wait, and his veto stays (DG4).

**Terms.** *The controller* is the project session that coordinates his working session: the session he talks to, recorded by its session id. *A delegated RFD* is a `gate` RFD accepted under RFD 0034's D1 to D6.

## Why

Every `gate` RFD waits for him: his words, one review and a confirmation (RFD 0021 L1). Five did from 10 to 15 December. He has asked to be involved only when he needs to be, with safeguards against cost, legal exposure and his credits.

## Proposal

### The fixed ground

Only these six are fixed. Changing one takes a superseding `founding` RFD, with his approval. RFD 0034's rules apply them, and may only narrow what they allow.

- **DG1. Never his.** The controller's acceptance is never recorded, cited or read as his approval, word, answer or silence. Its record says `by = "controller"`. Only a review or comment from the `ndouglas` account, or his words in a session, is his.
- **DG2. What stays his.** None of these is a delegated RFD, and each needs his approval as before.
  1. *Cost.*
     - Model spend and token credits: no delegated acceptance, and no new work, while `meter.py --check` exits 2 at the pot. Exit 1 is reported in the daily line. Once F3 lands, a hook enforces this before every agent or workflow is started. The acceptance itself rests on the controller and the merging session running the check (RFD 0034 D1.5). `budget.toml` is his: no session edits it.
     - GitHub Actions: any change to spending limits, billing, paid or larger runners, or the App's permissions, and any workflow that would cost money (A2, A3).
     - Any other spending, and any change to the budget (RFD 0017 V1.1).
  2. *Legal and public exposure.*
     - Anything that leaves the world (RFD 0025 K8.4): an outside account, network reach (a listener reachable from another machine included), publishing or export; atproto, the PDS and the domain.
     - Licensing and the contribution terms (RFD 0003; RFD 0008 G5).
     - Any real person's details.
     - Impersonating anyone, him included (RFD 0025 K8.2).
     - Anything that could expose him publicly, letting outsiders in (gate 1) included.
     - Anything touching his employer (RFD 0017 V1.2).
  3. Any `founding` RFD, and any RFD that changes text or a default of a founding RFD. Back doors are founding text (RFD 0011 K1, carried by RFD 0028).
  4. His identity, credentials and keys, and the porter's sign-in, pages and data.
  5. The files `CODEOWNERS` keeps his (RFD 0034, T5), the grant files `roles.toml`, `gates.toml` and `allowlist.toml` among them, and any RFD that grants a role (gate 4).
  6. The approval and escalation rules themselves: RFDs 0033 and 0034, the marking, the escalation list, and any RFD that reduces review, his oversight, a back door's tracking or the escalation list (RFD 0018, proposal 4).
  7. Anything else inside his reserve by effect (RFD 0017 V1), or doubted (V2), which includes making AI more dangerous, deceptive or manipulative (V1.4); and any change to a default that records an answer of his, except O7's for RFD 0034's class.
  8. Any RFD for which a reviewer does not state "needs him: no" on the pull request, in its own words, and any RFD that anyone, a reviewer above all, marks "needs him" before merge.
- **DG3. Doubt goes to him, however split.** Anyone who doubts that DG2 does not apply escalates as today. DG2 is judged by effect, across delegated RFDs taken together, as RFD 0008's G1 and RFD 0017's V1 judge "however split". A blocking point stands until its reviewer resolves it.
- **DG4. His veto stands.** He can veto any RFD at any time (RFD 0018, "Veto"). His "no" stops an unmerged delegated RFD. A merged one is reversed by a later RFD, which may itself be delegated if DG2 allows.
- **DG5. The check first.** No RFD is accepted under D1 to D6 until `rfd-check` enforces D6 on `main` and the registry says so (RFD 0034, F1; RFD 0017 T4).
- **DG6. The App's ceiling.** The App never holds the `workflows`, `checks`, `statuses`, `administration`, `secrets` or `variables` permissions, or any organisation permission, billing included. No session deletes a workflow run or its logs. `.github/` stays his on every repository.

## What this leaves open

- *The switch* (RFD 0014 N7). After it, R1's residual goes.
- *A look back* over delegated RFDs, by a fresh dissenter, is left to a later `process` RFD. Meanwhile each merging session lists the delegated RFDs since the last `gate` RFD he approved (RFD 0034 D3).
- *Narrowing again.* Any later RFD may send more back to him. That widens his oversight, and needs no word of his.

## Alternatives

- **One founding RFD.** The rule for kinds forbids it: see "Kind".
- **The safe version:** only gates that weaken no safeguard (`166bd57`). He picked "Everything but founding".
- **A 48-hour wait before merge** (`4275dfd` onward). He dropped it: "you can drop the 48-hour thing, I'm not going to wander through and read PRs."
- **Everything but founding, to the letter,** with grants, outsiders and the approval rules delegated too. Those are his reserve or the safeguards he named. The controller ruled to keep them.
- **Two acceptance pull requests.** Whichever merged first would supersede RFDs for good, alone.

## Open questions

None. O2 in RFD 0034 is answered by his pick, and O1 (the wait) is withdrawn by his words.
