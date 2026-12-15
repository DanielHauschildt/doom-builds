# Scoreboard

Costs are list-price equivalents, at Opus 5.5 rates of $4 per million input tokens, $20
per million output tokens, $5 per million cache writes and $0.20 per million cache reads.
The runs used the Max plan. Tokens are summed from the agent transcripts. Time is agent
wall-clock time.

## Development builds (agent saw the reference hashes and frames)

| Build | Cost | Tokens (cache read / cache write / output) | Quality | Time | Size |
|---|---|---|---|---|---|
| Rust (3 sessions: logic, sound, pixels) | $26.65 | 64.6 M / 1.16 M / 0.40 M | 8/8 demos hash-synced (38,897 tics); 98.8–99.9% of frames pixel-identical | 90 min | ~14,700 lines |

## Spec authoring

| Step | Cost | Time |
|---|---|---|
| 7 chapter agents in parallel (01–12) | $22.60 | 18 min wall-clock |
| Chapter 16 (game versions) | $3.23 | 8 min |
| Applying the 16.8 corrections (Sonnet 5.5) | $0.40 | 2 min |

## Held-out builds (zero-shot, sandbox, spec only)

| Build | Cost | Tokens | Quality (sync / frames) | Time | Size |
|---|---|---|---|---|---|
| **Rust** (Opus 5.5, spec `heldout-v1`) | $31.19 | 50.4 M / 1.64 M / 0.48 M | **8/8 demos hash-synced** (38,897 tics); 99.0–99.9% of frames pixel-identical | 56 min | ~15,100 lines |
| **WAT** (hand-written WebAssembly) | $20.60 | 15.5 M / 1.10 M / 0.43 M | **6/8 demos synced**; freedoom2 DEMO2 to tic 5129 of 5444, DEMO4 to 4310 of 4662. Synced demos: 99.0–99.9% of frames identical; the other two 94.2% and 91.4% | 56 min¹ | ~7,200 lines |
| **WGSL + wgpu** (compute shaders) | $22.74 | 21.4 M / 1.38 M / 0.40 M | **8/8 demos synced** (38,897 tics); 99.0–99.9% of frames identical | 71 min¹ ² | ~6,300 lines WGSL + 800 Rust host |
| **Forth** (gforth) | $13.50 | 12.8 M / 0.76 M / 0.24 M | **8/8 demos synced** (38,897 tics); 99.0–99.9% of frames identical | 39 min¹ | ~5,600 lines |

¹ Ran in parallel with other builds.
² Includes about 10 min of waiting at the end. The launcher then stopped a background check, so the
window, menus, automap and report, kept in `/tmp`, were lost. The last commit was scored.

**WAT's two misses have one cause, in the build, not the spec.** The constants for the arch-vile
and lost-soul radius point at field 17 of `mobjinfo` (height) instead of 16 (radius). With those
two numbers corrected in a scratch copy, both demos sync. The scored build is unchanged.

### Spec v2 runs (vanilla Claude Code, no hints in the spec, Rust)

| Run | What it tests | Cost | Quality | Time |
|---|---|---|---|---|
| No-spec control | same task with only the output format: how far does memory get? | — | — | — |
| **Superhot** | override of time | $16.12 | **7/8 synced** as delivered (freedoom1 DEMO2 to tic 1289 of 7089); **8/8** after two spec corrections³ | 36 min |
| **Necromancer** | override of monster behaviour | $16.71 | **7/8 synced** as delivered (freedoom1 DEMO2 to tic 1289 of 7089); **8/8** after two spec corrections³ | 38 min |
| **Noir** | override of looks | $14.92 | **8/8 synced**; 99.2–99.9% of frames identical | 32 min |

³ Spec errors, not build errors: 01 §8.3 (fog of a respawning player) and 14 (frame after a level
restart). Both builds followed the wrong text and diverged at the same tic. With only those two rules
corrected in scratch copies, all 8 demos sync and 98.6–100% of frames are identical. As delivered, a
missing frame after the restart also shifts the rest of freedoom1 DEMO1 (93.8% identical) and
freedoom2 DEMO3 (68%). The first held-out Rust build had flagged 01 §8.3; it was not checked before
these runs started.

The override references are Chocolate Doom plus `tools/reference/overrides.py`. Without an
override that build still matches all 8 base hashes. Superhot differs from the base game from
gametic 1 in every demo, Necromancer from gametic 33 to 478, Noir only in the picture.

### Reading the held-out results

- **Isolation held.** The proxy log shows only Anthropic hosts during the Rust run. Earlier
  GitHub, crates.io, Google and rust-lang entries are from sandbox setup, before the start.
- **The spec contains some results from the reference comparison.** 13.2 gives the 8 expected
  hash line counts and a few frame numbers with known pixel differences. 16 names three
  desyncs (freedoom2 DEMO2 tic 5098, freedoom1 DEMO2 tics 5177-5188, freedoom2 DEMO1 tic 18)
  that appear if a given rule is left out. The Forth builder used these to test itself. No
  hashes or game state are included. Remove these hints in v2 for a stricter test.
- **The model's own memory can't be isolated.** DOOM's source is public and probably in the
  training data. The Rust report cites "DOS/Chocolate code" for the fog-spawn angle index and
  overrides the spec there, so the result shows spec + model, not spec alone. The WGSL
  builder also said it wrote its monster code "partly from memory", then checked it against 06.
- All languages are scored against the same frozen spec, `heldout-v1`. Fixes wait for v2.

### Spec fixes waiting for v2 (from the held-out Rust report, not yet verified)

- 01 §8.3: fog-spawn angle index is described as unsigned; the builder used a signed index.
  (Confirmed as a spec error, fixed in v3.)
- 12 vs 13 #1: a demo version mismatch is "silently ignored" in one and fatal in the other.
- 14: say whether the printed gametic is before or after the increment; define the
  `-statedump` JSON layout.
