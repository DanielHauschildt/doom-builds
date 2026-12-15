#!/usr/bin/env python3
"""Compare two raw RGB24 320x200 frame streams (spec/14 -videoout), frame by frame.

Usage: compare-frames.py <reference.rgb> <candidate.rgb> [--diff out.rgb]
Prints frames compared, identical frames, first differing frame, and the mean share of
differing pixels. With --diff, writes a stream where differing pixels are red over a
dimmed reference frame (for the side-by-side video).
"""
import sys
import numpy as np

FRAME = 320 * 200 * 3


def main():
    ref_path, cand_path = sys.argv[1], sys.argv[2]
    diff_out = sys.argv[sys.argv.index("--diff") + 1] if "--diff" in sys.argv else None
    fr, fc = open(ref_path, "rb"), open(cand_path, "rb")
    fd = open(diff_out, "wb") if diff_out else None
    n = same = 0
    first = None
    shares = []
    while True:
        a, b = fr.read(FRAME), fc.read(FRAME)
        if len(a) < FRAME or len(b) < FRAME:
            break
        A = np.frombuffer(a, np.uint8).reshape(200, 320, 3)
        B = np.frombuffer(b, np.uint8).reshape(200, 320, 3)
        d = np.any(A != B, axis=2)
        share = float(d.mean())
        shares.append(share)
        if share == 0:
            same += 1
        elif first is None:
            first = n
        if fd:
            out = (A // 3).copy()
            out[d] = (255, 0, 0)
            fd.write(out.tobytes())
        n += 1
    extra = (len(a) + len(fr.read()) - len(b) - len(fc.read())) // FRAME
    print(f"frames {n}, identical {same} ({100 * same / max(n, 1):.1f}%), "
          f"first differing frame {first}, mean differing pixels "
          f"{100 * (sum(shares) / max(n, 1)):.3f}%, length difference {extra} frames")


if __name__ == "__main__":
    main()
