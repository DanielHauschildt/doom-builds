#!/usr/bin/env python3
"""distance from points to the nearest line: clearspot.py MAP x y [x y ...]"""
import struct, sys, math
sys.argv, args = sys.argv[:2], sys.argv[2:]
exec(open(__file__.replace('clearspot.py', 'sightpy.py')).read().split("if __name__")[0])
F = 65536
for i in range(0, len(args), 2):
    x, y = float(args[i]), float(args[i + 1])
    best = (1e9, None)
    for li, l in enumerate(lines):
        (ax, ay), (bx, by) = [(v[0] / F, v[1] / F) for v in (vs[l[0]], vs[l[1]])]
        dx, dy = bx - ax, by - ay
        t = max(0, min(1, ((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy or 1)))
        d = math.hypot(ax + t * dx - x, ay + t * dy - y)
        if d < best[0]:
            best = (d, li)
    s = sector_at(int(x * F), int(y * F))
    print('(%g,%g) sector %d floor %d ceil %d nearest line %d at %.0f' % (x, y, s, secs[s][0], secs[s][1], best[1], best[0]))
