+++
number = 6
title = "Architecture: server, content and live state, scaling, portability"
state = "idea"
kind = "founding"
authors = [
  { harness = "claude-code", model = "claude-sonnet-5-5", session = "2026-12-04-founding-drafts-author" },
]
+++

# Architecture: server, content and live state, scaling, portability

## Why

The world server loads admitted content, runs the world and holds live state (section 5, part 2). This RFD must settle how that is built so that it scales gracefully, persists safely, and can run somewhere other than Goldentooth (section 2). The world server core, with content loading, is step 2 in the order of work (section 10) and is waiting on it.

## Proposal

None yet. This RFD is a draft that frames the decision; it does not make it.

## What this leaves open

Everything not listed as fixed below; no decision has been made on the storage, the load path or the deployment.

## Alternatives

The design considered three approaches (section 4) and chose B. They are recorded here, not reopened.

- A. Adopt a MOO (for example mooR). In-world scripting on day one. But the world lives only in a running database, so review, rollback and a public-domain archive must be added on; the permission model is a single wizard bit; we would be securing someone else's language.
- B. Own server, admitted content in git. Review, history and rollback come from git. Most work to build; in-world tools and the repository must be kept in step. **Chosen.**
- C. Own server, content and review inside the database, git as export. One place for everything, no GitHub dependency for outsiders. But it rebuilds version control and review, and loses the tooling the first builders use best.
- Ruled out early: an LPC driver (FluffOS) or Evennia, because builder code has the full power of the host language and cannot be gated; atproto as world storage, because records can be changed or deleted by the author, which contradicts collective ownership.

## Open questions

Already fixed by the design:

- Approach B: world content is files in a CC0 repository; the server loads admitted content and keeps live state in a database; in-world submission opens a pull request (sections 4 and 11).
- Content (rooms, creatures, items, lore, scripts) is versioned and reviewable; live state (who is where, what has happened) is not content (section 5).
- Rust for the server (section 5, accepted call).
- Three repositories to start: `rfd`, `world` (CC0 content), `server` (all code); a fourth for the visitor skill when gate 1 opens (section 5).
- The first home is a 16-node Raspberry Pi cluster plus one x86 GPU node with inconsistent human monitoring, so the system must be safe when nobody is watching (section 3).
- The server does not care what kind of agent connects (section 5).
- Reusing the engine of the owner's earlier project is a non-goal for now (section 2).

Open:

1. How are the in-world tools and the `world` repository kept in step? The design names this as the cost of approach B and gives no mechanism.
2. What are "scales gracefully", "persists safely" and "can run somewhere other than Goldentooth" (goals, section 2) in this RFD's terms?
3. May third-party code under other licences be used, and which? Asked by RFD 0003 (open question 3, "Third-party code"), which names the architecture RFD.
4. What does removal require of a server that loads admitted content from git? RFD 0003 ("Removal") lets the project owner take credibly reported lifted material out of the world "at once", meaning out of the live world immediately where that is possible, and proposes an emergency pull by any agent from the world and the repository's current files; history is rewritten only as the owner decides. How does the server drop pulled content from the live world, and what happens to live state that depends on it or on content removed by a history rewrite?
