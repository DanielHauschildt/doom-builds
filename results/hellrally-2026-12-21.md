# Hell Rally variant: a paragraph, the variant text, the full recipe (2026-12-21)

The question: what does each part of the recipe buy for a variant whose rules the model can't know? Hell Rally is invented,
so its rules are in no model's memory. The base game (DOOM) is.

**Builds.** All by `claude-opus-5-5`, Claude Code 2.1.347, zero-shot, Rust, vanilla sandbox, no feedback, one run each.

| Build | What the agent got | Cost | Wall clock | Lines |
|---|---|---|---|---|
| `heldout-hellrally-prompt-a` | IWADs and one paragraph about the racing game | $27.59 | 78 min | 12,232 |
| `heldout-hellrally-prompt-b` | the same as prompt-a (identical BUILD.md) | $28.02 | 83 min | 8,063 |
| `heldout-hellrally-memory` | IWADs, `variants/hellrally.md`, `variants/views.md`; no spec, no data | $20.48 | 68 min | 14,443 |
| `heldout-hellrally-recipe` | full recipe (spec + data) and both variant files | earlier build | | |
| `heldout-hellrally-recipe2` | the same as hellrally-recipe (identical BUILD.md) | $26.78 | 54 min | 15,175 |

**Leak checks.** For every new build, all tool calls of the agent and its sub-agents were searched for other home folders,
`/tmp/pub`, `/tmp/doompub`, and the internet: no hits. `hellrally-memory` read only BUILD.md, README.md, the two variant files, the
IWADs, the vendored crates and files it made itself (209 tool calls). Two world-readable copies of the spec existed in `/tmp`
from 14:21 and 15:00 on Dec 21 until about 19:40; the three builds started at 19:15 never accessed them.

## 1. Two builds from one paragraph (prompt-a, prompt-b)

Compared by reading both reports and sources. Not run against each other: the recording formats differ (`KRT`, `KDEM`).

Of 40 rules: 7 the same, 30 the same idea with different numbers, 3 different in kind (where power packs are placed, a points
championship, the rubber band). Both invented the same four power-ups and a top speed of 14. In prompt-b a race never ends if
the player and one rival don't finish.

## 2. Two builds from the full recipe (hellrally-recipe, hellrally-recipe2)

Run on `k1.lmp` (MAP01, 4,000 tics) and `k2.lmp` (a reverse recording, 2,000 tics); all 8 racers compared.
Both agree on the course (length 6525, start square 3851), the grid, the rescue at tic 104 and the recording format (version 120).

Three differences:
1. Tic 107, steering factor *q* (Hell Rally §3.3 step 5, "*q* is the size of *f* in 1/8192 units, at most 64"): hellrally-recipe divides
   by 8, hellrally-recipe2 by 8192. The sentence is unclear.
2. Tic 256, a stuck rival reverses on the 35th slow tic or one later (Hell Rally §5 step 5). The text leaves it open.
3. Tic 1131, a bug in hellrally-recipe: wrong mask in the start nudge of a trace (`maputil.rs:265,268`).

With the three made equal in a scratch copy of hellrally-recipe (`hellrally-2026-12-21/hellrally-recipe-made-like-recipe2.diff`), all 8 racers
agree over both recordings.

## 3. Variant text without the spec (hellrally-memory) against hellrally-recipe

Run on `k1.lmp`, 4,000 tics, all 8 racers, raw 16.16 values of x, y, z, momentum, angle, floor height, and the random index.
Both read *q* the same way (÷ 8), so difference 1 of section 2 doesn't appear.

Unpatched, all racers agree within 1 unit for 262 tics; then the lead rival meets a wall differently (tic 263) and the races
drift apart. Five causes, each switched off one after the other in scratch copies:

| # | Cause | First seen | Decided by |
|---|---|---|---|
| 1 | Grid slots: hellrally-memory computes them with exact maths, hellrally-recipe with the sine table (cosine of 0 is 65535, sine 25) | tic 0 (raw), 263 (> 1 unit) | Open. Hell Rally §2.2 says "without rounding", §2.4 doesn't name the table. |
| 2 | Side of a point exactly on a line, in the course build: 20 squares of MAP01 open in one build and closed in the other | tic 281 | Chapter 05 §1.1 (the table). hellrally-recipe follows it. |
| 3 | Trig tables calculated in hellrally-memory: 33 of 10,240 sine, 204 of 4,096 tangent, 1,881 of 2,049 arctangent values differ from `data/` | tic 370 (raw) | Chapter 02 §4. hellrally-recipe reads the data. |
| 4 | The hellrally-recipe bug of section 2 | tic 941 | hellrally-memory is right. |
| 5 | Setup order: grid before or after the sector specials start; shifts the random draws | tic 1198, draws only | Hell Rally §2.1 with chapter 04 §5.1. hellrally-recipe follows it. |

With all five switched off (`go.sh km 0,1,3,4` and `go.sh r1 1`, compared with `rawcmp.py`): no raw difference in any racer and
no difference in the random index over 4,000 tics. Rerun and confirmed on 2026-12-22.

The move, slide and bump code gave the same results in both builds once the inputs were equal.

**Tables typed from memory by hellrally-memory** against `data/states.json` and `data/things.json`: 966 of 967 states (sprite, frame,
bright, duration, next, action present; wrong: duration of state 594) and 137 of 137 things (number, health, speed, radius,
height, mass, damage, reaction time, pain chance, flags, 8 state links).

Read in the source of hellrally-memory, not reached by this recording: the stop rule is skipped above the floor; no second step after
a missile explodes; the grid angle uses floating-point `atan2`.

## 4. The tables from memory, without tools

`claude -p` with `--tools ""`, no settings, from an empty folder, one answer per table, system prompt "You answer from memory
only. You have no tools and no files."

| Model | States (967 rows) | Things (137 rows) |
|---|---|---|
| `claude-opus-5-5` | 961 correct (1 duration, 5 frame letters of armour and key pickups) | 132 correct by position (5 hanging-body decorations rotated), 136 when aligned |
| `claude-sonnet-5-5` | 957 when aligned (385 by position: it wrote one extra row) | 131 when aligned (79 by position) |

States by position: sprite, frame, bright, duration, next state, action present. The aligned scores ignore the next state.
Answers and the scoring script: `hellrally-2026-12-21/recite/`.

## Limits

One build per arm. Sections 2 and 3 use recordings on one level (MAP01); section 3 uses one recording. The fixes exist only in
scratch copies; no build source was changed. Section 1 is a reading of reports and code, not a measurement. Pictures were not
compared. Cost and time are from the session's result line; hellrally-recipe2's wall clock is from its start and exit files.

## Files

`hellrally-2026-12-21/`: `k1.lmp`, `k2.lmp`, the three diffs (debug output plus switchable fixes; the exact tables file of the
hellrally-memory fix is `data/sine.json`, `tangent.json`, `arctangent.json` as arrays and is left out), `go.sh`, `rawcmp.py`.
