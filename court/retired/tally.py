#!/usr/bin/env python3
"""Count the bench's ranked ballots by instant run-off.

Usage:
    tally.py JUDGE_FILE [JUDGE_FILE ...]

Each judge's file must contain one line of the form
    BALLOT: 3, 1, 5, 2, 4
listing advocate numbers from most to least preferred. A judge may leave
positions off the end of the ballot; a ballot with none of the remaining
positions on it is set aside for that round.

Each round, every ballot counts for its highest-ranked position still in the
running. A position with more than half the counted ballots wins. Otherwise the
position with the fewest is struck (ties broken by fewest first preferences,
then by highest advocate number, and the tie is reported) and the count repeats.
The count is printed round by round so the result can be checked by hand.
"""
import re
import sys


def read_ballot(path):
    with open(path) as f:
        for line in f:
            m = re.match(r"\s*\**BALLOT\**\s*:\s*\**\s*([\d,\s]+)", line)
            if m:
                return [int(x) for x in re.findall(r"\d+", m.group(1))]
    sys.exit(f"{path}: no BALLOT line found")


def main():
    ballots = {p: read_ballot(p) for p in sys.argv[1:]}
    if not ballots:
        sys.exit(__doc__)
    running = sorted({c for b in ballots.values() for c in b})
    firsts = {c: sum(1 for b in ballots.values() if b and b[0] == c) for c in running}
    for path, b in ballots.items():
        print(f"{path}: {b}")
    rnd = 1
    while True:
        counts = {c: 0 for c in running}
        for b in ballots.values():
            for c in b:
                if c in counts:
                    counts[c] += 1
                    break
        total = sum(counts.values())
        print(f"round {rnd}: " + ", ".join(f"advocate {c}: {n}" for c, n in sorted(counts.items())))
        leader = max(counts, key=lambda c: counts[c])
        if counts[leader] * 2 > total or len(running) == 1:
            print(f"the bench rules for advocate {leader} ({counts[leader]} of {total})")
            return
        low = min(counts.values())
        tied = [c for c in running if counts[c] == low]
        out = sorted(tied, key=lambda c: (firsts[c], -c))[0]
        if len(tied) > 1:
            print(f"  tie for last between {tied}; striking advocate {out}")
        else:
            print(f"  striking advocate {out}")
        running.remove(out)
        rnd += 1


if __name__ == "__main__":
    main()
