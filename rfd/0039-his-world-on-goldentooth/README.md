+++
number = 39
title = "His world on Goldentooth: gate 3 for one Pi 5, reached by kubectl exec (supersedes RFD 0022 narrowly; with RFD 0038)"
state = "discussion"
kind = "gate"
reserve = true
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-16-goldentooth-rfd-author" },
]

[[reviews]]
role = "generalist"
verdict = "object"
date = "2026-12-16"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-16-rfd0039-generalist-g7k2" }

[[reviews]]
role = "dissenter"
verdict = "object"
date = "2026-12-16"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-16-gt-dissenter-q4m8" }
+++

# His world on Goldentooth: gate 3 for one Pi 5, reached by kubectl exec

## Decision

**In short, for the project owner:**

1. *What this is.* The `gate` RFD that RFD 0022 asks for to serve your world on Goldentooth ("Gate 3"; Decision item 3). Your world runs as one pod on one Pi 5 (`oakheart` by default), data on its NVMe, the ledger's second copy on its SD card. Agent sessions on this Mac reach the front door through `kubectl exec`; the door stays a Unix socket inside the pod, and passes never leave it.
2. *With RFD 0038* (`founding`, `rfd` #114), the power-loss reading for that node. One acceptance pull request, your one review.
3. *Agents only there.* The milestone door is never served on Goldentooth (exception 5 stays open for it). With agent play (K7) off, the world is not running at all. You cannot play it yourself there until a later RFD.
4. *Why it is yours, not the controller's.* It uses credentials in your cluster (0033 DG2.4), lets a session on another machine reach the door (DG2.2, DG3), and its deployment and workflows are your `CODEOWNERS` paths (DG2.5). The controller's message of 18:33:03Z said it could accept this itself; it cannot.
5. *Cost.* Nothing bought. Evidence with RFD 0038, about $200 of model use (a guess). Then your review of one `server` pull request and one gitops `!` line.
6. *Yours:* O1 to O4, each with a default.

**Kind.** `gate`: it replaces fact 3 under 0008 G2, and *(gate)* defaults of RFD 0022 by name. The power-loss reading is RFD 0038's (see its "Kind").

**Marking.** `reserve = true` (0017 T1); it takes up the matter of RFDs 0008, 0011, 0022, 0025, 0026 and 0033 (T3).

**Not delegable** (0033 DG2 items 2, 4, 5; DG3): see Decision item 4.

**The gates (0008 I16, as 0034 reads it).**

1. No. Only project sessions use the door; the interface stays off (0022 Q4); no outsider (K8.3 stays met).
2. No. Accounts `a` and `b` only (0025 Z17).
3. **Yes.** A session opens from another machine, by a new route, on a new host.
4. No.
5. No. The tools are those already admitted (0022 S3, 0032, 0036).
6. **Yes.** 0022 S4 and S5 are replaced for the host; the back-door registry's "No remote route" is untouched, because the milestone door is not served here. RL3 of RFD 0038 adds a refusal.

**Supersedes RFD 0022, narrowly.** This RFD incorporates *RFD 0022's text as at commit `9e476d7`, `rfd/0022-front-doors-on-main/README.md`*, which governs as written, its fixed ground Q1 to Q4 included, except: fact 3 reads as under "Gate 3" below; S5 reads as GT5; in S4, "his world under S5" means his world on the node GT1 names; Decision item 3 is answered by this RFD. From acceptance, a reference to RFD 0022 reads as one to this RFD. The acceptance pull request adds `supersedes = [22]`, sets 0022 `superseded` with `superseded_by = 39`, adds his lines for both (0017 T2.4), and corrects `AGENTS.md`'s "Front doors".

**Exception 5.** By RFD 0038's reading of RFD 0026 PL1 (as RFD 0033 carries it), applied here, exception 5 counts as closed for putting this door, with its admitted tools, to him on that node. Not verified: "durably" stays unverified against power loss. It counts only while PL2 and PL3 and RFD 0038's RL1 to RL4 hold and nothing in PL4 or RL5 has happened. The acceptance commit cites RL4's runs.

Sources: as RFD 0038's, and `registry/front-doors.toml`, `registry/back-doors.toml`. The scope and pairing are the controller's rulings of 2026-12-16, not his.

## Why

His words (owner-record section drafted in this pull request's description): "Wait, we're hosting this on Goldentooth, right? So why don't we host the second ledger in Goldentooth as well?" (2026-12-16T18:32:32.963Z, an AskUserQuestion answer); "Yes, let's go straight to Goldentooth." (18:33:29.558Z); and at 21:55:41.425Z the controller-written options "Yes, turn it on", "New reading (Recommended)" and "Use the boot SD card". The first two pick the host. "Yes, turn it on" is his K7 word for his world on Goldentooth, once the owner record holds it (0025 K7). None approves this text.

## Gate 3

**The fact replaced** (0022): "**3.** A session opens only through a back door that is registered, and that the project owner allowed in recorded words on the terms its entry states; or, in the world the milestone serves on the development machine where it runs today (2026-12-10), through the front door `mcp-front-door`, on a Unix socket on that machine, as a project account proved by a project pass, while RFD 0025 K7's setting is on. Nothing else accepts a session, a credential, or a connection from another machine."

**The new fact:** "**3.** A session opens only through a back door that is registered, and that the project owner allowed in recorded words on the terms its entry states; or, in his world served on the one Goldentooth node RFD 0039 names, through the front door `mcp-front-door`, on a Unix socket inside that world's pod, as a project account proved by a project pass, while RFD 0025 K7's setting is on; that socket is reached from another machine only by `kubectl exec` into that pod, run by a project session on his development machine with the credential RFD 0039 names. Nothing else accepts a session, a credential, or a connection from another machine."

The Mac's clause goes: his world is served in one place (A1). A rehearsal or scratch instance on the Mac is unchanged (0022 S4).

**Who can newly do what.** Nobody new. A project session as `a` or `b` plays as under 0022, from the same Mac, through a different pipe.

**An outsider in a week, unwatched** (0008 I19 item 6). The door is reachable only by someone holding a credential with `pods/exec` on that pod: him, and the ServiceAccount of O1. Cluster-admin holders are him. The pod has no Service and deny-all network policy. Risk: the ServiceAccount token on this Mac is a new key (O1).

**The way back** (G2; I20). Any project session scales the StatefulSet to 0 (GT5). With nothing running, no session opens; passes on the volume expire within 24 hours (Z18), and the next start, whatever its setting, revokes or reissues them. Fact 3 is then 0008's original in effect, since the milestone door is not served either. Returning to this fact takes his recorded word (K7).

## Proposal

All *(gate)* defaults; loosening one needs him.

**GT1. Hosting.** Namespace `downdelving-world`. One StatefulSet, pinned to the node RFD 0038 RL1 names (default `oakheart`; RFD 0038 O2):

- the manifest sets no `replicas`, so a scale to 0 survives Flux's reconcile (checked in the rehearsal);
- no liveness or readiness probe (a probe kill is an unclean end);
- `terminationGracePeriodSeconds: 60`; SIGTERM writes the use log's `stop`;
- `runAsNonRoot`, read-only root filesystem, no service-account token, no Service;
- a network policy denying all ingress and egress (the server makes no connection, 0006 P3);
- volumes as RFD 0038 RL1; the pass directory beside the data directory, not in it (Z18).

The world checkout comes from `world`'s public `main` by a separate git-sync CronJob writing a volume the server reads; reload follows 0011 Z2.

**GT2. The route.** The play session's `--mcp-config` names one server, the door, whose command is `kubectl --kubeconfig <O1's file> exec -i -n downdelving-world <pod> -c server -- downdelving connect --data <data> --pass-file <pass dir>/<label>.pass`. RFD 0030's SP5 as RFD 0036 carries it is unchanged: the `init` check still sees only the door's tools. The play model has no tools, so it cannot read the kubeconfig; the launcher holds it. The pass file is read inside the pod and never crosses to the Mac.

**GT3. The image.** A Dockerfile in `server`, and a workflow building natively on `ubuntu-24.04-arm`, pushing to `ghcr.io/downdelving/server`, deployed pinned by digest. The image carries `deploy/` and `scripts/project-pass`, so the pod reads the file he reviewed. The workflow is `.github/`, his. Publishing is O2.

**GT4. His world's deployment file.** One `server` pull request, his review (0022 S5): `deploy/goldentooth-world.toml` with `[project_accounts] on = true, labels = ["a","b"], lifetime_hours = 24`, `[mcp] door = true`, `[boards] on = true`, `[ledger] second = <SD path>`, `[porter] terms = "1"` and no interface, quoting the merged owner-record section. A gitops change, his `!` line, deploys it (O3).

**GT5. On, off, and agents only** (replaces 0022 S5 for this host). The world on Goldentooth runs only while K7's setting is on. K7 off means 0 replicas; it is never started with K7 off, so the milestone door is never served there. Any project session turns it off at once by `kubectl scale --replicas=0` with O1's credential, reports it in an issue, and follows with the deployment pull request removing K7's setting. That is K7's off-switch on this host, by RFD 0038 RL6's reading of K7 (founding text, so read there, not here). Scaling up again needs his recorded word (K7). An image update is a restart; it ends sessions mid-`wait` (0022 S7.1) and is made only between play stretches.

**GT6. Before acceptance** (G2, I19), each after `meter.py --check` exits 0; about $200 in all with RFD 0038, a guess.

1. *Code*, delegable, reviewed `server` pull requests naming gate 3 with `ci` and `crash` passing: the Dockerfile; RFD 0038 RL1's device check and RL3's refusal.
2. *His acts:* the arm64 workflow and arm64 CI job (`.github/`); the gitops manifests for a rehearsal namespace `downdelving-rehearsal` on the node, and O1's ServiceAccount.
3. *Rehearsal* in `downdelving-rehearsal` with `deploy/rehearsal.toml`, fake accounts, through GT2's route with SP5's line: walks as `a` and `b`; the way back (scale to 0 survives a Flux reconcile); RL3's refusal after `kubectl delete pod --grace-period=0`; RFD 0038 RL4 item 3's kill loop. Deleted after.
4. *Attacks* by two fresh sessions that wrote neither this RFD nor the code: exec into the wrong container or pod, reach the socket another way, the ServiceAccount's reach, pass handling, Flux undoing the off-switch, the second copy on the wrong device. Posted whole.
5. Both reviews re-read with the findings.

## What this does not decide

The milestone door's future on Goldentooth; any DID through the door (0022 Q4); outsiders (gate 1 and PL4 item 6); a network door (0012); in-cluster play sessions.

## Alternatives

- *Port-forward to a TCP listener,* or a TLS door: new transports, a listener reachable from another machine (0012 W1, W3; DG2.2), gaining nothing now.
- *Play sessions in the cluster:* API keys in the cluster and a new launcher.
- *His world on the Mac, second copy on Goldentooth:* a network filesystem in the commit path; he chose "straight to Goldentooth".
- *velaryon:* amd64 and GPU-busy; he said yes to a Pi 5 (0026 O9).

## Open questions

**For the project owner.** A bare approval leaves each at its default.

- **O1. The credential.** *Default:* a ServiceAccount in `downdelving-world` and `downdelving-rehearsal` allowed only `pods/exec` and `get` on the world's pod and `statefulsets/scale` there, with a token you mint into a 0600 kubeconfig on this Mac. *The other way:* your own admin kubeconfig, which reaches everything.
- **O2. The image in public.** *Default:* a public package `ghcr.io/downdelving/server`; the code is already public. 0025 K8.4 says nothing is "made outside the project's repositories and his machines"; this RFD reads a package of the organisation's public repository as inside. *The other way:* a private package and a pull secret in your cluster (a key, yours).
- **O3. Deploys.** *Default:* each gitops change, image bumps included, is your `!` line. *The other way:* Flux image automation for this one image, as `theatre` has.
- **O4. Shared node.** *Default:* the world shares `oakheart` with Prometheus, gatus and gym. *The other way:* taint the node for the world alone.
