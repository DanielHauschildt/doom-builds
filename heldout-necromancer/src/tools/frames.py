"""frames.py <video.rgb> <out.png> <frame> [<frame> ...]: contact sheet of raw frames (needs ffmpeg)."""
import subprocess, sys
src, out, *idx = sys.argv[1:]
N = 320 * 200 * 3
cols = 2
rows = (len(idx) + 1) // cols
sheet = bytearray(cols * 320 * rows * 200 * 3)
with open(src, "rb") as f:
    for k, i in enumerate(idx):
        f.seek(int(i) * N)
        d = f.read(N)
        for y in range(200):
            o = ((k // cols) * 200 + y) * cols * 960 + (k % cols) * 960
            sheet[o:o + 960] = d[y * 960:y * 960 + 960]
subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{cols*320}x{rows*200}",
                "-i", "-", "-vf", "scale=iw*2:ih*2:flags=neighbor", "-update", "1", "-frames:v", "1", out], input=bytes(sheet), check=True)
