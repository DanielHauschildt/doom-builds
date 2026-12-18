; ===========================================================================
; m_menu1.asm - menu data: menus, items, globals (spec 10 §4.1)
; ===========================================================================

struc menuitem_t
  .status   resd 1          ; -1 empty, 0 can't be chosen, 1 ok, 2 slider
  .name     resd 1          ; lump name or 0
  .routine  resd 1          ; routine(choice) or 0
  .alphakey resd 1
endstruc

struc menu_t
  .numitems resd 1
  .prev     resd 1
  .items    resd 1
  .draw     resd 1
  .x        resd 1
  .y        resd 1
  .lastOn   resd 1
endstruc

%define LINEHEIGHT 16
%define SKULLXOFF  -32
%define SAVESTRINGSIZE 24

; MENUITEM status, "NAME" or 0, routine, key
%macro MENUITEM 4
    dd %1
%ifstr %2
[section .text]
%%n: db %2, 0
__SECT__
    dd %%n
%else
    dd %2
%endif
    dd %3, %4
%endmacro

section .data
align 4
; ---- main menu
mm_MainMenu:
    MENUITEM 1, "M_NGAME",  M_NewGame,  'n'
    MENUITEM 1, "M_OPTION", M_Options,  'o'
    MENUITEM 1, "M_LOADG",  M_LoadGame, 'l'
    MENUITEM 1, "M_SAVEG",  M_SaveGame, 's'
mm_MainRead:
    MENUITEM 1, "M_RDTHIS", M_ReadThis, 'r'
mm_MainQuit:
    MENUITEM 1, "M_QUITG",  M_QuitDOOM, 'q'
mm_MainDef:  dd 6, 0, mm_MainMenu, M_DrawMainMenu, 97, 64, 0

; ---- episodes
mm_EpisodeMenu:
    MENUITEM 1, "M_EPI1", M_Episode, 'k'
    MENUITEM 1, "M_EPI2", M_Episode, 't'
    MENUITEM 1, "M_EPI3", M_Episode, 'i'
    MENUITEM 1, "M_EPI4", M_Episode, 't'
mm_EpiDef:   dd 4, mm_MainDef, mm_EpisodeMenu, M_DrawEpisode, 48, 63, 0

; ---- skill
mm_NewGameMenu:
    MENUITEM 1, "M_JKILL", M_ChooseSkill, 'i'
    MENUITEM 1, "M_ROUGH", M_ChooseSkill, 'h'
    MENUITEM 1, "M_HURT",  M_ChooseSkill, 'h'
    MENUITEM 1, "M_ULTRA", M_ChooseSkill, 'u'
    MENUITEM 1, "M_NMARE", M_ChooseSkill, 'n'
mm_NewDef:   dd 5, mm_EpiDef, mm_NewGameMenu, M_DrawNewGame, 48, 63, 2

; ---- options
mm_OptionsMenu:
    MENUITEM 1,  "M_ENDGAM", M_EndGame, 'e'
    MENUITEM 1,  "M_MESSG",  M_ChangeMessages, 'm'
    MENUITEM 1,  "M_DETAIL", M_ChangeDetail, 'g'
    MENUITEM 2,  "M_SCRNSZ", M_SizeDisplay, 's'
    MENUITEM -1, 0, 0, 0
    MENUITEM 2,  "M_MSENS",  M_ChangeSensitivity, 'm'
    MENUITEM -1, 0, 0, 0
    MENUITEM 1,  "M_SVOL",   M_Sound, 's'
mm_OptionsDef: dd 8, mm_MainDef, mm_OptionsMenu, M_DrawOptions, 60, 37, 0

; ---- help pages (10 §4.6)
mm_ReadMenu1:
    MENUITEM 1, 0, M_ReadThis2, 0
mm_ReadDef1: dd 1, mm_MainDef, mm_ReadMenu1, M_DrawReadThis1, 280, 185, 0
mm_ReadMenu2:
    MENUITEM 1, 0, M_FinishReadThis, 0
mm_ReadDef2: dd 1, mm_ReadDef1, mm_ReadMenu2, M_DrawReadThis2, 330, 175, 0

; ---- sound volume
mm_SoundMenu:
    MENUITEM 2,  "M_SFXVOL", M_SfxVol, 's'
    MENUITEM -1, 0, 0, 0
    MENUITEM 2,  "M_MUSVOL", M_MusicVol, 'm'
    MENUITEM -1, 0, 0, 0
mm_SoundDef: dd 4, mm_OptionsDef, mm_SoundMenu, M_DrawSound, 80, 64, 0

; ---- load / save
mm_LoadMenu:
%assign i 1
%rep 6
    MENUITEM 1, 0, M_LoadSelect, '0'+i
%assign i i+1
%endrep
mm_LoadDef:  dd 6, mm_MainDef, mm_LoadMenu, M_DrawLoad, 80, 54, 0
mm_SaveMenu:
%assign i 1
%rep 6
    MENUITEM 1, 0, M_SaveSelect, '0'+i
%assign i i+1
%endrep
mm_SaveDef:  dd 6, mm_MainDef, mm_SaveMenu, M_DrawSave, 80, 54, 0

; ---- globals of m_menu.c (defaults; M_LoadDefaults overwrites them)
GLOBAL_DATA screenblocks
    dd 9
GLOBAL_DATA detailLevel
    dd 0
GLOBAL_DATA showMessages
    dd 1
GLOBAL_DATA mouseSensitivity
    dd 5
GLOBAL_DATA quickSaveSlot
    dd -1

mm_skullName: dd mm_s_skull1, mm_s_skull2
mm_s_skull1:  db "M_SKULL1", 0
mm_s_skull2:  db "M_SKULL2", 0
mm_s_doom:    db "M_DOOM", 0
mm_s_episod:  db "M_EPISOD", 0
mm_s_newg:    db "M_NEWG", 0
mm_s_skill:   db "M_SKILL", 0
mm_s_optttl:  db "M_OPTTTL", 0
mm_s_svol:    db "M_SVOL", 0
mm_s_loadg:   db "M_LOADG", 0
mm_s_saveg:   db "M_SAVEG", 0
mm_s_lsleft:  db "M_LSLEFT", 0
mm_s_lscntr:  db "M_LSCNTR", 0
mm_s_lsrght:  db "M_LSRGHT", 0
mm_s_therml:  db "M_THERML", 0
mm_s_thermm:  db "M_THERMM", 0
mm_s_thermr:  db "M_THERMR", 0
mm_s_thermo:  db "M_THERMO", 0
mm_s_help:    db "HELP", 0
mm_s_help1:   db "HELP1", 0
mm_s_help2:   db "HELP2", 0
mm_s_playpal: db "PLAYPAL", 0
mm_s_under:   db "_", 0
mm_s_empty:   db "empty slot", 0          ; 10 §4.3: not changed by a patch
mm_s_quitfmt: db "%s", 10, 10, "%s", 0
align 4
mm_detailNames: dd mm_s_gdhigh, mm_s_gdlow
mm_msgNames:    dd mm_s_msgoff, mm_s_msgon
mm_s_gdhigh:  db "M_GDHIGH", 0
mm_s_gdlow:   db "M_GDLOW", 0
mm_s_msgoff:  db "M_MSGOFF", 0
mm_s_msgon:   db "M_MSGON", 0
align 4
mm_gammamsg:  dd txt_GAMMA_0, txt_GAMMA_1, txt_GAMMA_2, txt_GAMMA_3, txt_GAMMA_4
mm_quit1:     dd txt_QUIT_DOOM_I_0, txt_QUIT_DOOM_I_1, txt_QUIT_DOOM_I_2, txt_QUIT_DOOM_I_3
              dd txt_QUIT_DOOM_I_4, txt_QUIT_DOOM_I_5, txt_QUIT_DOOM_I_6, txt_QUIT_DOOM_I_7
mm_quit2:     dd txt_QUIT_DOOM_II_0, txt_QUIT_DOOM_II_1, txt_QUIT_DOOM_II_2, txt_QUIT_DOOM_II_3
              dd txt_QUIT_DOOM_II_4, txt_QUIT_DOOM_II_5, txt_QUIT_DOOM_II_6, txt_QUIT_DOOM_II_7
mm_quitsnd1:  dd sfx_pldeth, sfx_dmpain, sfx_popain, sfx_slop, sfx_telept, sfx_posit1, sfx_posit3, sfx_sgtatk
mm_quitsnd2:  dd sfx_vilact, sfx_getpow, sfx_boscub, sfx_slop, sfx_skeswg, sfx_kntdth, sfx_bspact, sfx_sgtatk

section .bss
alignb 4
GLOBAL_DATA menuactive
    resd 1
GLOBAL_DATA inhelpscreens
    resd 1
GLOBAL_DATA messageToPrint
    resd 1
GLOBAL_DATA messageString
    resd 1
GLOBAL_DATA screenSize
    resd 1
GLOBAL_DATA saveStringEnter
    resd 1
GLOBAL_DATA itemOn
    resd 1
GLOBAL_DATA currentMenu
    resd 1
GLOBAL_DATA savegamestrings
    resb 10*SAVESTRINGSIZE
mm_messageLastMenuActive: resd 1
mm_messageRoutine:  resd 1
mm_messageNeedsInput: resd 1
mm_whichSkull:      resd 1
mm_skullAnimCounter: resd 1
mm_saveSlot:        resd 1
mm_saveCharIndex:   resd 1
mm_epi:             resd 1
mm_saveOldString:   resb SAVESTRINGSIZE+4
mm_tempstring:      resb 512
mm_linebuf:         resb 164

section .text
