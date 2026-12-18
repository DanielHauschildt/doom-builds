// f_finale.S - finale: text screens, end pictures of Doom 1, the cast of Doom II (chapter 10 §6)
.include "doom.inc"

.equ HU_FONTSTART, 33
.equ HU_FONTSIZE, 63
.equ TEXTSPEED, 3
.equ TEXTWAIT, 250
.equ NUMCAST, 17

// ================================================================ helpers

// f_font(w0 character) -> x0 patch or 0 if it isn't in the font (small letters as capitals)
f_font:
    sub     w1, w0, #'a'
    cmp     w1, #25
    b.hi    1f
    sub     w0, w0, #32
1:  subs    w0, w0, #HU_FONTSTART
    b.lt    2f
    cmp     w0, #HU_FONTSIZE
    b.ge    2f
    adrl    x1, f_hu_font
    ldr     x0, [x1, w0, uxtw #3]
    ret
2:  mov     x0, #0
    ret

// f_drawnamed(w0 x, w1 y, x2 name)
f_drawnamed:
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

f_sound:
    mov     w1, w0
    mov     x0, #0
    b       S_StartSound

// ================================================================ F_StartFinale (§6.1)
func F_StartFinale
    fenter
    strw    wzr, gameaction             // ga_nothing
    mov     w0, #GS_FINALE
    strw    w0, gamestate
    strw    wzr, viewactive
    strw    wzr, automapactive          // the automap closes
    // font stcfn033 .. stcfn095
    mov     w19, #HU_FONTSTART
    adrl    x20, f_hu_font
1:  adrl    x0, f_namebuf
    adrl    x1, .Ls_fontfmt
    mov     w2, w19
    bl      M_Sprintf
    adrl    x0, f_namebuf
    bl      W_CacheLumpName
    str     x0, [x20], #8
    add     w19, w19, #1
    cmp     w19, #HU_FONTSTART + HU_FONTSIZE
    b.lt    1b
    // text and flat
    ldrw    w0, gamemode
    cmp     w0, #GM_COMMERCIAL
    b.ne    .Lsf_doom1
    mov     w0, #mus_read_m
    mov     w1, #1
    bl      S_ChangeMusic
    ldrw    w0, gamemap
    adrl    x1, f_d2maps
    mov     x2, #0
2:  ldr     w3, [x1, x2, lsl #2]
    cmp     w3, w0
    b.eq    3f
    add     x2, x2, #1
    cmp     x2, #6
    b.lt    2b
    mov     x2, #0                      // other maps: not reached by the rules; MAP06 text
3:  adrl    x1, f_d2texts
    b       .Lsf_set
.Lsf_doom1:
    mov     w0, #mus_victor
    mov     w1, #1
    bl      S_ChangeMusic
    ldrw    w0, gameepisode
    sub     w2, w0, #1
    cmp     w2, #3
    b.ls    4f
    mov     w2, #0
4:  adrl    x1, f_d1texts
.Lsf_set:
    add     x1, x1, x2, lsl #4
    ldp     x0, x1, [x1]
    adrl    x2, f_text
    stp     x0, x1, [x2]                // f_text, f_flat
    strw    wzr, f_stage
    strw    wzr, f_count
    fexit

// ================================================================ F_Ticker (§6.1 each tic)
func F_Ticker
    fenter
    // 1. Doom II: a button of any of the four players after clock 50
    ldrw    w0, gamemode
    cmp     w0, #GM_COMMERCIAL
    b.ne    2f
    ldrw    w0, f_count
    cmp     w0, #50
    b.le    2f
    adrl    x1, players
    mov     w2, #0
1:  ldrb    w3, [x1, #PL_CMD_BUTTONS]
    cbnz    w3, 3f
    add     x1, x1, #PLAYER_SIZE
    add     w2, w2, #1
    cmp     w2, #MAXPLAYERS
    b.lt    1b
    b       2f
3:  ldrw    w0, gamemap
    cmp     w0, #30
    b.ne    4f
    bl      f_StartCast
    b       2f
4:  mov     w0, #ga_worlddone
    strw    w0, gameaction
2:  // 2. the clock
    ldrw    w0, f_count
    add     w0, w0, #1
    strw    w0, f_count
    // 3. the cast
    ldrw    w1, f_stage
    cmp     w1, #2
    b.ne    5f
    bl      f_CastTicker
    b       9f
5:  // 4. Doom 1: end picture after the text
    ldrw    w2, gamemode
    cmp     w2, #GM_COMMERCIAL
    b.eq    9f
    cbnz    w1, 9f
    mov     w19, w0
    adrl    x0, f_text
    ldr     x0, [x0]
    bl      strlen
    mov     w1, #TEXTSPEED
    mov     w2, #TEXTWAIT
    madd    w0, w0, w1, w2
    cmp     w19, w0
    b.le    9f
    strw    wzr, f_count
    mov     w0, #1
    strw    w0, f_stage
    mov     w0, #-1
    strw    w0, wipegamestate           // screen melt
    ldrw    w0, gameepisode
    cmp     w0, #3
    b.ne    9f
    mov     w0, #mus_bunny
    bl      S_StartMusic
9:  fexit

// ================================================================ text (§6.1 drawing)
f_TextWrite:
    fenter
    // flat in tiles of 64 x 64
    adrl    x0, f_flat
    ldr     x0, [x0]
    bl      W_CacheLumpName
    mov     x19, x0
    adrl    x1, screens
    ldr     x20, [x1]
    mov     w2, #0                      // y
1:  and     w3, w2, #63
    add     x3, x19, x3, lsl #6         // row of the flat
    mov     w4, #5
2:  mov     x5, x3
    mov     w6, #4
3:  ldp     x7, x8, [x5], #16
    stp     x7, x8, [x20], #16
    subs    w6, w6, #1
    b.ne    3b
    subs    w4, w4, #1
    b.ne    2b
    add     w2, w2, #1
    cmp     w2, #SCREENHEIGHT
    b.lt    1b
    // text
    mov     w19, #10                    // cx
    mov     w20, #10                    // cy
    adrl    x21, f_text
    ldr     x21, [x21]
    ldrw    w0, f_count
    sub     w0, w0, #10
    mov     w1, #TEXTSPEED
    sdiv    w22, w0, w1                 // count
.Ltw_loop:
    cmp     w22, #0
    b.le    .Ltw_done
    sub     w22, w22, #1
    ldrb    w0, [x21], #1
    cbz     w0, .Ltw_done
    cmp     w0, #10
    b.ne    1f
    mov     w19, #10
    add     w20, w20, #11
    b       .Ltw_loop
1:  bl      f_font
    cbnz    x0, 2f
    add     w19, w19, #4
    b       .Ltw_loop
2:  mov     x3, x0
    ldrsh   w23, [x0]
    add     w1, w19, w23
    cmp     w1, #SCREENWIDTH
    b.gt    .Ltw_done
    mov     w0, w19
    mov     w1, w20
    mov     w2, #0
    bl      V_DrawPatch
    add     w19, w19, w23
    b       .Ltw_loop
.Ltw_done:
    fexit

// ================================================================ end pictures (§6.2)

// f_DrawPatchCol(w0 x, x1 patch, w2 column): one column from row 0, offsets ignored
f_DrawPatchCol:
    add     x3, x1, #8
    ldr     w3, [x3, w2, uxtw #2]
    add     x3, x1, x3                  // column
    adrl    x4, screens
    ldr     x4, [x4]
    add     x4, x4, w0, uxtw            // top of the screen column
1:  ldrb    w5, [x3]                    // topdelta
    cmp     w5, #255
    b.eq    9f
    ldrb    w6, [x3, #1]                // length
    add     x7, x3, #3
    mov     w8, #0
2:  cmp     w8, w6
    b.ge    3f
    add     w9, w5, w8
    cmp     w9, #SCREENHEIGHT
    b.ge    3f
    mov     w10, #SCREENWIDTH
    mul     w9, w9, w10
    ldrb    w10, [x7, x8]
    strb    w10, [x4, x9]
    add     w8, w8, #1
    b       2b
3:  add     x3, x3, x6
    add     x3, x3, #4
    b       1b
9:  ret

f_BunnyScroll:
    fenter
    adrl    x0, .Ls_pfub2
    bl      W_CacheLumpName
    mov     x19, x0
    adrl    x0, .Ls_pfub1
    bl      W_CacheLumpName
    mov     x20, x0
    ldrw    w0, f_count
    sub     w0, w0, #230
    mov     w1, #2
    sdiv    w0, w0, w1
    mov     w1, #320
    sub     w21, w1, w0                 // scrolled
    cmp     w21, #320
    csel    w21, w1, w21, gt
    cmp     w21, #0
    csel    w21, wzr, w21, lt
    mov     w22, #0
1:  add     w2, w22, w21
    mov     w0, w22
    cmp     w2, #320
    b.ge    2f
    mov     x1, x19
    bl      f_DrawPatchCol
    b       3f
2:  sub     w2, w2, #320
    mov     x1, x20
    bl      f_DrawPatchCol
3:  add     w22, w22, #1
    cmp     w22, #SCREENWIDTH
    b.lt    1b
    ldrw    w0, f_count
    cmp     w0, #1130
    b.lt    9f
    mov     w1, #1180
    cmp     w0, w1
    b.ge    4f
    mov     w0, #108
    mov     w1, #68
    adrl    x2, .Ls_end0
    bl      f_drawnamed
    strw    wzr, f_laststage
    b       9f
4:  sub     w0, w0, w1
    mov     w1, #5
    sdiv    w19, w0, w1
    cmp     w19, #6
    mov     w1, #6
    csel    w19, w1, w19, gt
    ldrw    w0, f_laststage
    cmp     w19, w0
    b.le    5f
    mov     w0, #sfx_pistol
    bl      f_sound
    strw    w19, f_laststage
5:  adrl    x0, f_namebuf
    adrl    x1, .Ls_endfmt
    mov     w2, w19
    bl      M_Sprintf
    mov     w0, #108
    mov     w1, #68
    adrl    x2, f_namebuf
    bl      f_drawnamed
9:  fexit

// ================================================================ the cast (§6.3)

// f_castinfo() -> x0 = mobjinfo entry of the current character
f_castinfo:
    ldrw    w0, f_castnum
    adrl    x1, f_casttypes
    ldr     w0, [x1, w0, uxtw #2]
    adrl    x1, mobjinfo
    mov     w2, #MI_SIZE
    umaddl  x0, w0, w2, x1
    ret

// f_state(w0 number) -> x0 = &states[number]
f_state:
    adrl    x1, states
    mov     w2, #STATE_SIZE
    umaddl  x0, w0, w2, x1
    ret

f_setstate:                             // x0 = state pointer
    adrl    x1, f_caststate
    str     x0, [x1]
    ret

f_StartCast:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    mov     w0, #-1
    strw    w0, wipegamestate           // screen melt
    strw    wzr, f_castnum
    bl      f_castinfo
    ldr     w0, [x0, #MI_SEESTATE]
    bl      f_state
    bl      f_setstate
    ldr     w0, [x0, #ST_TICS]
    strw    w0, f_casttics
    strw    wzr, f_castdeath
    mov     w0, #2
    strw    w0, f_stage
    strw    wzr, f_castframes
    strw    wzr, f_castonmelee
    strw    wzr, f_castattacking
    mov     w0, #mus_evil
    mov     w1, #1
    bl      S_ChangeMusic
    ldp     x29, x30, [sp], #16
    ret

f_CastTicker:
    fenter
    ldrw    w0, f_casttics
    sub     w0, w0, #1
    strw    w0, f_casttics
    cmp     w0, #0
    b.gt    .Lct_ret
    adrl    x19, f_caststate
    ldr     x20, [x19]                  // current state
    ldr     w0, [x20, #ST_TICS]
    cmn     w0, #1
    b.eq    1f
    ldr     w0, [x20, #ST_NEXTSTATE]
    cbnz    w0, 2f
1:  // 1. the next character
    ldrw    w0, f_castnum
    add     w0, w0, #1
    cmp     w0, #NUMCAST
    csel    w0, wzr, w0, ge
    strw    w0, f_castnum
    strw    wzr, f_castdeath
    bl      f_castinfo
    mov     x21, x0
    ldr     w1, [x21, #MI_SEESOUND]
    cbz     w1, 11f
    mov     w0, w1
    bl      f_sound
11: ldr     w0, [x21, #MI_SEESTATE]
    bl      f_state
    str     x0, [x19]
    strw    wzr, f_castframes
    b       .Lct_attack
2:  // 2. state 154: the attack ends
    adrl    x1, states
    sub     x1, x20, x1
    mov     x2, #STATE_SIZE
    udiv    x1, x1, x2
    cmp     x1, #S_PLAYER_ATTACK_1_STATE
    b.eq    .Lct_stop
    // 3. the following state, with its sound
    mov     w21, w0                     // next state number
    bl      f_state
    str     x0, [x19]
    ldrw    w0, f_castframes
    add     w0, w0, #1
    strw    w0, f_castframes
    adrl    x1, f_castsounds
3:  ldr     w2, [x1], #8
    cbz     w2, .Lct_attack
    cmp     w2, w21
    b.ne    3b
    ldur    w0, [x1, #-4]
    bl      f_sound
.Lct_attack:
    // 4. step count 12: an attack begins
    ldrw    w0, f_castframes
    cmp     w0, #12
    b.ne    .Lct_during
    mov     w0, #1
    strw    w0, f_castattacking
    bl      f_castinfo
    mov     x21, x0
    ldrw    w22, f_castonmelee
    ldr     w0, [x21, #MI_MISSILESTATE]
    cbz     w22, 4f
    ldr     w0, [x21, #MI_MELEESTATE]
4:  eor     w22, w22, #1
    strw    w22, f_castonmelee
    cbnz    w0, 5f
    ldr     w0, [x21, #MI_MISSILESTATE]
    cbz     w22, 5f
    ldr     w0, [x21, #MI_MELEESTATE]
5:  bl      f_state
    str     x0, [x19]
.Lct_during:
    // 5. during an attack: step count 24 or the see state ends it
    ldrw    w0, f_castattacking
    cbz     w0, .Lct_tics
    ldrw    w0, f_castframes
    cmp     w0, #24
    b.eq    .Lct_stop
    bl      f_castinfo
    ldr     w0, [x0, #MI_SEESTATE]
    bl      f_state
    ldr     x1, [x19]
    cmp     x0, x1
    b.ne    .Lct_tics
.Lct_stop:
    strw    wzr, f_castattacking
    strw    wzr, f_castframes
    bl      f_castinfo
    ldr     w0, [x0, #MI_SEESTATE]
    bl      f_state
    str     x0, [x19]
.Lct_tics:
    // 6. the duration of the state now; forever counts as 15
    ldr     x0, [x19]
    ldr     w0, [x0, #ST_TICS]
    cmn     w0, #1
    mov     w1, #15
    csel    w0, w1, w0, eq
    strw    w0, f_casttics
.Lct_ret:
    fexit

// name centered at y 180
f_CastPrint:
    fenter
    mov     x19, x0
    mov     x20, x0
    mov     w21, #0                     // width
1:  ldrb    w0, [x20], #1
    cbz     w0, 3f
    bl      f_font
    cbnz    x0, 2f
    add     w21, w21, #4
    b       1b
2:  ldrsh   w0, [x0]
    add     w21, w21, w0
    b       1b
3:  mov     w0, #160
    mov     w1, #2
    sdiv    w21, w21, w1
    sub     w21, w0, w21                // cx
4:  ldrb    w0, [x19], #1
    cbz     w0, 9f
    bl      f_font
    cbnz    x0, 5f
    add     w21, w21, #4
    b       4b
5:  mov     x3, x0
    ldrsh   w22, [x0]
    mov     w0, w21
    mov     w1, #180
    mov     w2, #0
    bl      V_DrawPatch
    add     w21, w21, w22
    b       4b
9:  fexit

// f_SpriteLump(w0 sprite, w1 frame) -> x0 patch or 0, w1 = 1 if mirrored
// the lump of the sprite range for view 0 or view 1 of the picture (chapter 03 §4.5)
f_SpriteLump:
    fenter
    adrl    x2, sprnames
    ldr     w19, [x2, w0, uxtw #2]      // 4-letter name
    add     w20, w1, #'A'               // picture letter
    adrl    x0, .Ls_sstart
    bl      W_CheckNumForName
    add     w21, w0, #1
    adrl    x0, .Ls_send
    bl      W_CheckNumForName
    mov     w22, w0
1:  cmp     w21, w22
    b.ge    8f
    mov     w0, w21
    bl      W_LumpName
    ldr     w1, [x0]
    cmp     w1, w19
    b.ne    5f
    ldrb    w1, [x0, #4]
    cmp     w1, w20
    b.ne    3f
    ldrb    w1, [x0, #5]
    cmp     w1, #'0'
    b.eq    2f
    cmp     w1, #'1'
    b.ne    3f
2:  mov     w23, #0
    b       7f
3:  ldrb    w1, [x0, #6]
    cmp     w1, w20
    b.ne    5f
    ldrb    w1, [x0, #7]
    cmp     w1, #'0'
    b.eq    4f
    cmp     w1, #'1'
    b.ne    5f
4:  mov     w23, #1
    b       7f
5:  add     w21, w21, #1
    b       1b
7:  mov     w0, w21
    bl      W_CacheLumpNum
    mov     w1, w23
    fexit
8:  mov     x0, #0
    mov     w1, #0
    fexit

f_CastDrawer:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    mov     w0, #0
    mov     w1, #0
    adrl    x2, txt_BGCASTCALL
    bl      f_drawnamed
    ldrw    w0, f_castnum
    adrl    x1, f_castnames
    ldr     x0, [x1, w0, uxtw #3]
    bl      f_CastPrint
    adrl    x0, f_caststate
    ldr     x0, [x0]
    ldr     w1, [x0, #ST_FRAME]
    and     w1, w1, #FF_FRAMEMASK
    ldr     w0, [x0, #ST_SPRITE]
    bl      f_SpriteLump
    cbz     x0, 9f
    mov     x3, x0
    mov     w4, w1
    mov     w0, #160
    mov     w1, #170
    mov     w2, #0
    cbnz    w4, 1f
    bl      V_DrawPatch
    b       9f
1:  bl      V_DrawPatchFlipped
9:  ldp     x29, x30, [sp], #16
    ret

// ================================================================ F_Drawer
func F_Drawer
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    ldrw    w0, f_stage
    cmp     w0, #2
    b.ne    1f
    bl      f_CastDrawer
    b       9f
1:  cbnz    w0, 2f
    bl      f_TextWrite
    b       9f
2:  ldrw    w0, gameepisode
    cmp     w0, #1
    b.ne    3f
    adrl    x2, .Ls_help2
    ldrw    w1, gamemode
    cmp     w1, #GM_RETAIL
    b.ne    8f
    adrl    x2, .Ls_credit
    b       8f
3:  cmp     w0, #2
    b.ne    4f
    adrl    x2, .Ls_victory2
    b       8f
4:  cmp     w0, #3
    b.ne    5f
    bl      f_BunnyScroll
    b       9f
5:  cmp     w0, #4
    b.ne    9f                          // others: the picture stays as it is
    adrl    x2, .Ls_endpic
8:  mov     w0, #0
    mov     w1, #0
    bl      f_drawnamed
9:  ldp     x29, x30, [sp], #16
    ret

// ================================================================ F_Responder (§6.3 keys)
func F_Responder
    ldrw    w1, f_stage
    cmp     w1, #2
    b.ne    8f
    ldr     w1, [x0, #EV_TYPE]
    cmp     w1, #ev_keydown
    b.ne    8f
    ldrw    w1, f_castdeath
    cbnz    w1, 7f
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    mov     w0, #1
    strw    w0, f_castdeath
    bl      f_castinfo
    mov     x9, x0
    ldr     w0, [x9, #MI_DEATHSTATE]
    str     x9, [sp, #-16]!
    bl      f_state
    bl      f_setstate
    ldr     w0, [x0, #ST_TICS]
    strw    w0, f_casttics
    strw    wzr, f_castframes
    strw    wzr, f_castattacking
    ldr     x9, [sp], #16
    ldr     w0, [x9, #MI_DEATHSOUND]
    cbz     w0, 6f
    bl      f_sound
6:  ldp     x29, x30, [sp], #16
7:  mov     w0, #1
    ret
8:  mov     w0, #0
    ret

// ================================================================ data
.equ S_PLAYER_ATTACK_1_STATE, 154

    .section .rodata
.Ls_fontfmt:  .asciz "STCFN%03d"
.Ls_endfmt:   .asciz "END%d"
.Ls_end0:     .asciz "END0"
.Ls_pfub1:    .asciz "PFUB1"
.Ls_pfub2:    .asciz "PFUB2"
.Ls_help2:    .asciz "HELP2"
.Ls_credit:   .asciz "CREDIT"
.Ls_victory2: .asciz "VICTORY2"
.Ls_endpic:   .asciz "ENDPIC"
.Ls_sstart:   .asciz "S_START"
.Ls_send:     .asciz "S_END"
    .balign 8
// text, flat name (patched names BG*)
f_d1texts:
    .quad txt_finale_E1, txt_BGFLATE1
    .quad txt_finale_E2, txt_BGFLATE2
    .quad txt_finale_E3, txt_BGFLATE3
    .quad txt_finale_E4, txt_BGFLATE4
f_d2texts:
    .quad txt_finale_MAP06, txt_BGFLAT06
    .quad txt_finale_MAP11, txt_BGFLAT11
    .quad txt_finale_MAP20, txt_BGFLAT20
    .quad txt_finale_MAP30, txt_BGFLAT30
    .quad txt_finale_MAP15, txt_BGFLAT15
    .quad txt_finale_MAP31, txt_BGFLAT31
f_d2maps: .word 6, 11, 20, 30, 15, 31
    .balign 8
f_castnames:
    .quad txt_cast_zombieman, txt_cast_shotgun_guy, txt_cast_chaingunner, txt_cast_imp
    .quad txt_cast_demon, txt_cast_lost_soul, txt_cast_cacodemon, txt_cast_hell_knight
    .quad txt_cast_baron, txt_cast_arachnotron, txt_cast_pain_elemental, txt_cast_revenant
    .quad txt_cast_mancubus, txt_cast_arch_vile, txt_cast_spider_mastermind, txt_cast_cyberdemon
    .quad txt_cast_player
f_casttypes:
    .word MT_ZOMBIEMAN, MT_SHOTGUN_GUY, MT_CHAINGUNNER, MT_IMP, MT_DEMON, MT_LOST_SOUL
    .word MT_CACODEMON, MT_HELL_KNIGHT, MT_BARON, MT_ARACHNOTRON, MT_PAIN_ELEMENTAL
    .word MT_REVENANT, MT_MANCUBUS, MT_ARCH_VILE, MT_SPIDER_MASTERMIND, MT_CYBERDEMON, MT_PLAYER
// state entered in step 3 -> sound; 0 ends the list
f_castsounds:
    .word 154, sfx_dshtgn, 185, sfx_pistol, 218, sfx_shotgn, 256, sfx_vilatk
    .word 336, sfx_skeswg, 338, sfx_skepch, 340, sfx_skeatk
    .word 377, sfx_firsht, 380, sfx_firsht, 383, sfx_firsht
    .word 417, sfx_shotgn, 418, sfx_shotgn, 419, sfx_shotgn
    .word 454, sfx_claw, 486, sfx_sgtatk
    .word 505, sfx_firsht, 538, sfx_firsht, 567, sfx_firsht
    .word 590, sfx_sklatk, 616, sfx_shotgn, 617, sfx_shotgn, 648, sfx_plasma
    .word 685, sfx_rlaunc, 687, sfx_rlaunc, 689, sfx_rlaunc, 710, sfx_sklatk
    .word 0, 0

    .data
    .balign 8
f_text:          .quad 0
f_flat:          .quad 0
f_caststate:     .quad 0
f_stage:         .word 0
f_count:         .word 0
f_laststage:     .word 0
f_castnum:       .word 0
f_casttics:      .word 0
f_castdeath:     .word 0
f_castframes:    .word 0
f_castonmelee:   .word 0
f_castattacking: .word 0
    .bss
    .balign 8
f_hu_font:       .space 8*HU_FONTSIZE
f_namebuf:       .space 16
