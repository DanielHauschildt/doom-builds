"""Prints per-player progress of a demo at regular tics (uses -statedump)."""
import sys, json, subprocess, os, tempfile
exe, wad, demo, total, n = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4]), int(sys.argv[5])
d = tempfile.mkdtemp()
tics = [total * (i + 1) // n - 1 for i in range(n)]
ps = [subprocess.Popen([exe, "-iwad", wad, "-playdemo", demo, "-nodraw", "-statehash", f"{d}/{t}", "-statedump", str(t), "-maxtics", str(t + 1)], stderr=subprocess.DEVNULL) for t in tics]
for t, p in zip(tics, ps):
    p.wait()
    j = json.load(open(f"{d}/{t}.{t}.json"))
    s = f"{t:6} lt{j['leveltime']:6} mobjs {len(j['M']):4} "
    for q in j["P"]:
        if q["playeringame"]:
            s += f"| st{q['playerstate']} hp{q['health']:4} ar{q['armorpoints']:3} k{q['killcount']:3} i{q['itemcount']:2} s{q['secretcount']} w{q['readyweapon']} ({q['mo.x']>>16},{q['mo.y']>>16}) "
    print(s)
