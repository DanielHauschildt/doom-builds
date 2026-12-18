# status module notes

Files: `st_lib.asm` (widgets), `st_stuff.asm` (status bar), `am_map.asm` (automap state, keys, ticker),
`am_draw.asm` (automap drawing), `wi_stuff1.asm` (intermission data, WI_Start, WI_Ticker, animations),
`wi_stuff2.asm` (counting: single, coop, deathmatch), `wi_stuff3.asm` (intermission drawing).

## Implemented
- **st_lib**: number / percent / multi icon / binary icon widgets as in st_lib.c (spec 10 §1.2, §1.3), including
  restoring fields from the empty bar in `screens[4]` rows 0..31, negative clamp, `sttminus` optional, 1994 draws nothing.
- **st_stuff**: `ST_Init` (loads graphics; `stfb<consoleplayer>` at init time; `stbar` or `stmbarl`+`stmbarr`),
  `ST_Start` (= initData + createWidgets, palette 0 through ST_Stop), `ST_Stop`, `ST_Ticker` (one M_Random display draw
  per tic, keys, face, frags), `ST_Drawer(fullscreen, refresh)`, `ST_Responder` (only the automap "entered" notice
  forces a complete drawing; always returns 0), `ST_doPaletteStuff` (§1.5). The face logic follows §1.4 exactly
  (rank/priority, time left and fire count persist across ST_Start). Holes in the arms panel come out naturally
  (oldinum only reset by ST_Start). Exported data: `st_statusbaron`.
- **am_map**: `AM_Start`, `AM_Stop`, `AM_Responder`, `AM_Ticker`, `AM_Drawer`, `AM_CycleCheat`, `automapactive`.
  Scale/limits/rescale (§3.1), opening (§3.2: re-init only when map/episode changed), keys (§3.3), each tic (§3.4),
  drawing order (§3.5: clear, grid with the remainder bug, walls, players, things when cheat state 2, crosshair, marks),
  shapes with the spec's raw numbers (§3.6, pre-scaled object triangle), Cohen-Sutherland clip + Bresenham (§3.7).
- **wi_stuff**: `WI_Start(wbstartstruct_t*)`, `WI_Ticker`, `WI_Drawer`, `WI_End`. Phases, accelerate from player
  commands (marks attackdown/usedown in players[]), all counting rules with sounds (pistol every 4th tic, barexp,
  sgcock / pldeth / slop), par hidden in episode 4 but still counted, coop `dofrags` +1 bug (static), deathmatch
  table, Doom 1 map with splats, you-are-here (wiurh0/wiurh1 fit rule), animations (display draws at setup for
  episodes 1 and 3; episode 2 level animations; anim 7 not during statistics; anim 8 reuses anim 4's picture),
  Doom II: plain INTERPIC, MAP33 shows only `wif`, higher map is a fatal error, "entering" left out for MAP31.
  Calls `G_WorldDone()` when the end phase is over.

## Decisions / ambiguities
- 10 §3.2 "closing feeds the cheats": `AM_Stop` sends `ST_Responder({ev_keyup, AM_MSGEXITED})` and then calls
  `M_CheatResponder(&{ev_keydown, data1 = 0})` (game module). Because G_InitNew clears `automapactive` directly
  (without AM_Stop), the next `AM_Start` calls `AM_Stop` first, which gives the "next time the map is opened" rule.
- 10 §3.3 `iddt`: the game module's cheat code must check it (only while the map is open, not in deathmatch) and call
  `AM_CycleCheat()`; AM_Responder itself does not look at cheats.
- 10 §5.7 a splat that doesn't fit is left out (only `wisplat` is tried; the C code read past the array).
- Intermission background is drawn straight to screens[0] every picture (C copied it through screens[1]);
  identical for 320x200 backgrounds, and screens[1] (view border backup) is not touched.
- `wbs->epsd > 2` is reduced by 3 unless gamemode == retail; retail episode 4 uses INTERPIC (16 §16.6).
- Lumps that the spec calls optional: `sttminus`, `wiminus`, `wiobj`, and for the episode map `wiurh0/1`, `wisplat`.

## Not done / uncertain
- Closing the map when the local player dies is the caller's job (play: P_DeathThink / game) - call `AM_Stop()`.
- `ST_Start` must be called when the local player's body is created (P_SpawnPlayer), as in the C code.
- Tested in a private harness (build-status/test.asm) with freedoom2 and freedoom1: status bar complete and
  differential drawing, palettes, faces, automap (grid, walls, clipping, arrow, mark), intermission statistics,
  time/par, entering. Freedoom1 has 1x1 placeholder splat/pointer/animation graphics, so those could not be
  checked visually. Coop/deathmatch screens were not exercised.

## Relies on
V_DrawPatch, V_CopyRect, V_MarkRect (ui); S_StartSound, S_ChangeMusic, G_WorldDone, M_CheatResponder, players,
playeringame, consoleplayer, deathmatch, netgame, singledemo, gamemode, gameepisode, gamemap, viewactive (game);
lines, numlines, vertexes, numvertexes, sectors, numsectors, bmaporgx, bmaporgy (play; `lines`/`vertexes`/`sectors`
are pointers to the arrays); core: W_*, M_Sprintf, M_Random, FixedDiv, R_PointToAngle2, I_SetPalette, finesine,
finecosine, screens, memset; gen: weaponinfo, txt_* automap texts, sfx_*/mus_* numbers.

## Audit (UI audit against 10 §1, §3, §5, 13.2 #18/#31, 16 §16.6)
- Fixed: face "attacked" step (10 §1.4 step 3) lost the turned-A/turned-B decision because `stu_calcPainOffset`
  (cdq/idiv) clobbered edx, which held the flag; every directional face came out as turned B. edx is now saved.
- `ST_Drawer` now skips the differential drawing when the bar is off, as C does (`else if (st_statusbaron)`).
  No visible change (every widget's `on` already depends on st_statusbaron); just closer to C.
- Checked without findings: widgets/drawNum (clamps, 1994, sttminus, field restore), multicon/binicon restore,
  face ranks/times/draw, palettes, frags, keys; automap scale/limits/rescale/keys/follow/zoom/pan/marks/grid
  remainder bug/line colours/shapes/clipping/Bresenham; intermission phases, accelerate, counting + sounds for
  single/coop/deathmatch, par in ep. 4, splats/pointer fit, animations (display draws, ep. 2 level anims, anim 7/8),
  "entering" for MAP31, MAP33.
- Tested in QEMU (freedoom2 and freedoom1 with -DTESTEXIT): status bar, automap (grid, follow, mark), intermission stats.
