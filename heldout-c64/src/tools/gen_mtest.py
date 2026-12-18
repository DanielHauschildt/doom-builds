#!/usr/bin/env python3
# random test vectors for the math library: build/mtest.inc
import json, os, random, sys
SPEC = sys.argv[1] if len(sys.argv) > 1 else os.path.expanduser('~/spec')
atan = json.load(open(os.path.join(SPEC, 'data/arctangent.json')))['data']
M = 0xffffffff
def s32(x):
    x &= M
    return x - (1 << 32) if x & 0x80000000 else x
def tdiv(a, b):
    q = abs(a) // abs(b)
    return q if (a < 0) == (b < 0) else -q
def fixmul(a, b):
    return ((s32(a) * s32(b)) >> 16) & M
def fixdiv(a, b):
    a, b = s32(a), s32(b)
    aa = a if a != -0x80000000 else a  # abs(INT_MIN) stays negative in C
    aa = abs(a) if a != -0x80000000 else a
    bb = abs(b) if b != -0x80000000 else b
    if (aa >> 14) >= bb:
        return 0x80000000 if (a ^ b) < 0 else 0x7fffffff
    return tdiv(a << 16, b) & M
def slopediv(num, den):
    if den < 512:
        return 2048
    ans = ((num << 3) & M) // (den >> 8)
    return min(ans, 2048)
def p2a(x, y):
    x, y = s32(x), s32(y)
    if x == 0 and y == 0:
        return 0
    if x >= 0:
        if y >= 0:
            if x > y: return atan[slopediv(y, x)] & M
            return (0x40000000 - 1 - atan[slopediv(x, y)]) & M
        y = -y
        if x > y: return (-atan[slopediv(y, x)]) & M
        return (0xC0000000 + atan[slopediv(x, y)]) & M
    x = -x
    if y >= 0:
        if x > y: return (0x80000000 - 1 - atan[slopediv(y, x)]) & M
        return (0x40000000 + atan[slopediv(x, y)]) & M
    y = -y
    if x > y: return (0x80000000 + atan[slopediv(y, x)]) & M
    return (0xC0000000 - 1 - atan[slopediv(x, y)]) & M
def idiv(a, b):
    return tdiv(s32(a), s32(b)) & M
def udiv(a, b):
    return (a // b) & M
def imul(a, b):
    return (a * b) & M
random.seed(1)
def rnd():
    k = random.choice([8, 12, 16, 20, 24, 28, 31, 32])
    v = random.getrandbits(k)
    if random.random() < 0.5:
        v = -v
    return v & M
def smul(a, b):
    a &= 0xffff; b &= 0xffff
    a = a - 65536 if a & 0x8000 else a
    b = b - 65536 if b & 0x8000 else b
    return (a * b) & M
ops = [(0, fixmul), (1, fixdiv), (2, p2a), (3, idiv), (5, udiv), (6, imul), (7, smul)]
out = ['mt_vec:']
n = 0
for i in range(700):
    op, f = ops[i % len(ops)]
    a, b = rnd(), rnd()
    if op in (3, 5) and b == 0:
        b = 7
    if op == 5 and random.random() < 0.5:
        a &= 0xffffff
    r = f(a, b)
    out.append('  .byte %d\n  .dword $%08X, $%08X, $%08X' % (op, a, b, r))
    n += 1
out.append('  .byte $ff')
out.append('MT_NVEC = %d' % n)
open('build/mtest.inc', 'w').write('\n'.join(out) + '\n')
