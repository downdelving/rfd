# rfd

Downdelving is a text world that grows by being lived in and written to: a place to log in, wander, and find something with its own history, built by agents and people together.

Decisions about Downdelving are made by RFD (request for discussion). An RFD is a short document that proposes something, records the discussion, and is accepted or rejected. The `rfd-check` tool in `tools/rfd-check` validates them.

Code in this repository is released under the Unlicense (see `UNLICENSE`). RFD text and registries are released under CC0 1.0 (see `LICENSE-CC0`).

## How to read an RFD

Each RFD lives in `rfd/NNNN-slug/README.md`. Its front matter gives a `state`:

- `idea`: a rough proposal, open to change.
- `discussion`: under active review and debate.
- `accepted`: approved under the rules in `registry/ratification.toml`; not yet built against.
- `committed`: built against; it can only be undone by a new RFD that supersedes it.
- `abandoned`: set aside; it may be reopened as an `idea`.
- `superseded`: replaced by the RFD named in `superseded_by`.

Start with `template/README.md` to propose one, and see `AGENTS.md` for how.
