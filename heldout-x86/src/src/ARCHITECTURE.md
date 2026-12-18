# Architecture and rules for all modules

Goal: DOOM (DOS v1.9 behaviour, as described in `~/spec/spec/*.md`, tables in `~/spec/data/*.json`) running on a
bare x86 PC, written entirely in NASM assembly. The spec is authoritative; where it differs from what you remember
of the Doom source, follow the spec. Demo playback must stay in sync, so every game-state rule must be exact
(draw order of P_Random, overflows, original mistakes listed in the spec).

## Build and run

```
cd src
make B=build-<module>        # private build dir; image is build-<module>/doom.img
python3 tools/qemu_run.py --img build-<module>/doom.img --out build-<module>/run --time 20 @15 shot:a
```
`qemu_run.py` runs QEMU headless (no KVM, it's slow-ish), writes the serial log to `OUT/serial.log` (printed at the
end) and screenshots as PNG (look at them with the Read tool). Script items: `@T` wait until T s, `key:ret`,
`key:esc`, `key:up`, `hold:up:500`, `type:iddqd`, `shot:name`. See the top of the file.

Everything is ONE NASM translation unit: `main.asm` includes `core/*`, then each module's `module.inc`, the
generated data, then the stub files. Flat 32-bit protected mode, no paging, ring 0, interrupts on (timer +
keyboard). Kernel at 1 MB, IWAD in memory at `WAD_BASE` (0x02000000), heap 64 MB..127 MB. No FPU use.

Other agents work in the same tree at the same time. **Only edit files of your own module** (your directory,
your `stubs/<module>.inc`). Never edit `main.asm`, `core/`, `inc/`, `tools/`, or another module's files. If you
need something changed there, write it in your final report. If the build fails because of an error in a file
that isn't yours, wait a bit and retry (someone is mid-edit); don't fix it. When you add a file to your
`module.inc`, make sure the build passes right away. Don't commit to git (the coordinator does).

## Conventions

- **Calling convention: cdecl.** Args pushed right to left, caller pops, result in eax (edx:eax for 64-bit).
  Callee preserves ebx, esi, edi, ebp. Direction flag clear. Use `ccall f, a, b` (macro) or push/call/add.
  `PROLOGUE n` / `EPILOGUE` macros give a frame with n bytes of locals ([ebp-4]...) and save ebx/esi/edi;
  args are at [ebp+8], [ebp+12], ...
- **Names follow the original Doom C source** (linuxdoom 1.10): functions `P_SpawnMobj`, `R_RenderPlayerView`,
  `G_Ticker`, `A_Chase`, ...; globals `gametic`, `players`, `consoleplayer`, `viewx`, `validcount` ... with the
  same argument order and meaning as the C functions. This is how modules find each other's code without
  talking. If the C function returned a value, return it in eax. Booleans: 0/1 in eax.
- Define every function with `FUNC Name` (not a bare label) and every global variable that other modules may use
  with `GLOBAL_DATA name` (followed by `dd`/`resd`/...). These record `HAVE_name` so stubs get skipped.
- Use local labels (`.loop`) inside functions. Prefix file-private globals with a short module tag to avoid
  clashes (e.g. `rs_` for r_segs.asm private data). Assembly is case sensitive.
- Sections: put code in `section .text`, initialized data in `section .data`, zeroed storage in `section .bss`.
  End each file in `section .text`.
- Structures are in `inc/structs.inc` (`mobj_t`, `player_t`, `sector_t`, `line_t`, `side_t`, `seg_t`,
  `subsector_t`, `node_t`, `vertex_t`, `state_t`, `mobjinfo_t`, `ticcmd_t`, `pspdef_t`, movers ...). Access as
  `[esi + mobj_t.x]`, sizes as `mobj_t_size`. mobj_t and player_t have the original 32-bit layouts (saved games
  depend on them). Map structures (sector_t etc.) are all-dword versions of the C structs. Constants
  (`MF_*`, `ML_*`, `FRACUNIT`, `ANG90`, `PU_*`, key codes `KEY_*`, `wp_*`, `am_*`, `pw_*`, `GS_*`, `ga_*`, ...)
  are in `inc/consts.inc`.
- Pointers vs. numbers follow the C source: `mobj->state` is a `state_t*` (address inside `states`),
  `mobj->info` is a `mobjinfo_t*`, `mobjinfo_t` fields hold state numbers and sfx numbers, `sector.lines` is a
  pointer into ONE big array of `line_t*` (sector lists stored one after the other, needed by spec 13.2 #32).
- Thinkers: `thinker_t.function` = address of the think routine, called as `function(thinker*)` (cdecl).
  0 = no function (e.g. paused/stopped), -1 = removed (freed by P_RunThinkers), as in the C source.
- Actions: states hold the code address in `state_t.action`. Object actions are `A_X(mobj_t*)`; weapon
  actions are `A_X(player_t*, pspdef_t*)` (cdecl, two args).
- Memory: `Z_Malloc(size, tag, user)` always returns zeroed memory. `PU_LEVEL`/`PU_LEVSPEC` blocks are freed by
  `Z_FreeTags(PU_LEVEL, PU_PURGELEVEL-1)`; `Z_Free(ptr)` works for all blocks. No other allocator.
- Lumps: the IWAD is already in memory. `W_CacheLumpNum(lump, tag)` / `W_CacheLumpName(name, tag)` return a
  pointer into it (never free it, don't write to it). `W_CheckNumForName` (-1 if missing), `W_GetNumForName`,
  `W_LumpLength`, `W_ReadLump`, globals `numlumps`, `lumpinfo` (array of `lumpinfo_t` {name[8], position
  (absolute address), size}). Lump data can be unaligned (fine on x86).
- 64-bit products: `imul` gives edx:eax. FixedMul = `imul` + `shrd eax, edx, 16`.

## Core services (src/core, owned by the coordinator)

| Function / data | Meaning |
|---|---|
| `I_Print(str)`, `I_Printf(fmt, ...)`, `I_PutChar(c)` | text to the serial port (COM1). Use generously for debugging and for the messages the program writes |
| `I_Error(fmt, ...)` | prints "Error: ..." to serial, halts. Use for every fatal error of the spec |
| `I_Quit()` | ends the program (halt) |
| `M_Sprintf(buf, fmt, ...)`, `M_VSprintf` | %s %d %i %u %x %X %c %%, flags `-` `0`, width |
| `memset memcpy memmove strlen strcpy strncpy strcat strcmp strcasecmp strncasecmp toupper tolower atoi` | as in C |
| `FixedMul(a,b)`, `FixedDiv(a,b)` (= FixedDiv2) | chapter 02 exact |
| `P_Random()`, `M_Random()`, `M_ClearRandom()`, `prndindex`, `rndindex`, `rndtable` | chapter 02 §9 |
| `R_PointToAngle2(x1,y1,x2,y2)`, `SlopeDiv(num,den)`, `P_AproxDistance(dx,dy)` | chapter 02 §5, §6 |
| `PointToAngle_xy` | internal: eax=dx, edx=dy -> eax angle (non-cdecl helper; R_PointToAngle can use it) |
| `finesine`, `finecosine` (= finesine+2048*4), `finetangent` (directly before finesine), `tantoangle`, `gammatable` (5x256 bytes) | tables |
| `I_GetTime()` | tics since boot (ms*35/1000); `I_GetMs()` milliseconds |
| `I_StartTic()` | reads the keyboard and calls `D_PostEvent(event_t*)` for each key down/up |
| `I_SetPalette(byte *playpal_part)` | 768 RGB bytes, applies `gammatable[usegamma]`; `usegamma` is defined in core |
| `I_FinishUpdate()` | copies `screens[0]` (320x200 bytes) to VGA |
| `I_ReadScreen(dest)`, `I_WaitVBL(n)`, `I_Sleep()` (hlt until next interrupt) | |
| `screens` | 5 pointers to 64000-byte buffers. screens[0] is shown |
| `I_DiskIO(write, lba, count<=128, buf)`, `I_SaveAreaLBA()` | raw disk sectors through a BIOS thunk; the image reserves 6 x 0x2C000 bytes for saved games plus 64 KB for settings at I_SaveAreaLBA |
| `timer_hook` | dword: if not 0, called (no args, from the IRQ, interrupts off) every millisecond; for the PC speaker driver |
| `Z_Init Z_Malloc Z_Free Z_FreeTags Z_ChangeTag` | memory |
| `W_Init` and the W_ functions above | WAD |

## Generated data (tools/mkdata.py -> gen/, from ~/spec/data and the IWAD's DEHACKED patch, already applied)

- `states` (state_t[NUMSTATES]; constants `S_<LABEL>` from the labels of states.json, e.g. "player attack 1" ->
  `S_PLAYER_ATTACK_1`; grep `gen/info_consts.inc`), `mobjinfo` (mobjinfo_t[137]; `MT_<LABEL>` from things.json,
  e.g. `MT_PLAYER`, `MT_ZOMBIEMAN`, `MT_SHOTGUN_GUY`, `MT_IMP_SHOT`, `MT_BARREL` - grep, the names differ from
  the C source), `weaponinfo` (9 x weaponinfo_t),
  `sprnames` (pointers to 4-char names, `SPR_TROO`...), `S_sfx` (sfxinfo_t[NUMSFX], `sfx_pistol`...),
  `S_music` (musicinfo_t[], `mus_e1m1`, `mus_runnin`...), `NUMSTATES NUMMOBJTYPES NUMSPRITES NUMSFX NUMMUSIC`.
- Texts: `txt_<KEY>` zero-terminated strings, one for each key of texts.json (see `build/gen/texts_list.txt` for
  names and values after the patch). e.g. `txt_PICKUP_GREEN_ARMOR`, `txt_TITLE_MAP01`, `txt_FINALE_E1`.
- Cheat sequences `cheatseq_<NAME>` (after the patch), finale backgrounds `name_BGFLATE1` ... `name_BGCASTCALL`.
- `switchlist` (entries of 8-byte off name, 8-byte on name, dd game; ends with game 0), `animdefs` (entries of
  28 bytes: dd kind (0 flat, 1 texture), 9-byte last name, 9-byte first name, 2 pad, dd tics; ends with dd -1).

## Modules and ownership

Ownership follows the C file that defines a function or global in linuxdoom 1.10. A module owns the
functions AND global variables of its files.

| Module dir | C files it covers | Spec chapters |
|---|---|---|
| `core` (coordinator) | i_system, i_video, i_main, w_wad, z_zone, m_fixed, m_random, tables, info | 02 |
| `game` | d_main, d_net, g_game, m_misc (settings), m_argv, m_cheat AND the cheat effects of st_stuff (spec 01 §9), s_sound + i_sound (PC speaker / sound output), p_saveg, doomstat (`gamemode`, `gameversion`...) | 01, 11, 12, 15, 16 |
| `play` | p_setup, p_mobj, p_map, p_maputl, p_sight, p_tick, p_user, m_bbox, plus `R_PointInSubsector` and `validcount` (moved from r_main) | 03 §2-3, 04, 05 |
| `combat` | p_enemy, p_pspr, p_inter | 06, 07 |
| `specials` | p_spec, p_doors, p_floor, p_ceilng, p_plats, p_lights, p_switch, p_telept | 08 |
| `render` | r_main, r_bsp, r_segs, r_plane, r_things, r_draw, r_data, r_sky, f_wipe (screen melt) | 09, 03 §4, 10 §7 |
| `ui` | v_video, hu_stuff, hu_lib, m_menu, f_finale | 10 §0, §2, §4, §6 |
| `status` | st_stuff (drawing; not the cheats), st_lib, am_map, wi_stuff | 10 §1, §3, §5 |

Notes on the split:
- Cheats: the `game` module implements them (`M_CheatResponder(event_t*)`, called from `G_Responder` at the
  place where the C code calls ST_Responder). `status` still provides `ST_Responder` for its own needs.
- `R_PointInSubsector` and `validcount` belong to `play`. `R_PointToAngle2` is in core.
- Sky: `skyflatnum`, `skytexture` are `render` globals; `G_InitNew` (game) sets `skytexture`.
- `screenblocks`, `detailLevel`, `showMessages`, `mouseSensitivity` are `ui` globals (m_menu.c);
  `snd_SfxVolume`, `snd_MusicVolume`, `numChannels` are `game` (s_sound/m_misc).
- Version/edition: `gamemode` (shareware/registered/commercial/retail) and `gameversion` are `game` globals,
  set at the start of D_DoomMain (freedoom2 -> commercial + 1.9, freedoom1 -> retail + Ultimate Doom).
- There is no command line, no file system: the program starts with the title loop (spec 01 §7). Settings and
  saved games live in reserved disk sectors (see I_DiskIO).

## Stubs

Your module will call functions and read globals of modules that may not exist yet. For each such symbol add a
line to `stubs/<your module>.inc`:
- `STUB FuncName` - defines a function returning 0 if nobody defined it.
- `STUBBSS name, bytes` - defines zeroed storage of the right size if nobody defined it (use the real size of
  arrays, e.g. `STUBBSS players, 4*player_t_size`).
They are skipped automatically once the owner defines the symbol with FUNC/GLOBAL_DATA. Action routines
(`A_*`) are already stubbed in `gen/action_stubs.inc`.

## Output and messages

The program writes its messages to the serial port: the startup lines (like the original's "V_Init: allocate
screens.", "W_Init: ...", "P_Init: ...", etc.), the player's HUD messages, and fatal errors. Use `I_Printf`.

## Quality bar

- Exactness first for anything that changes game state (spec chapter 00 §1). Keep all original mistakes the spec
  lists. Count every P_Random draw.
- Write each file in big chunks, keep it readable with short comments naming the spec section.
- At the end write `src/<module>/NOTES.md`: what is implemented, what is missing or uncertain, spec ambiguities
  you met (chapter/section + your decision), and which functions/globals of other modules you rely on.
