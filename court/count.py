#!/usr/bin/env python3
"""Count a bench's ballots head to head, or count its shortlist.

This replaces tally.py for hearings held under the second version of the
process. tally.py's instant run-off looked only at first choices when deciding
whom to strike, so with a small bench it could eliminate a position most judges
ranked second and crown one that lost most of its pairings (it did so in the
first magic and moral-structure hearings). Here every pairing is counted.

Usage:
    count.py FILE [FILE ...]              final ballots
    count.py --shortlist K FILE [...]     shortlist ballots, keep the top K

Final ballots: each file has one line `BALLOT: 3, 1, 5` ranking positions from
most to least preferred. A position left off a ballot ranks below those on it.
For every pair, the position ranked higher on more ballots wins the pairing; an
equal split is a tied pairing. If one position wins every pairing it has, the
bench rules for it. If none does, there is NO RULING: the output names the
positions with the best records, and the property goes to a run-off round, or
after a run-off to the project owner.

Shortlist ballots: each file has one line `SHORTLIST: 2, 4, 5` naming, in no
order, the positions that judge wants heard further. The K positions named most
often go forward; positions tied at the cut all go forward.
"""
import itertools
import re
import sys


def read_line(path, key):
    with open(path) as f:
        for line in f:
            m = re.match(r"\s*\**" + key + r"\**\s*:\s*\**\s*([\d,\s]+)", line)
            if m:
                return [int(x) for x in re.findall(r"\d+", m.group(1))]
    sys.exit(f"{path}: no {key} line found")


def shortlist(k, paths):
    votes = {}
    for p in paths:
        named = read_line(p, "SHORTLIST")
        print(f"{p}: {named}")
        for c in set(named):
            votes[c] = votes.get(c, 0) + 1
    ranked = sorted(votes.items(), key=lambda kv: (-kv[1], kv[0]))
    for c, n in ranked:
        print(f"position {c}: named by {n} of {len(paths)}")
    cut = ranked[k - 1][1] if len(ranked) >= k else 0
    forward = sorted(c for c, n in ranked if n >= cut)
    print(f"go forward: {forward}")


def final(paths):
    ballots = {p: read_line(p, "BALLOT") for p in paths}
    for p, b in ballots.items():
        print(f"{p}: {b}")
    cands = sorted({c for b in ballots.values() for c in b})
    record = {c: {"won": 0, "lost": 0, "tied": 0} for c in cands}

    def prefers(b, x, y):
        if x in b and y in b:
            return b.index(x) < b.index(y)
        return x in b and y not in b

    for x, y in itertools.combinations(cands, 2):
        fx = sum(1 for b in ballots.values() if prefers(b, x, y))
        fy = sum(1 for b in ballots.values() if prefers(b, y, x))
        if fx > fy:
            record[x]["won"] += 1; record[y]["lost"] += 1; out = f"{x} wins"
        elif fy > fx:
            record[y]["won"] += 1; record[x]["lost"] += 1; out = f"{y} wins"
        else:
            record[x]["tied"] += 1; record[y]["tied"] += 1; out = "tied"
        print(f"  {x} v {y}: {fx}-{fy}  {out}")
    for c in cands:
        r = record[c]
        print(f"position {c}: won {r['won']}, lost {r['lost']}, tied {r['tied']}")
    clean = [c for c in cands if record[c]["won"] == len(cands) - 1]
    if clean:
        print(f"RULING: the bench rules for position {clean[0]} (wins every pairing)")
    else:
        best = max(r["won"] for r in record.values())
        top = [c for c in cands if record[c]["won"] == best]
        print(f"NO RULING: no position wins every pairing. Best records: {top}")


if __name__ == "__main__":
    args = sys.argv[1:]
    if not args:
        sys.exit(__doc__)
    if args[0] == "--shortlist":
        shortlist(int(args[1]), args[2:])
    else:
        final(args)
