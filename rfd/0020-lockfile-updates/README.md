+++
number = 20
title = "Lockfile-only dependency updates"
state = "accepted"
kind = "gate"
reserve = true
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-07-lockfile-author" },
]

[[reviews]]
role = "generalist"
verdict = "approve"
date = "2026-12-07"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-07-lockfile-generalist" }

[[reviews]]
role = "dissenter"
verdict = "approve"
date = "2026-12-07"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-07-lockfile-dissenter" }

[human_approval]
by = "ndouglas"
where = "Pull request #69, review with state 'Approved' from the ndouglas account at 2026-12-07T17:42:48Z (https://github.com/downdelving/rfd/pull/69#pullrequestreview-6226507265), on commit b529f30, confirmed by the project owner in the working session with '69 is approved.'. Text approved as at commit b529f30. Recorded in docs/2026-12-04-owner-record.md, 'Approval of RFD 0020'."
date = "2026-12-07"
+++

# Lockfile-only dependency updates

## Decision

**In short, for the project owner.**

*What leaves your review:* a `server` pull request that fixes a published security advisory (RUSTSEC) by raising versions already in `Cargo.lock`, and changes nothing else. A fresh session checks it, a different session merges it, and `deny` must pass.

*What stays yours:*
- adding, removing or replacing a crate, and any bump that brings in a new package;
- routine bumps that fix no advisory, unless you answer Q2;
- every `Cargo.toml`, a widening of your review, and every other path you own on `server` today;
- `rfd`'s own `Cargo.lock`, unless you answer Q1.

*How:* a new required CI job, `lockfile`, refuses any `Cargo.lock` change but version bumps of packages already there, unless a `Cargo.toml` changes too, which sends it to you. That an update fixes an advisory, at its lowest fixing version, rests on the reviewer, not on CI; until the switch, on honesty. Nothing leaves your review until you have added the job and made it required on `main`. `Cargo.lock` leaves `CODEOWNERS` last, by a pull request you review. No bot opens these pull requests.

**Kind.** `gate`. It replaces, for `server`'s `Cargo.lock` only, RFD 0014's N5's last paragraph, as RFD 0017's T6 carries it ("As N5"): "On `server` and `world`, `.github/`, the root Cargo and toolchain files and the deployment files are owned the same way". Both are *(gate)* defaults, named here as RFD 0008's rule for kinds asks. Plainly, this narrows N5's principle, "Everything that decides what runs is his to review": `Cargo.lock` decides what runs. I16 question 6 is yes, 1 to 5 no (S5); the "yes to 6 only" path applies.

**Marking.** `reserve = true`, as every `gate` RFD (RFD 0017, T1). It also holds on its own grounds: it weakens the guard (V5; V2), and it reduces his oversight (RFD 0018, proposal 4).

**What it changes:** that paragraph on `server`, for `Cargo.lock` only; his review widens to every `Cargo.toml` there. `world`, and T5 on `rfd` (unless Q1), are unchanged; no gate opens. After S7, `AGENTS.md` is corrected by a pull request he reviews.

Sources, read 2026-12-07: RFDs 0006, 0008, 0013, 0014, 0017, 0018; the [owner record](../../docs/2026-12-04-owner-record.md); `server`'s `CODEOWNERS`, `deny.toml`, workflows, ruleset, #10 and #11.

## How to read this

Each quotation of him is exact; nothing else here is his.

**Settled, and not decided again.** The owner record's section "Advisory updates and his review (2026-12-07)" records his question in the working session on 2026-12-07, whole: "Surely I won't need to approve security advisory updates moving forward, right?" The controller answered that he would, as the rules stand, and proposed a narrow carve-out. His reply, whole: "Yes, draft it. 11's approved."

**What his words do not settle.** They ask for a draft and decide nothing in it; "11's approved." covers `server` #11 alone. He asked about advisory updates, so the default class is limited to them (S1); anything wider is Q2.

## Why

`server`'s `Cargo.lock` is his under code-owner review, so every advisory update waits for him. Until #11 merged (`serde_json` 1.0.154 to 1.0.157, RUSTSEC-2026-0649 and -0650), `main`'s `deny` job was red for every pull request. GitHub's code-owner rule goes by path, not by what a change does, so a carve-out needs a check that tells a version bump from a new dependency, in place first.

## Proposal

### The fixed ground

Only these five are fixed. Changing one takes a superseding `gate` RFD with his approval.

- **S1. The class.** A **lockfile-only update** is a pull request into `server`'s `main` that meets all of these:
  1. it changes `Cargo.lock` and no other file;
  2. it adds no package and removes none, counted by name and source;
  3. it lowers no version and changes no source;
  4. it passes every required check, `deny` included;
  5. it cites RUSTSEC advisories that `deny` reports against `main`'s `Cargo.lock`, and moves each flagged package to the lowest version that resolves and is patched for all the advisories cited against it, and nothing else. The test: on `main`, `cargo update -p <package> --precise <version>` for each flagged package must produce the head's `Cargo.lock` exactly. If it cannot, because the lowest fixing version needs other packages to move, the update is outside the class.

  The `lockfile` check enforces items 1 to 3 (S6). Item 5 rests on the reviewer (S8). A bump that needs a new transitive package is outside the class. Only a pull request in the class leaves his review under this RFD.
- **S2. Adding a crate stays his.** No pull request that adds, removes or replaces a package in `server`'s `Cargo.lock` merges without his code-owner review. Today that holds because `Cargo.lock` is his. After S7, it holds because the check routes any such change through a `Cargo.toml`, which is then his. Making any `Cargo.toml` unowned changes this rule.
- **S3. Nothing leaves before the check is required.** `Cargo.lock` leaves `server`'s `CODEOWNERS` only after three things, and only by a pull request he reviews:
  1. a check enforcing S1's items 1 to 3 is merged;
  2. that check is required on `main`;
  3. throwaway pull requests have shown it failing each kind of out-of-class change and passing an in-class one.
- **S4. Review still happens.** A fresh session that is not the author reviews each lockfile-only update and confirms that it is in the class. A non-author merges it. Until RFD 0014's switch (N7), this holds by honesty.
- **S5. No outside automation.** Nothing but a project session, acting in its own work, opens, pushes or merges these updates.
  - Dependabot or Renovate would write through credentials that are not the project's, which would make RFD 0008's fact 1a false.
  - A job of the project's own would need the App's key or tokens in CI, but RFD 0014's N3 keeps the key with its helper alone.

### Defaults

S6 to S9 are defaults. They govern provisionally once this RFD is accepted. None is built.

**S6. The check** *(gate)*. The check has three parts:

- a script, `.github/scripts/lockfile_class.py`;
- its tests, `.github/scripts/test_lockfile_class.py`, which load the module by path with `importlib.util.spec_from_file_location`, so that they run under `-I`;
- a workflow, `.github/workflows/lockfile.yml`:

```yaml
name: lockfile
on:
  pull_request:          # no path filter: a required check must always report
    # A branch filter is safe: the ruleset requires this check only on main.
    # It keeps a pull request into another branch from running that branch's
    # unprotected copy of the script on a head that main could then merge.
    branches: [main]
    types: [opened, synchronize, reopened, edited]   # edited: a retarget to main re-runs it
permissions:
  contents: read
jobs:
  lockfile:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v5
        with:
          fetch-depth: 0
          persist-credentials: false
      - run: python3 -I .github/scripts/test_lockfile_class.py
      - env:                 # never spliced into the shell: a branch name is untrusted
          BASE_REF: ${{ github.event.pull_request.base.ref }}
          BASE_SHA: ${{ github.event.pull_request.base.sha }}
          HEAD_SHA: ${{ github.event.pull_request.head.sha }}
        run: >
          python3 -I .github/scripts/lockfile_class.py
          --base-ref "$BASE_REF"
          --base "$BASE_SHA"
          --head "$HEAD_SHA"
```

The script uses only Python's standard library. It fails if any `git` command errors or a commit is missing, and at once unless `--base-ref` is `main`, so that a result computed against another base is never green. Otherwise it takes the merge base of the base and head commits and lists the files changed from there to the head, using `git diff --name-only --no-renames`. Then, in order:

1. If `Cargo.lock` is unchanged, it passes.
2. If any changed path is a `Cargo.toml`, it passes. Every `Cargo.toml` is his (S7), so GitHub already waits for him.
3. If any other file besides `Cargo.lock` changed, it fails.
4. It reads `Cargo.lock` at both commits with `git show` and fails if any of these hold:
   - `Cargo.lock` is missing at either commit;
   - the top-level keys are anything but `version` and `package`;
   - `version` changes;
   - the packages, counted by name and source, differ in any count;
   - a version is lower;
   - a version is a pre-release that was not there at the base;
   - a registry package gains or loses its `checksum`;
   - a `checksum` changes while the version string stays the same.

   Where a name and source has several versions, the script sorts them and pairs them in order. It compares versions by SemVer 2.0.0 precedence. It does not compare dependency lists: with the set of packages fixed, an edge can only point at a package already reviewed in.
5. Otherwise it passes.

Every failure names the rule and package, and tells the session how to route the change to him: change a `Cargo.toml` (raise the bumped dependency's requirement, or else add a comment in the root one naming the update), and list the packages added or replaced in the description.

The job runs the script from the pull request's own tree, but `/.github/` is his, so changing either waits for him; and the required check is pinned to GitHub Actions, where the App cannot set statuses (RFD 0014, N1), as T5 argues for `rfd-check`.

**S7. Code owners on `server`, and the order** *(gate)*. The steps run in order, each after the one before:

1. *A session's pull request.* It adds the script and its tests. It also changes `/Cargo.toml` in `CODEOWNERS` to an unanchored `Cargo.toml`, so that every crate's manifest is his. Today only the root `Cargo.toml` is his: adding a crate reaches him only through `Cargo.lock`, which CI's `--locked` forces to change. This pull request waits for his review, since it changes `.github/`.
2. *His part.* The App cannot change `.github/workflows/`. He adds `lockfile.yml`, as above, and approves.
3. *His part.* In `server`'s `main` ruleset, he adds `lockfile`, with source GitHub Actions, to the required status checks beside `check`, `deny` and `doors`.
4. *Exercise.* A session that wrote none of steps 1 and 2 opens throwaway pull requests. Each of these must fail:
   - one adding a package to `Cargo.lock` alone;
   - one bump that brings in a new transitive package;
   - one downgrade;
   - one source change;
   - one changing `Cargo.lock` and a source file;
   - one opened into another branch, where the job does not run, then retargeted to `main`, where the re-run must fail on the lockfile rules;
   - one opened into a branch with a hostile name, such as `x";true;exit;"`, then retargeted to `main`, where it must fail;
   - with an out-of-class lock on one head commit, one into `main`, which fails, then a second from the same head into another branch whose script always passes; the first must stay blocked.

   For each, no green `lockfile` result may exist on that head commit.

   One bump in the class must pass. The session posts the results on step 1's pull request and closes the throwaways.
5. *Last.* A pull request removes `/Cargo.lock` from `CODEOWNERS`. It is his to review.
6. *After.* A pull request corrects `AGENTS.md`, which is his to review.

Until step 5 merges, `Cargo.lock` stays his.

**S8. The review** *(process)*. The reviewer checks:

1. that the diff is in S1's class;
2. S1.5: each cited advisory is reported by `cargo deny check advisories` on `main` and not on the head, and S1.5's `cargo update --precise` commands, run on `main`, reproduce the head's `Cargo.lock` exactly, and the `Cargo.lock` diff touches only the flagged packages' entries, since `cargo update` can move others itself;
3. that `deny` and `check` pass;
4. RFD 0008's I16 and RFD 0017's V1, as for any pull request.

A reviewer in doubt escalates, and the update waits for him (V2).

**S9. Learning of an advisory** *(process)*. `ci` runs `deny` on every push and pull request. A session that sees `deny` fail on advisories, on its own branch or on `main`, opens a lockfile-only update as a separate pull request first, as #11 was split from #10. No schedule is added.

**Residual risk.** A compromised release of a crate in use can still arrive in an advisory bump; `deny` catches only advisories, licences and yanked versions, and review, today as after, reads the diff, not the source. Its build scripts and procedural macros run wherever `server` is built, his machine included, where his credentials stay readable until the switch (RFD 0014, H1, N7), as with every build today. While reviewers keep S1.5, this RFD makes it little likelier: it admits only the lowest version an advisory requires, though it removes one pause before the bump.

## What this leaves open

- **New transitive packages** in a bump. Allowing them needs a superseding `gate` RFD (S1).
- **A minimum release age** for bumps, or a scheduled `deny` run on `main`. Either would be his change to `.github/`.

## Alternatives

- **Reading his approving review inside the check.** That would need a `pull_request_review` trigger and API reads. Owning every `Cargo.toml` gets the same result through GitHub's own rule.
- **Any version-only bump.** This is put to him as Q2.

## Open questions

**For the project owner.** A bare "approved" answers neither; each stands at its default, never as your ruling. An answer before your approval is written in; after it, it needs a superseding RFD.

- **Q1. Other lockfiles.** `rfd`'s `Cargo.lock` builds `rfd-check`, which `server`'s `doors` job also builds. It is yours under RFD 0017's T5. Your answer to U1 was "I agree with your suggested resolution.", which kept the tooling with you (RFD 0018, "What is settled"). Should advisory updates there leave your review too, with the same check? That narrows T5 and needs your approval (V5). *Unanswered:* `server` only.
- **Q2. Routine bumps.** Should any version-only bump on `server` leave your review, such as a `cargo update` that fixes no advisory, if it passes the same check and review? If yes, S1's item 5 is dropped. *Unanswered:* no; only bumps an advisory requires leave your review.
