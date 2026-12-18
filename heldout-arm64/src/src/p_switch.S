// p_switch.S - chapter 08 §10: switch textures, returning switches (buttons) and their sounds (13.2 #10, #29).
.include "doom.inc"

.equ MAXSWITCHES, 50            // pairs
.equ MAXBUTTONS, 16
.equ BUTTONTIME, 35
// button place (32 bytes). The address of BT_SOUNDORG is the place's own sound source (§10, 13.2 #29):
// read as an object, its x (+MO_X = +24) is the timer of the next place and its y (+MO_Y) the always-zero
// word of the next place. A 17th, always empty place follows the last one, so the last one gives (0, 0).
.equ BT_LINE, 0                 // x line
.equ BT_WHERE, 8                // w offset of the side texture field (SD_TOPTEXTURE/SD_MIDTEXTURE/SD_BOTTOMTEXTURE)
.equ BT_TEXTURE, 12             // w texture to restore
.equ BT_TIMER, 16               // w
.equ BT_ZERO, 20                // w always 0
.equ BT_SOUNDORG, 24            // x sector sound origin of the line's front sector (or 0)
.equ BT_SIZE, 32

// P_InitSwitchList(): number pairs of the switch list, by game (13.2 #10)
func P_InitSwitchList
    fenter
    ldrw w9, gamemode
    mov  w22, #1
    cmp  w9, #GM_REGISTERED
    b.eq 1f
    cmp  w9, #GM_RETAIL
    b.ne 2f
1:  mov  w22, #2
2:  cmp  w9, #GM_COMMERCIAL
    b.ne 3f
    mov  w22, #3
3:  adrl x19, switchlist
    adrl x20, .Lsw_nums
    mov  w21, #0                    // index
4:  ldr  w9, [x19, #16]             // game
    cbz  w9, 6f
    cmp  w9, w22
    b.gt 5f
    mov  x0, x19
    bl   R_TextureNumForName
    str  w0, [x20, w21, uxtw #2]
    add  w21, w21, #1
    add  x0, x19, #8
    bl   R_TextureNumForName
    str  w0, [x20, w21, uxtw #2]
    add  w21, w21, #1
5:  add  x19, x19, #24
    b    4b
6:  strw w21, .Lsw_count
    fexit

// P_ClearButtons(): empty all places (level start, §12.4)
func P_ClearButtons
    adrl x0, buttonlist
    mov  w1, #0
    mov  x2, #(MAXBUTTONS+1)*BT_SIZE
    b    memset

// P_ChangeSwitchTexture(x0 line, w1 useAgain)
func P_ChangeSwitchTexture
    fenter
    mov  x19, x0
    mov  w20, w1
    cbnz w20, 1f
    strh wzr, [x19, #LN_SPECIAL]    // works once: set to 0 first
1:  adrp x9, sides
    ldr  x9, [x9, :lo12:sides]
    ldr  w10, [x19, #LN_SIDENUM0]
    mov  w11, #SIDE_SIZE
    smaddl x21, w10, w11, x9        // front side
    ldrsh w22, [x21, #SD_TOPTEXTURE]
    ldrsh w23, [x21, #SD_MIDTEXTURE]
    ldrsh w24, [x21, #SD_BOTTOMTEXTURE]
    adrl x25, .Lsw_nums
    ldrw w26, .Lsw_count
    mov  w27, #0                    // i
2:  cmp  w27, w26
    b.ge 9f
    ldr  w28, [x25, w27, uxtw #2]
    mov  x9, #SD_TOPTEXTURE
    cmp  w28, w22
    b.eq 3f
    mov  x9, #SD_MIDTEXTURE
    cmp  w28, w23
    b.eq 3f
    mov  x9, #SD_BOTTOMTEXTURE
    cmp  w28, w24
    b.eq 3f
    add  w27, w27, #1
    b    2b
3:  mov  x24, x9                    // where
    // sound from the sector stored in the first place (or nowhere)
    adrl x10, buttonlist
    ldr  x0, [x10, #BT_SOUNDORG]
    mov  w1, #sfx_swtchn
    bl   S_StartSound
    eor  w9, w27, #1
    ldr  w9, [x25, w9, uxtw #2]
    strh w9, [x21, x24]
    cbz  w20, 9f
    // P_StartButton(line, where, texture, 35)
    adrl x10, buttonlist
    mov  w11, #0
4:  ldr  w12, [x10, #BT_TIMER]
    cbz  w12, 5f
    ldr  x12, [x10, #BT_LINE]
    cmp  x12, x19
    b.eq 9f                         // this line already returns
5:  add  x10, x10, #BT_SIZE
    add  w11, w11, #1
    cmp  w11, #MAXBUTTONS
    b.lt 4b
    adrl x10, buttonlist
    mov  w11, #0
6:  ldr  w12, [x10, #BT_TIMER]
    cbz  w12, 7f
    add  x10, x10, #BT_SIZE
    add  w11, w11, #1
    cmp  w11, #MAXBUTTONS
    b.lt 6b
    adrl x0, .Lsw_noslots
    bl   I_Error
7:  str  x19, [x10, #BT_LINE]
    str  w24, [x10, #BT_WHERE]
    str  w28, [x10, #BT_TEXTURE]
    mov  w12, #BUTTONTIME
    str  w12, [x10, #BT_TIMER]
    ldr  x12, [x19, #LN_FRONTSECTOR]
    add  x12, x12, #SEC_SOUNDORG
    str  x12, [x10, #BT_SOUNDORG]
9:  fexit

// P_UpdateButtons(): end of tic, §10 "Returning"
func P_UpdateButtons
    fenter
    adrl x19, buttonlist
    mov  w20, #0
1:  ldr  w9, [x19, #BT_TIMER]
    cbz  w9, 2f
    sub  w9, w9, #1
    str  w9, [x19, #BT_TIMER]
    cbnz w9, 2f
    ldr  x10, [x19, #BT_LINE]
    ldr  w11, [x10, #LN_SIDENUM0]
    adrp x12, sides
    ldr  x12, [x12, :lo12:sides]
    mov  w13, #SIDE_SIZE
    smaddl x12, w11, w13, x12
    ldr  w13, [x19, #BT_WHERE]
    ldr  w14, [x19, #BT_TEXTURE]
    strh w14, [x12, x13]
    add  x0, x19, #BT_SOUNDORG      // the place's own sound source near (0, 0)
    mov  w1, #sfx_swtchn
    bl   S_StartSound
    stp  xzr, xzr, [x19]
    stp  xzr, xzr, [x19, #16]
2:  add  x19, x19, #BT_SIZE
    add  w20, w20, #1
    cmp  w20, #MAXBUTTONS
    b.lt 1b
    fexit

    .data
    .balign 4
.Lsw_count: .word 0
    .bss
    .balign 16
.global buttonlist
buttonlist: .space (MAXBUTTONS+1)*BT_SIZE
.Lsw_nums:  .space MAXSWITCHES*2*4
    .section .rodata
.Lsw_noslots: .asciz "P_StartButton: no button slots left!"
