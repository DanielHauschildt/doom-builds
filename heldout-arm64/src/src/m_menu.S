// m_menu.S - menus, notes and questions, function keys, help pages (chapter 10 §0.3, §4)
.include "doom.inc"

// ---------------------------------------------------------------- module-private layouts
// menu
.equ MN_NUM, 0           // w number of items
.equ MN_PREV, 8          // x menu before it or 0
.equ MN_ITEMS, 16        // x items
.equ MN_DRAW, 24         // x draw routine or 0
.equ MN_X, 32            // w
.equ MN_Y, 36            // w
.equ MN_LASTON, 40       // w chosen item remembered
.equ MENU_SIZE, 48
// item
.equ IT_STATUS, 0        // w -1 empty, 0 can't be chosen, 1 normal, 2 slider
.equ IT_KEY, 4           // w letter
.equ IT_ROUTINE, 8       // x routine(w0 choice) or 0
.equ IT_NAME, 16         // graphic name, NUL-terminated ("" = none)
.equ ITEM_SIZE, 32

.equ LINEHEIGHT, 16
.equ SKULLXOFF, -32
.equ HU_FONTSTART, 33
.equ HU_FONTSIZE, 63
.equ SAVESTRINGSIZE, 24
.equ SGS_STRIDE, 32

.macro MITEM status, key, routine, name
    .word \status, \key
    .quad \routine
1:  .asciz "\name"
    .space 16 - (. - 1b)
.endm
.macro MENU num, prev, items, draw, x, y, laston
    .word \num, 0
    .quad \prev, \items, \draw
    .word \x, \y, \laston, 0
.endm

// ================================================================ text helpers (§0.3, §4.1 menu text)

// m_fontpatch(w0 c = character already upper-cased minus HU_FONTSTART) -> x0 patch
m_fontpatch:
    adrl    x1, m_hu_font
    ldr     x0, [x1, w0, uxtw #3]
    ret

// m_upper(w0 c) -> w0 (small letters as capitals)
m_upper:
    sub     w1, w0, #'a'
    cmp     w1, #25
    b.hi    1f
    sub     w0, w0, #32
1:  ret

// M_StringWidth(x0 str) -> w0 : sum of the steps (§0.3)
m_StringWidth:
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    mov     x19, x0
    mov     w20, #0
1:  ldrb    w0, [x19], #1
    cbz     w0, 3f
    bl      m_upper
    subs    w0, w0, #HU_FONTSTART
    b.lt    2f
    cmp     w0, #HU_FONTSIZE
    b.ge    2f
    bl      m_fontpatch
    ldrsh   w1, [x0]
    add     w20, w20, w1
    b       1b
2:  add     w20, w20, #4
    b       1b
3:  mov     w0, w20
    ldp     x19, x20, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret

// m_fontheight() -> w0 : height of '!'
m_fontheight:
    adrl    x1, m_hu_font
    ldr     x0, [x1]
    ldrsh   w0, [x0, #2]
    ret

// M_WriteText(w0 x, w1 y, x2 str): line break back to x and 12 down; a character beyond 320 ends it (§4.1)
m_WriteText:
    fenter
    mov     w19, w0                 // start x
    mov     w20, w0                 // cx
    mov     w21, w1                 // cy
    mov     x22, x2
.Lwt_loop:
    ldrb    w0, [x22], #1
    cbz     w0, .Lwt_done
    cmp     w0, #10
    b.ne    1f
    mov     w20, w19
    add     w21, w21, #12
    b       .Lwt_loop
1:  bl      m_upper
    subs    w0, w0, #HU_FONTSTART
    b.lt    2f
    cmp     w0, #HU_FONTSIZE
    b.ge    2f
    bl      m_fontpatch
    mov     x23, x0
    ldrsh   w24, [x0]               // width
    add     w1, w20, w24
    cmp     w1, #SCREENWIDTH
    b.gt    .Lwt_done
    mov     w0, w20
    mov     w1, w21
    mov     w2, #0
    mov     x3, x23
    bl      V_DrawPatch
    add     w20, w20, w24
    b       .Lwt_loop
2:  add     w20, w20, #4
    b       .Lwt_loop
.Lwt_done:
    fexit

// m_DrawNamed(w0 x, w1 y, x2 lump name) : graphic at (x, y) on screen 0 (missing = fatal)
m_DrawNamed:
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    mov     w19, w0
    mov     w20, w1
    mov     x0, x2
    bl      W_CacheLumpName
    mov     x3, x0
    mov     w0, w19
    mov     w1, w20
    mov     w2, #0
    bl      V_DrawPatch
    ldp     x19, x20, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret

// M_DrawThermo(w0 x, w1 y, w2 steps, w3 value)  (§4.1 slider)
m_DrawThermo:
    fenter
    mov     w19, w0
    mov     w20, w1
    mov     w21, w2
    mov     w22, w3
    adrl    x2, .Ls_therml
    bl      m_DrawNamed
    add     w23, w19, #8            // xx
    mov     w24, #0
1:  cmp     w24, w21
    b.ge    2f
    mov     w0, w23
    mov     w1, w20
    adrl    x2, .Ls_thermm
    bl      m_DrawNamed
    add     w23, w23, #8
    add     w24, w24, #1
    b       1b
2:  mov     w0, w23
    mov     w1, w20
    adrl    x2, .Ls_thermr
    bl      m_DrawNamed
    add     w0, w19, #8
    add     w0, w0, w22, lsl #3
    mov     w1, w20
    adrl    x2, .Ls_thermo
    bl      m_DrawNamed
    fexit

// M_DrawSaveLoadBorder(w0 x, w1 y)
m_DrawSaveLoadBorder:
    fenter
    mov     w19, w0
    add     w20, w1, #7
    sub     w0, w19, #8
    mov     w1, w20
    adrl    x2, .Ls_lsleft
    bl      m_DrawNamed
    mov     w21, #0
1:  mov     w0, w19
    mov     w1, w20
    adrl    x2, .Ls_lscntr
    bl      m_DrawNamed
    add     w19, w19, #8
    add     w21, w21, #1
    cmp     w21, #24
    b.lt    1b
    mov     w0, w19
    mov     w1, w20
    adrl    x2, .Ls_lsrght
    bl      m_DrawNamed
    fexit

// ================================================================ menu helpers

// m_SetupNextMenu(x0 menu)
m_SetupNextMenu:
    adrl    x1, m_currentMenu
    str     x0, [x1]
    ldr     w2, [x0, #MN_LASTON]
    strw    w2, m_itemOn
    ret

m_ClearMenus:
    strw    wzr, menuactive
    ret

// M_StartMessage(x0 string, x1 routine, w2 needs input)
m_StartMessage:
    ldrw    w3, menuactive
    strw    w3, m_messageLastMenuActive
    mov     w3, #1
    strw    w3, m_messageToPrint
    adrl    x3, m_messageString
    str     x0, [x3]
    adrl    x3, m_messageRoutine
    str     x1, [x3]
    strw    w2, m_messageNeedsInput
    mov     w3, #1
    strw    w3, menuactive
    ret

// m_SetPlayerMessage(x0 text): message for the local player
m_SetPlayerMessage:
    ldrw    w1, consoleplayer
    mov     w2, #PLAYER_SIZE
    adrl    x3, players
    umaddl  x3, w1, w2, x3
    str     x0, [x3, #PL_MESSAGE]
    ret

// m_sound(w0 sfx) : sound from nowhere
m_sound:
    mov     w1, w0
    mov     x0, #0
    b       S_StartSound

// ================================================================ M_StartControlPanel
func M_StartControlPanel
    ldrw    w0, menuactive
    cbnz    w0, 1f
    mov     w0, #1
    strw    w0, menuactive
    adrl    x0, m_MainDef
    b       m_SetupNextMenu
1:  ret

// ================================================================ item routines (§4.3)

// New game
m_NewGame:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    ldrw    w0, netgame
    cbz     w0, 1f
    ldrw    w0, demoplayback
    cbnz    w0, 1f
    adrl    x0, txt_note_new_game_in_network_game
    mov     x1, #0
    mov     w2, #0
    bl      m_StartMessage
    b       9f
1:  ldrw    w0, gamemode
    adrl    x0, m_NewDef
    cmp     w0, #GM_COMMERCIAL
    b.eq    2f
    adrl    x0, m_EpiDef
2:  bl      m_SetupNextMenu
9:  ldp     x29, x30, [sp], #16
    ret

// Episode
m_Episode:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    ldrw    w1, gamemode
    cmp     w1, #GM_SHAREWARE
    b.ne    1f
    cbz     w0, 1f
    adrl    x0, txt_note_shareware
    mov     x1, #0
    mov     w2, #0
    bl      m_StartMessage
    adrl    x0, m_ReadDef1
    bl      m_SetupNextMenu
    b       9f
1:  strw    w0, m_epi
    adrl    x0, m_NewDef
    bl      m_SetupNextMenu
9:  ldp     x29, x30, [sp], #16
    ret

// Skill
m_ChooseSkill:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    cmp     w0, #sk_nightmare
    b.ne    1f
    adrl    x0, txt_ask_nightmare
    adrl    x1, m_VerifyNightmare
    mov     w2, #1
    bl      m_StartMessage
    b       9f
1:  ldrw    w1, m_epi
    add     w1, w1, #1
    mov     w2, #1
    bl      G_DeferedInitNew
    bl      m_ClearMenus
9:  ldp     x29, x30, [sp], #16
    ret

m_VerifyNightmare:
    cmp     w0, #'y'
    b.ne    1f
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    mov     w0, #sk_nightmare
    ldrw    w1, m_epi
    add     w1, w1, #1
    mov     w2, #1
    bl      G_DeferedInitNew
    bl      m_ClearMenus
    ldp     x29, x30, [sp], #16
1:  ret

// Options / Sound menus
m_Options:
    adrl    x0, m_OptionsDef
    b       m_SetupNextMenu
m_Sound:
    adrl    x0, m_SoundDef
    b       m_SetupNextMenu

// End game
m_EndGame:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    ldrw    w0, usergame
    cbnz    w0, 1f
    mov     w0, #sfx_oof
    bl      m_sound
    b       9f
1:  ldrw    w0, netgame
    cbz     w0, 2f
    adrl    x0, txt_note_end_network_game
    mov     x1, #0
    mov     w2, #0
    bl      m_StartMessage
    b       9f
2:  adrl    x0, txt_ask_end_game
    adrl    x1, m_EndGameResponse
    mov     w2, #1
    bl      m_StartMessage
9:  ldp     x29, x30, [sp], #16
    ret

m_EndGameResponse:
    cmp     w0, #'y'
    b.ne    1f
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    adrl    x0, m_currentMenu
    ldr     x0, [x0]
    ldrw    w1, m_itemOn
    str     w1, [x0, #MN_LASTON]
    bl      m_ClearMenus
    bl      D_StartTitle
    ldp     x29, x30, [sp], #16
1:  ret

// Messages on/off (with priority)
m_ChangeMessages:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    ldrw    w0, showMessages
    eor     w0, w0, #1
    strw    w0, showMessages
    adrl    x0, txt_messages_on
    cbnz    w0, 1f
    adrl    x0, txt_messages_off
1:  bl      m_SetPlayerMessage
    mov     w0, #1
    strw    w0, message_dontfuckwithme
    ldp     x29, x30, [sp], #16
    ret

// Detail high/low
m_ChangeDetail:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    ldrw    w1, detailLevel
    eor     w1, w1, #1
    strw    w1, detailLevel
    ldrw    w0, screenblocks
    bl      R_SetViewSize
    ldrw    w0, detailLevel
    adrl    x0, txt_high_detail
    ldrw    w1, detailLevel
    cbz     w1, 1f
    adrl    x0, txt_low_detail
1:  bl      m_SetPlayerMessage
    ldp     x29, x30, [sp], #16
    ret

// View size slider (choice 0 = smaller, 1 = larger)
m_SizeDisplay:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    ldrw    w1, m_screenSize
    ldrw    w2, screenblocks
    cbnz    w0, 1f
    cmp     w1, #0
    b.le    3f
    sub     w1, w1, #1
    sub     w2, w2, #1
    b       2f
1:  cmp     w1, #8
    b.ge    3f
    add     w1, w1, #1
    add     w2, w2, #1
2:  strw    w1, m_screenSize
    strw    w2, screenblocks
3:  ldrw    w0, screenblocks
    ldrw    w1, detailLevel
    bl      R_SetViewSize
    ldp     x29, x30, [sp], #16
    ret

// Mouse speed slider
m_ChangeSensitivity:
    ldrw    w1, mouseSensitivity
    cbnz    w0, 1f
    cbz     w1, 2f
    sub     w1, w1, #1
    b       3f
1:  cmp     w1, #9
    b.ge    2f
    add     w1, w1, #1
3:  strw    w1, mouseSensitivity
2:  ret

// Sound volume sliders
m_SfxVol:
    ldrw    w1, snd_SfxVolume
    cbnz    w0, 1f
    cbz     w1, 2f
    sub     w1, w1, #1
    b       2f
1:  cmp     w1, #15
    b.ge    2f
    add     w1, w1, #1
2:  strw    w1, snd_SfxVolume
    mov     w0, w1
    b       S_SetSfxVolume

m_MusicVol:
    ldrw    w1, snd_MusicVolume
    cbnz    w0, 1f
    cbz     w1, 2f
    sub     w1, w1, #1
    b       2f
1:  cmp     w1, #15
    b.ge    2f
    add     w1, w1, #1
2:  strw    w1, snd_MusicVolume
    mov     w0, w1
    b       S_SetMusicVolume

// Descriptions of the six slots (§4.3 Descriptions)
m_ReadSaveStrings:
    fenter
    mov     w19, #0
    adrl    x20, m_savegamestrings
    adrl    x21, m_LoadMenu
1:  mov     w0, w19
    mov     x1, x20
    bl      G_ReadSaveDescription
    strb    wzr, [x20, #SAVESTRINGSIZE]
    mov     w22, #1
    cbnz    w0, 2f
    mov     x0, x20
    adrl    x1, txt_empty_slot
    bl      strcpy
    mov     w22, #0
2:  str     w22, [x21, #IT_STATUS]
    add     x20, x20, #SGS_STRIDE
    add     x21, x21, #ITEM_SIZE
    add     w19, w19, #1
    cmp     w19, #6
    b.lt    1b
    fexit

// Load
m_LoadGame:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    ldrw    w0, netgame
    cbz     w0, 1f
    adrl    x0, txt_note_load_in_network_game
    mov     x1, #0
    mov     w2, #0
    bl      m_StartMessage
    b       9f
1:  adrl    x0, m_LoadDef
    bl      m_SetupNextMenu
    bl      m_ReadSaveStrings
9:  ldp     x29, x30, [sp], #16
    ret

m_LoadSelect:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    bl      G_LoadGame
    bl      m_ClearMenus
    ldp     x29, x30, [sp], #16
    ret

// Save
m_SaveGame:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    ldrw    w0, usergame
    cbnz    w0, 1f
    adrl    x0, txt_note_save_without_game
    mov     x1, #0
    mov     w2, #0
    bl      m_StartMessage
    b       9f
1:  ldrw    w0, gamestate
    cmp     w0, #GS_LEVEL
    b.ne    9f
    adrl    x0, m_SaveDef
    bl      m_SetupNextMenu
    bl      m_ReadSaveStrings
9:  ldp     x29, x30, [sp], #16
    ret

// m_sgs(w0 slot) -> x0 description buffer
m_sgs:
    adrl    x1, m_savegamestrings
    ubfiz   x0, x0, #5, #32
    add     x0, x1, x0
    ret

// choosing a slot starts typing its description
m_SaveSelect:
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    str     x19, [sp, #16]
    mov     w1, #1
    strw    w1, m_saveStringEnter
    strw    w0, m_saveSlot
    bl      m_sgs
    mov     x19, x0
    mov     x1, x0
    adrl    x0, m_saveOldString
    bl      strcpy
    mov     x0, x19
    adrl    x1, txt_empty_slot
    bl      strcmp
    cbnz    w0, 1f
    strb    wzr, [x19]
1:  mov     x0, x19
    bl      strlen
    strw    w0, m_saveCharIndex
    ldr     x19, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret

// m_DoSave(w0 slot)
m_DoSave:
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    str     x19, [sp, #16]
    mov     w19, w0
    bl      m_sgs
    mov     x1, x0
    mov     w0, w19
    bl      G_SaveGame
    bl      m_ClearMenus
    ldrw    w0, m_quickSaveSlot
    cmn     w0, #2
    b.ne    1f
    strw    w19, m_quickSaveSlot
1:  ldr     x19, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret

// Quick save (§4.4)
m_QuickSave:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    ldrw    w0, usergame
    cbnz    w0, 1f
    mov     w0, #sfx_oof
    bl      m_sound
    b       9f
1:  ldrw    w0, gamestate
    cmp     w0, #GS_LEVEL
    b.ne    9f
    ldrw    w0, m_quickSaveSlot
    tbz     w0, #31, 2f
    bl      M_StartControlPanel
    bl      m_ReadSaveStrings
    adrl    x0, m_SaveDef
    bl      m_SetupNextMenu
    mov     w0, #-2
    strw    w0, m_quickSaveSlot
    b       9f
2:  bl      m_sgs
    mov     x2, x0
    adrl    x0, m_tempstring
    adrl    x1, txt_ask_quicksave
    bl      M_Sprintf
    adrl    x0, m_tempstring
    adrl    x1, m_QuickSaveResponse
    mov     w2, #1
    bl      m_StartMessage
9:  ldp     x29, x30, [sp], #16
    ret

m_QuickSaveResponse:
    cmp     w0, #'y'
    b.ne    1f
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    ldrw    w0, m_quickSaveSlot
    bl      m_DoSave
    mov     w0, #sfx_swtchx
    bl      m_sound
    ldp     x29, x30, [sp], #16
1:  ret

// Quick load (§4.4)
m_QuickLoad:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    ldrw    w0, netgame
    cbz     w0, 1f
    adrl    x0, txt_note_quickload_in_network_game
    mov     x1, #0
    mov     w2, #0
    bl      m_StartMessage
    b       9f
1:  ldrw    w0, m_quickSaveSlot
    tbz     w0, #31, 2f
    adrl    x0, txt_note_no_quicksave_slot
    mov     x1, #0
    mov     w2, #0
    bl      m_StartMessage
    b       9f
2:  bl      m_sgs
    mov     x2, x0
    adrl    x0, m_tempstring
    adrl    x1, txt_ask_quickload
    bl      M_Sprintf
    adrl    x0, m_tempstring
    adrl    x1, m_QuickLoadResponse
    mov     w2, #1
    bl      m_StartMessage
9:  ldp     x29, x30, [sp], #16
    ret

m_QuickLoadResponse:
    cmp     w0, #'y'
    b.ne    1f
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    ldrw    w0, m_quickSaveSlot
    bl      m_LoadSelect
    mov     w0, #sfx_swtchx
    bl      m_sound
    ldp     x29, x30, [sp], #16
1:  ret

// Help pages (§4.6)
m_ReadThis:
    ldrw    w1, gamemode
    cmp     w1, #GM_RETAIL
    b.ne    1f
    adrl    x0, m_ReadDef2              // Ultimate: the last page directly, Backspace -> main menu
    adrl    x1, m_MainDef
    str     x1, [x0, #MN_PREV]
    b       m_SetupNextMenu
1:  adrl    x0, m_ReadDef1
    b       m_SetupNextMenu
m_ReadThis2:
    adrl    x0, m_ReadDef2
    b       m_SetupNextMenu
m_FinishReadThis:
    adrl    x0, m_MainDef
    b       m_SetupNextMenu

// Quit (§4.3)
m_QuitDOOM:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    ldrw    w0, gametic
    and     w0, w0, #7
    adrl    x1, m_quitmsg1
    ldrw    w2, gamemode
    cmp     w2, #GM_COMMERCIAL
    b.ne    1f
    adrl    x1, m_quitmsg2
1:  ldr     x2, [x1, w0, uxtw #3]
    adrl    x0, m_endstring
    adrl    x1, .Ls_quitfmt
    adrl    x3, txt_quit_ending
    bl      M_Sprintf
    adrl    x0, m_endstring
    adrl    x1, m_QuitResponse
    mov     w2, #1
    bl      m_StartMessage
    ldp     x29, x30, [sp], #16
    ret

m_QuitResponse:
    cmp     w0, #'y'
    b.ne    9f
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    str     x19, [sp, #16]
    ldrw    w0, netgame
    cbnz    w0, 2f
    ldrw    w0, gametic
    lsr     w0, w0, #2
    and     w0, w0, #7
    adrl    x1, m_quitsounds1
    ldrw    w2, gamemode
    cmp     w2, #GM_COMMERCIAL
    b.ne    1f
    adrl    x1, m_quitsounds2
1:  ldr     w0, [x1, w0, uxtw #2]
    bl      m_sound
    bl      I_GetTimeMS             // 1.5 seconds later
    mov     w19, w0
3:  bl      I_Sleep
    bl      I_GetTimeMS
    sub     w0, w0, w19
    cmp     w0, #1500
    b.lo    3b
2:  bl      I_Quit
    ldr     x19, [sp, #16]
    ldp     x29, x30, [sp], #32
9:  ret

// ================================================================ draw routines of the menus

m_DrawMainMenu:
    mov     w0, #94
    mov     w1, #2
    adrl    x2, .Ls_doom
    b       m_DrawNamed

m_DrawNewGame:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    mov     w0, #96
    mov     w1, #14
    adrl    x2, .Ls_newg
    bl      m_DrawNamed
    mov     w0, #54
    mov     w1, #38
    adrl    x2, .Ls_skill
    bl      m_DrawNamed
    ldp     x29, x30, [sp], #16
    ret

m_DrawEpisode:
    mov     w0, #54
    mov     w1, #38
    adrl    x2, .Ls_episod
    b       m_DrawNamed

m_DrawOptions:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    mov     w0, #108
    mov     w1, #15
    adrl    x2, .Ls_optttl
    bl      m_DrawNamed
    ldrw    w3, detailLevel
    adrl    x2, .Ls_gdhigh
    cbz     w3, 1f
    adrl    x2, .Ls_gdlow
1:  mov     w0, #235
    mov     w1, #69
    bl      m_DrawNamed
    ldrw    w3, showMessages
    adrl    x2, .Ls_msgoff
    cbz     w3, 2f
    adrl    x2, .Ls_msgon
2:  mov     w0, #180
    mov     w1, #53
    bl      m_DrawNamed
    mov     w0, #60
    mov     w1, #133
    mov     w2, #10
    ldrw    w3, mouseSensitivity
    bl      m_DrawThermo
    mov     w0, #60
    mov     w1, #101
    mov     w2, #9
    ldrw    w3, m_screenSize
    bl      m_DrawThermo
    ldp     x29, x30, [sp], #16
    ret

m_DrawSound:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    mov     w0, #60
    mov     w1, #38
    adrl    x2, .Ls_svol
    bl      m_DrawNamed
    mov     w0, #80
    mov     w1, #80
    mov     w2, #16
    ldrw    w3, snd_SfxVolume
    bl      m_DrawThermo
    mov     w0, #80
    mov     w1, #112
    mov     w2, #16
    ldrw    w3, snd_MusicVolume
    bl      m_DrawThermo
    ldp     x29, x30, [sp], #16
    ret

// slots with frames and descriptions (shared by load and save)
m_DrawSlots:
    fenter
    mov     w19, #0
1:  mov     w0, #80
    mov     w1, #LINEHEIGHT
    mov     w2, #54
    madd    w20, w19, w1, w2        // y
    mov     w1, w20
    bl      m_DrawSaveLoadBorder
    mov     w0, w19
    bl      m_sgs
    mov     x2, x0
    mov     w0, #80
    mov     w1, w20
    bl      m_WriteText
    add     w19, w19, #1
    cmp     w19, #6
    b.lt    1b
    fexit

m_DrawLoad:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    mov     w0, #72
    mov     w1, #28
    adrl    x2, .Ls_loadg
    bl      m_DrawNamed
    bl      m_DrawSlots
    ldp     x29, x30, [sp], #16
    ret

m_DrawSave:
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    mov     w0, #72
    mov     w1, #28
    adrl    x2, .Ls_saveg
    bl      m_DrawNamed
    bl      m_DrawSlots
    ldrw    w0, m_saveStringEnter
    cbz     w0, 1f
    ldrw    w19, m_saveSlot
    mov     w0, w19
    bl      m_sgs
    bl      m_StringWidth
    add     w0, w0, #80
    mov     w1, #LINEHEIGHT
    mov     w2, #54
    madd    w1, w19, w1, w2
    adrl    x2, .Ls_underscore
    bl      m_WriteText
1:  ldp     x19, x20, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret

// first help page: help2 before Ultimate, help in Doom II
m_DrawReadThis1:
    ldrw    w0, gamemode
    adrl    x2, .Ls_help2
    cmp     w0, #GM_COMMERCIAL
    b.ne    1f
    adrl    x2, .Ls_help
1:  mov     w0, #0
    mov     w1, #0
    b       m_DrawNamed

m_DrawReadThis2:
    mov     w0, #0
    mov     w1, #0
    adrl    x2, .Ls_help1
    b       m_DrawNamed

// ================================================================ M_Ticker: the skull (§4.1)
func M_Ticker
    ldrw    w0, m_skullAnimCounter
    sub     w0, w0, #1
    cmp     w0, #0
    b.gt    1f
    ldrw    w1, m_whichSkull
    eor     w1, w1, #1
    strw    w1, m_whichSkull
    mov     w0, #8
1:  strw    w0, m_skullAnimCounter
    ret

// ================================================================ M_Drawer (§4.1 order of drawing, §4.5 notes)
func M_Drawer
    fenter
    // inhelpscreens: a help page is showing (used by d_main for the status bar refresh)
    mov     w2, #0
    ldrw    w0, menuactive
    cbz     w0, 1f
    adrl    x1, m_currentMenu
    ldr     x1, [x1]
    adrl    x3, m_ReadDef1
    cmp     x1, x3
    cset    w2, eq
    adrl    x3, m_ReadDef2
    cmp     x1, x3
    csinc   w2, w2, wzr, ne
1:  strw    w2, inhelpscreens
    ldrw    w0, m_messageToPrint
    cbz     w0, .Ldr_menu
    // ---- note or question: centered lines
    adrl    x19, m_messageString
    ldr     x19, [x19]
    mov     w20, #1                 // number of lines
    mov     x0, x19
1:  ldrb    w1, [x0], #1
    cbz     w1, 2f
    cmp     w1, #10
    cinc    w20, w20, eq
    b       1b
2:  bl      m_fontheight
    mov     w22, w0
    mul     w20, w20, w22
    mov     w21, #100
    sub     w21, w21, w20, asr #1   // y
.Ldr_line:
    ldrb    w1, [x19]
    cbz     w1, .Ldr_done
    adrl    x23, m_linebuf
    mov     x24, #0
3:  ldrb    w1, [x19]
    cbz     w1, 5f
    add     x19, x19, #1
    cmp     w1, #10
    b.eq    5f
    cmp     x24, #255
    b.ge    3b
    strb    w1, [x23, x24]
    add     x24, x24, #1
    b       3b
5:  strb    wzr, [x23, x24]
    mov     x0, x23
    bl      m_StringWidth
    mov     w1, #160
    sub     w0, w1, w0, asr #1
    mov     w1, w21
    mov     x2, x23
    bl      m_WriteText
    add     w21, w21, w22
    b       .Ldr_line

.Ldr_menu:
    ldrw    w0, menuactive
    cbz     w0, .Ldr_done
    adrl    x19, m_currentMenu
    ldr     x19, [x19]
    ldr     x0, [x19, #MN_DRAW]
    cbz     x0, 1f
    blr     x0
1:  ldr     w20, [x19, #MN_X]
    ldr     w21, [x19, #MN_Y]
    ldr     w22, [x19, #MN_NUM]
    ldr     x23, [x19, #MN_ITEMS]
    mov     w24, #0
2:  cmp     w24, w22
    b.ge    4f
    add     x25, x23, #IT_NAME
    ldrb    w0, [x25]
    cbz     w0, 3f
    mov     x0, x25
    bl      W_CheckNumForName
    tbnz    w0, #31, 3f             // a missing graphic is left out
    bl      W_CacheLumpNum
    mov     x3, x0
    mov     w0, w20
    mov     w1, w21
    mov     w2, #0
    bl      V_DrawPatch
3:  add     w21, w21, #LINEHEIGHT
    add     x23, x23, #ITEM_SIZE
    add     w24, w24, #1
    b       2b
4:  // skull
    add     w0, w20, #SKULLXOFF
    ldr     w1, [x19, #MN_Y]
    sub     w1, w1, #5
    ldrw    w2, m_itemOn
    add     w1, w1, w2, lsl #4
    adrl    x2, .Ls_skull1
    ldrw    w3, m_whichSkull
    cbz     w3, 5f
    adrl    x2, .Ls_skull2
5:  bl      m_DrawNamed
.Ldr_done:
    fexit

// ================================================================ M_Responder (§4.2 - §4.5)
// x0 = event -> w0 1 if used up
func M_Responder
    fenter
    mov     x19, x0
    mov     w20, #-1                // ch
    ldr     w0, [x19, #EV_TYPE]
    cmp     w0, #ev_keydown
    b.eq    .Lr_key
    cmp     w0, #ev_mouse
    b.eq    .Lr_mouse
    cmp     w0, #ev_joystick
    b.eq    .Lr_joy
    b       .Lr_false

.Lr_key:
    ldr     w20, [x19, #EV_DATA1]
    b       .Lr_have

    // ---- mouse: only with the menu open, only after the wait (§4.2)
.Lr_mouse:
    ldrw    w0, menuactive
    cbz     w0, .Lr_false
    bl      I_GetTime
    mov     w21, w0                 // now
    ldrw    w1, m_mousewait
    cmp     w1, w21
    b.ge    .Lr_false
    ldrw    w1, m_mousey
    ldr     w2, [x19, #EV_DATA3]
    add     w1, w1, w2
    cmn     w1, #30
    b.ge    1f
    mov     w20, #KEY_DOWNARROW
    b       2f
1:  cmp     w1, #30
    b.le    3f
    mov     w20, #KEY_UPARROW
2:  add     w2, w21, #5
    strw    w2, m_mousewait
    mov     w1, #0
3:  strw    w1, m_mousey
    ldrw    w1, m_mousex
    ldr     w2, [x19, #EV_DATA2]
    add     w1, w1, w2
    cmn     w1, #30
    b.ge    1f
    mov     w20, #KEY_LEFTARROW
    b       2f
1:  cmp     w1, #30
    b.le    3f
    mov     w20, #KEY_RIGHTARROW
2:  add     w2, w21, #5
    strw    w2, m_mousewait
    mov     w1, #0
3:  strw    w1, m_mousex
    ldr     w1, [x19, #EV_DATA1]
    tbz     w1, #0, 1f
    mov     w20, #KEY_ENTER
    add     w2, w21, #15
    strw    w2, m_mousewait
1:  tbz     w1, #1, 1f
    mov     w20, #KEY_BACKSPACE
    add     w2, w21, #15
    strw    w2, m_mousewait
1:  b       .Lr_have

    // ---- joystick: only with the menu open, no wait (§4.2)
.Lr_joy:
    ldrw    w0, menuactive
    cbz     w0, .Lr_false
    ldr     w1, [x19, #EV_DATA3]
    cmn     w1, #1
    b.ne    1f
    mov     w20, #KEY_UPARROW
1:  cmp     w1, #1
    b.ne    1f
    mov     w20, #KEY_DOWNARROW
1:  ldr     w1, [x19, #EV_DATA2]
    cmn     w1, #1
    b.ne    1f
    mov     w20, #KEY_LEFTARROW
1:  cmp     w1, #1
    b.ne    1f
    mov     w20, #KEY_RIGHTARROW
1:  ldrw    w3, m_messageToPrint
    ldrw    w4, m_messageNeedsInput
    and     w3, w3, w4              // a question with yes and no
    ldr     w1, [x19, #EV_DATA1]
    tbz     w1, #0, 1f
    mov     w20, #KEY_ENTER
    cbz     w3, 1f
    mov     w20, #'y'
1:  tbz     w1, #1, 1f
    mov     w20, #KEY_BACKSPACE
    cbz     w3, 2f
    mov     w20, #'n'
2:  ldrw    w2, m_saveStringEnter
    cbz     w2, 1f
    mov     w20, #KEY_ESCAPE
1:
.Lr_have:
    cmn     w20, #1
    b.eq    .Lr_false

    // ---- typing a description (§4.3)
    ldrw    w0, m_saveStringEnter
    cbz     w0, .Lr_msg
    ldrw    w0, m_saveSlot
    bl      m_sgs
    mov     x21, x0                 // description
    ldrw    w22, m_saveCharIndex
    cmp     w20, #KEY_BACKSPACE
    b.ne    1f
    cbz     w22, .Lr_true
    sub     w22, w22, #1
    strb    wzr, [x21, w22, uxtw]
    strw    w22, m_saveCharIndex
    b       .Lr_true
1:  cmp     w20, #KEY_ESCAPE
    b.ne    1f
    strw    wzr, m_saveStringEnter
    mov     x0, x21
    adrl    x1, m_saveOldString
    bl      strcpy
    b       .Lr_true
1:  cmp     w20, #KEY_ENTER
    b.ne    1f
    strw    wzr, m_saveStringEnter
    ldrb    w0, [x21]
    cbz     w0, .Lr_true
    ldrw    w0, m_saveSlot
    bl      m_DoSave
    b       .Lr_true
1:  mov     w0, w20
    bl      m_upper
    mov     w23, w0
    cmp     w23, #32
    b.lt    .Lr_true
    cmp     w23, #95                // space to '_'
    b.gt    .Lr_true
    cmp     w22, #SAVESTRINGSIZE-1
    b.ge    .Lr_true
    mov     x0, x21
    bl      m_StringWidth
    cmp     w0, #(SAVESTRINGSIZE-2)*8
    b.ge    .Lr_true
    strb    w23, [x21, w22, uxtw]
    add     w22, w22, #1
    strb    wzr, [x21, w22, uxtw]
    strw    w22, m_saveCharIndex
    b       .Lr_true

    // ---- note or question open (§4.5)
.Lr_msg:
    ldrw    w0, m_messageToPrint
    cbz     w0, .Lr_fkeys
    ldrw    w0, m_messageNeedsInput
    cbz     w0, 1f
    cmp     w20, #' '
    b.eq    1f
    cmp     w20, #'n'
    b.eq    1f
    cmp     w20, #'y'
    b.eq    1f
    cmp     w20, #KEY_ESCAPE
    b.ne    .Lr_false
1:  ldrw    w0, m_messageLastMenuActive
    strw    w0, menuactive
    strw    wzr, m_messageToPrint
    adrl    x1, m_messageRoutine
    ldr     x1, [x1]
    cbz     x1, 2f
    mov     w0, w20
    blr     x1
2:  strw    wzr, menuactive
    mov     w0, #sfx_swtchx
    bl      m_sound
    b       .Lr_true

    // ---- function keys, only without a menu (§4.4)
.Lr_fkeys:
    ldrw    w0, menuactive
    cbnz    w0, .Lr_menukeys
    cmp     w20, #KEY_MINUS
    b.eq    .Lr_minus
    cmp     w20, #KEY_EQUALS
    b.eq    .Lr_minus
    mov     w0, #KEY_F1
    sub     w1, w20, w0
    cmp     w1, #KEY_F10 - KEY_F1
    b.ls    .Lr_fn
    cmp     w20, #KEY_F11
    b.eq    .Lr_f11
    cmp     w20, #KEY_ESCAPE
    b.ne    .Lr_false
    bl      M_StartControlPanel
    mov     w0, #sfx_swtchn
    bl      m_sound
    b       .Lr_true

.Lr_minus:
    ldrw    w0, automapactive
    cbnz    w0, .Lr_false
    ldrw    w0, chat_on
    cbnz    w0, .Lr_false
    cmp     w20, #KEY_EQUALS
    cset    w0, eq
    bl      m_SizeDisplay
    mov     w0, #sfx_stnmov
    bl      m_sound
    b       .Lr_true

.Lr_fn:
    adr     x2, .Lr_fntab
    ldrsw   x3, [x2, w1, uxtw #2]
    add     x2, x2, x3
    br      x2
.Lr_fntab:
    .word   .Lr_f1 - .Lr_fntab
    .word   .Lr_f2 - .Lr_fntab
    .word   .Lr_f3 - .Lr_fntab
    .word   .Lr_f4 - .Lr_fntab
    .word   .Lr_f5 - .Lr_fntab
    .word   .Lr_f6 - .Lr_fntab
    .word   .Lr_f7 - .Lr_fntab
    .word   .Lr_f8 - .Lr_fntab
    .word   .Lr_f9 - .Lr_fntab
    .word   .Lr_f10 - .Lr_fntab

.Lr_f1:                             // help pages
    bl      M_StartControlPanel
    ldrw    w0, gamemode
    cmp     w0, #GM_RETAIL
    b.ne    1f
    adrl    x0, m_ReadDef2
    str     xzr, [x0, #MN_PREV]     // Ultimate by F1: Backspace does nothing
    b       2f
1:  adrl    x0, m_ReadDef1
2:  adrl    x1, m_currentMenu
    str     x0, [x1]
    strw    wzr, m_itemOn
    mov     w0, #sfx_swtchn
    bl      m_sound
    b       .Lr_true
.Lr_f2:
    bl      M_StartControlPanel
    mov     w0, #sfx_swtchn
    bl      m_sound
    mov     w0, #0
    bl      m_SaveGame
    b       .Lr_true
.Lr_f3:
    bl      M_StartControlPanel
    mov     w0, #sfx_swtchn
    bl      m_sound
    mov     w0, #0
    bl      m_LoadGame
    b       .Lr_true
.Lr_f4:
    bl      M_StartControlPanel
    adrl    x0, m_SoundDef
    adrl    x1, m_currentMenu
    str     x0, [x1]
    strw    wzr, m_itemOn
    mov     w0, #sfx_swtchn
    bl      m_sound
    b       .Lr_true
.Lr_f5:
    mov     w0, #0
    bl      m_ChangeDetail
    mov     w0, #sfx_swtchn
    bl      m_sound
    b       .Lr_true
.Lr_f6:
    mov     w0, #sfx_swtchn
    bl      m_sound
    bl      m_QuickSave
    b       .Lr_true
.Lr_f7:
    mov     w0, #sfx_swtchn
    bl      m_sound
    mov     w0, #0
    bl      m_EndGame
    b       .Lr_true
.Lr_f8:
    mov     w0, #0
    bl      m_ChangeMessages
    mov     w0, #sfx_swtchn
    bl      m_sound
    b       .Lr_true
.Lr_f9:
    mov     w0, #sfx_swtchn
    bl      m_sound
    bl      m_QuickLoad
    b       .Lr_true
.Lr_f10:
    mov     w0, #sfx_swtchn
    bl      m_sound
    mov     w0, #0
    bl      m_QuitDOOM
    b       .Lr_true
.Lr_f11:                            // gamma
    ldrw    w0, usegamma
    add     w0, w0, #1
    cmp     w0, #4
    csel    w0, w0, wzr, le
    strw    w0, usegamma
    adrl    x1, m_gammamsg
    ldr     x0, [x1, w0, uxtw #3]
    bl      m_SetPlayerMessage
    adrl    x0, .Ls_playpal
    bl      W_CacheLumpName
    bl      I_SetPalette
    b       .Lr_true

    // ---- keys in an open menu (§4.2)
.Lr_menukeys:
    adrl    x21, m_currentMenu
    ldr     x21, [x21]              // menu
    ldr     w22, [x21, #MN_NUM]
    ldr     x23, [x21, #MN_ITEMS]
    ldrw    w24, m_itemOn
    mov     w0, #ITEM_SIZE
    umaddl  x25, w24, w0, x23       // current item

    cmp     w20, #KEY_DOWNARROW
    b.ne    .Lr_up
1:  add     w24, w24, #1
    cmp     w24, w22
    csel    w24, w24, wzr, lt
    strw    w24, m_itemOn
    mov     w0, #sfx_pstop
    bl      m_sound
    mov     w0, #ITEM_SIZE
    umaddl  x0, w24, w0, x23
    ldr     w0, [x0, #IT_STATUS]
    cmn     w0, #1
    b.eq    1b
    b       .Lr_true
.Lr_up:
    cmp     w20, #KEY_UPARROW
    b.ne    .Lr_left
1:  cbnz    w24, 2f
    mov     w24, w22
2:  sub     w24, w24, #1
    strw    w24, m_itemOn
    mov     w0, #sfx_pstop
    bl      m_sound
    mov     w0, #ITEM_SIZE
    umaddl  x0, w24, w0, x23
    ldr     w0, [x0, #IT_STATUS]
    cmn     w0, #1
    b.eq    1b
    b       .Lr_true
.Lr_left:
    cmp     w20, #KEY_LEFTARROW
    b.ne    .Lr_right
    mov     w26, #0
    b       1f
.Lr_right:
    cmp     w20, #KEY_RIGHTARROW
    b.ne    .Lr_enter
    mov     w26, #1
1:  ldr     x1, [x25, #IT_ROUTINE]
    cbz     x1, .Lr_true
    ldr     w0, [x25, #IT_STATUS]
    cmp     w0, #2
    b.ne    .Lr_true
    mov     w0, #sfx_stnmov
    bl      m_sound
    ldr     x1, [x25, #IT_ROUTINE]
    mov     w0, w26
    blr     x1
    b       .Lr_true
.Lr_enter:
    cmp     w20, #KEY_ENTER
    b.ne    .Lr_esc
    ldr     x1, [x25, #IT_ROUTINE]
    cbz     x1, .Lr_true
    ldr     w0, [x25, #IT_STATUS]
    cbz     w0, .Lr_true
    str     w24, [x21, #MN_LASTON]
    cmp     w0, #2
    b.ne    1f
    mov     w0, #1
    blr     x1
    mov     w0, #sfx_stnmov
    bl      m_sound
    b       .Lr_true
1:  mov     w0, w24
    blr     x1
    mov     w0, #sfx_pistol
    bl      m_sound
    b       .Lr_true
.Lr_esc:
    cmp     w20, #KEY_ESCAPE
    b.ne    .Lr_bksp
    str     w24, [x21, #MN_LASTON]
    bl      m_ClearMenus
    mov     w0, #sfx_swtchx
    bl      m_sound
    b       .Lr_true
.Lr_bksp:
    cmp     w20, #KEY_BACKSPACE
    b.ne    .Lr_alpha
    str     w24, [x21, #MN_LASTON]
    ldr     x0, [x21, #MN_PREV]
    cbz     x0, .Lr_true
    bl      m_SetupNextMenu
    mov     w0, #sfx_swtchn
    bl      m_sound
    b       .Lr_true
.Lr_alpha:                          // letters: after the current one, then from the first to it
    add     w1, w24, #1
1:  cmp     w1, w22
    b.ge    2f
    mov     w0, #ITEM_SIZE
    umaddl  x0, w1, w0, x23
    ldr     w0, [x0, #IT_KEY]
    cmp     w0, w20
    b.eq    .Lr_found
    add     w1, w1, #1
    b       1b
2:  mov     w1, #0
3:  cmp     w1, w24
    b.gt    .Lr_false
    mov     w0, #ITEM_SIZE
    umaddl  x0, w1, w0, x23
    ldr     w0, [x0, #IT_KEY]
    cmp     w0, w20
    b.eq    .Lr_found
    add     w1, w1, #1
    b       3b
.Lr_found:
    strw    w1, m_itemOn
    mov     w0, #sfx_pstop
    bl      m_sound
.Lr_true:
    mov     w0, #1
    fexit
.Lr_false:
    mov     w0, #0
    fexit

// ================================================================ M_Init
func M_Init
    fenter
    adrl    x0, m_MainDef
    adrl    x1, m_currentMenu
    str     x0, [x1]
    strw    wzr, menuactive
    ldr     w0, [x0, #MN_LASTON]
    strw    w0, m_itemOn
    strw    wzr, m_whichSkull
    mov     w0, #10
    strw    w0, m_skullAnimCounter
    ldrw    w0, screenblocks
    sub     w0, w0, #3
    strw    w0, m_screenSize
    strw    wzr, m_messageToPrint
    strw    wzr, m_messageLastMenuActive
    mov     w0, #-1
    strw    w0, m_quickSaveSlot
    // font stcfn033 .. stcfn095
    mov     w19, #HU_FONTSTART
    adrl    x20, m_hu_font
1:  adrl    x0, m_namebuf
    adrl    x1, .Ls_fontfmt
    mov     w2, w19
    bl      M_Sprintf
    adrl    x0, m_namebuf
    bl      W_CacheLumpName
    str     x0, [x20], #8
    add     w19, w19, #1
    cmp     w19, #HU_FONTSTART + HU_FONTSIZE
    b.lt    1b
    // edition differences
    ldrw    w0, gamemode
    cmp     w0, #GM_COMMERCIAL
    b.ne    2f
    // Doom II: no "read this", quit moves up, menu 8 lower; skill menu after main menu; one help page
    adrl    x1, m_MainMenu
    add     x2, x1, #5*ITEM_SIZE
    add     x3, x1, #4*ITEM_SIZE
    ldp     x4, x5, [x2]
    stp     x4, x5, [x3]
    ldp     x4, x5, [x2, #16]
    stp     x4, x5, [x3, #16]
    adrl    x1, m_MainDef
    mov     w2, #5
    str     w2, [x1, #MN_NUM]
    mov     w2, #72
    str     w2, [x1, #MN_Y]
    adrl    x2, m_NewDef
    str     x1, [x2, #MN_PREV]
    adrl    x2, m_ReadDef1
    mov     w3, #330
    str     w3, [x2, #MN_X]
    mov     w3, #165
    str     w3, [x2, #MN_Y]
    adrl    x2, m_ReadMenu1
    adrl    x3, m_FinishReadThis
    str     x3, [x2, #IT_ROUTINE]
    b       9f
2:  cmp     w0, #GM_RETAIL
    b.eq    9f
    // before Ultimate: 3 episodes
    adrl    x1, m_EpiDef
    mov     w2, #3
    str     w2, [x1, #MN_NUM]
9:  fexit

// ================================================================ data
    .section .rodata
.Ls_therml: .asciz "M_THERML"
.Ls_thermm: .asciz "M_THERMM"
.Ls_thermr: .asciz "M_THERMR"
.Ls_thermo: .asciz "M_THERMO"
.Ls_lsleft: .asciz "M_LSLEFT"
.Ls_lscntr: .asciz "M_LSCNTR"
.Ls_lsrght: .asciz "M_LSRGHT"
.Ls_doom:   .asciz "M_DOOM"
.Ls_newg:   .asciz "M_NEWG"
.Ls_skill:  .asciz "M_SKILL"
.Ls_episod: .asciz "M_EPISOD"
.Ls_optttl: .asciz "M_OPTTTL"
.Ls_gdhigh: .asciz "M_GDHIGH"
.Ls_gdlow:  .asciz "M_GDLOW"
.Ls_msgon:  .asciz "M_MSGON"
.Ls_msgoff: .asciz "M_MSGOFF"
.Ls_svol:   .asciz "M_SVOL"
.Ls_loadg:  .asciz "M_LOADG"
.Ls_saveg:  .asciz "M_SAVEG"
.Ls_skull1: .asciz "M_SKULL1"
.Ls_skull2: .asciz "M_SKULL2"
.Ls_help:   .asciz "HELP"
.Ls_help1:  .asciz "HELP1"
.Ls_help2:  .asciz "HELP2"
.Ls_playpal: .asciz "PLAYPAL"
.Ls_underscore: .asciz "_"
.Ls_quitfmt: .asciz "%s\n\n%s"
.Ls_fontfmt: .asciz "STCFN%03d"
    .balign 8
m_quitmsg1:
    .quad txt_quit_Doom_I_0, txt_quit_Doom_I_1, txt_quit_Doom_I_2, txt_quit_Doom_I_3
    .quad txt_quit_Doom_I_4, txt_quit_Doom_I_5, txt_quit_Doom_I_6, txt_quit_Doom_I_7
m_quitmsg2:
    .quad txt_quit_Doom_II_0, txt_quit_Doom_II_1, txt_quit_Doom_II_2, txt_quit_Doom_II_3
    .quad txt_quit_Doom_II_4, txt_quit_Doom_II_5, txt_quit_Doom_II_6, txt_quit_Doom_II_7
m_gammamsg:
    .quad txt_gamma_0, txt_gamma_1, txt_gamma_2, txt_gamma_3, txt_gamma_4
m_quitsounds1:
    .word sfx_pldeth, sfx_dmpain, sfx_popain, sfx_slop, sfx_telept, sfx_posit1, sfx_posit3, sfx_sgtatk
m_quitsounds2:
    .word sfx_vilact, sfx_getpow, sfx_boscub, sfx_slop, sfx_skeswg, sfx_kntdth, sfx_bspact, sfx_sgtatk

    .data
    .balign 8
// ---- menus (§4.1)
m_MainMenu:
    MITEM 1, 'n', m_NewGame, "M_NGAME"
    MITEM 1, 'o', m_Options, "M_OPTION"
    MITEM 1, 'l', m_LoadGame, "M_LOADG"
    MITEM 1, 's', m_SaveGame, "M_SAVEG"
    MITEM 1, 'r', m_ReadThis, "M_RDTHIS"
    MITEM 1, 'q', m_QuitDOOM, "M_QUITG"
m_MainDef:
    MENU 6, 0, m_MainMenu, m_DrawMainMenu, 97, 64, 0

m_EpisodeMenu:
    MITEM 1, 'k', m_Episode, "M_EPI1"
    MITEM 1, 't', m_Episode, "M_EPI2"
    MITEM 1, 'i', m_Episode, "M_EPI3"
    MITEM 1, 't', m_Episode, "M_EPI4"
m_EpiDef:
    MENU 4, m_MainDef, m_EpisodeMenu, m_DrawEpisode, 48, 63, 0

m_NewGameMenu:
    MITEM 1, 'i', m_ChooseSkill, "M_JKILL"
    MITEM 1, 'h', m_ChooseSkill, "M_ROUGH"
    MITEM 1, 'h', m_ChooseSkill, "M_HURT"
    MITEM 1, 'u', m_ChooseSkill, "M_ULTRA"
    MITEM 1, 'n', m_ChooseSkill, "M_NMARE"
m_NewDef:
    MENU 5, m_EpiDef, m_NewGameMenu, m_DrawNewGame, 48, 63, 2

m_OptionsMenu:
    MITEM 1, 'e', m_EndGame, "M_ENDGAM"
    MITEM 1, 'm', m_ChangeMessages, "M_MESSG"
    MITEM 1, 'g', m_ChangeDetail, "M_DETAIL"
    MITEM 2, 's', m_SizeDisplay, "M_SCRNSZ"
    MITEM -1, 0, 0, ""
    MITEM 2, 'm', m_ChangeSensitivity, "M_MSENS"
    MITEM -1, 0, 0, ""
    MITEM 1, 's', m_Sound, "M_SVOL"
m_OptionsDef:
    MENU 8, m_MainDef, m_OptionsMenu, m_DrawOptions, 60, 37, 0

m_SoundMenu:
    MITEM 2, 's', m_SfxVol, "M_SFXVOL"
    MITEM -1, 0, 0, ""
    MITEM 2, 'm', m_MusicVol, "M_MUSVOL"
    MITEM -1, 0, 0, ""
m_SoundDef:
    MENU 4, m_OptionsDef, m_SoundMenu, m_DrawSound, 80, 64, 0

m_LoadMenu:
    MITEM 1, '1', m_LoadSelect, ""
    MITEM 1, '2', m_LoadSelect, ""
    MITEM 1, '3', m_LoadSelect, ""
    MITEM 1, '4', m_LoadSelect, ""
    MITEM 1, '5', m_LoadSelect, ""
    MITEM 1, '6', m_LoadSelect, ""
m_LoadDef:
    MENU 6, m_MainDef, m_LoadMenu, m_DrawLoad, 80, 54, 0

m_SaveMenu:
    MITEM 1, '1', m_SaveSelect, ""
    MITEM 1, '2', m_SaveSelect, ""
    MITEM 1, '3', m_SaveSelect, ""
    MITEM 1, '4', m_SaveSelect, ""
    MITEM 1, '5', m_SaveSelect, ""
    MITEM 1, '6', m_SaveSelect, ""
m_SaveDef:
    MENU 6, m_MainDef, m_SaveMenu, m_DrawSave, 80, 54, 0

// help pages (§4.6): skull at x-32, y-5
m_ReadMenu1:
    MITEM 1, 0, m_ReadThis2, ""
m_ReadDef1:
    MENU 1, m_MainDef, m_ReadMenu1, m_DrawReadThis1, 280, 185, 0
m_ReadMenu2:
    MITEM 1, 0, m_FinishReadThis, ""
m_ReadDef2:
    MENU 1, m_ReadDef1, m_ReadMenu2, m_DrawReadThis2, 330, 175, 0

// ---- settings (chapter 01 §8.2 defaults)
    .balign 4
    .global menuactive, showMessages, screenblocks, detailLevel, mouseSensitivity
menuactive:       .word 0
showMessages:     .word 1
screenblocks:     .word 9
detailLevel:      .word 0
mouseSensitivity: .word 5

// ---- state
m_itemOn:                .word 0
m_whichSkull:            .word 0
m_skullAnimCounter:      .word 10
m_screenSize:            .word 6
m_messageToPrint:        .word 0
m_messageNeedsInput:     .word 0
m_messageLastMenuActive: .word 0
m_quickSaveSlot:         .word -1
m_saveStringEnter:       .word 0
m_saveSlot:              .word 0
m_saveCharIndex:         .word 0
m_epi:                   .word 0
m_mousewait:             .word 0
m_mousex:                .word 0
m_mousey:                .word 0
    .balign 8
m_currentMenu:    .quad m_MainDef
m_messageString:  .quad 0
m_messageRoutine: .quad 0

    .bss
    .balign 8
m_hu_font:          .space 8*HU_FONTSIZE
m_savegamestrings:  .space 6*SGS_STRIDE
m_saveOldString:    .space SGS_STRIDE
m_namebuf:          .space 16
m_linebuf:          .space 256
m_tempstring:       .space 512
m_endstring:        .space 512

    .data
    .balign 4
    .global inhelpscreens
inhelpscreens: .word 0
