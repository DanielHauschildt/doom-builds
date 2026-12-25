# Core module (module 0): slots 3, 4, 5, 6

## Implemented
- **Slot 5 leaves** (pure `call`/`ret`): PointToAngle 0x8100, P_AproxDistance 0x8200, P_PointOnLineSide 0x8300,
  P_BoxOnLineSide 0x8400, P_PointOnDivlineSide 0x8500, R_PointOnSide 0x8600, R_PointInSubsector 0x8700,
  FixedMul 0x8800, R_PointToDist 0x8900, W_NameKey 0x8A00, **FixedDiv 0x8B00** (moved: the hub jumps to the slot
  base 0x8000 for slot-5 tokens, so verify-elf refuses a `ret` range there; 0x8000 holds `jmp BADTOKEN`).
  verify-elf also needs one direct `call` to each leaf: `s003.leafrefs` (never executed) provides them.
- **Slot 3** (API order, entries 1–17, plus 18 W_Fatal3): W_InitFile, W_CheckNumForName (last match, upper-case
  8-byte keys), W_GetNumForName, W_LumpLength, W_CacheLumpNum (fatal for a bad number or a lump past its file end),
  W_CacheLumpName, W_AddFile (`*.wad` → directory, IWAD/PWAD id check, PWAD > 4046 lumps fatal; anything else → one
  lump named after the file, up to the first dot, upper case, 8 chars; missing file → message, returns 0),
  R_InitData (→ slot 4), R_TextureNumForName / R_CheckTextureNumForName (first match, `-` → 0),
  R_FlatNumForName (any lump of that name − firstflat), P_LoadLevelData (→ slot 6), Z_Thinker (zeroed slot; LIFO free
  stack, then bump), Z_FreeThinker (content left as is), Z_ResetThinkers, Z_LevelAlloc (zeroed, 16-aligned),
  W_FindSpriteRange.
- **Slot 4**: constant strings (written by W_InitFile), R_InitData: PNAMES → patchlookup, TEXTURE1/2 descriptors
  (bad directory offset fatal, missing patch fatal only for a texture that uses it, widthmask = largest power of
  two ≤ width, −1), flats F_START/F_END, sprites S_START/S_END, COLORMAP/PLAYPAL pointers.
- **Slot 6**: P_LoadLevelData per spec 03 §2 / DESIGN §9: map name (ExMy / MAPxx by gamemode), blockmap copy +
  origin/size + zeroed blocklinks, vertexes, sectors (+ made-up back sector after the last one), sides, lines
  (dx/dy, bbox, slopetype via FixedDiv, front fatal if missing, back from side 2 only), subsectors, nodes (u16
  children), segs (front fatal if missing, back by the two-sided flag, made-up sector when the other side is −1),
  subsector sectors, sector line lists in sector order (one linebuffer), soundorg with the "only otherwise" box,
  blockbox, REJECT copy with the 16 padding bytes (4n+24, 0, 50, 0x1D4A11) when short, mapthings/numthings.
  Also sets leveltime 0, bodyqueslot 0, deathmatch_p = G+0x200 and resets the level area.

## Memory
lumpinfo 0x13F80000 (32768 max), texture descriptors 0x13F40000 (8192 max), patchlookup 0x13F00000; WAD data
0x12000000–0x13EFFFFF (IWAD + added files; ~2.2 MB left for PWADs with a Freedoom IWAD). Private: 0x10012000.. (see
s003 header), strings 0x10012100–0x1001233F, message buffer 0x10012800, free stack 0x10018000. Core-shared:
0x10011000 patchlookup ptr, 0x10011004 PNAMES count (documented in API.md).

## Tests (drivers in tests/drivers/, Python models in /tmp only)
- core_leaves.hex: 50 000 random vectors for 9 leaves vs. a model written from the spec 02/05 formulas: all equal.
- core_wad.hex: lump counts, case-insensitive lookup, last-match, PLAYPAL, sprite range, Z_* reuse, single-lump file,
  missing file (warning / fatal), PWAD add, WAD-space-full fatal, `W_GetNumForName: NOPE not found!`.
- core_level.hex: all 36 freedoom1 and 32 freedoom2 maps; dump compared field by field with a spec-03 model
  (textures, patchlookup, every structure, line lists, soundorg, blockbox, blockmap, reject): all equal. A modified
  WAD (10-byte REJECT, two-sided lines without back side) checks the padding and the made-up sector.
- core_pis.hex: R_PointInSubsector on 20 000 E1M1 points vs. a BSP walk: all equal.

## Not done / untested
- `~` files (re-read at each level start) are not supported.
- FixedDiv(MININT, 0) traps (SIGFPE) instead of a fatal message (a leaf cannot call I_Fatal).
- Under `zero run-elf` here, openat of any `/fixture/...` path fails (also COPYING.txt), so the guest runs stop at
  W_InitFile; native runs are fine. Looks like an environment/slot-2 matter, not slot 3.
- R_InitData has to run after every W_AddFile (module 4 should call W_InitFile, W_AddFile…, then R_InitData).
