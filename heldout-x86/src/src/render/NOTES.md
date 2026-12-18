# render module - notes

Files: r_main, r_bsp, r_segs, r_plane, r_things, r_draw, r_data, r_sky, f_wipe (spec 09, 03 §4, 10 §7).
Structure and arithmetic follow the linuxdoom 1.10 renderer one-to-one (same globals, same order of
operations, same roundings), so pixel output matches the spec formulas.

## Implemented (spec references)
- View size 3..11 and low detail (09 §2): R_SetViewSize / R_ExecuteSetViewSize, R_InitBuffer, light tables
  (09 §4: scalelight 60-4q-floor(160j/V), zlight 60-4q-floor(80/(j+1))), texture mapping tables (09 §3.1).
- BSP walk, box test, solid/pass clipping, closed-area limit 32 (counted like the original solidsegs array,
  fatal after a subsector), 256-stretch limit (09 §5.1, §15).
- Walls (09 §5.2-5.5): unsigned angles for sine lookups (13.2 #30), scale interpolation, 4096ths edges,
  sky-to-sky back ceiling, U/L 16-bit clip arrays, pegging with the map's (untranslated) texture height,
  tangent read past the table end (finetangent sits directly before finesine in core), light by
  unsigned scale >> 12.
- Floors/ceilings (09 §6): visplanes with byte top/bottom and pad bytes, R_CheckPlane splitting,
  128-plane fatal error, span packing 6.10 per half with carry from y into x (13.2 #16), unsigned distance
  for light. Sky: column (angle >> 22), iscale pspriteiscale>>detailshift, light table 0 always.
- Texture columns (09 §7, 03 §4.2): single-patch columns point into the patch lump (+3, 16-bit offsets),
  composite columns built lazily with the "first pixels kept" top-cut mistake; 8-bit patch counts; >64k
  fatal; "column without a patch" message and early stop. The composite block is followed by the emulated
  zone header (n+40 / 1 / 0x1D4A11 at n, n+16, n+20) and preceded by a 0xff byte, so that masked drawing
  of the first composite column draws nothing (09 §10). Masked drawing of composite columns stops at the
  end of the put-together columns (rd_colend).
- **Fixed in the audit:** a single-patch column whose 128-row read runs past the end of the patch lump now
  reads 0 there (09 §7 "after the end of the file ... use 0"); before, the bytes of the following WAD lump
  were shown. R_GetColumn copies such a column (from its strip head) into a zero-padded buffer.
- **Fixed in the audit:** sprite lump names are matched to sprite names case-insensitively in places 1-4
  (03 §4.5 "capitals or not"); places 5-8 stay case-sensitive (small letter = fatal error).
- Sprites (09 §8, §9): projection, 4*depth wrap, rotation (ang - angle + 9*ANG45/2) >> 29, x1 > W / x2 < 0
  rejection, overflow sprite beyond 128, stable sort by scale, clipping against drawsegs from last to first
  with -2 = "no limit", masked walls drawn when behind. Sprite frame installation with all fatal errors of
  03 §4.5 (frame >= 29, rotation > 8, rot 0 + others, two lumps, missing rotations, gaps).
- Weapon (09 §11): pspritescale/iscale, T = 100.5 - sy + topoffset, shadow when invisibility > 128 or bit 3
  set, sector light at j = 47, no translation, not drawn with viewangleoffset != 0.
- Shadows (09 §12.1): 50-entry pattern, global fuzzpos never reset, first/last view row skipped; low detail
  reads each pixel's own neighbor with one step per row (13.2 #17).
- Player colors (09 §12.2): translation tables, no &127 in the translated drawer (pixel -1 = byte before).
- Fatal "drawing outside the screen" check in every column drawer (09 §15).
- Border (09 §14.1): R_FillBackScreen (FLOOR7_2 / GRNROCK + BRDR_*), R_DrawViewBorder, R_VideoErase.
  When to draw it is decided by D_Display (game module).
- Melt (09 §14.2, 10 §7): screens[2] old, screens[3] new; 320 M_Random draws at the start (only 160 used),
  steps, done when no band changed.

## Decisions / known gaps
- xtoviewangle[W] (one past the last column) follows the original (computed before -1/W+1 are clamped);
  the spec's clamped table would give a different value, but column W is never drawn.
- R_CheckPlane also checks the 128-plane limit (the original only checks in R_FindPlane/R_DrawPlanes);
  both are fatal, only the message differs.
- Sprite pixels read past the end of a sprite lump (only possible with broken lumps) are not zeroed.
- Composite masked columns: strips are parsed from the composite bytes as the original does; only the
  "stop at the end of the put-together columns" bound is added (as the spec asks).
- No -file / PWAD sprite replacement (no command line in this port).

## Relies on
core: FixedMul/FixedDiv, PointToAngle_xy, finesine/finetangent/tantoangle, W_* (lumpinfo position/size),
Z_Malloc, I_Error/I_Printf, I_ReadScreen, M_Random, screens. play: validcount, nodes/subsectors/segs,
sector thinglist. ui: V_DrawPatch, V_MarkRect, screenblocks, detailLevel. game: gamemode, D_Display
calling R_ExecuteSetViewSize / R_FillBackScreen / R_DrawViewBorder / wipe_*.
