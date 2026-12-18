# Module contract

Build order (see `Makefile`): `gen_tables fixed doomdata wad rdata mapload sound render ui play g_game i_sdl d_main`.
A module may only `use` modules before it. Later modules talk to earlier ones only through variables in
`doomdata` (request flags) or by being called.

Compile flags: `-fwrapv -fno-range-check -ffree-line-length-none`. Default integers are 32-bit and wrap
like the original (rely on `-fwrapv`). Never write a literal above 2147483647; use `fixed` constants
(`ANG90`, `ANG180`, `MININT`...). Unsigned compare: `ult/ugt/ule/uge` from `fixed`. Logical shift right:
`ishft(a,-n)`; arithmetic shift right: `shifta(a,n)`. `fixmul`, `fixdiv` follow chapter 02.

## Shared (written by the lead)
- `gen_tables`: all `data/*.json` tables (`finesine`, `finetangent`, `tantoangle`, states `st_*`, types `mi_*`,
  sprites `sprnames`, sounds `sfx_*`, texts `txt(TXT_...)%s`, weapons `wp_*`, switches, animations, `gammatable`).
  `finecosine(i)` = `finesine(i+2048)` (function in doomdata).
- `doomdata`: types and globals. Map arrays are 0-based (`sectors(0:numsectors)` - index `numsectors` is the
  made-up sector of ch03 §2.5), objects `mobjs(1:nummobjs)` 1-based with 0 = none. Sector object list:
  `sectors(s)%thinglist` -> `mobjs(i)%snext` ... 0. `mobjs(i)%sector` = sector it is linked in. Removed objects
  have `removed=.true.` and are not in any list. `players(0:3)`, `consoleplayer`, `displayplayer`.
  `screen(0:63999)` int8 color numbers, index `y*320+x`. `cur_palette` = palette number (0..13) the platform
  layer shows. `usegamma`. View window: `viewwindowx, viewwindowy, scaledviewwidth, viewheight_px, detailshift`.
  Helpers: `R_PointToAngle2`, `P_AproxDistance`, `P_Random` (game), `M_Random` (display), `I_Error`,
  `itoa`, `upper`, `ub(int8)`, `P_Visibility(pnum)` (stealth meter value 0..18).
  Request flags set by menus: `req_newgame` (with `d_skill,d_episode,d_map`), `req_loadgame`/`req_savegame`
  (`req_slot`, `savedescription`), `req_quit`, `req_starttitle`, `req_cheat_zero`, `req_worlddone`.
- `wad`: `wadbytes(0:)` holds all files; `lumppos(l)`, `lumpsize(l)`, `lumpname(l)`; `W_CheckNumForName`,
  `W_GetNumForName`; readers `rd8 rd16 rdu16 rd32 rdname` at absolute positions.
- `rdata`: `texturenames/texturewidth/textureheight(0:numtextures-1)`, `texturedefpos(t)` (absolute pos of
  the TEXTURE1/2 entry), `patchlump(0:numpnames-1)`, `texturetranslation(t)` (animated: picture shown),
  `firstflat, numflats, flattranslation(f)`, `R_FlatLump(flatnum)`, `firstspritelump, lastspritelump`,
  `skyflatnum`, `skytexture` (doomdata), `palette_rgb`, `I_WritePPM(file)`.
- `mapload`: `P_LoadMapGeometry(lump)` fills vertexes, sectors, sides, lines, segs, subsectors, nodes,
  blockmap, reject, line lists, `mapthings(5,n)` (x,y,angle,type,options).
- `sound`: `S_StartSound(origin, sfx)` (origin 0 = nowhere, >0 object), `S_StopSound(origin)`,
  `S_ChangeMusic(num, loop)`, `S_MusicNum(name)`, `S_PauseSound/S_ResumeSound`, `S_StartSound` makes the
  display draws of ch11.

## render (agent R) - chapter 09, ch03 §4
- `R_Init()` (after `R_InitTextureNames`, `R_InitFlatsAndSprites`): textures, colormaps, sprites.
- Sprite tables public for the UI (cast), exactly this declaration in module `render`:
  ```fortran
  type spriteframe_t
    logical :: rotate = .false.
    integer :: lump(0:7) = -1          ! absolute lump number
    logical :: flip(0:7) = .false.
  end type
  type spritedef_t
    integer :: numframes = 0
    type(spriteframe_t), allocatable :: frames(:)   ! (0:numframes-1)
  end type
  type(spritedef_t), allocatable :: sprdefs(:)       ! (0:NUMSPRITES-1)
  ```
- `R_SetViewSize(blocks, detail)` + `R_ExecuteSetViewSize()` (sets the doomdata view window values).
- `R_RenderPlayerView(pnum)`: 3D view + weapon of player pnum into `screen`. Sets ML_MAPPED on drawn lines.

## ui (agent U) - chapter 10, ch09 §14, VARIANT §6
- `UI_Init()`, `UI_Display(dowipe)`: draw one picture per ch10 §0.4 (calls `R_RenderPlayerView`); returns
  `dowipe=.true.` if it begins with a melt (then the old picture is restored in `screen` and the melt
  initialized with its 320 display draws). `UI_MeltStep(tics, done)`: steps + menu on top.
- `V_DrawPatch(x, y, lump, flipped)` (ch09 §1.2), the view border (ch09 §14.1, ch10 §0.5) and the melt.
- Status bar `ST_Start ST_Ticker ST_Drawer`, palette choice (sets `cur_palette`), stealth meter (VARIANT §6).
- Messages/chat `HU_Start HU_Ticker HU_Responder HU_DequeueChatChar`.
- Automap `AM_Start AM_Stop AM_Ticker AM_Responder`.
- Menus `M_Init M_Ticker M_Responder M_StartControlPanel`.
- Intermission `WI_Start WI_Ticker` (uses `wminfo`; at the end sets `req_worlddone`).
- Finale `F_StartFinale F_Ticker F_Responder` (Doom II: buttons -> `gameaction = GA_WORLDDONE` or cast).
- play calls `ST_Start`, `HU_Start` when the local player's body is created, `AM_Stop` when the local
  player dies.

## play / g_game / i_sdl / d_main (lead)
Game logic, level start, game flow, recordings, saves, cheats, input, window, sound output.
