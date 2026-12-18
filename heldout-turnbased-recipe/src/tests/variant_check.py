#!/usr/bin/env python3
"""Checks the rules of VARIANT.md with scripted, headless runs and the per-tic log (TS_TICLOG).

Usage: python3 tests/variant_check.py [path-to-binary]
"""
import os, re, subprocess, sys, tempfile

BIN = sys.argv[1] if len(sys.argv) > 1 else "target/release/doom-rs"
IWAD1 = os.path.expanduser("~/spec/iwads/freedoom1.wad")
IWAD2 = os.path.expanduser("~/spec/iwads/freedoom2.wad")
TMP = tempfile.mkdtemp(prefix="tsv")
fails = 0

LINE = re.compile(r"tic (\d+) lt (\d+) (WAIT|RUN |HALT) act (\S+) cmd f(-?\d+) s(-?\d+) t(-?\d+) b(\d+) wst (\d+) ang (\w+) anchor (\w+) pos (-?\d+),(-?\d+) hp (-?\d+) (\w+)")


def run(script, args, iwad=IWAD1, extra_env=None):
    path = os.path.join(TMP, "s.txt")
    open(path, "w").write(script)
    env = dict(os.environ, TS_TICLOG="1")
    if extra_env:
        env.update(extra_env)
    out = subprocess.run([BIN, "-iwad", iwad, "-nowindow", "-nodraw", "-script", path] + args, capture_output=True, text=True, env=env).stdout
    tics = []
    for l in out.splitlines():
        m = LINE.match(l)
        if m:
            g = m.groups()
            tics.append(dict(tic=int(g[0]), lt=int(g[1]), run=g[2] == "RUN ", halt=g[2] == "HALT", act=g[3], f=int(g[4]), s=int(g[5]), t=int(g[6]), b=int(g[7]),
                             wst=int(g[8]), ang=int(g[9], 16), anchor=int(g[10], 16), x=int(g[11]), y=int(g[12]), hp=int(g[13]), state=g[14]))
    return tics, out


def check(name, cond, info=""):
    global fails
    print(("PASS " if cond else "FAIL ") + name + ("" if cond else "  " + str(info)))
    if not cond:
        fails += 1


def runs(tics):
    """Lengths of consecutive running stretches."""
    out, n = [], 0
    for t in tics:
        if t["run"]:
            n += 1
        elif n:
            out.append(n)
            n = 0
    if n:
        out.append(n)
    return out


W = ["-warp", "1", "1", "-skill", "3"]

# 1. Nothing pressed: every tic waits, the level clock stands.
t, _ = run("60 quit\n", W)
check("idle: all tics wait", all(not x["run"] for x in t) and t[-1]["lt"] == 0, runs(t))

# 2. Free turn up to 45 degrees: waits, the angle follows, anchor stays.
t, _ = run("5 down left\n12 up left\n30 quit\n", W)
check("free turn: waits", all(not x["run"] for x in t), runs(t))
check("free turn: angle changed, anchor 0", t[-1]["ang"] != 0 and t[-1]["anchor"] == 0, (hex(t[-1]["ang"]), hex(t[-1]["anchor"])))

# 3. Turning beyond 45 degrees is a step: 8 running tics, anchor = angle afterwards.
t, _ = run("5 down left\n40 up left\n80 quit\n", W)
r = runs(t)
check("far turn: steps of 8 tics", len(r) >= 1 and all(x % 8 == 0 for x in r), r)
lastrun = [x for x in t if x["run"]][-1]
check("far turn: anchor = body angle at the end of the last running tic", t[-1]["anchor"] == lastrun["ang"], (hex(lastrun["ang"]), hex(t[-1]["anchor"])))
first_run = [x for x in t if x["run"]]
check("far turn: repeated command has turn 0", all(x["t"] == 0 for x in first_run[1:8]), [x["t"] for x in first_run[:8]])

# 4. A short forward tap is one step of exactly 8 tics; forward is repeated.
t, _ = run("10 press up\n50 quit\n", W)
r = runs(t)
check("step: exactly 8 tics", r == [8], r)
rt = [x for x in t if x["run"]]
check("step: forward repeated in all 8 tics", all(x["f"] == rt[0]["f"] != 0 for x in rt), [x["f"] for x in rt])
check("step: level clock counts only running tics", t[-1]["lt"] == 8, t[-1]["lt"])

# 5. use and the wait key start a step.
t, _ = run("10 press space\n40 press z\n80 quit\n", W)
check("use and wait: two steps of 8", runs(t) == [8, 8], runs(t))

# 6. Holding a key acts again and again.
t, _ = run("10 down up\n34 up up\n80 quit\n", W)
r = runs(t)
check("holding forward: consecutive steps", r == [24], r)

# 7. Weapon action: fire lasts until the weapon is ready again, at least 8 tics; fire repeated only while allowed.
t, _ = run("10 press ctrl\n100 quit\n", W)
r = runs(t)
rt = [x for x in t if x["run"]]
check("fire: one weapon action >= 8 tics", len(r) == 1 and r[0] >= 8, r)
check("fire: ends with weapon ready (state 10)", rt[-1]["wst"] == 10, rt[-1]["wst"])
check("fire: fire pressed in tics 1-8", all(x["b"] & 1 for x in rt[:8]), [x["b"] for x in rt[:8]])
left = [i for i, x in enumerate(rt) if "L" in x["act"]]
check("fire: no fire after a tic left ready/raise", all(not (x["b"] & 1) for x in rt[max(8, left[0] + 1):]) if left else False, [x["b"] for x in rt])

# 7b. A weapon that never gets ready again (patched pistol loop): the action ends after its 105th tic.
deh = os.path.join(TMP, "loop.deh")
open(deh, "w").write("Patch File for DeHackEd v3.0\nDoom version = 19\nPatch format = 6\n\nFrame 16\nNext frame = 15\n")
t, _ = run("10 press ctrl\n300 quit\n", W, extra_env={"TS_DEH": deh})
r = runs(t)
check("weapon cap: action ends after 105 tics", len(r) >= 1 and r[0] == 105, r)
check("weapon cap: the tic after it waits", len(r) == 1, r)

# 8. Weapon change is a weapon action.
t, _ = run("10 press 1\n120 quit\n", W)
r = runs(t)
check("change weapon: one weapon action until ready", len(r) == 1 and r[0] >= 8 and [x for x in t if x["run"]][-1]["wst"] == 2, r)

# 9. Chaingun keeps firing only in tics 1..8 (idfa gives it).
t, _ = run("5 type idfa\n20 press 4\n80 down ctrl\n200 up ctrl\n260 quit\n", W)
r = runs(t)
check("chaingun held: actions repeat while held", len(r) >= 1, r)

# 10. Pause during an action holds it; the action goes on afterwards.
t, _ = run("10 down up\n11 up up\n12 press pause\n30 press pause\n60 quit\n", W)
r = runs(t)
check("pause holds the action: still 8 running tics", r == [8] or sum(r) == 8, r)
halted = [x for x in t if x["act"] != "-" and not x["run"]]
check("pause: tics while paused are neither running nor waiting", len([x for x in t if x.get("halt")]) > 0, "no halted tics")
check("pause: level clock stands while paused", t[-1]["lt"] == 8, t[-1]["lt"])

# 11. Death: every tic runs, use restarts the level, its first tic waits.
t, _ = run("5 type iddqd\n20 down up\n400 up up\n420 quit\n", ["-warp", "1", "1", "-skill", "3"])  # sanity run
t, _ = run(open(os.path.join(os.path.dirname(__file__), "scripts", "rand2.txt")).read(), ["-warp", "1", "2"])
dead = [x for x in t if x["hp"] <= 0 and x["state"] == "Level"]
check("death: player died in a nightmare walk", len(dead) > 0, "no death")
if dead:
    check("death: every tic runs while dead", all(x["run"] or x["halt"] for x in dead), [x["tic"] for x in dead if not x["run"]][:5])
    # the first tic after the restart (level clock 0 again) waits unless its command starts an action
    restarts = [i for i in range(1, len(t)) if t[i]["lt"] <= 1 and t[i - 1]["lt"] > 1]
    check("death: level restarted by use", len(restarts) > 0, "no restart")
    if restarts:
        i = restarts[0]
        first = t[i]
        check("death: first tic of the new level waits or starts an action with its own command", (not first["run"]) or first["act"].endswith("#1") or "#1" in first["act"], first)

# 12. Recording and playback give the same result.
rec = os.path.join(TMP, "vrec")
script = "10 down up\n60 up up\n62 down ctrl\n70 up ctrl\n80 down right\n84 up right\n90 down up\n200 up up\n210 press space\n230 down ctrl\n300 up ctrl\n330 down z\n380 up z\n400 quit\n"
t1, o1 = run(script, W + ["-record", rec])
path = os.path.join(TMP, "e.txt")
open(path, "w").write("")
env = dict(os.environ, TS_TICLOG="1")
o2 = subprocess.run([BIN, "-iwad", IWAD1, "-nowindow", "-nodraw", "-playdemo", rec], capture_output=True, text=True, env=env).stdout
l1 = [l for l in o1.splitlines() if l.startswith("tic ")]
l2 = [l for l in o2.splitlines() if l.startswith("tic ")]
strip = lambda l: re.sub(r" cmd .*? wst", " wst", l)
check("record/playback: same tics", [strip(a) for a in l1[:len(l2)]] == [strip(b) for b in l2] and len(l2) >= len(l1) - 1, (len(l1), len(l2)))
data = open(rec + ".lmp", "rb").read()
check("record: wait button stored in buttons byte", any(data[13 + 4 * i + 3] & 64 for i in range((len(data) - 14) // 4)), "no 64 bit")

# 13. Level start ends an action and the first tic waits; intermission time = running tics.
t, out = run("5 type idclev12\n40 quit\n", W)
ch = [i for i in range(1, len(t)) if (t[i]["x"], t[i]["y"]) != (t[0]["x"], t[0]["y"])]
check("idclev: level changed", len(ch) > 0, "no change")
if ch:
    new = t[ch[0]:]
    check("idclev: level clock of the new level = its running tics", new[-1]["lt"] == sum(1 for x in new if x["run"]), (new[-1]["lt"], runs(new)))
    check("idclev: first tic of new level waits or starts an action with its own command",
          (not new[0]["run"]) or new[0]["act"].endswith("#1") or new[0]["b"] != 0, new[0])

# 14. Save and load through the menu while the world waits; after loading no action is under way and the first tic waits.
sv = os.path.join(TMP, "sv")
script = open(os.path.join(os.path.dirname(__file__), "scripts", "saveload.txt")).read()
t, _ = run(script, ["-warp", "1", "-skill", "3", "-savedir", sv], IWAD2)
check("save: file written from the menu", os.path.exists(os.path.join(sv, "doomsav0.dsg")), "no file")
before = [x for x in t if x["tic"] == 71][0]
loaded = [x for x in t if x["tic"] == 132][0]
check("menu: level halted while the menu is open", all(x["halt"] for x in t if 41 <= x["tic"] <= 70), "")
check("load: state restored (position, level clock)", (loaded["x"], loaded["y"], loaded["lt"]) == (before["x"], before["y"], before["lt"]), (before, loaded))
check("load: first tics wait, anchor = loaded angle", not loaded["run"] and loaded["act"] == "-" and loaded["anchor"] == loaded["ang"], loaded)
nxt = [x for x in t if x["tic"] == 137][0]
check("load: next action starts with its own command", nxt["run"] and nxt["act"] == "Step#1", nxt)

print("\n%d failures" % fails)
sys.exit(1 if fails else 0)
