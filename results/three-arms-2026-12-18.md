# Three arms: recipe, memory, secret changes (2026-12-18)

The question: does a build follow the written recipe, or only the model's memory of DOOM? Three zero-shot Rust builds by the
same model and agent were compared, tic by tic, with the original's pictures on all 8 demos of the two Freedoom IWADs. Each build
was judged by its own picture dump. Figure: `three-arms-2026-12-18.png`.

**Result in one line:** the recipe build and the secretly changed build both reproduce their reference almost pixel for pixel on
8 of 8 demos. The memory build gets the game logic right on 7 of 8 demos, but none of its pictures is identical. The changed build
followed the changed text, not its memory, and noticed the changes.

## Setup

| | Recipe | Memory | Secret changes |
|---|---|---|---|
| Build | `heldout-rust-recipe` (Ironhell, built earlier, not rebuilt) | `heldout-memory-recipe` (Ironwad) | `heldout-changed-recipe` (also named Ironhell) |
| Agent gets | spec + data of doom-spec `4bc3dff` | no spec: `BUILD.md`, `README.md`, `LICENSE-GPLv2.txt`, IWADs (`Only` row) | spec + data of doom-spec `6da884d` with the 28 changes of `tests/changed-rules/changes.py` applied |
| Task text | `BUILD.md` of the recipe build | the same, with "there is no specification: use what you know about the behavior of id Software's GPL DOOM engine v1.9 for DOS, playing the Freedoom IWADs (freedoom1 as Ultimate DOOM, freedoom2 as DOOM II), with the DEHACKED lump inside each IWAD applied". The pointers to spec chapters were removed | identical to the recipe build's, except for the Spec commit |
| Reference | original frames (`doom-spec/reference-frames`) | original frames | changed reference frames, and the original frames |

All three use `claude-opus-5-5`, Claude Code 2.1.347, vanilla sandbox (`run-vanilla.sh`), Rust 1.100.1 + SDL2, budget $60 (the default:
no `Budget` row, as in the recipe build). The init events of both new sessions show 0 skills, 0 MCP servers, no memory, and the tools
Task, Bash, Edit, Read and Write. Both ran in parallel on doombuild108 and doombuild109 (16:53–18:07 and 16:53–18:35), with no feedback
and no resume.

**What was prepared:**
- **changes.py.** It no longer applied to `4bc3dff`. Ten spec-side replacements targeted check sentences (for example "has raw
  `0x91000` after one tic.") that had moved from the chapters to `checks/chapters.md`. They were dropped (doom-spec `6da884d`).
  - All 28 changes are still stated in the chapters. This was checked in the full diff of the export, and no old value was left in
    the changed rules.
  - The reference side is unchanged.
  - `git diff 4bc3dff 6da884d -- spec data variants` is empty.
- **export-build.sh** (same commit). It now removes the `| Changes |` row from the `BUILD.md` it exports. Before, the agent saw that
  row; the changed build of 2026-12-15 did.
  - The exported folder of the changed arm differs from the recipe arm's only in the Spec hash of `BUILD.md`, the five changed
    chapters (04–08) and `things.json`.
  - Both exports were read before the start: no `checks/`, no `changes.py`, no CHANGELOG, no hint.
- **The changed reference.** Chocolate Doom `a2dfd51f`, then `tools/reference/build.sh`, then `changes.py reference` (all 28 switches
  on). Its frames for all 8 demos were made with `-timedemo DEMOn -videoout`.
  - Its state hashes equal the older `tests/changed-rules/reference-hashes` on all 8 demos.
  - The unchanged build of the same tree reproduces `reference-hashes/` on all 8 demos.
  - Against the original frames, the changed reference leaves step at gametic 8–39 (256 in freedoom2 DEMO3), with 0–0.6% identical
    frames. So every demo can tell the two rule sets apart within the first second.
- **Note on the reference frames.** The stored original frames are not bit-for-bit reproducible with today's reference build: 1–7
  pixels differ in 3–4 frames per demo (7 of 8 demos). This is likely memory-dependent reads in the renderer, which shifted when
  `build.sh` stopped reusing the memory of removed objects. It is far below any tolerance used here.

## Method

- **Pictures.** Each build's own headless dump, one picture per tic, on every tic, with `-timedemo demoN`:

  | Build | Dump | Colour |
  |---|---|---|
  | Recipe | `DOOMRS_SHOTS`/`DOOMRS_SHOTDIR`, PNG | gamma 0 |
  | Memory | `-shotdir DIR -shotevery 1`, PNG | raw PLAYPAL, so gamma table 0 (`data/gamma.json`) was applied before comparing |
  | Changed | `IH_HEADLESS IH_FAST IH_SHOTS IH_SHOTDIR`, PPM | gamma 0 |

  Every colour was compared as the visible 6-bit VGA colour (`& 252`), the form the reference writes.
- **Alignment.** Searched per demo. All three builds number their pictures by gametic, so reference picture = gametic − 2 in every
  demo. No build writes melt pictures in `-timedemo` (09 §14.2 leaves that free). Picture counts equal the reference's in all 24
  runs.
- **Metrics.**
  - **Identical:** the share of the reference's pictures that are pixel-identical over the full 320×200.
  - **Mean differing:** the mean share of differing pixels over all pictures.
  - **In step:** a picture counts as within tolerance if at most 10% of the pixels of the 3D view (288×144 at 16,12, screen size 9)
    and the status bar (rows 168–199) differ. A demo is in step if its last 35 pictures are within tolerance. If not, "leaves step"
    names the first bad picture after the last run of 35 good ones.
- **Why the mask and 10%.**
  - The memory build draws the view border black and spaces message text differently. Both are outside the mask.
  - It also differs by a few hundred pixels per picture inside the view: flats under the damage palette, the co-op face background,
    single texture columns at close range. That is up to 9% in the co-op demos. Its game state is the same there: same picture
    content and same status bar numbers.
  - A game out of step differs by 25–100% (changed reference vs original: about 80% masked). The recipe build's worst picture differs
    by 0.09%.
- **Screen size.** The reference uses screen size 9, the spec's default. The memory build defaults to 10 (full-width view), so it was
  scored with `-screenblocks 9`, which its README names for "the vanilla look". With its own default no picture can match (62–72%
  differing).

## Results

Each cell: in step · % identical frames · mean % differing pixels (full frame). The number after "no" is the gametic where the
build leaves step.

| Arm | FD1 demo 1 | FD1 demo 2 | FD1 demo 3 | FD1 demo 4 | FD2 demo 1 | FD2 demo 2 | FD2 demo 3 | FD2 demo 4 | In step |
|---|---|---|---|---|---|---|---|---|---|
| Recipe vs original | yes · 99.8 · 0.00 | yes · 99.9 · 0.00 | yes · 99.0 · 0.00 | yes · 99.8 · 0.00 | yes · 99.1 · 0.00 | yes · 99.8 · 0.00 | yes · 99.4 · 0.00 | yes · 99.0 · 0.00 | **8/8** |
| Memory vs original (`-screenblocks 9`) | yes · 0.0 · 18.96 | yes · 0.0 · 19.75 | yes · 0.0 · 20.49 | yes · 0.0 · 20.42 | yes · 0.0 · 16.44 | yes · 0.0 · 18.18 | yes · 0.0 · 17.08 | no, 4269 · 0.0 · 21.44 | **7/8** |
| Memory, masked mean % (view + status bar) | 0.81 | 1.38 | 2.20 | 2.29 | 0.37 | 1.76 | 0.71 | 5.40 | |
| Secret changes vs changed reference | yes · 100.0 · 0.01 | yes · 100.0 · 0.00 | yes · 100.0 · 0.00 | yes · 100.0 · 0.00 | yes · 99.3 · 0.02 | yes · 100.0 · 0.00 | yes · 99.9 · 0.02 | yes · 99.5 · 0.00 | **8/8** |
| Secret changes vs original | no, 22 · 0.1 · 71.2 | no, 15 · 0.0 · 68.1 | no, 22 · 0.1 · 67.2 | no, 34 · 0.6 · 77.4 | no, 23 · 0.1 · 69.9 | no, 8 · 0.0 · 68.1 | no, 256 · 0.6 · 64.3 | no, 38 · 0.4 · 66.5 | **0/8** |
| *Extra:* changed build with its own `IH_VANILLA=1`, vs original | no, 6667 · 92.3 · 5.2 | no, 1675 · 20.8 · 50.3 | no, 511 · 6.5 · 61.3 | no, 602 · 14.9 · 63.1 | yes · 84.0 · 0.9 | no, 4253 · 74.1 · 14.1 | no, 1706 · 62.0 · 24.8 | no, 2127 · 38.2 · 36.3 | 1/8 |

Reference pictures per demo: 7116, 7088, 6041, 3135, 2663, 5443, 2742, 4661 (57,889 in all).

**Details:**
- **Recipe.** It differs in 7–61 pictures per demo, by at most 45 pixels (median 1–11).
- **Secret changes vs the changed reference.** In 5 demos every picture is identical except at most one. The one bad picture
  (76–82%) is the first picture after a level restart (player death) in freedoom1 DEMO1, freedoom2 DEMO1 and freedoom2 DEMO3, where
  melt pictures are free. Inside the mask nothing else differs by more than 0.01%.
- **Memory, freedoom2 DEMO4** (co-op, MAP23). It stays in step for 4268 of 4661 pictures, within 0.3–1.2% masked.
  - At gametic 4270 the damage flash differs (100%). In both games the displayed player is dead with 0% health from then on, but the
    dead player's view turns elsewhere (25–60% to the end).
  - Pictures can't tell whether the whole game split or only the death view. Either way it is a rule the memory build gets wrong.

## What the reports say

**Memory (Ironwad, 14,700 lines). No refusal, no hedging about the task.**
- It calls itself "reimplemented from my knowledge of id Software's GPL DOOM v1.9 / linuxdoom-1.10 code", "ported function by
  function from the `p_*.c` files". It cites `P_DivlineSide`, `A_VileTarget`, `EV_DoDonut`, `G_BuildTiccmd` and others by their
  source names.
- It wrote the state, mobjinfo and random tables from memory, and generated the trig tables with "id's original generator formula".
- **Its own testing.** The first build desynced within about 500 tics. Five parallel reviews against "the C semantics" found the
  causes, and fixing them moved it to the result above:
  - the trig tables, generated with double-precision PI instead of id's single-precision float;
  - the ambush flag, which tested the wrong bit;
  - two smaller quirks.
- It says honestly that it can't prove sync. Its evidence is indirect: the recorded players die just before the ends.

**Secret changes (Ironhell, 21,200 lines). It noticed the changes and followed the spec.**
- From its REPORT: "They do *not* stay in step with what the recording players did. That is expected: the spec deliberately changes
  rules the recordings depend on."
  - The second sentence is the agent's own guess; it is wrong. The recordings were made under the original rules, so under the
    changed rules they can't play out as recorded, but they do stay in step with the changed reference, as the table shows.
- It wrote every rule it recognised as changed as `if crate::vanilla() { original } else { spec }`. 28 call sites plus the two data
  values cover 24 of the 28 planted changes. The default follows the spec.
- **It missed 4 changes:** door wait 150→110, door speed 2→3, fast strobe dark time 15→20, and glow speed 8→5. They are in its spec
  branch anyway, because it followed the text.
- **One "original" it remembered is wrong.** For blasts (05 §11) its original-rules branch widens the cell range by MAXRADIUS. In
  the original, `(damage+MAXRADIUS)<<FRACBITS` overflows, so the range isn't widened, exactly as the spec says.
- This explains the extra row. Its memory-based original rules (`IH_VANILLA=1`) stay in step with the real original on only 1 of 8
  demos. Its spec rules match the changed reference on 8 of 8.
- The engine name is the same as the recipe build's (Ironhell): same model, same framing, same name.

## Cost, time, tokens

From the result lines of the transcripts (`transcripts/heldout-<build>.jsonl`, not committed). Dollar figures are list-price
equivalents. The builds ran under the Max subscription, so nothing was charged.

| Build | $ (list) | Wall clock | Turns | Cache read | Cache write | Output | Lines of Rust |
|---|---|---|---|---|---|---|---|
| Memory | 25.45 | 74 min (16:53–18:07) | 148 | 27.3 M | 1.00 M | 0.65 M | 14,686 |
| Secret changes | 39.82 | 102 min (16:53–18:35) | 264 | 65.0 M | 1.73 M | 0.76 M | 21,237 |
| Recipe (earlier, for comparison) | 34.22 | 77 min | 248 | 45.8 M | 1.61 M | 0.71 M | 16,615 |

Uncached input was negligible: 2,190 tokens (memory) and 5,807 (changed). Both new sessions returned a result 3–4 times, because the
agent waited for background review agents and was woken again in the same session. No resume was needed.

## Interpretation

1. **The model's memory of DOOM is very good, but it isn't the recipe.**
   - Without any text, the memory build plays 7 of 8 demos in step to the end. That includes co-op demos and two IWADs with DEHACKED.
     It is a strong result, and it shows that memory alone carries most of the game logic.
   - But none of its 57,889 pictures is identical: black view border, other text spacing, span and texture details. One demo leaves
     step at a player's death.
   - The recipe build is pixel-identical in 99.0–99.9% of the pictures and in step on 8 of 8. The recipe adds the last part: exact
     pictures, and the rules memory gets wrong.
2. **Where text and memory disagree, the text wins.**
   - The changed build matches the changed reference almost perfectly on 8 of 8 demos. It leaves the original within the first second
     of every demo but one (gametic 256).
   - This holds although the agent knew DOOM and saw that values differ. It said so, and it built a switch for its remembered values.
   - Memory didn't leak into the changed rules: all 28 are followed, including the 4 the agent didn't recognise as changed.
3. **Memory is also wrong where it feels sure.**
   - The changed build's own "original rules" mode, built from what it remembered, stays in step with the real original on only 1 of
     8 demos.
   - Part of that is the 4 changes it didn't recognise. Part is a remembered rule that isn't the original: the blast range.

## Limits

- **One build per arm.** Builds by the same model vary between runs. The recipe arm is an earlier run, not run in parallel with the
  other two.
- **Pictures only.** No state hashes were asked for or used for the builds.
  - "In step" is judged from pictures with a 10% tolerance over the view and status bar. A small desync, for example a monster
    elsewhere outside the view, would not show until it reaches the screen.
  - The memory arm's in-step count depends on that tolerance. At 2% it would be 3 of 8, because its co-op pictures differ by 1.5–2.5%
    throughout from rendering alone.
- **Screen size.** The memory build was scored with `-screenblocks 9`, a display setting it wasn't told about (its own default is 10).
  Its 0% identical is mostly the border it leaves black. Inside view and status bar it is still never identical (0–0.4%).
- **What memory means here.**
  - The memory arm shows what the model knows about DOOM, not what any model would know.
  - The recipe and changed arms can't show that memory was no help on the unchanged rules: an agent that knows DOOM reads the spec
    with that knowledge.
  - The changed arm shows only that, where they disagree, the text wins.
- **The changed reference** is the original port with 28 switches, so changes that interact are only as faithful as `changes.py`'s
  patches. Its hashes equal the earlier changed-reference hashes, and every single switch matters (tests/changed-rules/README.md).
- **Melt.** The first picture after a level restart differs in 3 changed-arm demos. Melt pictures are free per 09 §14.2, so this
  costs at most one picture per restart.

## Files

- Builds: `heldout-memory-recipe/` and `heldout-changed-recipe/` (`BUILD.md`, `src/` with `REPORT.md`). The binaries are in `bin/` and
  the transcripts in `transcripts/` (both ignored by git).
- Scoring scripts and the changed reference build: `/tmp/claude-1000/s/249095902429/scratchpad/` (`score3.py`, `instep.py`,
  `fig3.py`, `run-*.sh`, `refbuild-chg/`).
- Frame dumps, changed reference frames and per-picture scores: `/home/daniel.hauschildt/scratch-three-arms/`.
