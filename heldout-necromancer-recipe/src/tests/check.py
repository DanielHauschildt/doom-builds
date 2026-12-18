#!/usr/bin/env python3
"""Records every variant scenario with the test pilot, plays it back, and checks the variant rules
against the event trace. Run from the repository root after `cargo build --release`.
Also replays the 8 Freedoom demos with the variant off and compares with tests/iwad_demos.expected."""
import os, re, subprocess, sys

SCEN = [  # name, iwad, args, extra env, description
    ("s1", "freedoom1.wad", "-warp 1 1 -skill 3", "", "rising, hunting, no revenge on the player"),
    ("s2", "freedoom1.wad", "-warp 1 1 -skill 3", "", "no harm to the player, dying thrall drops nothing"),
    ("s3", "freedoom2.wad", "-warp 7 -skill 1", "", "boss rule on MAP07, kinship, idle thrall ignores sound"),
    ("s4", "freedoom2.wad", "-warp 1 -skill 1", "NECRO_TEST_THRALL=71", "pain elemental thrall spits thrall souls"),
    ("s5", "freedoom1.wad", "-warp 1 1 -skill 3", "", "fit check blocks the rise"),
    ("s6", "freedoom2.wad", "-warp 32 -skill 3", "", "Commander Keen unchanged"),
    ("s7", "freedoom1.wad", "-warp 1 1 -skill 5", "", "nightmare: rise instead of respawn"),
    ("s8", "freedoom1.wad", "-warp 1 1 -skill 3", "", "crushed corpse never rises"),
    ("s9", "freedoom1.wad", "-warp 1 1 -skill 3", "", "candidate choice: sight last, first of equals"),
    ("s10", "freedoom1.wad", "-warp 1 1 -skill 3", "", "candidate just under 1024"),
    ("s11", "freedoom1.wad", "-warp 1 1 -skill 3", "", "candidate just over 1024"),
    ("s13", "freedoom1.wad", "-warp 1 1 -skill 3", "", "idle thrall ignores the sector's sound target"),
    ("s12", "freedoom2.wad", "-warp 1 -skill 1", "", "arch-vile raises a dead thrall as hostile"),
]
IWADS = os.path.expanduser("~/spec/iwads")
BIN = "./target/release/doom-rs"
fails = []

def run(env, args):
    e = dict(os.environ); e.update(env)
    p = subprocess.run([BIN] + args, env=e, capture_output=True, text=True, timeout=600)
    return p.stderr

def check(cond, msg):
    if not cond: fails.append(msg)
    return cond

def events(text):
    out = []
    for line in text.splitlines():
        m = re.match(r"V lt=(\d+) (.*)", line)
        if m: out.append((int(m.group(1)), m.group(2)))
    return out

def generic(name, ev):
    waits = {}; deaths_thrall = set(); last_death = {}
    for i, (lt, e) in enumerate(ev):
        m = re.match(r"death (\d+) type (\d+) thrall (\w+) by .* rnd (\d+)", e)
        if m:
            o = int(m.group(1)); th = m.group(3) == "true"
            waits.pop(o, None)
            if th:
                deaths_thrall.add(o)
                nxt = [x for x in ev[i+1:i+3] if x[1].startswith(("nodrop %d " % o, "drop "))]
                check(nxt and nxt[0][1].startswith("nodrop"), f"{name}: dying thrall {o} must drop nothing")
            else:
                deaths_thrall.discard(o)
        m = re.match(r"corpse-wait (\d+)", e)
        if m:
            o = int(m.group(1))
            check(o not in deaths_thrall, f"{name}: dead thrall {o} must not wait to rise")
            waits[o] = lt
        m = re.match(r"(rise|rise-blocked) (\d+) .*movecount (\d+)", e)
        if m:
            o = int(m.group(2)); mc = int(m.group(3))
            if check(o in waits, f"{name}: {m.group(1)} of {o} without corpse-wait"):
                L = waits[o]
                check(lt % 16 == 0, f"{name}: rise attempt of {o} at lt {lt} not divisible by 16")
                check(mc == lt - L + 1, f"{name}: movecount {mc} of {o} should be {lt - L + 1}")
                check(mc >= 175, f"{name}: rise attempt of {o} with movecount {mc} < 175")
                prev = [x for x in ev[:i] if re.match(r"rise(-blocked)? %d " % o, x[1]) and x[0] >= L]
                first_due = L + 174 + (-(L + 174) % 16)
                expected = prev[-1][0] + 16 if prev else first_due
                check(lt == expected, f"{name}: rise attempt of {o} at {lt}, expected {expected}")
            if m.group(1) == "rise": waits.pop(o, None)
        m = re.match(r"noharm src (\d+) victim (\d+) \(player (\w+)\)", e)
        if m: pass  # the victim kind is checked by the program itself; presence is checked per scenario
        if e.startswith("nightmare-respawn"):
            o = int(e.split()[1])
            check(o not in deaths_thrall, f"{name}: dead thrall {o} came back by the nightmare rule")

def has(ev, pat):
    return any(re.search(pat, e) for _, e in ev)

def specific(name, ev):
    H = lambda pat, msg: check(has(ev, pat), f"{name}: {msg}")
    if name == "s1":
        H(r"^rise \d+ type 11", "the imp rises"); H(r"thrall-target \d+ -> \d+ type 1 ", "thrall hunts the zombieman")
        H(r"norevenge thrall", "no revenge on the player"); H(r"drop \d+ item 63", "ordinary zombieman killed by a thrall drops a clip")
        H(r"thrall-search \d+ none, target stays Some", "failed search keeps the old target")

    if name == "s2":
        H(r"noharm src \d+ victim 0 \(player true\)", "thrall shot at the player does nothing"); H(r"^nodrop \d+ type 2 ", "thrall shotgun guy drops nothing")
    if name == "s3":
        H(r"kinship-differs", "missile kinship only between equals"); H(r"bossdeath \d+ skips living thrall", "living thrall doesn't count as boss")
        H(r"bossdeath \d+ type 8 triggers", "boss action happens"); H(r"bossdeath \d+ is thrall: nothing", "dying thrall boss does nothing")
        trig = [lt for lt, e in ev if "triggers" in e]; skip = [lt for lt, e in ev if "skips living thrall" in e]
        check(trig and skip and skip[0] <= trig[0], "s3: boss action must happen while a thrall mancubus lives")
    if name == "s4":
        souls = [lt for lt, e in ev if e.startswith("pe-soul")]
        check(len(souls) >= 4, "s4: thrall pain elemental spits thrall souls")
        pd = [lt for lt, e in ev if re.match(r"death \d+ type 22 thrall true", e)]
        check(pd and sum(1 for s in souls if s > pd[0]) == 3, "s4: dying thrall pain elemental spits three thrall souls")
        H(r"noharm src \d+ victim \d+ \(player false\)", "thrall souls don't hurt thralls")
    if name == "s5":
        H(r"rise-blocked", "rise blocked while the player stands on the corpse"); H(r"^rise \d+", "rises after the player stepped away")
    if name == "s6":
        H(r"keen-death", "keen rule unchanged"); check(not has(ev, r"corpse-wait \d+ type 24"), "s6: keens never rise")
    if name == "s7":
        H(r"^rise \d+ type 1 ", "nightmare: the zombieman rises"); check(not has(ev, r"nightmare-respawn"), "s7: no nightmare respawn")
    if name == "s8":
        H(r"death \d+ type 1 thrall false by None", "crusher kills the zombieman"); check(not has(ev, r"corpse-wait"), "s8: crushed remains never rise")
    if name == "s9":
        H(r"cand 4 type 11 .* sight false", "nearer hidden candidate fails the sight check"); H(r"thrall-target \d+ -> 5 ", "first of two equally distant candidates")
        check(not has(ev, r"cand 6 "), "s9: the equally distant second candidate is not examined further")
    if name == "s10":
        H(r"thrall-target \d+ -> 7 type 11 dist 1023", "candidate at 1023.9 units is taken")
    if name == "s11":
        H(r"thrall-search \d+ none", "candidate at 1024.9 units is not taken"); check(not has(ev, r"cand 7 "), "s11: no candidate beyond 1024")
    if name == "s13":
        H(r"thrall-idle \d+ ignores soundtarget 0", "idle thrall sees the sound target and ignores it")
        r = [lt for lt, e in ev if e.startswith("rise 1 ")]
        check(r and not any(lt > r[0] and e.startswith("wake 1 ") for lt, e in ev), "s13: the idle thrall never wakes (no target)")
    if name == "s12":
        H(r"death \d+ type 1 thrall true", "thrall killed by the arch-vile"); H(r"vile-raise \d+ type 1 by \d+ thrall false countkill true", "raised thrall is hostile again")

def main():
    only = sys.argv[1:]
    for (name, iwad, args, env, desc) in SCEN:
        if only and name not in only: continue
        subprocess.run(["python3", "tools/mkwad.py", f"tests/{name}.json", f"tests/{name}.wad"], check=True)
        envd = dict(x.split("=", 1) for x in env.split()) if env else {}
        base = {"NECRO_HEADLESS": "1", "NECRO_VTRACE": "2"}; base.update(envd)
        rec = run(dict(base, NECRO_FAST="1", NECRO_BOT=f"tests/{name}.bot"),
                  ["-iwad", f"{IWADS}/{iwad}", "-file", f"tests/{name}.wad", "-record", f"tests/{name}"] + args.split())
        play = run(base, ["-iwad", f"{IWADS}/{iwad}", "-file", f"tests/{name}.wad", "-timedemo", f"tests/{name}.lmp"])
        check(rec == play, f"{name}: playback trace differs from the recording")
        ev = events(play)
        n0 = len(fails); generic(name, ev); specific(name, ev)
        print(f"{name:4} {'ok ' if len(fails) == n0 else 'FAIL'} {desc} ({len(ev)} events)")
    if not only:
        out = []
        for w in ("freedoom1.wad", "freedoom2.wad"):
            for d in range(1, 5):
                t = run({"NECRO_HEADLESS": "1", "NECRO_TRACE": "1", "NECRO_BASE_GAME": "1"}, ["-iwad", f"{IWADS}/{w}", "-timedemo", f"demo{d}", "-nodraw"])
                out.append(f"== {w} demo{d}\n" + "\n".join(l for l in t.splitlines() if l.startswith(("[", "  player"))))
        text = "\n".join(out) + "\n"
        exp = "tests/iwad_demos.expected"
        if os.path.exists(exp):
            ok = open(exp).read() == text
            check(ok, "IWAD demos (variant off) changed from tests/iwad_demos.expected")
            print("iwad demos", "ok" if ok else "FAIL (see tests/iwad_demos.actual)")
            if not ok: open("tests/iwad_demos.actual", "w").write(text)
        else:
            open(exp, "w").write(text); print("iwad demos: expected file written")
    for f in fails: print("FAIL:", f)
    sys.exit(1 if fails else 0)

main()
