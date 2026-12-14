#!/usr/bin/env python3
"""Compare two state-hash files (spec/14). Prints sync tics and the first desync.

Usage: compare-hashes.py <reference.txt> <candidate.txt> [--json]
Exit code 0 = fully synced, 1 = desync or length mismatch.
"""
import json, sys

CHAPTERS = {"R": "02 + RNG call sites", "P": "04/07 players", "M": "04/05/06/07 mobjs",
            "S": "08 sectors", "L": "08 lines/sides", "T": "08 special thinkers"}


def parse(line):
    f = line.split()
    out = {"gametic": int(f[0]), "map": f[1], "leveltime": int(f[2])}
    for kv in f[3:]:
        k, v = kv.split("=")
        out[k] = v
    return out


def main():
    ref = open(sys.argv[1]).read().splitlines()
    cand = open(sys.argv[2]).read().splitlines()
    as_json = "--json" in sys.argv
    sync = 0
    first = None
    for a, b in zip(ref, cand):
        if a == b:
            sync += 1
            continue
        ra, rb = parse(a), parse(b)
        sections = [k for k in "RPMSLT" if ra.get(k) != rb.get(k)]
        first = {"line": sync, "gametic": ra["gametic"], "map": ra["map"],
                 "leveltime": ra["leveltime"], "sections": sections,
                 "look_at": [CHAPTERS[s] for s in sections], "ref": a, "cand": b}
        break
    synced = first is None and len(ref) == len(cand)
    result = {"ref_tics": len(ref), "cand_tics": len(cand), "sync_tics": sync,
              "synced": synced, "first_desync": first}
    if as_json:
        print(json.dumps(result))
    else:
        print(f"sync {sync}/{len(ref)} tics" + (" — SYNCED" if synced else ""))
        if first:
            print(f"first desync at gametic {first['gametic']} {first['map']} leveltime "
                  f"{first['leveltime']}: sections {''.join(first['sections'])} -> "
                  f"{', '.join(first['look_at'])}")
        elif not synced:
            print(f"length differs: reference {len(ref)}, candidate {len(cand)}")
    sys.exit(0 if synced else 1)


if __name__ == "__main__":
    main()
