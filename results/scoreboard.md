# Scoreboard

Costs are list-price equivalents, at Opus 5.5 rates of $4 per million input tokens, $20
per million output tokens, $5 per million cache writes and $0.20 per million cache reads.
The runs used the Max plan. Tokens are summed from the agent transcripts. Time is agent
wall-clock time.

## Development builds (agent saw the reference hashes and frames)

| Build | Cost | Tokens (cache read / cache write / output) | Quality | Time | Size |
|---|---|---|---|---|---|
| Rust (3 sessions: logic, sound, pixels) | $26.65 | 64.6 M / 1.16 M / 0.40 M | 8/8 demos hash-synced (52,897 tics); 98.8–99.9% of frames pixel-identical | 90 min | ~14,700 lines |

## Spec authoring

| Step | Cost | Time |
|---|---|---|
| 7 chapter agents in parallel (01–12) | $22.60 | 18 min wall-clock |
| Chapter 16 (game versions) | $3.23 | 8 min |
| Applying the 16.8 corrections (Sonnet 5.5) | $0.40 | 2 min |

## Held-out builds (zero-shot, sandbox, spec only)

| Build | Cost | Tokens | Quality (sync / frames) | Time | Size |
|---|---|---|---|---|---|
| Rust | — | — | — | — | — |
| WAT | — | — | — | — | — |
| WGSL + wgpu | — | — | — | — | — |
| Forth | — | — | — | — | — |
