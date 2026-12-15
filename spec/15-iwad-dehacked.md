# 15 — IWAD `DEHACKED` lump (subset required for Freedoom)

The original v1.9 executable has no DeHackEd support. The Freedoom IWADs, however, ship
a `DEHACKED` lump that the reference port (Chocolate Doom) applies at startup, and their
built-in demos are recorded with it applied. A conforming engine therefore **must**, after
loading the IWAD and before anything else uses the tables in `../data/`, apply the IWAD's
`DEHACKED` lump if present (skip it only with the `-nodeh` option). PWAD `DEHACKED` lumps
and `-deh` files are out of scope.

## What Freedoom 0.13 uses

Both `freedoom1.wad` and `freedoom2.wad` contain (verified by parsing the lumps):

| Change | Effect | Affects sync? |
|---|---|---|
| `Frame 47` `Duration = 4` (S_DSGUNFLASH1, was 5) | super shotgun muzzle flash shorter | **yes** (psprite tics, `extralight` timing) |
| `Frame 48` `Duration = 3` (S_DSGUNFLASH2, was 4) | same | **yes** |
| `Frame 185, 419, 685, 687, 689` `Sprite subnumber = 32773` | frame 5 (`F`) with the fullbright bit `0x8000` set, for attack frames of the zombieman, chaingunner and cyberdemon | not gameplay, but `mobj.frame` is hashed (chapter 14, M), so the hash changes |
| `[PARS]` `par <map> <seconds>` (Doom II style) and `par <ep> <map> <seconds>` | replaces par times on the intermission screen | no |
| `[STRINGS]` `NAME = text` | replaces UI strings by their `d_englsh.h` name (chapter 10, Appendix A) | no |
| `Cheat` block (freedoom1 only) | renames cheat codes | no (demos contain no cheats) |

## Parsing rules (the subset)

- Text, line-based, Latin-1. A line starting with `#` is a comment. Leading/trailing
  whitespace is trimmed. Header lines (`Patch File for DeHackEd v3.0`, `Doom version =`,
  `Patch format =`) are ignored.
- A block starts with a header line: `Frame <n>`, `Sprite <n>`, `Cheat 0`, `[PARS]`,
  `[STRINGS]` (and any other header, whose block is skipped until the next header).
- Inside `Frame <n>` (n = state index into `states.json`), lines `Key = value` with
  integer values:
  `Sprite number` → state.sprite, `Sprite subnumber` → state.frame (raw, including bit
  `0x8000` = fullbright), `Duration` → state.tics, `Next frame` → state.nextstate,
  `Unknown 1` → misc1, `Unknown 2` → misc2. Unknown keys are ignored.
- `[PARS]`: `par <ep> <map> <secs>` sets the Doom 1 par for ExMy; `par <map> <secs>` sets
  the Doom II par for MAPxx. Text after `#` is a comment.
- `[STRINGS]`: `NAME = value`, where a value may continue on following lines when a line
  ends with `\`; the escape `\n` means newline. NAME is a string identifier from
  chapter 10 Appendix A (e.g. `GOTARMOR`). Unknown names are ignored.
- `Cheat 0`: `Key = value` lines rename cheats; may be ignored (no demo uses cheats).
- `Sprite <n>` blocks (DeHackEd v2 sprite offset patching) are ignored by the reference
  for v3.0 patches; ignore them.

## Verification
- After applying `freedoom2.wad`'s lump: `states[47].tics == 4`, `states[48].tics == 3`,
  `states[185].frame == 32773`.
- Freedoom DEMO hashes (chapter 14) match the reference only with the lump applied; with
  `-nodeh` they diverge as soon as a patched state is entered.
