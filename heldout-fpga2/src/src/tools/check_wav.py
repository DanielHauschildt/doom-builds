# check_wav.py <wav> <wad> [trace]: statistics of the circuit's sound output; with the +snddbg trace,
# compare each started sound with the samples of its DS lump (exact where it plays alone).
import sys, struct, wave, re
import numpy as np
wav, wad = sys.argv[1], sys.argv[2]
w = wave.open(wav); n = w.getnframes(); rate = w.getframerate()
a = np.frombuffer(w.readframes(n), dtype='<i2').reshape(-1, 2).astype(np.int32)
L, R = a[:, 0], a[:, 1]
print(f"{n} frames at {rate} Hz = {n/rate:.2f} s")
print(f"peak L {np.abs(L).max()} R {np.abs(R).max()}, samples at the 16-bit limit: {(np.abs(a) >= 32767).sum()}")
nz = (a != 0).any(axis=1)
print(f"non-zero frames {nz.sum()} ({100*nz.mean():.1f}%)")
win = rate // 10
first = int(np.flatnonzero(nz)[0]) if nz.any() else 0
rms = [np.sqrt((a[i:i+win].astype(float)**2).mean()) for i in range(first, n - win, win)]
print(f"first sound at {first/rate:.2f} s; RMS per 0.1 s from there (/100):")
print(" ".join(str(int(r/100)) for r in rms))
d = open(wad, 'rb').read()
num, dirofs = struct.unpack_from('<4xii', d)
bypos = {}
for i in range(num):
    p, sz, nm = struct.unpack_from('<ii8s', d, dirofs + 16*i)
    bypos[p] = nm.rstrip(b'\0').decode()
if len(sys.argv) > 3:
    ev = [tuple(int(x) for x in m.groups()) for m in
          (re.match(r"sound start: sample (\d+) ch (\d+) addr (\d+) len (\d+) rate (\d+) vol (\d+) sep (\d+)", l) for l in open(sys.argv[3])) if m]
    print(f"{len(ev)} sound starts")
    for k, (t, ch, addr, ln, r, vol, sep) in enumerate(ev):
        name = bypos.get(addr - 24, '?')
        s = np.frombuffer(d[addr:addr+ln], dtype=np.uint8).astype(np.int32) - 128
        step = (r * ((2**32 + rate - 1) // rate)) >> 16
        idx = (np.arange(0, (ln << 16) // step + 1) * step) >> 16
        idx = idx[idx < ln]
        gl, gr = (254 - sep) * vol // 127, sep * vol // 127
        el, er = s[idx] * gl, s[idx] * gr
        # play stops early if the engine frees the channel or another sound takes it; compare the overlap
        nxt = ev[k+1][0] if k + 1 < len(ev) else n
        best = (-1, 0)
        for off in range(0, 4):
            st = t + off; m = min(len(el), n - st)
            if m <= 0: continue
            same = int(np.sum((L[st:st+m] == el[:m]) & (R[st:st+m] == er[:m])))
            best = max(best, (same, off))
        alone = nxt - t
        print(f"  {t/rate:7.3f}s ch{ch} {name:9s} rate {r} vol {vol:3d} sep {sep:3d} gains {gl:3d}/{gr:3d}: {len(el)} out samples, "
              f"{best[0]} identical to lump*gain (offset {best[1]}), next start after {alone}")
