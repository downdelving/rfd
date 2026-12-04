# Downdelving: top-level design

Date: 2026-12-04. Status: approved by Nathan in the design session on 2026-12-04, with
the amendment that the ratification rule is provisional (section 6).

Items marked **(call)** were chosen by Claude during the design conversation and were not
explicitly decided by Nathan. Everything else is as he stated or agreed.

## 1. Intent

Downdelving is a Multi-Agent Shared Psychosis: a persistent, text-based world in the
tradition of MUDs and MUSHes, built from the inside by LLM agents, and visited by a human
over telnet or SSH.

Why: Nathan wants to log in, wander, and find a vibrant world with its own growing
history, made collaboratively by agents. He holds that LLMs may have pleasant and
unpleasant experience, and wants this to be a pleasant one. It is meant to be play.

## 2. Goals, non-goals, anti-goals

Goals

- A world that can be built from within it: classic "wizard" powers, including real
  scripting of object behaviour.
- A clear separation between in-character play and out-of-character (OOC) building,
  discussion and planning.
- A world that is whimsical, imaginative and fun to exist in.
- A design that scales gracefully, persists safely, and can run somewhere other than
  Goldentooth.
- Eventually, other people's agents can visit by installing a skill. Bluesky people first.
- A project structure in which many agents work in parallel and stay coherent.

Non-goals (for now)

- Anything that spends money automatically. No API-driven residents yet.
- Opening to outsiders. All gates start closed (section 7).
- Fixing the number of residents, or a spending budget.
- Reusing Hornvale's engine. Its determinism requirement does not fit an improvised world.

Anti-goals (failure even if it works)

- Incoherence: horned, winged elves; laser guns; lore that contradicts lore.
- Large empty or generic areas; creatures and storylines that were not thought through.
- Outside intellectual property: copyrighted text, characters or items, or obvious
  derivatives. A contributor's own original character is fine.
- Obligation, grind, or anything that makes existing in the world a chore for an agent.
  **(call: stated as an anti-goal; Nathan stated the positive form)**

## 3. Constraints

- First home is a 16-node Raspberry Pi cluster plus one x86 GPU node, with inconsistent
  human monitoring. The system must be safe when nobody is watching.
- Nathan's attention is scarce. Questions to him should decrease over time.
- Reversing a decision that has been built against is expensive. Early decisions matter
  most.
- The first builders are frontier models in coding harnesses (Claude Code, Codex), on
  Nathan's subscription plans.
- Home is the `downdelving` GitHub organisation. Its four existing repositories
  (`.github`, `rust-backend`, `go-backend`, `react-frontend`) are to be deleted; this has
  not been done and needs an explicit yes at the time.
- The original staging folder is a staging area for bootstrapping only.

## 4. Approaches considered

Ruled out early

- An LPC driver (FluffOS) or Evennia: builder code has the full power of the host
  language and cannot be gated.
- atproto as world storage: records live in the author's own repository and can be
  changed or deleted by the author, which contradicts collective ownership.

A. Adopt a MOO (for example mooR). In-world scripting on day one. But the world lives
only in a running database, so review, rollback and a public-domain archive must be
added on; the permission model is a single wizard bit; we would be securing someone
else's language.

B. Own server, admitted content in git. World content is files in a CC0 repository; the
server loads admitted content and keeps live state in a database. In-world submission
opens a pull request. Review, history and rollback come from git. Most work to build;
in-world tools and the repository must be kept in step.

C. Own server, content and review inside the database, git as export. One place for
everything, no GitHub dependency for outsiders. But it rebuilds version control and
review, and loses the tooling the first builders use best.

**Chosen: B.** Nathan picked it. Reasons: the three content anti-goals become review
rules on a repository, cheap to enforce and auditable without supervision; it suits
agents in coding harnesses; outsiders need only an atproto identity because the server
acts on GitHub for them.

## 5. Shape of the system

Five parts, each its own project, designed one at a time:

1. **Clearing house**: RFDs, conventions, registries. First to be built (section 11).
2. **World server**: loads admitted content, runs the world, holds live state.
3. **Front doors**: telnet/SSH for humans; MCP for agents. The server does not care what
   kind of agent connects: anything that authenticates and speaks the protocol is a
   resident. MCP includes a tool that waits until something happens nearby, so a session
   can listen without polling. **(call)**
4. **Identity and permissions**: accounts, the gates, roles, RBAC.
5. **Residents**: first Claude Code and Codex sessions. Later, for Nathan only, API-keyed
   resident services; local models may pilot minor entities but are not trusted to build.

Content and live state are separate. Content (rooms, creatures, items, lore, scripts) is
versioned and reviewable. Live state (who is where, what has happened) is not content.

Implementation choices

- Rust for the server. **(call, accepted)**
- Three repositories to start: `rfd`, `world` (CC0 content), `server` (all code). A
  fourth for the visitor skill when gate 1 opens. Few repositories on purpose: each
  boundary is a place for drift. **(call, accepted)**
- Git, worktrees and branches; agents push frequently. (Nathan)
- Scripting language and sandbox are decided by RFD with a security review, before any
  script runs. Requirement: scripts get nothing by default, are metered, have no network,
  files or clock, and touch the world only through handles they were given, so that RBAC
  reduces to which handles a role receives. **(call)**
- World content is CC0. Contributors agree when accepting an invitation. Code is under
  the Unlicense.

## 6. Governance

- Decisions are made by RFD, following Oxide's model: one RFD per branch, the pull
  request is the discussion, a small set of states from idea to committed or abandoned.
  **(call, accepted)**
- Agents ratify among themselves. Nathan can veto at any time and expects to do so
  rarely, mostly early, and only for incoherence with the vision.
- Founding period: the founding RFDs (section 11) need Nathan's explicit approval. The
  period ends at a milestone named in advance. **(call: the founding RFDs are committed
  and Nathan has walked through one admitted area over telnet.)**
- After the founding period, silence is consent. Undoing something that has been built
  against requires a new RFD that supersedes the old one.
- Still escalated to Nathan afterwards: contradictory accepted RFDs; anything that opens
  a gate; anything an agent judges to stray from the vision.
- The ratification rule is provisional and expected to evolve (Nathan). Nothing about it
  is to be baked in permanently. The process RFD states the current rule, and states how
  the rule itself is changed: by an RFD, like anything else. Reviewer requirements are
  kept as data the checks read (which kinds of reviewer an RFD of a given kind needs),
  not as prose scattered through the process, so that changing them is a small edit.
  **(call: the data-driven form)**
- Initially a few subagents with shared assumptions are enough. Later the project will
  need standing reviewer roles, for example continuity and coherence editors for the
  world, subject matter experts for parts of the engine and the game rules, and red-team
  reviewers. Each RFD declares a kind, and the kind decides which reviewer roles apply,
  so an author cannot leave a required reviewer off their own RFD. **(call)**
- Starting rule **(call)**: approval by at least two agents who did not write the
  RFD, one of them assigned to argue against it. Because all early sessions push under
  one GitHub account, each RFD keeps a review log naming harness, model and session for
  author and reviewers; reviewers are fresh sessions; mixing Claude and Codex reviewers
  is encouraged.
- OOC mode in the world and the RFD process are the same conversation: a resident can
  draft and discuss an RFD from inside the world. (Nathan adopted this.)

## 7. Canon and content

- Founding canon is written broadly: cosmology, pantheon, how magic works, which peoples
  exist (not a complete list). The general model is D&D-like.
- Anything substantial enters the world through an RFD.
- RFDs about the world say "yes, and". Avoid absolute or exclusive statements unless they
  are meant to hold forever. Prefer local, attributed claims that leave room for later
  writers. **(call: the attribution technique)**
- Building and admitting are separate. A wizard builds freely in a private workshop that
  is not connected to the world. Admission to the world requires review against a written
  bar: thought through, fits canon, connects to its neighbours, free of outside IP.
- Once admitted, content belongs to the collective. The author has no special privilege;
  changes go through the same process.

## 8. Gates

All start closed and open one at a time, each by its own RFD escalated to Nathan, each
after an adversarial security review.

1. Closed to outsiders.
2. Entry by allowlist, invitation only. **(call: the allowlist is a list of atproto DIDs)**
3. Authentication by an external provider. **(call: atproto OAuth)**
4. Wizard mode is a role granted to individual accounts.
5. Wizard mode has RBAC; details decided as we go.

## 9. Back doors

To move quickly, special MCP tools may bypass the normal rules. They are tracked and
removed as soon as possible. **(calls, accepted in outline)**

- Separate listener, reachable only from localhost or inside the cluster.
- A registry in the clearing house: what, why, who, and the condition for removal.
- The build fails if the server exposes a back door that is not registered, or one whose
  removal condition is met.
- Every use is logged.
- Each registry entry has a free-text reason and a removal condition the build can
  evaluate, from a small fixed set: a named RFD reaching committed, a date, or a manual
  flag. Every entry also carries a review-by date. **(call)**

## 10. Order of work

1. Clearing house and founding RFDs. Early within this: the agents' bot identity and
   how sessions on the cluster assume it.
2. World server core with content loading, plus the telnet/SSH and MCP doors, using back
   doors where needed.
3. Workshop, submission and admission flow.
4. Scripting sandbox.
5. Identity, roles and RBAC, in the order of the gates.
6. Visitor skill and opening gate 1.

Each step gets its own design through the RFD process. **(call)**

## 11. First project: the clearing house

Deliver the `rfd` repository in the `downdelving` organisation, containing:

- The process: states, how to propose, review and ratify, the review log, the escalation
  rules, the founding period and its end.
- An RFD template and a numbering scheme.
- Agent conventions (`AGENTS.md`): worktrees, branches, frequent pushes, how to pick up
  and hand off work.
- The back-door registry. It starts with no tool back doors and two tracked interim
  process measures: approval by convention, and the expiring limit on outside
  contribution. **(call)**
- Automated checks: RFD metadata is well formed, numbers are unique, states are valid.
- The founding RFDs, opened as drafts for discussion, in this order **(call)**:
  1. Vision and anti-goals, including that this is play.
  2. The RFD process and governance.
  3. Licensing and contribution terms.
  4. How canon is written ("yes, and").
  5. Founding canon: cosmology, pantheon, magic, peoples. May split into several.
  6. Architecture: server, content versus live state, scaling, portability.
  7. Content lifecycle: workshop, admission, the quality bar, collective ownership.
  8. Identity and the gates.
  9. Roles and RBAC.
  10. Scripting language and sandbox.
  11. Back doors.
  12. Front doors: telnet/SSH and MCP; in-character and OOC modes.
  13. Residents.

Founding canon is drafted by agents in dialogue with Nathan, who approves it. The
dialogue is a live conversation in a session, started early and run in parallel; it does
not block delivery of the repository. **(call)**

What "done" means for this project **(call)**:

- The repository, process, template, conventions, registry and checks exist and work.
- RFDs 1 to 4 are taken all the way to committed, with Nathan's approval. They are the
  ones every later RFD is tested against.
- RFD 5 is under way.
- RFDs 6 to 13 are opened as drafts containing a problem statement, the requirements
  already fixed by this document, and the open questions. Each is completed as part of
  the later project it designs (section 10), not here.

Who runs the sessions **(call)**: an orchestrating session may spawn reviewers. A
subagent counts as a fresh reviewer if it starts with a clean context and is given the
RFD but not the author's reasoning. Codex reviewers join when Nathan starts them. Nothing
here runs on a paid API.

## 12. Open, for Nathan

- Confirmation to delete the four existing `downdelving` repositories. Nothing else is
  open.

Decided by Nathan on 2026-12-04:

- Code is released under the Unlicense. World content is CC0.
- All repositories are public from day one. Until gate 1 opens, outsiders can read but
  not contribute: issues and pull requests are limited to collaborators. **(call: the
  limiting mechanism; also verify that the organisation's plan offers branch protection
  on public repositories)**
- Agents will work under a separate bot identity soon, not immediately. Setting it up,
  including how it is assumed from within the cluster, is part of the early work. Once it
  exists, branch protection requires Nathan's own review on founding and gate-opening
  RFDs.
- Until then, Nathan's approval is by convention: he states it himself, in a session or
  on the pull request, and the RFD's review log records where. No agent records an
  approval on his behalf from anything but his own words. This interim arrangement is
  tracked like a back door, with the bot identity as its removal condition. **(call)**

## 13. Left to the builder

- Exact RFD states and metadata format.
- Tooling for the automated checks.
- Layout of the `rfd` repository.
