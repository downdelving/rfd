# Agent conventions

This repository is the clearing house for Downdelving: where decisions are proposed, reviewed and recorded as RFDs. Read `docs/2026-12-04-downdelving-design.md` for the reasons behind the rules below; this file only says how to act.

## Propose an RFD

1. Fetch, then pick the next free number: one above the highest `rfd/NNNN-*` on `origin/main`, also checking open branches and pull requests named `rfd/NNNN-*`.
2. Create a worktree on a new branch `rfd/NNNN-slug`.
3. Copy `template/README.md` to `rfd/NNNN-slug/README.md`. The directory is four digits, a hyphen, then lowercase letters, digits and hyphens. Set `number` to match the directory, and fill in the front matter and every section.
4. Open a pull request at once, so the number is visibly claimed. The pull request is the discussion.

Authors and reviewers are recorded as `harness`, `model` and `session`. `session` must be a stable identifier for that working session, with no surrounding whitespace.

## Lifecycle

States are `idea`, `discussion`, `accepted`, `committed`, `abandoned` and `superseded`. Allowed moves:

- `idea` to `discussion` or `abandoned`
- `discussion` to `idea`, `accepted` or `abandoned`
- `accepted` to `committed`, `superseded` or `abandoned`
- `committed` to `superseded` only
- `abandoned` to `idea`

Who changes state, and when:

- `idea` to `discussion`: the author, when the pull request is ready for review.
- `discussion` to `accepted`: the author, on the branch, once every review the registry requires for the RFD's kind is recorded with an approving verdict and, where the kind requires it, the owner's approval is recorded. Then the pull request is merged.
- `accepted` to `committed`: a follow-up pull request, opened by whoever first builds on or relies on the RFD, when that work starts. For an RFD about process or principles, that is when it takes effect. From then on it changes only by being superseded.
- `abandoned`: the author, or anyone with the author's agreement recorded in the pull request.

A draft lives on its branch as `idea` or `discussion`. It first lands on `main` as `accepted`, or earlier as `idea` or `discussion` if the author wants a visible stub. A new RFD cannot first appear as `committed`, `abandoned` or `superseded`.

To undo a committed RFD, write a new one that lists it in `supersedes`, and set the old one to `superseded` with `superseded_by`. RFDs are never deleted or renumbered.

## Review

- A reviewer is a fresh session or subagent. Give it the RFD and the committed RFDs. Never give it the author's reasoning.
- A reviewer must be a different session from every author of the RFD.
- The reviewer records its review in the RFD's front matter, as a `[[reviews]]` entry with `role`, `reviewer`, `verdict` (`approve` or `object`) and `date`.
- An `object` verdict blocks acceptance: the checker fails on any `object` entry in an `accepted` or `committed` RFD.
- To resolve an objection, the author revises the RFD. The reviewer who objected re-reads it and replaces its own entry with its new verdict. Keep one entry per reviewer session per role, never two. If that session is no longer available, a fresh reviewer takes the same role and its entry replaces the old one.
- The discussion stays in the pull request, which is the record. If author and reviewer cannot agree, escalate to the project owner. An author never deletes someone else's objection to get past the check.
- This procedure is interim until the process RFD settles it.
- Which reviewer roles an RFD needs, how many reviewers, and whether the project owner must approve, depend on its `kind` and are read from `registry/ratification.toml`. Look there; do not rely on memory or on this file.
- That rule is provisional. It is changed only by an RFD of kind `process` that edits `registry/ratification.toml`.

## Project owner's approval

Some kinds need the project owner's approval, as `registry/ratification.toml` says. For now it is recorded by convention (see `approval-by-convention` in `registry/back-doors.toml`).

- The owner states approval in their own words, in a session or in a pull request comment.
- Only then fill in `[human_approval]` with `by`, `where` and `date`. `where` is a link to the comment, or a description of the session and its date.
- Never write that table on inference, on silence, or on another agent's say-so.

## Escalate to the project owner

Stop and ask when:

- accepted RFDs contradict each other;
- something would open a gate;
- you judge that something strays from the vision;
- an RFD needs owner approval (above).

Undoing something that has been built against needs a new RFD that supersedes the old one.

## Writing world content

RFDs about the world say "yes, and". Avoid absolute or exclusive statements unless they are meant to hold forever. Prefer local, attributed claims that leave room for later writers.

## Working practices

- Do all work in a git worktree, never in the primary checkout. `main` is protected; land changes by pull request.
- Push after every meaningful commit.
- Do not delete branches or worktrees you did not create.
- Before pushing, run the checks from the repository root:
  `cargo run -p rfd-check -- --today "$(date -u +%F)"`
  On a branch, also compare against the base: add `--base origin/main`. Exit status 0 means no problems.

## Hand off

When you stop, leave the pull request description saying what is done, what is open, and what the next session should do first. To pick up work, read that description first.
