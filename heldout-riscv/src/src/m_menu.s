# m_menu.s - menus, sliders, notes/questions, function keys, help pages,
# load/save menus, quit (spec chapter 10 §4).
.include "defs.inc"

# menu_t
.equ MN_NUM, 0          # w number of items
.equ MN_X, 4            # w
.equ MN_Y, 8            # w
.equ MN_LAST, 12        # w last chosen item
.equ MN_PREV, 16        # d previous menu or 0
.equ MN_DRAW, 24        # d drawer or 0
.equ MN_ITEMS, 32       # d item array
# menuitem_t (24 bytes)
.equ MNI_STATUS, 0      # w -1 empty, 0 can't choose, 1 normal, 2 slider
.equ MNI_KEY, 4         # w letter
.equ MNI_NAME, 8        # d graphic name or 0
.equ MNI_ROUTINE, 16    # d routine(choice) or 0
.equ SIZEOF_MNI, 24

.equ SAVESTRINGSIZE, 24
.equ SAVESLOTSZ, 32     # per slot buffer (24 chars + terminator, padded)
.equ LINEHEIGHT, 16
.equ SKULLXOFF, -32
.equ HU_FONTSTART, 33
.equ HU_FONTSIZE, 63

.macro SND n
    li a0, 0
    li a1, \n
    call S_StartSound
.endm

.macro TXT reg, idx
    la \reg, textptrs
    ld \reg, (\idx)*8(\reg)
.endm

# ======================================================================== data
.section .data
.balign 8
.globl menuactive
menuactive: .word 0
.globl mouseSensitivity
mouseSensitivity: .word 5
.globl screenblocks
screenblocks: .word 9
.globl detailLevel
detailLevel: .word 0
.globl inhelpscreens
inhelpscreens: .word 0
.globl messageNeedsInput
messageNeedsInput: .word 0
# showMessages belongs to the UI module; defined weak here so that a strong
# definition in hu_stuff.s wins without a clash.
.weak showMessages
showMessages: .word 1

mnu_screenSize: .word 6
mnu_itemOn: .word 0
mnu_whichSkull: .word 0
mnu_skullAnimCounter: .word 10
mnu_messageToPrint: .word 0
mnu_messageLastMenuActive: .word 0
mnu_saveStringEnter: .word 0
mnu_saveSlot: .word 0
mnu_saveCharIndex: .word 0
mnu_quickSaveSlot: .word -1
mnu_epi: .word 0
mnu_mousewait: .word 0
mnu_mousex: .word 0
mnu_mousey: .word 0
mnu_lastx: .word 0
mnu_lasty: .word 0
.balign 8
mnu_messageString: .dword 0
mnu_messageRoutine: .dword 0
mnu_currentMenu: .dword MainDef

# ---- menus
.balign 8
MainMenu:
    .word 1, 'n'
    .dword s_ngame, M_NewGame
    .word 1, 'o'
    .dword s_option, M_Options
    .word 1, 'l'
    .dword s_loadg, M_LoadGame
    .word 1, 's'
    .dword s_saveg, M_SaveGame
    .word 1, 'r'
    .dword s_rdthis, M_ReadThis
    .word 1, 'q'
    .dword s_quitg, M_QuitDOOM
MainDef:
    .word 6, 97, 64, 0
    .dword 0, M_DrawMainMenu, MainMenu

EpisodeMenu:
    .word 1, 'k'
    .dword s_epi1, M_Episode
    .word 1, 't'
    .dword s_epi2, M_Episode
    .word 1, 'i'
    .dword s_epi3, M_Episode
    .word 1, 't'
    .dword s_epi4, M_Episode
EpiDef:
    .word 4, 48, 63, 0
    .dword MainDef, M_DrawEpisode, EpisodeMenu

NewGameMenu:
    .word 1, 'i'
    .dword s_jkill, M_ChooseSkill
    .word 1, 'h'
    .dword s_rough, M_ChooseSkill
    .word 1, 'h'
    .dword s_hurt, M_ChooseSkill
    .word 1, 'u'
    .dword s_ultra, M_ChooseSkill
    .word 1, 'n'
    .dword s_nmare, M_ChooseSkill
NewDef:
    .word 5, 48, 63, 2
    .dword EpiDef, M_DrawNewGame, NewGameMenu

OptionsMenu:
    .word 1, 'e'
    .dword s_endgam, M_EndGame
    .word 1, 'm'
    .dword s_messg, M_ChangeMessages
    .word 1, 'g'
    .dword s_detail, M_ChangeDetail
    .word 2, 's'
    .dword s_scrnsz, M_SizeDisplay
    .word -1, 0
    .dword 0, 0
    .word 2, 'm'
    .dword s_msens, M_ChangeSensitivity
    .word -1, 0
    .dword 0, 0
    .word 1, 's'
    .dword s_svol, M_Sound
OptionsDef:
    .word 8, 60, 37, 0
    .dword MainDef, M_DrawOptions, OptionsMenu

ReadMenu1:
    .word 1, 0
    .dword 0, M_ReadThis2
ReadDef1:
    .word 1, 280, 185, 0
    .dword MainDef, M_DrawReadThis1, ReadMenu1

ReadMenu2:
    .word 1, 0
    .dword 0, M_FinishReadThis
ReadDef2:
    .word 1, 330, 175, 0
    .dword ReadDef1, M_DrawReadThis2, ReadMenu2

SoundMenu:
    .word 2, 's'
    .dword s_sfxvol, M_SfxVol
    .word -1, 0
    .dword 0, 0
    .word 2, 'm'
    .dword s_musvol, M_MusicVol
    .word -1, 0
    .dword 0, 0
SoundDef:
    .word 4, 80, 64, 0
    .dword OptionsDef, M_DrawSound, SoundMenu

LoadMenu:
    .word 1, '1'
    .dword 0, M_LoadSelect
    .word 1, '2'
    .dword 0, M_LoadSelect
    .word 1, '3'
    .dword 0, M_LoadSelect
    .word 1, '4'
    .dword 0, M_LoadSelect
    .word 1, '5'
    .dword 0, M_LoadSelect
    .word 1, '6'
    .dword 0, M_LoadSelect
LoadDef:
    .word 6, 80, 54, 0
    .dword MainDef, M_DrawLoad, LoadMenu

SaveMenu:
    .word 1, '1'
    .dword 0, M_SaveSelect
    .word 1, '2'
    .dword 0, M_SaveSelect
    .word 1, '3'
    .dword 0, M_SaveSelect
    .word 1, '4'
    .dword 0, M_SaveSelect
    .word 1, '5'
    .dword 0, M_SaveSelect
    .word 1, '6'
    .dword 0, M_SaveSelect
SaveDef:
    .word 6, 80, 54, 0
    .dword MainDef, M_DrawSave, SaveMenu

.section .rodata
s_ngame:  .asciz "M_NGAME"
s_option: .asciz "M_OPTION"
s_loadg:  .asciz "M_LOADG"
s_saveg:  .asciz "M_SAVEG"
s_rdthis: .asciz "M_RDTHIS"
s_quitg:  .asciz "M_QUITG"
s_epi1:   .asciz "M_EPI1"
s_epi2:   .asciz "M_EPI2"
s_epi3:   .asciz "M_EPI3"
s_epi4:   .asciz "M_EPI4"
s_jkill:  .asciz "M_JKILL"
s_rough:  .asciz "M_ROUGH"
s_hurt:   .asciz "M_HURT"
s_ultra:  .asciz "M_ULTRA"
s_nmare:  .asciz "M_NMARE"
s_endgam: .asciz "M_ENDGAM"
s_messg:  .asciz "M_MESSG"
s_detail: .asciz "M_DETAIL"
s_scrnsz: .asciz "M_SCRNSZ"
s_msens:  .asciz "M_MSENS"
s_svol:   .asciz "M_SVOL"
s_sfxvol: .asciz "M_SFXVOL"
s_musvol: .asciz "M_MUSVOL"
s_doom:   .asciz "M_DOOM"
s_episod: .asciz "M_EPISOD"
s_newg:   .asciz "M_NEWG"
s_skill:  .asciz "M_SKILL"
s_optttl: .asciz "M_OPTTTL"
s_gdhigh: .asciz "M_GDHIGH"
s_gdlow:  .asciz "M_GDLOW"
s_msgoff: .asciz "M_MSGOFF"
s_msgon:  .asciz "M_MSGON"
s_therml: .asciz "M_THERML"
s_thermm: .asciz "M_THERMM"
s_thermr: .asciz "M_THERMR"
s_thermo: .asciz "M_THERMO"
s_lsleft: .asciz "M_LSLEFT"
s_lscntr: .asciz "M_LSCNTR"
s_lsrght: .asciz "M_LSRGHT"
s_skull1: .asciz "M_SKULL1"
s_skull2: .asciz "M_SKULL2"
s_help:   .asciz "HELP"
s_help1:  .asciz "HELP1"
s_help2:  .asciz "HELP2"
s_playpal: .asciz "PLAYPAL"
s_empty:  .asciz "empty slot"
s_under:  .asciz "_"
s_nl2:    .asciz "\n\n"
.balign 8
mnu_quitsounds:
    .byte SFX_PLDETH, SFX_DMPAIN, SFX_POPAIN, SFX_SLOP, SFX_TELEPT, SFX_POSIT1, SFX_POSIT3, SFX_SGTATK
mnu_quitsounds2:
    .byte SFX_VILACT, SFX_GETPOW, SFX_BOSCUB, SFX_SLOP, SFX_SKESWG, SFX_KNTDTH, SFX_BSPACT, SFX_SGTATK

.section .bss
.balign 8
.globl mnu_font
mnu_font: .space 8*HU_FONTSIZE         # patch pointers for STCFN033..STCFN095
mnu_savegamestrings: .space SAVESLOTSZ*6
mnu_saveOldString: .space SAVESLOTSZ
mnu_linebuf: .space 256
mnu_tempstring: .space 512
mnu_namebuf: .space 16

# weak references to globals of other modules that aren't in the contract
.weak chat_on
.weak message_dontfuckwithme
.weak joybfire
.weak joybuse

.section .text

# ======================================================================== helpers
# mnu_drawname(a0 = x, a1 = y, a2 = lump name): draw graphic (fatal if missing)
mnu_drawname:
    FENTER 2
    mv s0, a0
    mv s1, a1
    mv a0, a2
    call W_CacheLumpName
    mv a2, a0
    mv a0, s0
    mv a1, s1
    call V_DrawPatch
    FLEAVE 2

# mnu_stpcpy(a0 = dst, a1 = src) -> a0 = pointer to the terminating 0 in dst
mnu_stpcpy:
1:  lbu t0, 0(a1)
    sb t0, 0(a0)
    beqz t0, 2f
    addi a0, a0, 1
    addi a1, a1, 1
    j 1b
2:  ret

# mnu_format(a0 = dst, a1 = fmt, a2 = string): copies fmt, the first %s replaced by string
mnu_format:
1:  lbu t0, 0(a1)
    beqz t0, 9f
    li t1, '%'
    bne t0, t1, 2f
    lbu t2, 1(a1)
    li t1, 's'
    bne t2, t1, 2f
    addi a1, a1, 2
3:  lbu t0, 0(a2)
    beqz t0, 1b
    sb t0, 0(a0)
    addi a0, a0, 1
    addi a2, a2, 1
    j 3b
2:  sb t0, 0(a0)
    addi a0, a0, 1
    addi a1, a1, 1
    j 1b
9:  sb zero, 0(a0)
    ret

# mnu_fontheight() -> a0 = height of '!'
mnu_fontheight:
    ld a0, mnu_font
    lh a0, PATCH_HEIGHT(a0)
    ret

# ------------------------------------------------------------------------
# M_StringWidth(a0 = string) -> a0 width in pixels
.globl M_StringWidth
M_StringWidth:
    li a1, 0
    la a2, mnu_font
1:  lbu t0, 0(a0)
    beqz t0, 9f
    addi a0, a0, 1
    li t1, 'a'
    blt t0, t1, 2f
    li t1, 'z'
    bgt t0, t1, 2f
    addi t0, t0, -32
2:  addi t0, t0, -HU_FONTSTART
    bltz t0, 3f
    li t1, HU_FONTSIZE
    bge t0, t1, 3f
    slli t0, t0, 3
    add t0, t0, a2
    ld t0, 0(t0)
    lh t0, PATCH_WIDTH(t0)
    addw a1, a1, t0
    j 1b
3:  addiw a1, a1, 4
    j 1b
9:  mv a0, a1
    ret

# M_WriteText(a0 = x, a1 = y, a2 = string): menu text (line break: back to x, 12 down)
.globl M_WriteText
M_WriteText:
    FENTER 6
    mv s0, a0           # start x
    mv s1, a0           # cx
    mv s2, a1           # cy
    mv s3, a2           # ptr
    la s4, mnu_font
1:  lbu t0, 0(s3)
    beqz t0, 9f
    addi s3, s3, 1
    li t1, 10
    bne t0, t1, 2f
    mv s1, s0
    addiw s2, s2, 12
    j 1b
2:  li t1, 'a'
    blt t0, t1, 3f
    li t1, 'z'
    bgt t0, t1, 3f
    addi t0, t0, -32
3:  addi t0, t0, -HU_FONTSTART
    bltz t0, 4f
    li t1, HU_FONTSIZE
    bge t0, t1, 4f
    slli t0, t0, 3
    add t0, t0, s4
    ld a2, 0(t0)
    lh s5, PATCH_WIDTH(a2)
    addw t1, s1, s5
    li t2, SCREENWIDTH
    bgt t1, t2, 9f
    mv a0, s1
    mv a1, s2
    call V_DrawPatch
    addw s1, s1, s5
    j 1b
4:  addiw s1, s1, 4
    j 1b
9:  FLEAVE 6

# ======================================================================== init / ticker
.globl M_Init
M_Init:
    FENTER 3
    # font
    li s0, 0
1:  la a0, mnu_namebuf
    li t0, 'S'
    sb t0, 0(a0)
    li t0, 'T'
    sb t0, 1(a0)
    li t0, 'C'
    sb t0, 2(a0)
    li t0, 'F'
    sb t0, 3(a0)
    li t0, 'N'
    sb t0, 4(a0)
    addi t1, s0, HU_FONTSTART
    li t2, 100
    divu t3, t1, t2
    remu t1, t1, t2
    addi t3, t3, '0'
    sb t3, 5(a0)
    li t2, 10
    divu t3, t1, t2
    remu t1, t1, t2
    addi t3, t3, '0'
    sb t3, 6(a0)
    addi t1, t1, '0'
    sb t1, 7(a0)
    sb zero, 8(a0)
    call W_CacheLumpName
    la t0, mnu_font
    slli t1, s0, 3
    add t0, t0, t1
    sd a0, 0(t0)
    addi s0, s0, 1
    li t0, HU_FONTSIZE
    blt s0, t0, 1b

    la t0, MainDef
    sd t0, mnu_currentMenu, t1
    sw zero, menuactive, t1
    lw t0, MainDef+MN_LAST
    sw t0, mnu_itemOn, t1
    sw zero, mnu_whichSkull, t1
    li t0, 10
    sw t0, mnu_skullAnimCounter, t1
    lw t0, screenblocks
    addiw t0, t0, -3
    sw t0, mnu_screenSize, t1
    sw zero, mnu_messageToPrint, t1
    sd zero, mnu_messageString, t1
    sw zero, mnu_messageLastMenuActive, t1
    li t0, -1
    sw t0, mnu_quickSaveSlot, t1

    lw s1, gamemode
    lw s2, gameversion
    # three episodes before Ultimate Doom
    li t0, GV_ULTIMATE
    beq s2, t0, 2f
    li t0, 3
    sw t0, EpiDef+MN_NUM, t1
    j 3f
2:  # Ultimate Doom: read this goes straight to the one help page
    la t0, M_ReadThis2
    la t1, MainMenu+4*SIZEOF_MNI
    sd t0, MNI_ROUTINE(t1)
    sd zero, ReadDef2+MN_PREV, t1
3:  li t0, GM_COMMERCIAL
    bne s1, t0, 4f
    # Doom II: no "read this", quit takes its place
    la t0, MainMenu+5*SIZEOF_MNI
    la t1, MainMenu+4*SIZEOF_MNI
    ld t2, 0(t0)
    sd t2, 0(t1)
    ld t2, 8(t0)
    sd t2, 8(t1)
    ld t2, 16(t0)
    sd t2, 16(t1)
    li t0, 5
    sw t0, MainDef+MN_NUM, t1
    li t0, 72
    sw t0, MainDef+MN_Y, t1
    la t0, MainDef
    sd t0, NewDef+MN_PREV, t1
    la t0, M_DrawReadThisCommercial
    sd t0, ReadDef1+MN_DRAW, t1
    li t0, 330
    sw t0, ReadDef1+MN_X, t1
    li t0, 165
    sw t0, ReadDef1+MN_Y, t1
    la t0, M_FinishReadThis
    sd t0, ReadMenu1+MNI_ROUTINE, t1
4:  FLEAVE 3

.globl M_Ticker
M_Ticker:
    lw t0, mnu_skullAnimCounter
    addiw t0, t0, -1
    bgtz t0, 1f
    lw t1, mnu_whichSkull
    xori t1, t1, 1
    sw t1, mnu_whichSkull, t2
    li t0, 8
1:  sw t0, mnu_skullAnimCounter, t2
    ret

# ======================================================================== control
.globl M_StartControlPanel
M_StartControlPanel:
    lw t0, menuactive
    bnez t0, 1f
    li t0, 1
    sw t0, menuactive, t1
    la t0, MainDef
    sd t0, mnu_currentMenu, t1
    lw t0, MN_LAST(t0)
    sw t0, mnu_itemOn, t1
1:  ret

M_ClearMenus:
    sw zero, menuactive, t0
    ret

# M_SetupNextMenu(a0 = menu)
M_SetupNextMenu:
    sd a0, mnu_currentMenu, t0
    lw t1, MN_LAST(a0)
    sw t1, mnu_itemOn, t0
    ret

# M_StartMessage(a0 = string, a1 = routine or 0, a2 = needs input)
.globl M_StartMessage
M_StartMessage:
    lw t0, menuactive
    sw t0, mnu_messageLastMenuActive, t1
    li t0, 1
    sw t0, mnu_messageToPrint, t1
    sd a0, mnu_messageString, t1
    sd a1, mnu_messageRoutine, t1
    sw a2, messageNeedsInput, t1
    sw t0, menuactive, t1
    ret

# local player's message: a0 = text pointer
mnu_setmessage:
    lw t0, consoleplayer
    li t1, SIZEOF_PLAYER
    mul t0, t0, t1
    la t1, players
    add t0, t0, t1
    sd a0, PL_MESSAGE(t0)
    ret

# ======================================================================== item routines
M_NewGame:
    FENTER 0
    lw t0, netgame
    beqz t0, 1f
    lw t0, demoplayback
    bnez t0, 1f
    TXT a0, TXT_NOTE_NEW_GAME_IN_NETWORK_GAME
    li a1, 0
    li a2, 0
    call M_StartMessage
    j 9f
1:  lw t0, gamemode
    li t1, GM_COMMERCIAL
    la a0, NewDef
    beq t0, t1, 2f
    la a0, EpiDef
2:  call M_SetupNextMenu
9:  FLEAVE 0

M_Episode:
    FENTER 0
    lw t0, gamemode
    li t1, GM_SHAREWARE
    bne t0, t1, 1f
    beqz a0, 1f
    TXT a0, TXT_NOTE_SHAREWARE
    li a1, 0
    li a2, 0
    call M_StartMessage
    la a0, ReadDef1
    call M_SetupNextMenu
    j 9f
1:  sw a0, mnu_epi, t0
    la a0, NewDef
    call M_SetupNextMenu
9:  FLEAVE 0

M_ChooseSkill:
    FENTER 0
    li t0, 4
    bne a0, t0, 1f
    TXT a0, TXT_ASK_NIGHTMARE
    la a1, M_VerifyNightmare
    li a2, 1
    call M_StartMessage
    j 9f
1:  lw a1, mnu_epi
    addiw a1, a1, 1
    li a2, 1
    call G_DeferedInitNew
    call M_ClearMenus
9:  FLEAVE 0

M_VerifyNightmare:
    FENTER 0
    li t0, 'y'
    bne a0, t0, 9f
    li a0, 4
    lw a1, mnu_epi
    addiw a1, a1, 1
    li a2, 1
    call G_DeferedInitNew
    call M_ClearMenus
9:  FLEAVE 0

M_Options:
    la a0, OptionsDef
    j M_SetupNextMenu

M_Sound:
    la a0, SoundDef
    j M_SetupNextMenu

M_ReadThis:
    la a0, ReadDef1
    j M_SetupNextMenu

M_ReadThis2:
    la a0, ReadDef2
    j M_SetupNextMenu

M_FinishReadThis:
    la a0, MainDef
    j M_SetupNextMenu

M_LoadGame:
    FENTER 0
    lw t0, netgame
    beqz t0, 1f
    TXT a0, TXT_NOTE_LOAD_IN_NETWORK_GAME
    li a1, 0
    li a2, 0
    call M_StartMessage
    j 9f
1:  la a0, LoadDef
    call M_SetupNextMenu
    call M_ReadSaveStrings
9:  FLEAVE 0

M_SaveGame:
    FENTER 0
    lw t0, usergame
    bnez t0, 1f
    TXT a0, TXT_NOTE_SAVE_WITHOUT_GAME
    li a1, 0
    li a2, 0
    call M_StartMessage
    j 9f
1:  lw t0, gamestate
    li t1, GS_LEVEL
    bne t0, t1, 9f
    la a0, SaveDef
    call M_SetupNextMenu
    call M_ReadSaveStrings
9:  FLEAVE 0

# M_ReadSaveStrings: descriptions of the 6 slots
M_ReadSaveStrings:
    FENTER 3
    li s0, 0
1:  mv a0, s0
    call G_GetSaveDescription
    la s1, mnu_savegamestrings
    slli t0, s0, 5
    add s1, s1, t0
    li t0, SIZEOF_MNI
    mul t0, t0, s0
    la s2, LoadMenu
    add s2, s2, t0
    beqz a0, 2f
    mv a1, a0
    mv a0, s1
    li a2, SAVESTRINGSIZE
    call memcpy
    sb zero, SAVESTRINGSIZE(s1)
    li t0, 1
    sw t0, MNI_STATUS(s2)
    j 3f
2:  mv a0, s1
    la a1, s_empty
    call mnu_stpcpy
    sw zero, MNI_STATUS(s2)
3:  addi s0, s0, 1
    li t0, 6
    blt s0, t0, 1b
    FLEAVE 3

M_LoadSelect:
    FENTER 0
    call G_LoadGame
    call M_ClearMenus
    FLEAVE 0

# M_SaveSelect(a0 = slot): start typing a description
M_SaveSelect:
    FENTER 2
    li t0, 1
    sw t0, mnu_saveStringEnter, t1
    sw a0, mnu_saveSlot, t1
    la s0, mnu_savegamestrings
    slli t0, a0, 5
    add s0, s0, t0
    la a0, mnu_saveOldString
    mv a1, s0
    call mnu_stpcpy
    mv a0, s0
    la a1, s_empty
    call strcmp_local
    bnez a0, 1f
    sb zero, 0(s0)
1:  mv a0, s0
    call strlen
    sw a0, mnu_saveCharIndex, t0
    FLEAVE 2

# strcmp_local(a0, a1) -> 0 if equal
strcmp_local:
1:  lbu t0, 0(a0)
    lbu t1, 0(a1)
    bne t0, t1, 2f
    beqz t0, 3f
    addi a0, a0, 1
    addi a1, a1, 1
    j 1b
2:  li a0, 1
    ret
3:  li a0, 0
    ret

# M_DoSave(a0 = slot)
M_DoSave:
    FENTER 1
    mv s0, a0
    la a1, mnu_savegamestrings
    slli t0, s0, 5
    add a1, a1, t0
    call G_SaveGame
    call M_ClearMenus
    lw t0, mnu_quickSaveSlot
    li t1, -2
    bne t0, t1, 1f
    sw s0, mnu_quickSaveSlot, t0
1:  FLEAVE 1

M_QuickSave:
    FENTER 0
    lw t0, usergame
    bnez t0, 1f
    SND SFX_OOF
    j 9f
1:  lw t0, gamestate
    li t1, GS_LEVEL
    bne t0, t1, 9f
    lw t0, mnu_quickSaveSlot
    bgez t0, 2f
    call M_StartControlPanel
    call M_ReadSaveStrings
    la a0, SaveDef
    call M_SetupNextMenu
    li t0, -2
    sw t0, mnu_quickSaveSlot, t1
    j 9f
2:  la a2, mnu_savegamestrings
    slli t0, t0, 5
    add a2, a2, t0
    TXT a1, TXT_ASK_QUICKSAVE
    la a0, mnu_tempstring
    call mnu_format
    la a0, mnu_tempstring
    la a1, M_QuickSaveResponse
    li a2, 1
    call M_StartMessage
9:  FLEAVE 0

M_QuickSaveResponse:
    FENTER 0
    li t0, 'y'
    bne a0, t0, 9f
    lw a0, mnu_quickSaveSlot
    call M_DoSave
    SND SFX_SWTCHX
9:  FLEAVE 0

M_QuickLoad:
    FENTER 0
    lw t0, netgame
    beqz t0, 1f
    TXT a0, TXT_NOTE_QUICKLOAD_IN_NETWORK_GAME
    li a1, 0
    li a2, 0
    call M_StartMessage
    j 9f
1:  lw t0, mnu_quickSaveSlot
    bgez t0, 2f
    TXT a0, TXT_NOTE_NO_QUICKSAVE_SLOT
    li a1, 0
    li a2, 0
    call M_StartMessage
    j 9f
2:  la a2, mnu_savegamestrings
    slli t0, t0, 5
    add a2, a2, t0
    TXT a1, TXT_ASK_QUICKLOAD
    la a0, mnu_tempstring
    call mnu_format
    la a0, mnu_tempstring
    la a1, M_QuickLoadResponse
    li a2, 1
    call M_StartMessage
9:  FLEAVE 0

M_QuickLoadResponse:
    FENTER 0
    li t0, 'y'
    bne a0, t0, 9f
    lw a0, mnu_quickSaveSlot
    call M_LoadSelect
    SND SFX_SWTCHX
9:  FLEAVE 0

M_EndGame:
    FENTER 0
    lw t0, usergame
    bnez t0, 1f
    SND SFX_OOF
    j 9f
1:  lw t0, netgame
    beqz t0, 2f
    TXT a0, TXT_NOTE_END_NETWORK_GAME
    li a1, 0
    li a2, 0
    call M_StartMessage
    j 9f
2:  TXT a0, TXT_ASK_END_GAME
    la a1, M_EndGameResponse
    li a2, 1
    call M_StartMessage
9:  FLEAVE 0

M_EndGameResponse:
    FENTER 0
    li t0, 'y'
    bne a0, t0, 9f
    ld t0, mnu_currentMenu
    lw t1, mnu_itemOn
    sw t1, MN_LAST(t0)
    call M_ClearMenus
    call D_StartTitle
9:  FLEAVE 0

M_QuitDOOM:
    FENTER 1
    lw t0, gametic
    andi t0, t0, 7
    lw t1, gamemode
    li t2, GM_COMMERCIAL
    li t3, TXT_QUIT_DOOM_I_0
    bne t1, t2, 1f
    li t3, TXT_QUIT_DOOM_II_0
1:  add t0, t0, t3
    slli t0, t0, 3
    la t1, textptrs
    add t0, t0, t1
    ld a1, 0(t0)
    la a0, mnu_tempstring
    call mnu_stpcpy
    la a1, s_nl2
    call mnu_stpcpy
    TXT a1, TXT_QUIT_ENDING
    call mnu_stpcpy
    la a0, mnu_tempstring
    la a1, M_QuitResponse
    li a2, 1
    call M_StartMessage
    FLEAVE 1

M_QuitResponse:
    FENTER 2
    li t0, 'y'
    bne a0, t0, 9f
    lw t0, netgame
    bnez t0, 5f
    lw t0, gametic
    sraiw t0, t0, 2
    andi t0, t0, 7
    lw t1, gamemode
    li t2, GM_COMMERCIAL
    la t3, mnu_quitsounds
    bne t1, t2, 1f
    la t3, mnu_quitsounds2
1:  add t3, t3, t0
    lbu a1, 0(t3)
    li a0, 0
    call S_StartSound
    # wait 1.5 seconds, keeping the sound fed
    call I_GetTimeUS
    mv s0, a0
2:  call I_UpdateSound
    li a0, 2000
    call I_WaitUS
    call I_GetTimeUS
    sub a0, a0, s0
    li t0, 1500000
    blt a0, t0, 2b
5:  lw t0, demorecording
    beqz t0, 6f
    call G_CheckDemoStatus
6:  li a0, 0
    call I_Exit
9:  FLEAVE 2

M_ChangeMessages:
    FENTER 0
    lw t0, showMessages
    seqz t0, t0
    sw t0, showMessages, t1
    TXT a0, TXT_MESSAGES_OFF
    beqz t0, 1f
    TXT a0, TXT_MESSAGES_ON
1:  call mnu_setmessage
    lla t0, message_dontfuckwithme
    beqz t0, 2f
    li t1, 1
    sw t1, 0(t0)
2:  FLEAVE 0

M_ChangeDetail:
    FENTER 0
    lw t0, detailLevel
    seqz t0, t0
    sw t0, detailLevel, t1
    lw a0, screenblocks
    mv a1, t0
    call R_SetViewSize
    lw t0, detailLevel
    TXT a0, TXT_HIGH_DETAIL
    beqz t0, 1f
    TXT a0, TXT_LOW_DETAIL
1:  call mnu_setmessage
    FLEAVE 0

# M_SizeDisplay(a0 = 0 smaller, 1 larger)
M_SizeDisplay:
    FENTER 0
    lw t0, mnu_screenSize
    lw t1, screenblocks
    bnez a0, 1f
    blez t0, 3f
    addiw t0, t0, -1
    addiw t1, t1, -1
    j 2f
1:  li t2, 8
    bge t0, t2, 3f
    addiw t0, t0, 1
    addiw t1, t1, 1
2:  sw t0, mnu_screenSize, t2
    sw t1, screenblocks, t2
3:  lw a0, screenblocks
    lw a1, detailLevel
    call R_SetViewSize
    FLEAVE 0

M_ChangeSensitivity:
    lw t0, mouseSensitivity
    bnez a0, 1f
    blez t0, 9f
    addiw t0, t0, -1
    j 2f
1:  li t1, 9
    bge t0, t1, 9f
    addiw t0, t0, 1
2:  sw t0, mouseSensitivity, t1
9:  ret

M_SfxVol:
    FENTER 0
    lw t0, snd_SfxVolume
    bnez a0, 1f
    blez t0, 3f
    addiw t0, t0, -1
    j 2f
1:  li t1, 15
    bge t0, t1, 3f
    addiw t0, t0, 1
2:  sw t0, snd_SfxVolume, t1
3:  lw a0, snd_SfxVolume
    call S_SetSfxVolume
    FLEAVE 0

M_MusicVol:
    FENTER 0
    lw t0, snd_MusicVolume
    bnez a0, 1f
    blez t0, 3f
    addiw t0, t0, -1
    j 2f
1:  li t1, 15
    bge t0, t1, 3f
    addiw t0, t0, 1
2:  sw t0, snd_MusicVolume, t1
3:  lw a0, snd_MusicVolume
    call S_SetMusicVolume
    FLEAVE 0

# ======================================================================== drawers
M_DrawMainMenu:
    li a0, 94
    li a1, 2
    la a2, s_doom
    j mnu_drawname

M_DrawEpisode:
    li a0, 54
    li a1, 38
    la a2, s_episod
    j mnu_drawname

M_DrawNewGame:
    FENTER 0
    li a0, 96
    li a1, 14
    la a2, s_newg
    call mnu_drawname
    li a0, 54
    li a1, 38
    la a2, s_skill
    call mnu_drawname
    FLEAVE 0

M_DrawReadThis1:
    li t0, 1
    sw t0, inhelpscreens, t1
    li a0, 0
    li a1, 0
    la a2, s_help2
    j mnu_drawname

M_DrawReadThis2:
    li t0, 1
    sw t0, inhelpscreens, t1
    li a0, 0
    li a1, 0
    la a2, s_help1
    j mnu_drawname

M_DrawReadThisCommercial:
    li t0, 1
    sw t0, inhelpscreens, t1
    li a0, 0
    li a1, 0
    la a2, s_help
    j mnu_drawname

# M_DrawThermo(a0 = x, a1 = y, a2 = width, a3 = dot)
M_DrawThermo:
    FENTER 6
    mv s0, a0
    mv s1, a1
    mv s2, a2
    mv s3, a3
    la a2, s_therml
    call mnu_drawname
    la a0, s_thermm
    call W_CacheLumpName
    mv s5, a0
    addiw s4, s0, 8
1:  blez s2, 2f
    mv a0, s4
    mv a1, s1
    mv a2, s5
    call V_DrawPatch
    addiw s4, s4, 8
    addiw s2, s2, -1
    j 1b
2:  mv a0, s4
    mv a1, s1
    la a2, s_thermr
    call mnu_drawname
    slliw a0, s3, 3
    addw a0, a0, s0
    addiw a0, a0, 8
    mv a1, s1
    la a2, s_thermo
    call mnu_drawname
    FLEAVE 6

M_DrawOptions:
    FENTER 0
    li a0, 108
    li a1, 15
    la a2, s_optttl
    call mnu_drawname
    lw t0, detailLevel
    la a2, s_gdhigh
    beqz t0, 1f
    la a2, s_gdlow
1:  lw a0, OptionsDef+MN_X
    addiw a0, a0, 175
    lw a1, OptionsDef+MN_Y
    addiw a1, a1, LINEHEIGHT*2
    call mnu_drawname
    lw t0, showMessages
    la a2, s_msgoff
    beqz t0, 2f
    la a2, s_msgon
2:  lw a0, OptionsDef+MN_X
    addiw a0, a0, 120
    lw a1, OptionsDef+MN_Y
    addiw a1, a1, LINEHEIGHT*1
    call mnu_drawname
    lw a0, OptionsDef+MN_X
    lw a1, OptionsDef+MN_Y
    addiw a1, a1, LINEHEIGHT*4
    li a2, 9
    lw a3, mnu_screenSize
    call M_DrawThermo
    lw a0, OptionsDef+MN_X
    lw a1, OptionsDef+MN_Y
    addiw a1, a1, LINEHEIGHT*6
    li a2, 10
    lw a3, mouseSensitivity
    call M_DrawThermo
    FLEAVE 0

M_DrawSound:
    FENTER 0
    li a0, 60
    li a1, 38
    la a2, s_svol
    call mnu_drawname
    lw a0, SoundDef+MN_X
    lw a1, SoundDef+MN_Y
    addiw a1, a1, LINEHEIGHT*1
    li a2, 16
    lw a3, snd_SfxVolume
    call M_DrawThermo
    lw a0, SoundDef+MN_X
    lw a1, SoundDef+MN_Y
    addiw a1, a1, LINEHEIGHT*3
    li a2, 16
    lw a3, snd_MusicVolume
    call M_DrawThermo
    FLEAVE 0

# M_DrawSaveLoadBorder(a0 = x, a1 = y)
M_DrawSaveLoadBorder:
    FENTER 4
    mv s0, a0
    addiw s1, a1, 7
    addiw a0, s0, -8
    mv a1, s1
    la a2, s_lsleft
    call mnu_drawname
    la a0, s_lscntr
    call W_CacheLumpName
    mv s3, a0
    li s2, 24
1:  mv a0, s0
    mv a1, s1
    mv a2, s3
    call V_DrawPatch
    addiw s0, s0, 8
    addiw s2, s2, -1
    bnez s2, 1b
    mv a0, s0
    mv a1, s1
    la a2, s_lsrght
    call mnu_drawname
    FLEAVE 4

# mnu_drawslots: borders and descriptions of the 6 slots
mnu_drawslots:
    FENTER 2
    li s0, 0
1:  lw a0, LoadDef+MN_X
    lw a1, LoadDef+MN_Y
    slliw t0, s0, 4
    addw a1, a1, t0
    mv s1, a1
    call M_DrawSaveLoadBorder
    lw a0, LoadDef+MN_X
    mv a1, s1
    la a2, mnu_savegamestrings
    slli t0, s0, 5
    add a2, a2, t0
    call M_WriteText
    addi s0, s0, 1
    li t0, 6
    blt s0, t0, 1b
    FLEAVE 2

M_DrawLoad:
    FENTER 0
    li a0, 72
    li a1, 28
    la a2, s_loadg
    call mnu_drawname
    call mnu_drawslots
    FLEAVE 0

M_DrawSave:
    FENTER 1
    li a0, 72
    li a1, 28
    la a2, s_saveg
    call mnu_drawname
    call mnu_drawslots
    lw t0, mnu_saveStringEnter
    beqz t0, 9f
    lw s0, mnu_saveSlot
    la a0, mnu_savegamestrings
    slli t0, s0, 5
    add a0, a0, t0
    call M_StringWidth
    lw t0, LoadDef+MN_X
    addw a0, a0, t0
    lw a1, LoadDef+MN_Y
    slliw t0, s0, 4
    addw a1, a1, t0
    la a2, s_under
    call M_WriteText
9:  FLEAVE 1

# ------------------------------------------------------------------------
# M_Drawer: the menu or a note/question, on top of everything
.globl M_Drawer
M_Drawer:
    FENTER 6
    sw zero, inhelpscreens, t0
    lw t0, mnu_messageToPrint
    beqz t0, 20f
    # ---- note or question: lines centered
    ld s0, mnu_messageString
    call mnu_fontheight
    mv s2, a0               # font height
    mv t1, a0               # string height
    mv t0, s0
1:  lbu t2, 0(t0)
    beqz t2, 2f
    addi t0, t0, 1
    li t3, 10
    bne t2, t3, 1b
    addw t1, t1, s2
    j 1b
2:  sraiw t1, t1, 1
    li s1, 100
    subw s1, s1, t1         # y
3:  lbu t0, 0(s0)
    beqz t0, 9f
    # copy one line into linebuf
    la t1, mnu_linebuf
    li t3, 0
4:  lbu t0, 0(s0)
    beqz t0, 6f
    addi s0, s0, 1
    li t2, 10
    beq t0, t2, 6f
    li t2, 255
    bge t3, t2, 4b
    add t2, t1, t3
    sb t0, 0(t2)
    addi t3, t3, 1
    j 4b
6:  add t2, t1, t3
    sb zero, 0(t2)
    la a0, mnu_linebuf
    call M_StringWidth
    sraiw a0, a0, 1
    li t0, 160
    subw a0, t0, a0
    mv a1, s1
    la a2, mnu_linebuf
    call M_WriteText
    addw s1, s1, s2
    j 3b

20: lw t0, menuactive
    beqz t0, 9f
    ld s0, mnu_currentMenu
    ld t0, MN_DRAW(s0)
    beqz t0, 21f
    jalr t0
21: ld s0, mnu_currentMenu
    lw s1, MN_X(s0)
    lw s2, MN_Y(s0)
    lw s3, MN_NUM(s0)
    ld s4, MN_ITEMS(s0)
22: blez s3, 25f
    ld a0, MNI_NAME(s4)
    beqz a0, 24f
    lbu t0, 0(a0)
    beqz t0, 24f
    call W_CheckNumForName
    bltz a0, 24f
    call W_CacheLumpNum
    mv a2, a0
    mv a0, s1
    mv a1, s2
    call V_DrawPatch
24: addiw s2, s2, LINEHEIGHT
    addi s4, s4, SIZEOF_MNI
    addiw s3, s3, -1
    j 22b
25: # skull
    lw a0, MN_X(s0)
    addiw a0, a0, SKULLXOFF
    lw a1, MN_Y(s0)
    addiw a1, a1, -5
    lw t0, mnu_itemOn
    slliw t0, t0, 4
    addw a1, a1, t0
    lw t0, mnu_whichSkull
    la a2, s_skull1
    beqz t0, 26f
    la a2, s_skull2
26: call mnu_drawname
9:  FLEAVE 6

# ======================================================================== responder
# M_Responder(a0 = event) -> a0 = 1 if eaten
.globl M_Responder
M_Responder:
    FENTER 6
    mv s0, a0
    li s1, -1               # ch
    lw t0, EVT_TYPE(s0)
    li t1, EV_JOYSTICK
    beq t0, t1, 100f
    li t1, EV_MOUSE
    beq t0, t1, 120f
    li t1, EV_KEYDOWN
    bne t0, t1, 200f
    lw s1, EVT_DATA1(s0)
    j 200f

100: # ---- joystick: only with the menu open, every report counts
    lw t0, menuactive
    beqz t0, 200f
    lw t1, EVT_DATA3(s0)
    bgez t1, 1f
    li s1, KEY_UPARROW
    j 2f
1:  blez t1, 2f
    li s1, KEY_DOWNARROW
2:  lw t1, EVT_DATA2(s0)
    bgez t1, 1f
    li s1, KEY_LEFTARROW
    j 2f
1:  blez t1, 2f
    li s1, KEY_RIGHTARROW
2:  lw t2, EVT_DATA1(s0)
    # fire button
    lla t3, joybfire
    li t4, 0
    beqz t3, 3f
    lw t4, 0(t3)
3:  bltz t4, 5f
    srl t5, t2, t4
    andi t5, t5, 1
    beqz t5, 5f
    li s1, KEY_ENTER
    lw t5, mnu_messageToPrint
    beqz t5, 5f
    lw t5, messageNeedsInput
    beqz t5, 5f
    li s1, 'y'
5:  # use button
    lla t3, joybuse
    li t4, 3
    beqz t3, 6f
    lw t4, 0(t3)
6:  bltz t4, 200f
    srl t5, t2, t4
    andi t5, t5, 1
    beqz t5, 200f
    li s1, KEY_BACKSPACE
    lw t5, mnu_messageToPrint
    beqz t5, 7f
    lw t5, messageNeedsInput
    beqz t5, 7f
    li s1, 'n'
    j 200f
7:  lw t5, mnu_saveStringEnter
    beqz t5, 200f
    li s1, KEY_ESCAPE
    j 200f

120: # ---- mouse: only with the menu open and after the wait
    lw t0, menuactive
    beqz t0, 200f
    call I_GetTime
    sext.w s2, a0           # now
    lw t1, mnu_mousewait
    bge t1, s2, 200f
    lw t0, mnu_mousey
    lw t1, EVT_DATA3(s0)
    addw t0, t0, t1
    lw t2, mnu_lasty
    addiw t3, t2, -30
    bge t0, t3, 1f
    li s1, KEY_DOWNARROW
    addiw t4, s2, 5
    sw t4, mnu_mousewait, t5
    addiw t2, t2, -30
    mv t0, t2
    j 2f
1:  addiw t3, t2, 30
    ble t0, t3, 2f
    li s1, KEY_UPARROW
    addiw t4, s2, 5
    sw t4, mnu_mousewait, t5
    addiw t2, t2, 30
    mv t0, t2
2:  sw t0, mnu_mousey, t5
    sw t2, mnu_lasty, t5
    lw t0, mnu_mousex
    lw t1, EVT_DATA2(s0)
    addw t0, t0, t1
    lw t2, mnu_lastx
    addiw t3, t2, -30
    bge t0, t3, 1f
    li s1, KEY_LEFTARROW
    addiw t4, s2, 5
    sw t4, mnu_mousewait, t5
    addiw t2, t2, -30
    mv t0, t2
    j 2f
1:  addiw t3, t2, 30
    ble t0, t3, 2f
    li s1, KEY_RIGHTARROW
    addiw t4, s2, 5
    sw t4, mnu_mousewait, t5
    addiw t2, t2, 30
    mv t0, t2
2:  sw t0, mnu_mousex, t5
    sw t2, mnu_lastx, t5
    lw t0, EVT_DATA1(s0)
    andi t1, t0, 1
    beqz t1, 3f
    li s1, KEY_ENTER
    addiw t4, s2, 15
    sw t4, mnu_mousewait, t5
3:  andi t1, t0, 2
    beqz t1, 200f
    li s1, KEY_BACKSPACE
    addiw t4, s2, 15
    sw t4, mnu_mousewait, t5

200: li t0, -1
    beq s1, t0, .Lfalse

    # ---- typing a save description
    lw t0, mnu_saveStringEnter
    beqz t0, 300f
    lw t0, mnu_saveSlot
    la s2, mnu_savegamestrings
    slli t0, t0, 5
    add s2, s2, t0
    lw s3, mnu_saveCharIndex
    li t0, KEY_BACKSPACE
    bne s1, t0, 1f
    blez s3, .Ltrue
    addiw s3, s3, -1
    sw s3, mnu_saveCharIndex, t0
    add t0, s2, s3
    sb zero, 0(t0)
    j .Ltrue
1:  li t0, KEY_ESCAPE
    bne s1, t0, 2f
    sw zero, mnu_saveStringEnter, t0
    mv a0, s2
    la a1, mnu_saveOldString
    call mnu_stpcpy
    j .Ltrue
2:  li t0, KEY_ENTER
    bne s1, t0, 3f
    sw zero, mnu_saveStringEnter, t0
    lbu t0, 0(s2)
    beqz t0, .Ltrue
    lw a0, mnu_saveSlot
    call M_DoSave
    j .Ltrue
3:  mv t0, s1
    li t1, 'a'
    blt t0, t1, 4f
    li t1, 'z'
    bgt t0, t1, 4f
    addi t0, t0, -32
4:  li t1, 32
    blt t0, t1, .Ltrue
    li t1, 95
    bgt t0, t1, .Ltrue
    mv s4, t0
    li t1, SAVESTRINGSIZE-1
    bge s3, t1, .Ltrue
    mv a0, s2
    call M_StringWidth
    li t1, (SAVESTRINGSIZE-2)*8
    bge a0, t1, .Ltrue
    add t0, s2, s3
    sb s4, 0(t0)
    sb zero, 1(t0)
    addiw s3, s3, 1
    sw s3, mnu_saveCharIndex, t0
    j .Ltrue

300: # ---- note or question open
    lw t0, mnu_messageToPrint
    beqz t0, 400f
    lw t0, messageNeedsInput
    beqz t0, 1f
    li t0, ' '
    beq s1, t0, 1f
    li t0, 'n'
    beq s1, t0, 1f
    li t0, 'y'
    beq s1, t0, 1f
    li t0, KEY_ESCAPE
    bne s1, t0, .Lfalse
1:  lw t0, mnu_messageLastMenuActive
    sw t0, menuactive, t1
    sw zero, mnu_messageToPrint, t1
    ld t0, mnu_messageRoutine
    beqz t0, 2f
    mv a0, s1
    jalr t0
2:  sw zero, menuactive, t1
    SND SFX_SWTCHX
    j .Ltrue

400: # ---- function keys, only with no menu open
    lw t0, menuactive
    bnez t0, 500f
    li t0, KEY_MINUS
    beq s1, t0, 410f
    li t0, KEY_EQUALS
    beq s1, t0, 410f
    li t0, KEY_F1
    beq s1, t0, 421f
    li t0, KEY_F2
    beq s1, t0, 422f
    li t0, KEY_F3
    beq s1, t0, 423f
    li t0, KEY_F4
    beq s1, t0, 424f
    li t0, KEY_F5
    beq s1, t0, 425f
    li t0, KEY_F6
    beq s1, t0, 426f
    li t0, KEY_F7
    beq s1, t0, 427f
    li t0, KEY_F8
    beq s1, t0, 428f
    li t0, KEY_F9
    beq s1, t0, 429f
    li t0, KEY_F10
    beq s1, t0, 430f
    li t0, KEY_F11
    beq s1, t0, 431f
    li t0, KEY_ESCAPE
    bne s1, t0, .Lfalse
    call M_StartControlPanel
    SND SFX_SWTCHN
    j .Ltrue
410: lw t0, automapactive
    bnez t0, .Lfalse
    lla t0, chat_on
    beqz t0, 1f
    lw t0, 0(t0)
    bnez t0, .Lfalse
1:  li a0, 0
    li t0, KEY_EQUALS
    bne s1, t0, 2f
    li a0, 1
2:  call M_SizeDisplay
    SND SFX_STNMOV
    j .Ltrue
421: call M_StartControlPanel
    lw t0, gameversion
    li t1, GV_ULTIMATE
    la a0, ReadDef1
    bne t0, t1, 1f
    la a0, ReadDef2
1:  sd a0, mnu_currentMenu, t0
    sw zero, mnu_itemOn, t0
    SND SFX_SWTCHN
    j .Ltrue
422: call M_StartControlPanel
    SND SFX_SWTCHN
    li a0, 0
    call M_SaveGame
    j .Ltrue
423: call M_StartControlPanel
    SND SFX_SWTCHN
    li a0, 0
    call M_LoadGame
    j .Ltrue
424: call M_StartControlPanel
    la a0, SoundDef
    sd a0, mnu_currentMenu, t0
    sw zero, mnu_itemOn, t0
    SND SFX_SWTCHN
    j .Ltrue
425: li a0, 0
    call M_ChangeDetail
    SND SFX_SWTCHN
    j .Ltrue
426: SND SFX_SWTCHN
    call M_QuickSave
    j .Ltrue
427: SND SFX_SWTCHN
    li a0, 0
    call M_EndGame
    j .Ltrue
428: li a0, 0
    call M_ChangeMessages
    SND SFX_SWTCHN
    j .Ltrue
429: SND SFX_SWTCHN
    call M_QuickLoad
    j .Ltrue
430: SND SFX_SWTCHN
    li a0, 0
    call M_QuitDOOM
    j .Ltrue
431: lw t0, usegamma
    addiw t0, t0, 1
    li t1, 4
    ble t0, t1, 1f
    li t0, 0
1:  sw t0, usegamma, t1
    addi t0, t0, TXT_GAMMA_0
    slli t0, t0, 3
    la t1, textptrs
    add t0, t0, t1
    ld a0, 0(t0)
    call mnu_setmessage
    la a0, s_playpal
    call W_CacheLumpName
    call I_SetPalette
    j .Ltrue

500: # ---- keys in an open menu
    ld s2, mnu_currentMenu
    lw s3, mnu_itemOn
    ld s4, MN_ITEMS(s2)
    li t0, SIZEOF_MNI
    mul t0, t0, s3
    add s5, s4, t0          # current item
    li t0, KEY_DOWNARROW
    beq s1, t0, 510f
    li t0, KEY_UPARROW
    beq s1, t0, 520f
    li t0, KEY_LEFTARROW
    beq s1, t0, 530f
    li t0, KEY_RIGHTARROW
    beq s1, t0, 535f
    li t0, KEY_ENTER
    beq s1, t0, 540f
    li t0, KEY_ESCAPE
    beq s1, t0, 550f
    li t0, KEY_BACKSPACE
    beq s1, t0, 560f
    j 570f
510: # down
    lw t1, MN_NUM(s2)
    addiw t1, t1, -1
    addiw t0, s3, 1
    ble t0, t1, 1f
    li t0, 0
1:  mv s3, t0
    sw s3, mnu_itemOn, t0
    SND SFX_PSTOP
    li t0, SIZEOF_MNI
    mul t0, t0, s3
    add t0, t0, s4
    lw t0, MNI_STATUS(t0)
    li t1, -1
    beq t0, t1, 510b
    j .Ltrue
520: # up
    mv t0, s3
    bnez t0, 1f
    lw t0, MN_NUM(s2)
1:  addiw s3, t0, -1
    sw s3, mnu_itemOn, t0
    SND SFX_PSTOP
    li t0, SIZEOF_MNI
    mul t0, t0, s3
    add t0, t0, s4
    lw t0, MNI_STATUS(t0)
    li t1, -1
    beq t0, t1, 520b
    j .Ltrue
530: li s1, 0
    j 536f
535: li s1, 1
536: ld t0, MNI_ROUTINE(s5)
    beqz t0, .Ltrue
    lw t1, MNI_STATUS(s5)
    li t2, 2
    bne t1, t2, .Ltrue
    SND SFX_STNMOV
    mv a0, s1
    ld t0, MNI_ROUTINE(s5)
    jalr t0
    j .Ltrue
540: # enter
    ld t0, MNI_ROUTINE(s5)
    beqz t0, .Ltrue
    lw t1, MNI_STATUS(s5)
    beqz t1, .Ltrue
    sw s3, MN_LAST(s2)
    li t2, 2
    bne t1, t2, 1f
    li a0, 1
    jalr t0
    SND SFX_STNMOV
    j .Ltrue
1:  mv a0, s3
    jalr t0
    SND SFX_PISTOL
    j .Ltrue
550: # escape
    sw s3, MN_LAST(s2)
    call M_ClearMenus
    SND SFX_SWTCHX
    j .Ltrue
560: # backspace
    sw s3, MN_LAST(s2)
    ld t0, MN_PREV(s2)
    beqz t0, .Ltrue
    sd t0, mnu_currentMenu, t1
    lw t1, MN_LAST(t0)
    sw t1, mnu_itemOn, t2
    SND SFX_SWTCHN
    j .Ltrue
570: # letter: after the current item, then from the first to the current one
    lw t3, MN_NUM(s2)
    addiw t0, s3, 1
1:  bge t0, t3, 2f
    li t1, SIZEOF_MNI
    mul t1, t1, t0
    add t1, t1, s4
    lw t1, MNI_KEY(t1)
    beq t1, s1, 5f
    addiw t0, t0, 1
    j 1b
2:  li t0, 0
3:  bgt t0, s3, .Lfalse
    li t1, SIZEOF_MNI
    mul t1, t1, t0
    add t1, t1, s4
    lw t1, MNI_KEY(t1)
    beq t1, s1, 5f
    addiw t0, t0, 1
    j 3b
5:  sw t0, mnu_itemOn, t1
    SND SFX_PSTOP
    j .Ltrue

.Ltrue:
    li a0, 1
    FLEAVE 6
.Lfalse:
    li a0, 0
    FLEAVE 6
