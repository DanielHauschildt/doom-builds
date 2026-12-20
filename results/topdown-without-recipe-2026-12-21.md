# Top-down variant without the spec (2026-12-21)

The question: is the big recipe needed for a variant, or are the model's knowledge of DOOM plus the variant file enough?

**Builds.** Both by `claude-opus-5-5`, Claude Code 2.1.347, zero-shot, Rust, vanilla sandbox, no feedback.
- `heldout-topdown-recipe` (Overhead): spec + data of doom-spec `c8753c2`, `variants/topdown.md`, `variants/views.md`. $30.85, 61 min, 23,982 lines.
- `heldout-topdown-memory`: no spec, no data; only the two variant files and the IWADs. $28.40, 61 min wall clock, 20,841 lines.

**Method.** The recipe build recorded six games from its own input scripts (`tests/scripts`). The build without the spec played the
same recordings (`-playdemo`). Per tic, in order: player x, y (whole units), angle (top 8 bits), health, kills, weapon and the
random index, from the recipe build's `-trace 1` and the other's `-trace file`.

| Recording | Tics | Different |
|---|---|---|
| freedoom2 MAP01, skill 3, variant_play | 3409 | 0 |
| freedoom2 MAP01, nightmare, variant_play (the player dies and is reborn) | 3409 | 0 |
| freedoom2 MAP01, skill 4, -turbo 150, variant_play | 3409 | 0 |
| freedoom2 MAP01, skill 3, fight | 900 | 0 |
| freedoom1 E1M3, skill 4, variant_play | 3409 | 0 |
| freedoom2 MAP07, skill 4, variant_play | 3409 | 0 |

**Result.** On all 17,945 tics the two builds agree in every compared value. The recording format (version 110) of the variant was
understood the same way by both.

**Limits.** One build per arm. Only the player's values and the random index were compared, not every object. The scripts are
generated input, with few kills (0 to 3 per recording). The pictures were not compared by number: both draw the level from above,
but with a different zoom and camera (`topdown-without-recipe-2026-12-21.png`, left with the spec, right without, tics 400, 2000,
3000 of the first recording; the pictures may be one tic apart).
