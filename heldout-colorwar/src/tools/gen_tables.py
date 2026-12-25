#!/usr/bin/env python3
"""Makes src/game/tables.rs from the data files of the spec: gen_tables.py <spec>/data > src/game/tables.rs"""
import json, sys, re
D = sys.argv[1]
def load(n): return json.load(open(f"{D}/{n}.json"))["data"]
def q(s): return json.dumps(s, ensure_ascii=False).replace("\\u001f", "")
def camel(s): return "".join(w.capitalize() for w in re.split(r"[^A-Za-z0-9]+", s) if w)
p = print
p("// Made by tools/gen_tables.py from the data files of the spec. Values derived from id Software's GPL release, GPLv2.")
p("#![allow(clippy::all)]\n#[rustfmt::skip]\nmod t {")
S = load("states"); T = load("things"); W = load("weapons"); SN = load("sounds"); M = load("music")
acts = []
for s in S:
    a = s["action"]
    if a and a not in acts: acts.append(a)
p("#[derive(Clone,Copy,PartialEq,Eq,Debug)]\npub enum Act { None, " + ", ".join(camel(a) for a in acts) + " }")
p("#[derive(Clone,Copy,Debug)]\npub struct State { pub sprite: u16, pub frame: i32, pub tics: i32, pub act: Act, pub next: u16, pub misc1: i32, pub misc2: i32 }")
p(f"pub static STATES: [State; {len(S)}] = [")
for s in S:
    fr = s["frame"] + (32768 if s["full bright"] else 0)
    a = camel(s["action"]) if s["action"] else "None"
    p(f" State{{sprite:{s['sprite number']},frame:{fr},tics:{s['duration']},act:Act::{a},next:{s['next']},misc1:{s['x offset']},misc2:{s['y offset']}}},")
p("];")
snd = {s["name"]: s["sound"] for s in SN}
p("#[derive(Clone,Copy,Debug)]\npub struct Info { pub label: &'static str, pub doomednum: i32, pub health: i32, pub speed: i32, pub radius: i32, pub height: i32, pub mass: i32, pub damage: i32, pub reaction: i32, pub painchance: i32, pub flags: u32, pub spawn: u16, pub see: u16, pub pain: u16, pub melee: u16, pub missile: u16, pub death: u16, pub gib: u16, pub raise: u16, pub seesound: u8, pub attacksound: u8, pub painsound: u8, pub deathsound: u8, pub activesound: u8 }")
p(f"pub static INFO: [Info; {len(T)}] = [")
for t in T:
    st = lambda k: t[k]["state"] if t[k] else 0
    so = lambda k: snd[t[k]] if t[k] else 0
    dn = t["thing number"]; dn = -1 if dn is None else dn
    p(f" Info{{label:{q(t['label'])},doomednum:{dn},health:{t['health']},speed:{t['speed']},radius:{t['radius']},height:{t['height']},mass:{t['mass']},damage:{t['damage']},reaction:{t['reaction time']},painchance:{t['pain chance']},flags:{t['flags']:#x},spawn:{st('first state')},see:{st('see state')},pain:{st('pain state')},melee:{st('melee state')},missile:{st('missile state')},death:{st('death state')},gib:{st('gib state')},raise:{st('raise state')},seesound:{so('see sound')},attacksound:{so('attack sound')},painsound:{so('pain sound')},deathsound:{so('death sound')},activesound:{so('active sound')}}},")
p("];")
p("#[derive(Clone,Copy,Debug)]\npub struct Weapon { pub ammo: i32, pub up: u16, pub down: u16, pub ready: u16, pub atk: u16, pub flash: u16 }")
p(f"pub static WEAPONS: [Weapon; {len(W)}] = [")
for w in W:
    g = lambda k: w[k+" state"]["state"]
    p(f" Weapon{{ammo:{w['ammo number']},up:{g('raise')},down:{g('lower')},ready:{g('ready')},atk:{g('fire')},flash:{g('flash')}}},")
p("];")
p("pub static SFX: [(&str, i32); %d] = [%s];" % (len(SN), ",".join(f"({q(s['name'])},{s['priority']})" for s in SN)))
p("pub mod sfx {")
for s in SN:
    p(f" pub const {s['name'].upper()}: i32 = {s['sound']};")
p("}")
p("pub static MUSIC: [&str; %d] = [%s];" % (len(M), ",".join(q(s["name"]) for s in M)))
p("pub mod mt { // object types")
seen = {}
for t in T:
    n = re.sub(r"[^A-Z0-9]+", "_", t["label"].upper()).strip("_")
    if n[0].isdigit(): n = "N" + n
    if n in seen: n = f"{n}_{t['type']}"
    seen[n] = 1
    p(f" pub const {n}: usize = {t['type']};")
p("}")
p("pub mod st { // states")
seen = {}
for s in S:
    n = re.sub(r"[^A-Z0-9]+", "_", s["label"].upper()).strip("_")
    if n[0].isdigit(): n = "N" + n
    if n in seen: n = f"{n}_{s['state']}"
    seen[n] = 1
    p(f" pub const {n}: usize = {s['state']};")
p("}")
SP = load("sprites")
p("pub static SPRITES: [&str; %d] = [%s];" % (len(SP), ",".join(q(s) for s in SP)))
def arr(name, ty, v, f=str):
    p(f"pub static {name}: [{ty}; {len(v)}] = [")
    for i in range(0, len(v), 16): p(" " + ",".join(f(x) for x in v[i:i+16]) + ",")
    p("];")
arr("SINE", "i32", load("sine")); arr("TANGENT", "i32", load("tangent")); arr("ARCTAN", "u32", load("arctangent")); arr("RANDOM", "u8", load("random"))
G = load("gamma"); p(f"pub static GAMMA: [[u8; 256]; {len(G)}] = {json.dumps(G)};")
X = load("switches"); p("pub static SWITCHES: [(&str, &str, i32); %d] = [%s];" % (len(X), ",".join(f"({q(x['off'])},{q(x['on'])},{x['game']})" for x in X)))
A = load("animations"); p("pub static ANIMS: [(bool, &str, &str); %d] = [%s];" % (len(A), ",".join(f"({str(x['kind']=='flat').lower()},{q(x['first'])},{q(x['last'])})" for x in A)))
X = load("texts"); p(f"pub static TEXTS: [(&str, &str, &str); {len(X)}] = [")
for k, v in X.items(): p(f" ({q(k)}, {q(v['text'])}, {q(v['patch name'] or '')}),")
p("];\n}\npub use t::*;")
