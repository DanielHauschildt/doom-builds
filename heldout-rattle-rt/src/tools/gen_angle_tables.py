#!/usr/bin/env python3
"""Writes src/fixed/specs/AngleTables.antt from the spec's sine.json, tangent.json
and arctangent.json.  Usage: tools/gen_angle_tables.py SPEC_DATA_DIR > src/fixed/specs/AngleTables.antt"""
import json, sys

def load(name):
    with open(f"{sys.argv[1]}/{name}.json") as f:
        return json.load(f)["data"]

def integer(v):
    return f"pos {v}" if v >= 0 else f"negsuc {-v - 1}"

def table(name, typ, values, show):
    out = [f"abbrev pub {name} : List {typ}", f"{name} = ["]
    items = [show(v) for v in values]
    for i in range(0, len(items), 12):
        last = i + 12 >= len(items)
        out.append("    " + ", ".join(items[i:i + 12]) + ("" if last else ","))
    out.append("  ]")
    return "\n".join(out)

print("""-- The angle tables of spec chapter 02 §4, copied from the spec's data files sine.json,
-- tangent.json and arctangent.json (in order).

from RattleIntegers.Integer use negsuc, pos, ℤ
from Prim.Native.Nat use ℕ
from std.List use List, [], ◌∷◌
""")
print(table("sine_values", "ℤ", load("sine"), integer))
print()
print(table("tangent_values", "ℤ", load("tangent"), integer))
print()
print(table("arctangent_values", "ℕ", load("arctangent"), str))
print()
