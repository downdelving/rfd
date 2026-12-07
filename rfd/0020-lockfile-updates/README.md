+++
number = 20
title = "Lockfile-only dependency updates"
state = "discussion"
kind = "gate"
reserve = true
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-07-lockfile-author" },
]
+++

# Lockfile-only dependency updates

## Decision

**In short, for the project owner:**

1. An update on `server` that only raises versions already in `Cargo.lock` stops needing your review. A fresh session reviews it, a different session merges it, and `deny` must pass.
2. Adding, removing or replacing a crate stays yours. So does a bump that brings in a new transitive package, and so does every `Cargo.toml`.
3. A new required CI job, `lockfile`, holds the line. Until you have added it and made it required on `main`, nothing leaves your review. `Cargo.lock` leaves `CODEOWNERS` last, by a pull request you review.
4. No bot opens these pull requests. Project sessions do.
5. The `rfd` repository's own `Cargo.lock` stays yours unless you answer Q1.

**Kind.** `gate`. It replaces part of RFD 0017's T6, a *(gate)* default: "the root Cargo files ... stay his", as it applies to `server`'s `Cargo.lock`. It names T6 here, as RFD 0008's rule for kinds asks. RFD 0008's I16, question 6, is yes, since a safeguard, his review, is narrowed. Questions 1 to 5 are no: nobody new writes to a repository (S5), and nothing new runs in the world. So the "yes to 6 only" path applies: escalated, with his approval, and no G2 exercise, adversarial review or way back, since no fact moves.

**Marking.** `reserve = true`. A `gate` RFD is always marked (RFD 0017, T1), and `rfd-check` rejects `false` on one. It also holds on its own grounds:

- *V1.6, the guard.* It narrows his review's paths. V1.6 and RFD 0018's M4 name T5's paths, which are `rfd`'s, and T6 is not named. Doubt means inside (V2), and narrowing T6 weakens the guard (V5).
- *RFD 0018, proposal 4.* It reduces his oversight.
- *V1.5, licensing.* A new version can change a crate's licence. `deny` holds RFD 0006's P4 on every update (S4).

**What it changes.** T6 on `server`, for `Cargo.lock` only. T6 on `world`, and T5 on `rfd`, are unchanged unless he answers Q1. It also widens his review to every `Cargo.toml` on `server` (S7). No other accepted RFD's text changes, and no gate opens.

Sources: RFDs 0006, 0008, 0013, 0014, 0017 and 0018; the [owner record](../../docs/2026-12-04-owner-record.md); `server`'s `CODEOWNERS`, `deny.toml`, workflows, `main` ruleset and pull requests #10 and #11, read on 2026-12-07.

## How to read this

**Settled** marks his recorded words or an accepted RFD. Each quotation of him is exact. Nothing else here is his, and recommendations are this RFD's.

**Settled, and not decided again.** The owner record, "Advisory updates and his review (2026-12-07)", has his question in the working session on 2026-12-07, whole: "Surely I won't need to approve security advisory updates moving forward, right?" The controller answered that, as the rules stand, he would, and proposed a narrow carve-out. His reply, whole: "Yes, draft it. 11's approved."

**What his words do not settle.** They ask for this draft. They decide nothing in it: not the class, the check, or Q1. "11's approved." covers `server` #11 alone.

## Why

Under RFD 0017's T6, `server`'s root Cargo files are his under code-owner review, `Cargo.lock` included. So every security-advisory update waits for him. An example is `server` #11, which raised `serde_json` from 1.0.154 to 1.0.157 for RUSTSEC-2026-0649 and -0650. `main`'s `deny` job was red for every pull request until it merged. These updates are frequent and mechanical. Adding a crate is not, and it should stay his.

GitHub's code-owner rule goes by path, not by what a change does. So a carve-out needs a check that can tell a version bump from a new dependency, and it must be built before `Cargo.lock` leaves `CODEOWNERS`.

## Proposal

### The fixed ground

Only these five are fixed. Changing one takes a superseding `gate` RFD with his approval.

- **S1. The class.** A **lockfile-only update** is a pull request on `server` that:
  1. changes `Cargo.lock` and no other file;
  2. adds no package and removes none, compared by name and source;
  3. lowers no version;
  4. changes no package's source;
  5. passes every required check, `deny` included.

  A bump that needs a new transitive package is not in the class, and it stays his. Only a pull request in the class leaves his review under this RFD.
- **S2. Adding a crate stays his.** No pull request that adds, removes or replaces a package in `server`'s `Cargo.lock` merges without his code-owner review. Today this holds because `Cargo.lock` is his; after S7, because the check sends any such change through a `Cargo.toml`, which is then his.
- **S3. Nothing leaves before the check is required.** `Cargo.lock` leaves `server`'s `CODEOWNERS` only after these three things:
  1. the `lockfile` job (S6) is merged;
  2. it is required on `main`;
  3. it has been exercised (S7).

  It leaves by a pull request he reviews.
- **S4. Review still happens.** A lockfile-only update is reviewed by a fresh session that is not its author. The reviewer confirms the update is in the class, and a non-author merges it. Until RFD 0014's switch (N7), this holds by honesty (`approval-by-convention`).
- **S5. No automation opens them.** No bot opens, pushes or merges these updates; project sessions do. Dependabot or Renovate would write to the repository through credentials that are not the project's. That would make RFD 0008's fact 1a false. A bot of the project's own, on a timer, would need the App's key or tokens in CI, where RFD 0014's N3 keeps the key with its helper alone. Neither launches a session, so RFD 0013's L4 is not what bars them.

### Defaults

**S6 to S9 are defaults.** They govern provisionally once this RFD is accepted. None is built.

**S6. The check** *(gate)*. A script, `.github/scripts/lockfile_class.py`, with tests beside it, and a workflow, `.github/workflows/lockfile.yml`:

```yaml
name: lockfile
on:
  pull_request:          # no path filter: a required check must always report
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
      - run: >
          python3 -I .github/scripts/lockfile_class.py
          --base "${{ github.event.pull_request.base.sha }}"
          --head "${{ github.event.pull_request.head.sha }}"
```

The script uses Python's standard library only (`tomllib`, `subprocess`). It works on the merge base of the base and head commits. It takes the files changed from the merge base to the head, and reads `Cargo.lock` at both commits with `git show`. Then:

1. If `Cargo.lock` is unchanged, it passes.
2. If any changed path is a `Cargo.toml`, it passes. Every `Cargo.toml` is his (S7), so GitHub already waits for him.
3. Otherwise, if any file besides `Cargo.lock` changed, it fails.
4. Otherwise it compares the two lockfiles. It fails on any of these:
   - `Cargo.lock` is missing at the head;
   - the top-level keys differ from `version` and `package`;
   - `version` changes;
   - the packages, counted by name and source, differ in any count;
   - a package's version is lower;
   - a registry package gains or loses its `checksum`.

   Where a name and source has several versions, they are sorted and paired in order. Versions are compared by SemVer 2.0.0 precedence. Dependency lists are not compared: with the set of packages fixed, an edge can only point at a package already reviewed in.
5. Otherwise it passes.

Every failure names the rule broken and the package. It also says how to route the change to him: change a `Cargo.toml`, usually by raising the requirement of the dependency being bumped. If no requirement fits, a comment in the root `Cargo.toml` naming the update will do.

The job runs the script from the pull request's own tree. Both files are under `/.github/`, which is his, so changing them waits for him. The required check is pinned to GitHub Actions, where the App cannot set statuses (RFD 0014, N1). This is the argument RFD 0017's T5 makes for `rfd-check`.

**S7. Code owners on `server`, and the order** *(gate)*. Replaces T6 on `server` for `Cargo.lock`. Every other T6 path stays his. Steps, each after the one before:

1. *A session's pull request.* It adds the script and its tests. It also changes `/Cargo.toml` in `CODEOWNERS` to an unanchored `Cargo.toml`, so that every crate's manifest is his. This widening needs no one, though `CODEOWNERS` is his to review. Today a crate's `Cargo.toml` is not his. Adding a crate reaches him only because `Cargo.lock` is his, and CI's `--locked` makes the lock change.
2. *His part.* The App cannot change `.github/workflows/`. He adds `lockfile.yml`, as above, to that pull request or his own, and approves it.
3. *His part.* In `server`'s `main` ruleset, he adds `lockfile`, source GitHub Actions, to the required status checks beside `check`, `deny` and `doors`.
4. *Exercise.* A session that wrote none of steps 1 and 2 opens three throwaway pull requests:
   - one adding a package to `Cargo.lock` alone, which must fail;
   - one changing `Cargo.lock` and a source file, which must fail;
   - one bump in the class, which must pass.

   It posts the results on step 1's pull request, then closes all three.
5. *Last.* A pull request removes `/Cargo.lock` from `CODEOWNERS`. It is his to review, since `CODEOWNERS` is his.

Until step 5 merges, `Cargo.lock` stays his, as today.

**S8. The review** *(process)*. The reviewer of a lockfile-only update checks five things:

1. the diff is in S1's class;
2. `deny` passes, with its licence and source checks;
3. `check` passes, which runs `cargo test --locked`;
4. each bump is a patch or minor release of a version already in use, or says why not;
5. RFD 0008's I16 and RFD 0017's V1 are asked of it, as of any pull request.

A reviewer in doubt escalates, and the update waits for him (V2).

**S9. Learning of an advisory** *(process)*. `ci` runs `deny` on every push and pull request. A session that sees `deny` fail on advisories, on its own branch or on `main`, opens a lockfile-only update as a separate pull request first, as #11 was split from #10. No schedule is added, so no timer is involved (RFD 0013, L4).

**Residual risk.** A compromised release of a crate already in use can still arrive in a version bump. `deny` catches published advisories, licence changes and yanked versions. The reviewer reads the bumps, but no one reads the source. That is also true today: his review of #11 did not include reading `serde_json`'s source.

## What this leaves open

- **New transitive packages** in a bump. Allowing them needs a superseding `gate` RFD with his approval (S1).
- **A scheduled `deny` run on `main`**, so that an advisory shows up without a push. It would be his change to `.github/` and launches no session.
- **`world`**, which has no lockfile today. When it gets one, T6 applies to it unchanged.

## Alternatives

- **Requiring his approving review inside the check**: the check would read pull request reviews and pass an out-of-class change only with one from `ndouglas`. That needs a `pull_request_review` trigger and API reads. Owning every `Cargo.toml` gives the same result, with GitHub's own rule doing the work.
- **Allowing new transitive packages.** This is not the default. A new package is new code from a new author, which is what adding a crate means.
- **Dependabot or Renovate.** Ruled out by S5. Allowing either would replace fact 1a, which is a G2 matter.

## Open questions

**For the project owner.** A bare "approved" answers no question; Q1 then stands at its default, never as your ruling. An answer given before your approval is written into this RFD. After your approval, it needs a superseding RFD.

- **Q1. Other lockfiles.** `rfd`'s `Cargo.lock`, which builds `rfd-check`, is yours under RFD 0017's T5. By your U1 answer, "tooling stayed". It is also what `server`'s `doors` job builds. Should lockfile-only updates there leave your review too, with the same check on `rfd`? That narrows T5, which changes RFD 0017 and needs your approval (V5). *Unanswered:* `server` only. `rfd`'s `Cargo.lock` stays yours.
