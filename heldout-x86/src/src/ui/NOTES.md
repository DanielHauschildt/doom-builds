# ui module - notes

Files: `v_video.asm`, `hu_stuff.asm` (+ `hu_resp.asm`, hu_lib folded in), `m_menu1.asm` (data/globals),
`m_menu2.asm` (drawing, init, ticker, text), `m_menu3.asm` (item routines) + `m_menu4.asm` (M_Responder),
`f_finale.asm` + `f_draw.asm`.

## Implemented
- v_video: V_Init (no-op, screens are core's), V_DrawPatch = V_DrawPatchDirect, V_DrawPatchFlipped,
  V_DrawBlock, V_GetBlock, V_CopyRect, V_MarkRect (no-op). Any patch/rect not fully inside 320x200 or a bad
  screen number -> I_Error("Bad V_DrawPatch") etc. (10 §0.2).
- hu: HU_Init (STCFN033..095 into `hu_font[63]`), HU_Start (also clears the local player's waiting message,
  10 §2.1), HU_Stop, HU_Ticker (10 §2.2 incl. priority = `message_dontfuckwithme`, chat receive §2.5 with
  radio/tink, no sound in 1.2 outside Doom II), HU_Drawer, HU_Erase (10 §0.5 incl. the low-detail right-strip
  mistake: erases at viewwindowx+viewwidth), HU_Responder (Enter refresh, chat t/g/i/b/r, talk-to-self
  messages, Alt macros, shift table), HU_queueChatChar, HU_dequeueChatChar (127-char queue, "chat unsent").
  Globals: `hu_font`, `chat_on`, `message_dontfuckwithme`, `chat_macros` (10 ptrs, default txt_CHAT_MACRO_n),
  `player_names`. Shown messages are also printed to serial.
- Map title: Doom 1 txt_TITLE_EeMm, episode 5 -> txt_TITLE_EPISODE_5, Doom II txt_TITLE_MAPnn, empty from
  MAP33 (1.9 behaviour). Plutonia/TNT titles not selected (no gamemission; only Freedoom).
- m_menu: all menus of 10 §4.1 (main, episodes 3/4, skill, options, sound, load, save, help pages), keys
  §4.2, items §4.3, function keys §4.4 (F1-F11, -, =, Esc, devparm F1 screenshot), notes/questions §4.5,
  help pages §4.6 (Doom 1 help2->help1, Ultimate help1 only with no Backspace, Doom II HELP at (298,160),
  Final Doom HELP at (298,170)), quicksave/quickload, quit texts + quit sounds, I_WaitVBL(105) then I_Quit.
  Missing item graphics are skipped (W_CheckNumForName). Globals: `menuactive`, `inhelpscreens`,
  `screenblocks` (9), `detailLevel`, `showMessages` (1), `mouseSensitivity` (5), `messageToPrint`,
  `messageString`, `quickSaveSlot`, `saveStringEnter`, `screenSize`, `itemOn`, `currentMenu`,
  `savegamestrings`. Functions M_* as in m_menu.c (M_StartMessage, M_ClearMenus, M_SetupNextMenu,
  M_WriteText, M_StringWidth, M_StringHeight, M_DrawThermo ...).
- f_finale: F_StartFinale, F_Ticker, F_Responder, F_Drawer, F_StartCast, F_CastTicker, F_CastDrawer,
  F_TextWrite (flat from name_BGFLAT*), F_BunnyScroll (pfub2|pfub1, end0..end6 + pistol), F_DrawPatchCol.
  Globals `finalestage`, `finalecount`. Cast sounds table by state number as 10 §6.3.

## Decisions / ambiguities
- 10 §2.1 "a message that still waits is lost": HU_Start sets players[consoleplayer].message = 0 (the C code
  doesn't).
- Cast sprite: found by scanning lumps between S_START and S_END for name+frame with rotation 0 or 1
  (mirrored if it is the second half of the lump name), last match wins. Does not use render's `sprites`.
- Finale text / cast name: characters with index >= 63 after toupper count as 4-pixel spaces (C reads
  hu_font[63] out of bounds).
- Message box lines are not limited to 40 chars (C buffer), 160 instead.
- "empty slot" is a literal, not the patchable text (10 §4.3).
- Mouse and joystick in the menu (10 §4.2) are not implemented: core only delivers keyboard events.
- Quit doesn't show ENDOOM (allowed by 01 §7.1); I_Quit writes the settings.

## Relied on from other modules
- game: gamestate, gamemode, gameversion (exe_* constants), gameepisode, gamemap, gameaction, gametic,
  consoleplayer, players, playeringame, netgame, demoplayback, usergame, devparm, viewactive, wipegamestate,
  snd_SfxVolume/snd_MusicVolume (0..15, menu passes v*8), G_DeferedInitNew, G_LoadGame(slot),
  G_SaveGame(slot, desc), G_ReadSaveDescription(slot, dest), G_ScreenShot, D_StartTitle, S_StartSound,
  S_ChangeMusic, S_StartMusic, S_SetSfxVolume, S_SetMusicVolume.
- render: R_SetViewSize, viewwidth, viewwindowx, viewwindowy, viewheight, R_VideoErase(ofs, count)
  (stubs/ui.inc has a working fallback copying screens[1] -> screens[0]).
- status: automapactive. play: P_SpawnPlayer must call HU_Start (and ST_Start) for the local player.
- core: usegamma, I_SetPalette, I_WaitVBL, I_Quit, W_*, toupper, M_Sprintf.

## Testing
build-ui/main_test.asm + build-ui/test.asm (renames game's D_DoomMain/D_PostEvent via %define): menu
screenshots (main, options, load, save typing, sound, help, quit question, skill), finale text page and cast
checked on freedoom2. Doom 1 paths (episode menu, end pictures, bunny) not run (would need regenerating the
shared gen/ with freedoom1).

## Audit (10 §0, §2, §4, §6, 01 §2.2/§8, 16 §16.6)
- Menus, items, letters, positions, sliders, sounds and their order, F-keys, notes/questions, quick save/load,
  quit texts/sounds (gametic%8, (gametic>>2)&7), help pages per edition (Doom 1 help2->help1, Ultimate/Final F1
  help page with no Backspace, Doom II HELP at (298,160)), messages/priority/countdown (140), chat send/receive,
  Enter refresh, map titles, finale text speed/wait, bunny scroll + end stages, cast logic/sounds/death: checked
  against the spec and m_menu.c / hu_stuff.c / f_finale.c, no differences found.
- Tested in QEMU: freedoom2 main/skill/options/quit/help menus, slider step; freedoom1 episode menu (4 episodes),
  F1 help (help1, skull at 298,170) -> Enter -> main menu.
- Remaining known differences: no mouse/joystick in menus (core delivers keys only); Plutonia/TNT titles and
  finale texts are not selected (no gamemission, only Freedoom IWADs); '^' with Shift gives '"' (C shiftxform,
  spec lists it as "no change" - unreachable with a keyboard that reports unshifted keys).
