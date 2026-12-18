"""Reference for the line part of the position check (chapter 05 §1.1, §1.3, §1.5, §2, §3.1 steps 1, 2, 4 and §3.3),
on plain Python integers, independent of the network's cplines service."""
from ref_sight import s32
from ref_trace import side_11
import sys, os
sys.path.insert(0, os.path.join(os.path.dirname(__file__), '..', 'src'))
from game.defs import FLAGBIT


def point_sector(md, x, y):
    """§1.3: walk the node tree; side test of §1.2 with the products of §1.1"""
    n = len(md.nodes) - 1
    if n < 0:
        num = 0
    else:
        while True:
            nd = md.nodes[n]
            lx, ly, ldx, ldy = nd[0] << 16, nd[1] << 16, nd[2] << 16, nd[3] << 16
            side = side_11(x, y, lx, ly, ldx, ldy)
            ch = nd[12 + side]
            if ch & 0x8000:
                num = ch & 0x7FFF
                break
            n = ch
    seg = md.segs[md.ssecs[num][1]]
    ln = md.lines[seg[3]]
    sd = ln[5] if seg[4] == 0 else ln[6]
    return md.sides[sd]


def check_lines(md, bm, S, thing, x, y):
    """returns (floorz, ceilingz, dropoffz, ceilline, blocked, touched special lines)"""
    fl = int(S['mo_flags'][thing])
    f = lambda name: (fl >> FLAGBIT[name]) & 1
    floor, ceil = S['sec_floor'], S['sec_ceil']
    sec = point_sector(md, x, y)
    tmf = tmd = int(floor[sec])
    tmc = int(ceil[sec])
    ceilline = -1
    spec = []
    if f('no clipping'):
        return tmf, tmc, tmd, -1, 0, []
    r = int(S['mo_radius'][thing])
    top, bot, right, left = s32(y + r), s32(y - r), s32(x + r), s32(x - r)
    xl, xh = s32(left - bm.ox) >> 23, s32(right - bm.ox) >> 23
    yl, yh = s32(bot - bm.oy) >> 23, s32(top - bm.oy) >> 23
    missile = f('missile')
    isplayer = int(S['mo_player'][thing]) >= 0
    seen = set()
    for bx in range(xl, xh + 1):
        for by in range(yl, yh + 1):
            if not (0 <= bx < bm.w and 0 <= by < bm.h):
                continue
            for li in bm.cells[by * bm.w + bx]:
                if li in seen:
                    continue
                seen.add(li)
                a, b, lflags, sp, tag, sd1, sd2 = md.lines[li]
                ax, ay = md.verts[a][0] << 16, md.verts[a][1] << 16
                bx2, by2 = md.verts[b][0] << 16, md.verts[b][1] << 16
                ldx, ldy = s32(bx2 - ax), s32(by2 - ay)
                bl, br, bb, bt = min(ax, bx2), max(ax, bx2), min(ay, by2), max(ay, by2)
                if not (right > bl and left < br and top > bb and bot < bt):
                    continue
                if ldx != 0 and ldy != 0:
                    rising = (ldx > 0) == (ldy > 0)
                    if rising:
                        p1, p2 = side_11(left, top, ax, ay, ldx, ldy), side_11(right, bot, ax, ay, ldx, ldy)
                    else:
                        p1, p2 = side_11(right, top, ax, ay, ldx, ldy), side_11(left, bot, ax, ay, ldx, ldy)
                    if p1 == p2:
                        continue
                if sd2 == -1:
                    return tmf, tmc, tmd, ceilline, 1, spec
                if not missile and ((lflags & 1) or ((lflags & 2) and not isplayer)):
                    return tmf, tmc, tmd, ceilline, 1, spec
                fs, bs = md.sides[sd1], md.sides[sd2]
                spc = int(S['ln_special'][li])
                ff, fc, bf, bc = int(floor[fs]), int(ceil[fs]), int(floor[bs]), int(ceil[bs])
                otop, obot, olow = min(fc, bc), max(ff, bf), min(ff, bf)
                if otop < tmc:
                    tmc, ceilline = otop, li
                if obot > tmf:
                    tmf = obot
                if olow < tmd:
                    tmd = olow
                if spc != 0:
                    spec.append(li)
    return tmf, tmc, tmd, ceilline, 0, spec


def first_object(bm, S, thing, x, y, T):
    """§3.1 step 3 and §3.2 for a check that starts fresh: the first object that blocks or has an effect.
    T: type numbers {'player', 'baron', 'hell knight'}. Returns (j, kind) with kind 1 block, 2 charge hit,
    3 missile hit, 4 pickup; or None."""
    fl = int(S['mo_flags'][thing])
    f = lambda v, name: (int(v) >> FLAGBIT[name]) & 1
    if f(fl, 'no clipping'):
        return None
    r = int(S['mo_radius'][thing])
    M = 32 << 16
    xl, xh = s32(x - r - M - bm.ox) >> 23, s32(x + r + M - bm.ox) >> 23
    yl, yh = s32(y - r - M - bm.oy) >> 23, s32(y + r + M - bm.oy) >> 23
    used, cellof, links = S['mo_used'], S['mo_cell'], S['mo_link']
    g = lambda k, i: int(S['mo_' + k][i])
    for bx in range(xl, xh + 1):
        for by in range(yl, yh + 1):
            if not (0 <= bx < bm.w and 0 <= by < bm.h):
                continue
            cell = by * bm.w + bx
            objs = [i for i in range(len(used)) if used[i] and cellof[i] == cell]
            objs.sort(key=lambda i: -int(links[i]))
            for j in objs:
                ofl = g('flags', j)
                sol, pick, shoot = f(ofl, 'solid'), f(ofl, 'pickup'), f(ofl, 'shootable')
                if not (sol or pick or shoot) or j == thing:
                    continue
                bd = g('radius', j) + r
                if abs(g('x', j) - x) >= bd or abs(g('y', j) - y) >= bd:
                    continue
                if f(fl, 'charging'):
                    return j, 2
                if f(fl, 'missile'):
                    mz, mh = g('z', thing), g('height', thing)
                    if mz > g('z', j) + g('height', j) or mz + mh < g('z', j):
                        continue
                    sh = g('target', thing)
                    if sh >= 0:
                        a, b = g('type', j), g('type', sh)
                        same = a == b or {a, b} == {T['baron'], T['hell knight']}
                        if same:
                            if j == sh:
                                continue
                            if a != T['player']:
                                return j, 1
                    if not shoot:
                        if sol:
                            return j, 1
                        continue
                    return j, 3
                if pick:
                    if f(fl, 'picks up items'):
                        return j, 4
                    if sol:
                        return j, 1
                    continue
                if sol:
                    return j, 1
    return None
