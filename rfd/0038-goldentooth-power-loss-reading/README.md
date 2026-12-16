+++
number = 38
title = "Power loss on Goldentooth: a new reading for his world on one Pi 5 (with RFD 0039)"
state = "discussion"
kind = "founding"
reserve = true
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-16-goldentooth-rfd-author" },
]

[[reviews]]
role = "generalist"
verdict = "object"
date = "2026-12-16"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-16-rfd0038-generalist-g7k2" }

[[reviews]]
role = "dissenter"
verdict = "object"
date = "2026-12-16"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-16-gt-dissenter-q4m8" }
+++

# Power loss on Goldentooth: a new reading for his world on one Pi 5

## Decision

**In short, for the project owner:**

1. *What this is.* The "new reading" you picked. Moving your world to Goldentooth ends the power-loss reading that covered this Mac (RFD 0026 PL4 item 2, as RFD 0033 carries it: "The new home needs its own test or a new reading"). This RFD is that new reading, for one Pi 5 (`oakheart` by default) with the data on its NVMe and the ledger's second copy on its boot SD card. RFD 0039 (`gate`, `rfd` #115) does the move itself. Both are accepted by one acceptance pull request and your one review.
2. *What it does not show.* That either disk keeps what it says it saved. The SD card is the weaker of the two. Both copies sit behind one power supply, so one cut can lose the same tail of both, silently.
3. *What it adds over the Mac's reading.* The server must refuse to start after an unclean end until your word (RL3). On the Mac, a session had to remember not to restart it. On Kubernetes, the cluster restarts it by itself, so memory is not enough.
4. *The off-switch here* is scaling the world to 0, not a restart, because a restart with agent play off would serve your milestone door on the Pi (RL6). A reading of K7, so it is here.
5. *What ends it.* Everything in PL4, plus: reflashing, replacing or reformatting the SD card or the NVMe; moving to another node (RL5).
6. *Cost.* Nothing bought. CI on free runners. Model use for the evidence (RL4), shared with RFD 0039: about $200, a guess.
7. *Yours:* O1 and O2, each with a default.

**Kind.** `founding`. PL1 to PL4 are fixed ground, changed only by a superseding founding RFD (RFD 0026, carried by 0028 and 0033); a reading of founding text that lets exception 5 count as closed is founding matter too (0022, "Exception 5": "A `gate` RFD cannot close it itself"). RFD 0039 replaces gate 3's fact, which only a `gate` RFD may do (0008 G2). Under 0008's rule for kinds ("No kind outranks another") neither may hold the other's matter, so there are two RFDs, as 0033 and 0034 were.

**Marking.** `reserve = true`, as every founding RFD (0017 T1). It takes up the matter of RFDs 0006, 0011, 0025 (K7, read by RL6), 0026, 0028 and 0033, all marked (T3).

**Not delegable.** Founding (0033 DG2 item 3). It needs your approval (`registry/ratification.toml`; 0017 T2).

**Beside RFD 0033, not superseding it** (the author's choice; reviewers should test it). PL4 item 2 names "a new reading" as the way back, so supplying one carries out PL4; it does not change PL1 to PL4. This RFD restates none of them. It says where they apply and adds RL1 to RL6. RL1 to RL5 only narrow; RL6 reads K7 for a host where a restart cannot be used. Superseding 0033 instead, as 0028 and 0033 did, would incorporate DG1 to DG6 and make this RFD the home of the delegation rules. If a reviewer holds that RL2, RL5 or RL6 changes fixed text, the fallback is a narrow supersession of RFD 0033 on the 0033-for-0028 pattern, with nothing changed but those items.

**The gates (0008 I16, as 0034 reads it).** 1 No. 2 No. 3 No: RFD 0039 moves fact 3; this RFD moves nothing. 4 No. 5 No. 6 Yes: it lets exception 5 count as closed for his world on new hardware without the verification it names, as 0026 did on the Mac. Nothing opens here: the reading is *applied* only by RFD 0039, accepted together with this RFD.

Sources, read on 2026-12-16: `AGENTS.md`; RFDs 0006 (P3, P19, P20, P22, P32, O1), 0008 (I15 to I17), 0011, 0017, 0022, 0025 (K5 to K8, Z17 to Z20), 0026, 0028, 0030, 0033, 0034, 0035, 0036; `server`'s `main` at `c38ce82` (`.github/workflows/ci.yml`, `crash.yml`, `deploy/`, `scripts/`); `~/Projects/goldentooth` gitops at `d97657a` (`infrastructure/local-path-nvme-provisioner/`, `netboot/eeprom-update-pi5-job.yaml`, `netboot/ha/README.md`), clog 091 and 094; goldentooth-mcp `get_node_status` (2026-12-16). The controller's design memo of 2026-12-16 was read as data and checked. The scope and the pairing are the controller's rulings of 2026-12-16, not his.

## Why

His words, quoted whole in the owner-record section that this pull request's description drafts, and that the acceptance commit carries (RFD 0034 R1 step 2):

- 2026-12-16T18:32:32.963Z, as his answer to the controller's question (an AskUserQuestion tool result): "Wait, we're hosting this on Goldentooth, right? So why don't we host the second ledger in Goldentooth as well?"
- 2026-12-16T18:33:29.558Z: "Yes, let's go straight to Goldentooth."
- 2026-12-16T21:55:41.425Z: he picked the option labelled "New reading (Recommended)", whose label and text the controller wrote ("A founding RFD reading, with no physical test. CI's crash runs plus an arm64 run and a kill loop on the node's own disks back it."), and "Use the boot SD card".

These pick the host, the route (a reading, not plug-pulls) and the second device. They are not his approval of this text, which did not exist, and they answer no question here. On 2026-12-09 he deferred the Mac's test "for the time being" (RFD 0026, "Why"); a plug-pull test on a Pi 5 is still the way to close exception 5 outright (PL4 item 1).

## What was checked of the hardware

- The four Pi 5s (`manderly`, `norcross`, `oakheart`, `payne`) are arm64, 16 GiB, Ubuntu 25.10 (live `get_node_status`).
- Each boots Ubuntu from an SD card and has a 932 GB NVMe formatted XFS, mounted at `/var/lib/longhorn` (clog 091; `eeprom-update-pi5-job.yaml` writes to "the SD card boot partition"). Not re-checked live: no read tool shows block devices. RL1 makes the server check it at every start.
- `local-path-nvme` provisions under `/var/lib/longhorn/local-path-provisioner` on the NVMe. So a hostPath outside `/var/lib/longhorn`, on the root filesystem, is on the SD card.
- SD write performance is poor (clog 094: 723 IOPS), enough for an append-only ledger at play rates.

**Why `oakheart`** (a default; O2). It is outside the netboot HA set (kube-vip and dnsmasq float on `manderly`, `norcross` and `payne`), and holds no SeaweedFS or Loki state (on `norcross` and `payne`). It does hold Prometheus's volume, and the Pi 5 EEPROM job's default target is `oakheart`. That job reboots the node after use; RL5 makes a reboot that is not a clean stop an unclean end.

## Proposal

PL1 to PL4, as RFD 0033 carries them, apply to his world served on the node RL1 names exactly as they applied on the Mac, read with RL1 to RL6. Exception 5 stays open for the milestone door served on any other machine: the milestone door is never served on Goldentooth (RFD 0039 GT5).

**RL1. Where the reading holds** *(fixed)*. One named Pi 5 (default `oakheart`, O2). The data directory on that node's NVMe, by a local hostPath or `local-path-nvme` volume, never Longhorn, SeaweedFS or any network or replicated volume (0006 P22). The ledger's second copy on the same node's boot SD card, by hostPath outside `/var/lib/longhorn`. The server refuses to start unless the data directory and the second copy are on different devices (by `st_dev`), and the deploy session records `findmnt` output for both, read through the running pod, in the deployment pull request.

**RL2. PL2 item 1 on Linux** *(fixed)*. The machine's own record on that node is: the node's boot time (Prometheus `node_boot_time_seconds`), the pod's last termination state and reason, and the node's Kubernetes events. A boot during the unclean run, a termination that is not `Completed` after SIGTERM, or no answer, counts as PL2 item 1's power loss or hard reset. Read with read-only tools, changing nothing (0011 Z2).

**RL3. The refusal, enforced** *(fixed)*. The reading holds only while the deployed server refuses to start when the use log's last run has no `stop`, until a file in the world root names that run as cleared. A project session writes that file through `kubectl exec` only on his recorded word for that run, quoted in the issue PL2 item 5 asks for. The refusal is a narrowing, built by a reviewed `server` pull request with kill and LazyFS tests (0022 S8.2). Without it, Kubernetes restarting the pod after a crash would fire PL4 item 4 at once.

**RL4. Evidence for this reading** *(fixed)*. Before acceptance, and again on any commit later deployed there (PL3, read for this node):

1. `ci` and `crash` pass on the commit put to him, as PL3 says, every tool's own tests included (RFD 0036's board tests among them).
2. The same short kill loops pass on `ubuntu-24.04-arm` on that commit's tree. This needs a workflow change, his (`.github/`).
3. A kill loop on the node: a Job pinned to the node runs the arm64 test binary against directories on the NVMe and on the SD card, 300 kills (a guess). It shows ordering on those filesystems, not that either honours a flush.
4. RL3's refusal: a kill and LazyFS test in CI, and on the node a `kubectl delete pod --grace-period=0` in the rehearsal namespace, after which the server does not serve until cleared.

Each is cited in RFD 0039's acceptance. "Failed" and "not run" count as not passing.

**RL5. What else ends it** *(fixed)*. Beside PL4: the SD card or NVMe is reflashed, replaced, reformatted or moved; the world, its data or the second copy moves to another node; the node's OS is reinstalled (the netboot notes recommend reflashing the Pi 5s, and Talos on them is a stated plan, clog 091). A move needs its own test or new reading, as PL4 item 2 says. Before any planned reflash, the world is stopped cleanly and the reading reported spent.

**RL6. K7's off-switch on this node** *(fixed)*, a reading of 0025 K7, which says it is turned off "by removing the setting and restarting". On this node a start with K7 off would bind the milestone door, which exception 5 bars here. So the switch reads: any project session scales the world to 0 at once (no session can open), reports it in an issue, and a `server` pull request removes K7's setting. The world is not started again with K7 off. Live project passes are not revoked by a start; they stay on the volume and expire within 24 hours (Z18), and the next start, on his recorded word, revokes or reissues them. Nothing is released or deleted (K7).

## What is risked

As RFD 0026's table, with these differences:

| What | On this node | How bad |
|---|---|---|
| Both ledger copies | Behind one Pi 5 power supply, as on the Mac. A cut can lose the same tail of both. | As 0026: silent |
| The second copy | On a consumer SD card. Whether it honours a flush is less likely than for NVMe; SD cards also wear out and fail whole. | Medium: one copy left; the server refuses a missing or empty copy beside a ledger with entries (`server` #65) |
| Restarts | Kubernetes restarts the pod on its own. Without RL3, PL2 would rest on nobody noticing. | Closed by RL3 |
| Other workloads | Prometheus, gatus and gym share the node and its NVMe. An OOM kill of the world's pod is an unclean end, and the world stays shut until his word. | Low; costs his attention |

0006 O1 stays open for both devices.

## What this leaves open

- The plug-pull test (PL4 item 1). He did not pick it; it stays the way to close exception 5 outright.
- 0026 O10 (a second copy on another machine). Not required.
- Snapshots and unattended restore (0006 P23 to P25).

## Alternatives

- *Plug-pulls on the Pi 5,* about 20 cuts (he did not pick it).
- *A USB SSD for the second copy:* money, his; he picked the SD card.
- *The second copy on another node:* a network filesystem in the commit path (0006 P22, P3).
- *No RL3, sessions remembering:* Kubernetes makes forgetting automatic.

## Open questions

**For the project owner.** A bare approval leaves each at its default.

- **O1. Clearing after an unclean end.** Must every unclean end on the node, an OOM kill or a node crash included, wait for your word before the world serves again? *Default:* yes, as PL2 says. A "no" would need a different reading.
- **O2. The node.** *Default:* `oakheart`. Another Pi 5 is the same reading if named before acceptance.
