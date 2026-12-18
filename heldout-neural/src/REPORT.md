# Neural Freedoom — the game logic as a neural network

Every tic of the game is computed by a fixed network: the game state and the player's command go in as numbers,
the next game state comes out. The network is made by a compiler (Python) from the rules of the spec. A C++ host
program runs the layers, draws the state with an ordinary renderer and reads keys (SDL2).

All art, levels and sounds come at run time from the Freedoom IWADs given with the spec. Nothing of the original game is included.

## How to build and play

```
make                                                         # host program: build/neural_freedoom (needs g++, SDL2, OpenMP)
tools/build_level.sh ~/spec/iwads/freedoom2.wad MAP03 build/map03   # compile the network for a level (≈ 15 min, see below)
build/neural_freedoom                                        # play MAP03 in a window (skill 3)
build/neural_freedoom --demo DEMO1                           # play back the recording DEMO1 of freedoom2.wad
build/neural_freedoom --demo DEMO1 --headless --tics 2100 --log build/log.txt   # without window, with a per-tic log
```

`make network` does the second line. It compiles in two stages. The first compile (≈ 1 min) gives the network
without level restarts. The host then runs that network's level start 256 times, once for each random index at the
start, and keeps the resulting states. The second compile folds them into the `begin` block as the table for restarting
the level after the player's death (see "What the network is"). Another level:
`tools/build_level.sh ~/spec/iwads/freedoom2.wad MAP22 build/map22 --napps 1024 --skill 3`, then
`build/neural_freedoom --net build/map22 --demo DEMO3`. `--skill` is the skill index of the recording (0–4) and
`--napps` the number of applications per tic (default 320). DEMO3 has tics in which about 20 monsters walk at once
and needs more than 640.

Keys: arrows turn / walk, Shift runs, Alt + arrows (or A / D) strafe, Ctrl fires, Space or E uses, 1–7 select
weapons, Esc quits. The title bar and the console show tics per second.

Options: `--net PREFIX` (network files, default `build/map03`), `--wad FILE`, `--demo LUMP|FILE`, `--headless`,
`--tics N`, `--log FILE`, `--scale N`, `--shots N` (save a picture every N tics to `build/shots/`),
`--checkpoint N` (save the state every N tics to `build/ckpt/`), `--resume FILE TIC`, `--trace-tic N`
(print every application of tic N). `OMP_NUM_THREADS` sets the threads (default 16).

## What the network is

**State.** One vector of 40 207 integers (`build/map03.layout` lists every field): all objects (320 slots ×
37 fields), sectors, lines and sides that can change, movers (64 slots), the player, the weapon sprites, the random
index, counters, plus the work state of the network itself (a call stack of 24 frames with 12 registers, service
requests and results). The command of the tic is written into 4 fields of the state.

**Layers.** Four kinds, all exact integer arithmetic (64-bit):

| Layer | What it computes | Allowed operation |
|---|---|---|
| linear | `W·x + b`, W sparse with constant integer weights | matrix–vector product, addition |
| product | `x ⊙ y` of two vectors | (elementwise) vector product |
| ReLU / step | `max(x, 0)`, `x ≥ 0 ? 1 : 0` | elementwise ReLU, comparison |
| floor shift | `⌊x / 2^k⌋` | rounding |

(A prefix sum layer is the product with a constant triangular matrix; the runtime computes it as a running sum.)
Everything else — comparisons, selections `c ? a : b = b + c·(a−b)`, table lookups (one-hot vectors times constant
tables), fixed-point multiplication and division (restoring division with a fixed number of steps), angles,
the BSP descent, sorting by keys — is built from these layers by the compiler.

**Program of one tic** (fixed, the same for every tic):

1. block `begin` (7 layers) once: resets the call stack, checks that the previous tic finished and, if the player
   waits to be reborn and the recording presses use, restarts the level (chapter 01 §5.1);
2. block `step` (1178 layers) **320 times**.

The `step` block is one "application" of a small machine whose program counter, stack and registers are part of the
state. Each application runs *all* phases of the game rules (214 phases, each masked by "program counter equals
my number"), merges their results, and then the four shared services (object creation, the position check's line
part, traces, sight checks). A phase may call another phase (push), return, or jump; loops of the rules (the
thinkers of a tic, the steps of a movement, the rays of a shot, ...) become a sequence of applications. Nothing
outside the network looks at the state during a tic: the host only runs the blocks in this fixed order. When a
tic needs fewer applications, the remaining ones change nothing (program counter 0).

The start of a level is a second fixed program: block `setup` once, then block `setstep` (the `step` block plus the
level-start phases) 1500 times. It spawns the things of the map exactly as the rules say (including draws).

**How the weights were made:** everything is compiled; nothing was trained. The compiler (`src/net/`) traces the
rules written in a small Python DSL (`src/game/`) into a graph of the operations above, tracks the value range of
every node (so that no 64-bit overflow can happen, checked at compile time), groups the nodes by depth into layers
and writes the weights. The level's fixed geometry (lines, BSP, blockmap, reject table, sector tags) is folded into
constant weights; everything that can change during play is in the state.

## Size of the network (MAP03)

| | layers | matrix weights | biases | units |
|---|---:|---:|---:|---:|
| `step` (applied 320 times per tic) | 1178 | 8.35 M | 1.62 M | 6.84 M |
| `begin` (once per tic) | 7 | 0.18 M | — | 0.12 M |
| `setstep` (level start, 1500 times) | 1178 | 8.55 M | — | 7.02 M |

Per tic that is 7 + 320 × 1178 = 376 967 layer applications with the same 8.35 M weights (the weights of the `step`
block are reused in every application, like a recurrent network). Values of `units` are the numbers computed
per application; product layers have no weights (1.21 M products per application). Most of the `begin` block is the table of
level-start states used for the restart after death (one entry per random index; only four fields depend on it).

What takes the weights (`python3 tools/size_report.py`):

| part | matrix weights | biases | units | share of weights |
|---|---:|---:|---:|---:|
| service trace | 2661277 | 504140 | 2287560 | 31.9% |
| service sight | 1393832 | 338864 | 1185435 | 16.7% |
| phases in specials.py | 1210523 | 221789 | 1149312 | 14.5% |
| service cplines | 646775 | 222989 | 581305 | 7.7% |
| phases in combat.py | 560356 | 43464 | 356592 | 6.7% |
| phases in monsters2.py | 469574 | 73683 | 295177 | 5.6% |
| phases in tic.py | 301482 | 74541 | 278713 | 3.6% |
| phases in player.py | 251605 | 26660 | 125184 | 3.0% |
| phases in monsters.py | 236682 | 49148 | 212386 | 2.8% |
| machine (frames, merge) | 210553 | 48 | 41656 | 2.5% |
| phases in move.py | 173695 | 26182 | 156503 | 2.1% |
| service spawn | 148873 | 26278 | 113878 | 1.8% |
| phases in core.py | 88018 | 10009 | 57158 | 1.1% |
| phases in ?.py | 980 | 476 | 1508 | 0.0% |
| **total** | 8354225 | 1618271 | 6842367 | |

The traces (shots, aiming, sliding along walls, using) and the sight checks are the biggest parts: they test
every line of the level against a segment in parallel, order the crossings exactly as the rules do and find the
first one that stops. Next come the sector specials (doors, lifts, stairs, switches... all vectorized over the
sectors and lines of the level) and the combat rules (noise propagation through all sectors, damage, blasts).

## How it was tested

* **Unit tests** against straightforward Python versions of the spec rules: fixed-point multiply / divide,
  truncating division (`tests/test_math.py`), point-to-angle and the BSP descent (`tests/test_geom.py`), the
  order-preserving compaction used by traces (`tests/test_compact.py`), the cell walk of traces against a
  step-by-step version on 3000 random traces including axis-aligned and cell-border cases (`tests/test_walk.py`),
  and the C++ runtime against the numpy reference executor of the compiled layers on real game states
  (`tests/test_runtime.py`, every state number must agree).
* **Self-checks inside the network.** A state counter `err` is raised whenever the network meets a case that it
  doesn't compute exactly (see "Limits" below): more than 128 crossings on a trace, more than 64 view-narrowing lines in
  a sight check, a full object pool, a 9th touched line (§05 14.1), a tic that doesn't finish within the 320
  applications, a phase that calls and returns in the same application, the reuse of an object slot that is still
  referenced, actions of monsters that aren't compiled, and a few capacity limits of sector specials. A run with
  `err 0` has stayed within the exactly computed part.
* **Playback of DEMO1** (MAP03, skill 3): all 2664 tics play with `err 0`. At most 227 of the 320 applications are
  used in one tic. The player kills 33 monsters, takes damage and dies at tic 2602; the recording ends 62 tics later.
  Ending shortly after a death is how recordings usually end, so this is good evidence that the playback stays in step
  to the end. More evidence: in 360 of the 606 tics in which the recording fires, a visible monster is within 10° of
  the aim (`tools/aim.py`: line of sight through one-sided walls only). Before the last fix (below) that was 64 of 606,
  and the player died at tic 1006.
* **Playback of DEMO3** (MAP22, skill 4, network with 1024 applications per tic): all 2743 tics play with `err 0`
  (at most 655 applications in one tic). The player kills 28 monsters and dies at tic 2609, 134 tics before the
  recording ends. In 475 of the 589 tics in which the recording fires, a visible monster is within 10° of the aim.
* **DEMO2 and DEMO4** are recordings with two players. The network handles one player only (see "Limits"), so they
  can't be played.
* **Reference checks of the services during the demos** (`tools/svccheck.py`): independent plain-Python versions of
  sight (05 §13, `tests/ref_sight.py`), traces with their stop rules for aiming, shots, use and sliding (05 §7–§10,
  `tests/ref_trace.py`), both parts of the position check (05 §3, `tests/ref_cp.py`) and the wall slide with its
  moves (05 §6, `tests/ref_slide.py`) were written from the spec without looking at the network's code. The tool runs
  the compiled network (numpy executor) through the whole recording and compares each of these on every request.
  Over the 2664 tics of DEMO1 that is 16 717 sight checks, 987 traces, 11 178 line checks, 11 176 object checks and
  161 slides; over the 2743 tics of DEMO3 46 665 sight checks, 933 traces, 111 143 line checks, 111 143 object
  checks and 156 slides. All agree. This found the last desync: the slide shortened the rest of the momentum by an extra raw
  2048 (05 §6 step 4).
* **Value ranges** (`tools/boundcheck.py`): runs tics with the numpy executor and checks every computed value of the
  active phases against the value range the compiler assumed for it. This found a compiler mistake: asserting a range
  could narrow the range of a shared node for every other reader. It is fixed; DEMO1 didn't depend on it.
* **Reviews against the spec**, chapter by chapter (monsters, weapons and damage, movement and sight, objects and the
  player, sectors and specials, the tic, random numbers and recordings), with fixes for what they found.
* **Restart after death** (01 §5.1): the level-start states folded into the network were compared with a real level
  start from the same random index; all fields are identical.
* **Regression:** after each change of the network, the per-tic log (player position, angle, health, weapon, kills,
  random index, error counter) of a demo run was compared with the log of the previous version; changes that should
  not change the game (speed work) gave identical logs.

There is no reference implementation of the whole game and no reference output of DEMO1. So beyond the checks of
single rules above, the playback can only be checked for plausibility: the player walks through doors, picks up
items, fights the monsters in front, no stuck positions, and the network never reports a case it can't compute.

## Speed

Far below the 35 tics per second of the original: **about 0.9 tics per second** (DEMO1, 16 threads, 96-core
machine; 0.27 tics/s with one thread, 0.5 with 4, 0.7 with 8, no gain above 16). The window shows the same rate in
its title bar, so the game can be played, but in slow motion.

The cost is fixed: each tic always runs all 320 applications of the 1178-layer `step` block, about 2.7 G weight
multiplications, however little happens. A quiet tic needs about 70 applications and the busiest tic of DEMO1 needs
227, but skipping the rest would be a branch on game values, which the task doesn't allow. One application reads
more than 100 MB of weights and indices, so the runtime is limited by memory bandwidth. Smaller weight types would help a
few times over, but not by the factor of 40 that would be needed.

## Limits

* Not compiled: Icon of Sin, its cubes (MAP30) and Commander Keen (MAP32) — their actions raise `err`. The last-boss
  rule of MAP07 raises `err` too. Nightmare / `-respawn` monster respawning and item respawning (deathmatch) are not
  compiled. Single player only; no saved games, menus, intermission or automap.
* Capacities (each raises `err` when exceeded, so a run can't silently go wrong): 320 objects, 64 movers, 128
  crossings per trace, 64 narrowing lines per sight check, 22 neighbor heights, 16 touched lines, a window of 32 lines
  for the floor-change search, 320 applications per tic.
* The overflow effects of chapter 05 §14 (9th touched line, 131st crossing) are not emulated (they raise `err`).
* The host program plays no sound (the network records which sounds start; they are not played).
* Speed: far below the 35 tics per second of the original (see above).

## Ambiguities and decisions

* **"Fixed weights" and the level geometry.** The spec asks for fixed weights; it doesn't say whether one network
  must serve every level. *Decision:* one network per level. The compiler folds the level's static geometry (lines, BSP,
  blockmap, reject, tags) into constant weights. The network for a level never changes while it is played, and
  `src/build.py` makes the network for any level of the IWAD. One network for all levels would need the geometry in
  the state and would be several times larger.
* **"Exact" and fixed capacities.** A fixed network has fixed-size arrays (objects, movers, crossings of a trace, ...),
  but the rules have no limits there. *Decision:* the capacities were chosen well above what the recordings need.
  Every one of them is checked inside the network, and going past one raises the state counter `err`, so a result is
  either exact or flagged. The same holds for the number of applications per tic (320).
* **Overflow effects of chapter 05 §14** (writing past the touched-line list or the crossing list) depend on memory
  that the spec doesn't describe. *Decision:* not emulated; they raise `err`.
* **References to removed objects.** The rules keep references (target, tracer, attacker, sound target) to objects
  that are removed later. In a fixed pool a removed slot is reused. *Decision:* the spawn service raises `err` when it
  hands out a slot that something still refers to, so a stale reference can never silently point to a new object.
* **"If the fire exists"** (arch-vile, 06 §6.6): the fire is a reference that may belong to an object removed
  meanwhile. *Decision:* "exists" means the reference is not empty. A removed fire can't be confused with a new object
  in its slot, because of the check above.
* **Sound** is outside the game logic. The network records which sound starts and where; the host doesn't play it
  (sound is optional in the task).

## Source

| Path | What |
|---|---|
| `src/net/dsl.py` | operations, value ranges, the building blocks (comparisons, lookups, fixed-point math, compaction) |
| `src/net/compile.py` | compiler: graph → layers, memory plan, network file; numpy reference executor |
| `src/net/machine.py` | the phase machine (program counter, call stack, registers, services) |
| `src/net/wad.py` | reads the IWAD and the level for the compiler |
| `src/game/*.py` | the rules: objects and states (`core`), movement and position checks (`move`), traces and sight (`trace`), combat (`combat`), player and weapons (`player`), monsters (`monsters`, `monsters2`), sectors and specials (`specials`), the tic and level start (`tic`) |
| `src/build.py` | compiles a level's network and its starting state |
| `src/runtime/nnet.cpp` | runs the layers (OpenMP) |
| `src/main.cpp` | host: recordings, keys, SDL window, conversion of the state into a picture |
| `src/render/` | the renderer (ordinary code, chapter 09) |
| `tests/`, `tools/` | tests, profiling and debugging tools |
