"""Reads the game file and the data tables (ordinary code: turns the game file into the network's input format)."""
import struct
import json
import os
import numpy as np

DATA = os.environ.get('DOOM_DATA', os.path.expanduser('~/spec/data'))


def jload(name):
    return json.load(open(os.path.join(DATA, name)))['data']


class Wad:
    def __init__(self, path):
        self.data = open(path, 'rb').read()
        ident, n, off = struct.unpack_from('<4sii', self.data, 0)
        self.lumps = []
        for i in range(n):
            p, s, nm = struct.unpack_from('<ii8s', self.data, off + 16 * i)
            self.lumps.append((nm.split(b'\0')[0].decode('latin1').upper(), p, s))

    def num(self, name):
        name = name.upper()[:8]
        for i in range(len(self.lumps) - 1, -1, -1):
            if self.lumps[i][0] == name:
                return i
        return -1

    def lump(self, i):
        _, p, s = self.lumps[i]
        return self.data[p:p + s]

    def get(self, name):
        i = self.num(name)
        return None if i < 0 else self.lump(i)


def i16(b):
    return np.frombuffer(b, '<i2').astype(np.int64)


def texture_numbers(w):
    names = {}
    k = 0
    for tl in ('TEXTURE1', 'TEXTURE2'):
        d = w.get(tl)
        if d is None:
            continue
        n = struct.unpack_from('<i', d, 0)[0]
        for i in range(n):
            o = struct.unpack_from('<i', d, 4 + 4 * i)[0]
            nm = d[o:o + 8].split(b'\0')[0].decode('latin1').upper()
            names.setdefault(nm, k)
            k += 1
    return names


def tex_num(names, nm):
    nm = nm.upper()
    if nm.startswith('-'):
        return 0
    return names[nm[:8]]


def flat_num(w, nm):
    first = w.num('F_START') + 1
    return w.num(nm) - first


FU = 65536


class Map:
    def __init__(self, w, name):
        self.name = name
        m = w.num(name)
        L = [w.lump(m + k) for k in range(1, 11)]
        th = i16(L[0]).reshape(-1, 5)
        self.things = th
        ld = i16(L[1]).reshape(-1, 7)
        sd_raw = L[2]
        vx = i16(L[3]).reshape(-1, 2) * FU
        sg = i16(L[4]).reshape(-1, 6)
        ss = i16(L[5]).reshape(-1, 2)
        nd = i16(L[6]).reshape(-1, 14)
        sc_raw = L[7]
        self.reject = L[8]
        bm = i16(L[9])
        tn = texture_numbers(w)
        # sides
        ns = len(sd_raw) // 30
        self.sides = []
        for i in range(ns):
            xo, yo, t, b, mdl, sec = struct.unpack_from('<hh8s8s8sh', sd_raw, 30 * i)
            dec = lambda x: x.split(b'\0')[0].decode('latin1')
            self.sides.append((xo, yo, tex_num(tn, dec(t)), tex_num(tn, dec(b)), tex_num(tn, dec(mdl)), sec))
        self.side_sector = np.array([s[5] for s in self.sides], np.int64)
        self.side_top = np.array([s[2] for s in self.sides], np.int64)
        self.side_bot = np.array([s[3] for s in self.sides], np.int64)
        self.side_mid = np.array([s[4] for s in self.sides], np.int64)
        # sectors
        nsec = len(sc_raw) // 26
        sec = []
        for i in range(nsec):
            fh, ch, fp, cp, li, sp, tg = struct.unpack_from('<hh8s8shhh', sc_raw, 26 * i)
            dec = lambda x: x.split(b'\0')[0].decode('latin1')
            sec.append((fh * FU, ch * FU, flat_num(w, dec(fp)), flat_num(w, dec(cp)), li, sp, tg))
        self.nsec = nsec
        self.sec_floor = np.array([s[0] for s in sec], np.int64)
        self.sec_ceil = np.array([s[1] for s in sec], np.int64)
        self.sec_floorpic = np.array([s[2] for s in sec], np.int64)
        self.sec_ceilpic = np.array([s[3] for s in sec], np.int64)
        self.sec_light = np.array([s[4] for s in sec], np.int64)
        self.sec_special = np.array([s[5] for s in sec], np.int64)
        self.sec_tag = np.array([s[6] for s in sec], np.int64)
        self.skyflat = flat_num(w, 'F_SKY1')
        # lines
        self.nlines = len(ld)
        v1 = ld[:, 0]
        v2 = ld[:, 1]
        self.lx1, self.ly1 = vx[v1, 0], vx[v1, 1]
        self.lx2, self.ly2 = vx[v2, 0], vx[v2, 1]
        wr = lambda a: ((a + 2 ** 31) % 2 ** 32) - 2 ** 31
        self.ldx = wr(self.lx2 - self.lx1)
        self.ldy = wr(self.ly2 - self.ly1)
        self.lflags = ld[:, 2] & 0xffff
        self.lspecial = ld[:, 3]
        self.ltag = ld[:, 4]
        self.lside0 = ld[:, 5]
        self.lside1 = ld[:, 6]
        self.lfront = self.side_sector[self.lside0]
        self.lback = np.where(self.lside1 >= 0, self.side_sector[np.maximum(self.lside1, 0)], -1)
        self.lbl = np.minimum(self.lx1, self.lx2)
        self.lbr = np.maximum(self.lx1, self.lx2)
        self.lbb = np.minimum(self.ly1, self.ly2)
        self.lbt = np.maximum(self.ly1, self.ly2)
        # slope type: 0 horizontal 1 vertical 2 positive 3 negative
        st = np.zeros(self.nlines, np.int64)
        for i in range(self.nlines):
            if self.ldx[i] == 0:
                st[i] = 1
            elif self.ldy[i] == 0:
                st[i] = 0
            else:
                # FixedDiv(dy, dx) > 0
                st[i] = 2 if (self.ldy[i] > 0) == (self.ldx[i] > 0) else 3
        self.lslope = st
        # segs
        self.seg_line = sg[:, 3]
        self.seg_side = sg[:, 4]
        self.ss_count = ss[:, 0]
        self.ss_first = ss[:, 1]
        self.ss_sector = self.side_sector[np.where(self.seg_side[self.ss_first] == 0,
                                                   self.lside0[self.seg_line[self.ss_first]],
                                                   self.lside1[self.seg_line[self.ss_first]])]
        # nodes
        self.nnodes = len(nd)
        self.nd_x, self.nd_y, self.nd_dx, self.nd_dy = nd[:, 0] * FU, nd[:, 1] * FU, nd[:, 2] * FU, nd[:, 3] * FU
        self.nd_child = (nd[:, 12:14] & 0xffff)
        # blockmap
        self.bm_ox, self.bm_oy = bm[0] * FU, bm[1] * FU
        self.bm_w, self.bm_h = int(bm[2]), int(bm[3])
        self.bm_lists = []
        bmu = bm  # signed words; offsets read unsigned
        for c in range(self.bm_w * self.bm_h):
            o = int(bm[4 + c]) & 0xffff
            lst = []
            while True:
                v = int(bm[o])
                if v == -1:
                    break
                lst.append(v & 0xffff if v >= 0 else v)
                o += 1
            self.bm_lists.append(lst)
        # sector line lists (each line once per sector, in line order)
        self.sec_lines = [[] for _ in range(nsec)]
        for i in range(self.nlines):
            self.sec_lines[self.lfront[i]].append(i)
            b = self.lback[i]
            if b >= 0 and b != self.lfront[i]:
                self.sec_lines[b].append(i)
        # sector bounding boxes / block ranges
        self.sec_blockbox = []
        for s in range(nsec):
            W, E, S, N = 2 ** 31 - 1, -2 ** 31, 2 ** 31 - 1, -2 ** 31
            for li in self.sec_lines[s]:
                for (x, y) in ((self.lx1[li], self.ly1[li]), (self.lx2[li], self.ly2[li])):
                    if x < W:
                        W = x
                    elif x > E:
                        E = x
                    if y < S:
                        S = y
                    elif y > N:
                        N = y
            # block range
            M = 32 * FU
            bt = (wr(N - self.bm_oy + M)) >> 23
            bt = min(bt, self.bm_h - 1)
            bb = (wr(S - self.bm_oy - M)) >> 23
            bb = max(bb, 0)
            br = (wr(E - self.bm_ox + M)) >> 23
            br = min(br, self.bm_w - 1)
            bl = (wr(W - self.bm_ox - M)) >> 23
            bl = max(bl, 0)
            self.sec_blockbox.append((bl, br, bb, bt))
        # reject bits
        nbits = nsec * nsec
        rej = bytearray(self.reject)
        need = (nbits + 7) // 8
        if len(rej) < need:
            tot = sum(len(l) for l in self.sec_lines)
            extra = struct.pack('<iiii', 4 * tot + 24, 0, 50, 0x1D4A11)
            rej += extra[:need - len(rej)]
            rej += bytes(max(0, need - len(rej)))
        bits = np.unpackbits(np.frombuffer(bytes(rej[:need]), np.uint8), bitorder='little')[:nbits]
        self.reject_bits = bits.reshape(nsec, nsec).astype(np.int64)


def dehacked_frames(w, states):
    """Apply the Frame blocks of the DEHACKED lump (chapter 15) to the state table (in place)."""
    if w.num('FREEDOOM') < 0:
        return
    d = w.get('DEHACKED')
    if d is None:
        return
    lines = d.replace(b'\r', b'').replace(b'\0', b'').decode('latin1').split('\n')
    cur = None
    for ln in lines:
        s = ln.strip()
        if s.startswith('#'):
            continue
        if not s:
            cur = None
            continue
        if cur is None:
            parts = s.split()
            if parts[0] == 'Frame' and len(parts) > 1 and parts[1].isdigit():
                cur = ('frame', int(parts[1]))
            elif parts[0].lower() in ('thing', 'weapon', 'ammo', 'misc', 'sound', 'text', 'pointer', 'cheat',
                                      '[strings]', '[pars]', 'frame'):
                cur = ('skip', 0)
            continue
        if cur[0] == 'frame' and '=' in s and 0 <= cur[1] < 966:
            k, v = [x.strip() for x in s.split('=', 1)]
            k = k.lower()
            import re
            mm = re.match(r'[+-]?\d+', v)
            val = int(mm.group(0)) if mm else 0
            st = states[cur[1]]
            if k == 'duration':
                st['duration'] = val
            elif k == 'next frame':
                st['next'] = val
            elif k == 'sprite subnumber':
                st['frame'] = val & 0x7fff
                st['full bright'] = bool(val & 0x8000)
            elif k == 'sprite number':
                st['sprite number'] = val


def texture_heights(w):
    """height of each texture, in texture number order"""
    hs = []
    for tl in ('TEXTURE1', 'TEXTURE2'):
        d = w.get(tl)
        if d is None:
            continue
        n = struct.unpack_from('<i', d, 0)[0]
        for i in range(n):
            o = struct.unpack_from('<i', d, 4 + 4 * i)[0]
            hs.append(struct.unpack_from('<h', d, o + 14)[0])
    return np.array(hs, np.int64)
