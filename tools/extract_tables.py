#!/usr/bin/env python3
"""Extract Doom's data tables from the GPL linuxdoom-1.10 source into JSON.

Usage: python3 -I extract_tables.py <path/to/linuxdoom-1.10> <out-dir>

Every table is copied value-for-value; enum names are kept alongside their
numeric index so the JSON is self-describing. Run it again to verify.
"""
import json, re, sys
from pathlib import Path

SRC = Path(sys.argv[1]); OUT = Path(sys.argv[2]); OUT.mkdir(parents=True, exist_ok=True)
FRACUNIT = 1 << 16


def read(name):
    t = SRC.joinpath(name).read_text(encoding="latin-1")
    t = re.sub(r"/\*.*?\*/", "", t, flags=re.S)
    return re.sub(r"//[^\n]*", "", t)


def block(text, start_pat):
    """Return the text between the '{' after start_pat and its matching '}'."""
    m = re.search(start_pat, text)
    if not m:
        raise SystemExit(f"not found: {start_pat}")
    i = text.index("{", m.end() - 1 if text[m.end() - 1] == "{" else m.end())
    depth, j = 0, i
    while True:
        c = text[j]
        if c == "{": depth += 1
        elif c == "}":
            depth -= 1
            if depth == 0: return text[i + 1:j]
        j += 1


def split_top(s):
    """Split on commas at brace depth 0; strip outer braces of each item."""
    items, depth, cur = [], 0, ""
    for c in s:
        if c == "{": depth += 1
        if c == "}": depth -= 1
        if c == "," and depth == 0:
            items.append(cur.strip()); cur = ""
        else:
            cur += c
    if cur.strip(): items.append(cur.strip())
    return items


def unbrace(s):
    s = s.strip()
    return s[1:-1] if s.startswith("{") and s.endswith("}") else s


def enum_list(text, enum_name):
    body = block(text, r"typedef\s+enum\s*\{" if enum_name is None else
                 r"typedef\s+enum\s*\{(?=[^}]*\}\s*" + enum_name + r"\s*;)")
    names, val, out = [], -1, {}
    for item in split_top(body):
        if not item: continue
        if "=" in item:
            n, v = [x.strip() for x in item.split("=", 1)]
            val = int(eval(v, {}, dict(out)))
        else:
            n = item; val += 1
        out[n] = val; names.append(n)
    return names, out


def find_enum(text, last_member):
    """Find the enum containing a given member (robust to typedef style)."""
    for m in re.finditer(r"typedef\s+enum\s*\{", text):
        body = block(text[m.start():], r"typedef\s+enum\s*\{")
        if re.search(r"\b" + last_member + r"\b", body):
            names, val, out = [], -1, {}
            for item in split_top(body):
                if not item: continue
                if "=" in item:
                    n, v = [x.strip() for x in item.split("=", 1)]
                    val = int(eval(v.replace("<<", "<<"), {}, dict(out)))
                else:
                    n = item; val += 1
                out[n] = val; names.append(n)
            return names, out
    raise SystemExit(f"enum with {last_member} not found")


info_h, info_c = read("info.h"), read("info.c")
sounds_h, sounds_c = read("sounds.h"), read("sounds.c")
mobj_h = read("p_mobj.h")

sprites, spr = find_enum(info_h, "SPR_TLP2")
statenames, st = find_enum(info_h, "S_TECH2LAMP4")
mobjtypes, mt = find_enum(info_h, "MT_MISC86")
sfxnames, sfx = find_enum(sounds_h, "sfx_radio")
musnames, mus = find_enum(sounds_h, "mus_dm2int")

# MF_ flags are an enum of explicit values in p_mobj.h
mf = {}
for n, v in re.findall(r"\b(MF_\w+)\s*=\s*([^,\n]+)", mobj_h):
    mf[n] = int(eval(v.strip(), {}, dict(mf)))

symbols = {**spr, **st, **mt, **sfx, **mus, **mf, "FRACUNIT": FRACUNIT, "NULL": 0, "false": 0, "true": 1}


def ev(expr):
    e = expr.strip()
    return int(eval(e, {}, symbols))


# ---- states ----
states = []
for i, item in enumerate(split_top(block(info_c, r"state_t\s+states\s*\[\s*NUMSTATES\s*\]\s*=\s*\{"))):
    f = split_top(unbrace(item))
    sprite, frame, tics, action, nxt, m1, m2 = f
    action = unbrace(action).strip()
    states.append({
        "index": i, "name": statenames[i], "sprite": sprite.strip(), "sprite_index": spr[sprite.strip()],
        "frame": ev(frame) & 0x7fff, "fullbright": bool(ev(frame) & 0x8000), "frame_raw": ev(frame),
        "tics": ev(tics), "action": None if action in ("NULL", "") else action,
        "nextstate": nxt.strip(), "nextstate_index": st[nxt.strip()], "misc1": ev(m1), "misc2": ev(m2)})
assert len(states) == len(statenames) - 1, (len(states), len(statenames))  # minus NUMSTATES

# ---- mobjinfo ----
fields = ["doomednum", "spawnstate", "spawnhealth", "seestate", "seesound", "reactiontime", "attacksound",
          "painstate", "painchance", "painsound", "meleestate", "missilestate", "deathstate", "xdeathstate",
          "deathsound", "speed", "radius", "height", "mass", "damage", "activesound", "flags", "raisestate"]
mobjinfo = []
for i, item in enumerate(split_top(block(info_c, r"mobjinfo_t\s+mobjinfo\s*\[\s*NUMMOBJTYPES\s*\]\s*=\s*\{"))):
    f = split_top(unbrace(item))
    assert len(f) == len(fields), (i, f)
    rec = {"index": i, "name": mobjtypes[i]}
    for k, v in zip(fields, f):
        v = v.strip()
        rec[k] = ev(v)
        if k.endswith("state") or k.endswith("sound"):
            rec[k + "_name"] = v
        if k == "flags":
            rec["flags_names"] = [x.strip() for x in v.split("|")] if v != "0" else []
    mobjinfo.append(rec)
assert len(mobjinfo) == len(mobjtypes) - 1

# ---- sprite names ----
sprnames = [s.strip().strip('"') for s in split_top(block(info_c, r"char\s*\*\s*sprnames\s*\[[^\]]*\]\s*=\s*\{"))]
sprnames = [s for s in sprnames if s and s != "0" and s != "NULL"]

# ---- sounds ----
sfxinfo = []
for i, item in enumerate(split_top(block(sounds_c, r"sfxinfo_t\s+S_sfx\s*\[\s*\]\s*=\s*\{"))):
    f = [x.strip() for x in split_top(unbrace(item))]
    name = f[0].strip('"')
    singularity = f[1] if len(f) > 1 else "0"
    priority = f[2] if len(f) > 2 else "0"
    link = f[3] if len(f) > 3 else "0"
    pitch = f[4] if len(f) > 4 else "-1"
    volume = f[5] if len(f) > 5 else "-1"
    sfxinfo.append({"index": i, "enum": sfxnames[i], "name": name, "singularity": ev(singularity),
                    "priority": ev(priority), "link": None if link in ("0", "NULL") else link.lstrip("&").split("[")[-1].rstrip("]"),
                    "link_pitch": ev(pitch), "link_volume": ev(volume)})
musicinfo = []
for i, item in enumerate(split_top(block(sounds_c, r"musicinfo_t\s+S_music\s*\[\s*\]\s*=\s*\{"))):
    f = [x.strip() for x in split_top(unbrace(item))]
    musicinfo.append({"index": i, "enum": musnames[i], "name": f[0].strip('"')})

# ---- weapons ----
d_items_c, doomdef_h = read("d_items.c"), read("doomdef.h")
am_names, am = find_enum(doomdef_h, "am_noammo")
symbols.update(am)
weaponinfo = []
wnames = ["wp_fist", "wp_pistol", "wp_shotgun", "wp_chaingun", "wp_missile", "wp_plasma", "wp_bfg", "wp_chainsaw", "wp_supershotgun"]
for i, item in enumerate(split_top(block(d_items_c, r"weaponinfo_t\s+weaponinfo\s*\[\s*NUMWEAPONS\s*\]\s*=\s*\{"))):
    f = [x.strip() for x in split_top(unbrace(item))]
    keys = ["ammo", "upstate", "downstate", "readystate", "atkstate", "flashstate"]
    rec = {"index": i, "name": wnames[i]}
    for k, v in zip(keys, f):
        rec[k] = ev(v); rec[k + "_name"] = v
    weaponinfo.append(rec)

# ---- tables.c ----
tables_c = read("tables.c")
def int_array(pat):
    return [int(x, 0) for x in split_top(block(tables_c, pat)) if x]
finetangent = int_array(r"int\s+finetangent\s*\[\s*4096\s*\]\s*=\s*\{")
finesine = int_array(r"int\s+finesine\s*\[\s*10240\s*\]\s*=\s*\{")
tantoangle = int_array(r"angle_t\s+tantoangle\s*\[\s*2049\s*\]\s*=\s*\{")
assert (len(finetangent), len(finesine), len(tantoangle)) == (4096, 10240, 2049)

rndtable = [int(x) for x in split_top(block(read("m_random.c"), r"rndtable\s*\[\s*256\s*\]\s*=\s*\{")) if x]
assert len(rndtable) == 256

# ---- switches & animated textures ----
p_switch_c, p_spec_c = read("p_switch.c"), read("p_spec.c")
switches = []
for item in split_top(block(p_switch_c, r"switchlist_t\s+alphSwitchList\s*\[\s*\]\s*=\s*\{")):
    f = [x.strip().strip('"') for x in split_top(unbrace(item))]
    if not f[0] or f[0] == "\\0": continue  # terminator
    switches.append({"name1": f[0], "name2": f[1], "episode": int(f[2])})
anims = []
for item in split_top(block(p_spec_c, r"animdef_t\s+animdefs\s*\[\s*\]\s*=\s*\{")):
    f = [x.strip().strip('"') for x in split_top(unbrace(item))]
    if len(f) < 4: continue  # {-1} terminator
    anims.append({"istexture": f[0] in ("true", "1"), "endname": f[1], "startname": f[2], "speed": int(f[3])})

# ---- gamma correction (v_video.c) ----
gamma_rows = split_top(block(read("v_video.c"), r"gammatable\s*\[\s*5\s*\]\s*\[\s*256\s*\]\s*=\s*\{"))
gammatable = [[int(x) for x in split_top(unbrace(r)) if x] for r in gamma_rows if r]
assert len(gammatable) == 5 and all(len(r) == 256 for r in gammatable)

notice = ("Extracted from id Software's DOOM source (linuxdoom-1.10), GPLv2. "
          "Values are exact; do not edit by hand.")

def dump(name, obj):
    OUT.joinpath(name).write_text(json.dumps({"_license": notice, "data": obj}, indent=1))

dump("states.json", states)
dump("mobjinfo.json", mobjinfo)
dump("sprnames.json", sprnames)
dump("sfx.json", sfxinfo)
dump("music.json", musicinfo)
dump("weaponinfo.json", weaponinfo)
dump("finesine.json", finesine)
dump("finetangent.json", finetangent)
dump("tantoangle.json", tantoangle)
dump("rndtable.json", rndtable)
dump("switches.json", switches)
dump("animdefs.json", anims)
dump("mobjflags.json", mf)
dump("gammatable.json", gammatable)
dump("enums.json", {"sprites": sprites[:-1], "states": statenames[:-1], "mobjtypes": mobjtypes[:-1],
                    "sfx": sfxnames[:-1], "music": musnames[:-1], "ammo": am_names})
print(f"states={len(states)} mobjinfo={len(mobjinfo)} sprites={len(sprnames)} sfx={len(sfxinfo)} "
      f"music={len(musicinfo)} weapons={len(weaponinfo)} switches={len(switches)} anims={len(anims)} mf={len(mf)}")
