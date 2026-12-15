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
| WAT | — | — | — | — | — |
| WGSL + wgpu | — | — | — | — | — |
| Forth | — | — | — | — | — |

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
- 12 vs 13 #1: a demo version mismatch is "silently ignored" in one and fatal in the other.
- 14: say whether the printed gametic is before or after the increment; define the
  `-statedump` JSON layout.
