// p_lights.S - chapter 08 §4: changing lights and the light rules of lines.
.include "doom.inc"

.macro SECPTR dst, idx
    adrp x16, sectors
    ldr  x16, [x16, :lo12:sectors]
    mov  w17, #SECTOR_SIZE
    smaddl \dst, \idx, w17, x16
.endm

// ---------------------------------------------------------------- §4.3 fire flicker
// P_SpawnFireFlicker(x0 sector)
func P_SpawnFireFlicker
    fenter
    mov  x19, x0
    strh wzr, [x19, #SEC_SPECIAL]
    mov  x0, #FIREFLICKER_SIZE
    bl   Z_LevelMalloc
    mov  x20, x0
    bl   P_AddThinker
    adrl x9, T_FireFlicker
    str  x9, [x20, #TH_FUNC]
    str  x19, [x20, #FF_SECTOR]
    ldrsh w21, [x19, #SEC_LIGHTLEVEL]
    str  w21, [x20, #FF_MAXLIGHT]
    mov  x0, x19
    mov  w1, w21
    bl   P_FindMinSurroundingLight
    add  w0, w0, #16
    str  w0, [x20, #FF_MINLIGHT]
    mov  w9, #4
    str  w9, [x20, #FF_COUNT]
    fexit

func T_FireFlicker
    ldr  w9, [x0, #FF_COUNT]
    sub  w9, w9, #1
    str  w9, [x0, #FF_COUNT]
    cbz  w9, 1f
    ret
1:  stp  x29, x30, [sp, #-32]!
    mov  x29, sp
    str  x19, [sp, #16]
    mov  x19, x0
    bl   P_Random
    and  w0, w0, #3
    lsl  w0, w0, #4                 // drop
    ldr  x10, [x19, #FF_SECTOR]
    ldrsh w11, [x10, #SEC_LIGHTLEVEL]
    ldr  w12, [x19, #FF_MINLIGHT]
    sub  w11, w11, w0
    cmp  w11, w12
    b.ge 2f
    strh w12, [x10, #SEC_LIGHTLEVEL]
    b    3f
2:  ldr  w13, [x19, #FF_MAXLIGHT]
    sub  w13, w13, w0
    strh w13, [x10, #SEC_LIGHTLEVEL]
3:  mov  w9, #4
    str  w9, [x19, #FF_COUNT]
    ldr  x19, [sp, #16]
    ldp  x29, x30, [sp], #32
    ret

// ---------------------------------------------------------------- §4.1 broken light
// P_SpawnLightFlash(x0 sector)
func P_SpawnLightFlash
    fenter
    mov  x19, x0
    strh wzr, [x19, #SEC_SPECIAL]
    mov  x0, #LIGHTFLASH_SIZE
    bl   Z_LevelMalloc
    mov  x20, x0
    bl   P_AddThinker
    adrl x9, T_LightFlash
    str  x9, [x20, #TH_FUNC]
    str  x19, [x20, #LF_SECTOR]
    ldrsh w21, [x19, #SEC_LIGHTLEVEL]
    str  w21, [x20, #LF_MAXLIGHT]
    mov  x0, x19
    mov  w1, w21
    bl   P_FindMinSurroundingLight
    str  w0, [x20, #LF_MINLIGHT]
    mov  w9, #64
    str  w9, [x20, #LF_MAXTIME]
    mov  w9, #7
    str  w9, [x20, #LF_MINTIME]
    bl   P_Random
    and  w0, w0, #64
    add  w0, w0, #1
    str  w0, [x20, #LF_COUNT]
    fexit

func T_LightFlash
    ldr  w9, [x0, #LF_COUNT]
    sub  w9, w9, #1
    str  w9, [x0, #LF_COUNT]
    cbz  w9, 1f
    ret
1:  stp  x29, x30, [sp, #-32]!
    mov  x29, sp
    str  x19, [sp, #16]
    mov  x19, x0
    ldr  x10, [x19, #LF_SECTOR]
    ldrsh w11, [x10, #SEC_LIGHTLEVEL]
    ldr  w12, [x19, #LF_MAXLIGHT]
    cmp  w11, w12
    b.ne 2f
    ldr  w12, [x19, #LF_MINLIGHT]
    strh w12, [x10, #SEC_LIGHTLEVEL]
    bl   P_Random
    ldr  w9, [x19, #LF_MINTIME]
    b    3f
2:  strh w12, [x10, #SEC_LIGHTLEVEL]
    bl   P_Random
    ldr  w9, [x19, #LF_MAXTIME]
3:  and  w0, w0, w9
    add  w0, w0, #1
    str  w0, [x19, #LF_COUNT]
    ldr  x19, [sp, #16]
    ldp  x29, x30, [sp], #32
    ret

// ---------------------------------------------------------------- §4.2 strobe
// P_SpawnStrobeFlash(x0 sector, w1 darktime, w2 inSync)
func P_SpawnStrobeFlash
    fenter
    mov  x19, x0
    mov  w22, w1
    mov  w23, w2
    mov  x0, #STROBE_SIZE
    bl   Z_LevelMalloc
    mov  x20, x0
    bl   P_AddThinker
    str  x19, [x20, #SB_SECTOR]
    str  w22, [x20, #SB_DARKTIME]
    mov  w9, #5
    str  w9, [x20, #SB_BRIGHTTIME]
    adrl x9, T_StrobeFlash
    str  x9, [x20, #TH_FUNC]
    ldrsh w21, [x19, #SEC_LIGHTLEVEL]
    str  w21, [x20, #SB_MAXLIGHT]
    mov  x0, x19
    mov  w1, w21
    bl   P_FindMinSurroundingLight
    cmp  w0, w21
    csel w0, wzr, w0, eq
    str  w0, [x20, #SB_MINLIGHT]
    strh wzr, [x19, #SEC_SPECIAL]
    mov  w0, #1
    cbnz w23, 1f
    bl   P_Random
    and  w0, w0, #7
    add  w0, w0, #1
1:  str  w0, [x20, #SB_COUNT]
    fexit

func T_StrobeFlash
    ldr  w9, [x0, #SB_COUNT]
    sub  w9, w9, #1
    str  w9, [x0, #SB_COUNT]
    cbnz w9, 2f
    ldr  x10, [x0, #SB_SECTOR]
    ldrsh w11, [x10, #SEC_LIGHTLEVEL]
    ldr  w12, [x0, #SB_MINLIGHT]
    cmp  w11, w12
    b.ne 1f
    ldr  w12, [x0, #SB_MAXLIGHT]
    strh w12, [x10, #SEC_LIGHTLEVEL]
    ldr  w9, [x0, #SB_BRIGHTTIME]
    str  w9, [x0, #SB_COUNT]
    ret
1:  strh w12, [x10, #SEC_LIGHTLEVEL]
    ldr  w9, [x0, #SB_DARKTIME]
    str  w9, [x0, #SB_COUNT]
2:  ret

// ---------------------------------------------------------------- §4.4 glow
// P_SpawnGlowingLight(x0 sector)
func P_SpawnGlowingLight
    fenter
    mov  x19, x0
    mov  x0, #GLOW_SIZE
    bl   Z_LevelMalloc
    mov  x20, x0
    bl   P_AddThinker
    str  x19, [x20, #GL_SECTOR]
    ldrsh w21, [x19, #SEC_LIGHTLEVEL]
    mov  x0, x19
    mov  w1, w21
    bl   P_FindMinSurroundingLight
    str  w0, [x20, #GL_MINLIGHT]
    str  w21, [x20, #GL_MAXLIGHT]
    adrl x9, T_Glow
    str  x9, [x20, #TH_FUNC]
    mov  w9, #-1
    str  w9, [x20, #GL_DIRECTION]
    strh wzr, [x19, #SEC_SPECIAL]
    fexit

func T_Glow
    ldr  x10, [x0, #GL_SECTOR]
    ldr  w9, [x0, #GL_DIRECTION]
    cmn  w9, #1
    b.ne 1f
    ldrsh w11, [x10, #SEC_LIGHTLEVEL]
    sub  w11, w11, #8
    strh w11, [x10, #SEC_LIGHTLEVEL]
    ldrsh w11, [x10, #SEC_LIGHTLEVEL]
    ldr  w12, [x0, #GL_MINLIGHT]
    cmp  w11, w12
    b.gt 9f
    add  w11, w11, #8
    strh w11, [x10, #SEC_LIGHTLEVEL]
    mov  w9, #1
    str  w9, [x0, #GL_DIRECTION]
    ret
1:  cmp  w9, #1
    b.ne 9f
    ldrsh w11, [x10, #SEC_LIGHTLEVEL]
    add  w11, w11, #8
    strh w11, [x10, #SEC_LIGHTLEVEL]
    ldrsh w11, [x10, #SEC_LIGHTLEVEL]
    ldr  w12, [x0, #GL_MAXLIGHT]
    cmp  w11, w12
    b.lt 9f
    sub  w11, w11, #8
    strh w11, [x10, #SEC_LIGHTLEVEL]
    mov  w9, #-1
    str  w9, [x0, #GL_DIRECTION]
9:  ret

// ---------------------------------------------------------------- §4.5 light rules of lines
// EV_StartLightStrobing(x0 line): slow strobe in every tagged sector without an attached mover
func EV_StartLightStrobing
    fenter
    mov  x19, x0
    mov  w20, #-1
1:  mov  x0, x19
    mov  w1, w20
    bl   P_FindSectorFromLineTag
    tbnz w0, #31, 9f
    mov  w20, w0
    SECPTR x21, w20
    ldr  x9, [x21, #SEC_SPECIALDATA]
    cbnz x9, 1b
    mov  x0, x21
    mov  w1, #35
    mov  w2, #0
    bl   P_SpawnStrobeFlash
    b    1b
9:  fexit

// EV_TurnTagLightsOff(x0 line): each tagged sector gets its darkest light (104)
func EV_TurnTagLightsOff
    ldrsh w2, [x0, #LN_TAG]
    ldrw w3, numsectors
    adrp x4, sectors
    ldr  x4, [x4, :lo12:sectors]
1:  cbz  w3, 9f
    ldrsh w5, [x4, #SEC_TAG]
    cmp  w5, w2
    b.ne 4f
    ldrsh w6, [x4, #SEC_LIGHTLEVEL]  // min
    ldr  w7, [x4, #SEC_LINECOUNT]
    ldr  x8, [x4, #SEC_LINES]
2:  cbz  w7, 3f
    ldr  x9, [x8], #8
    sub  w7, w7, #1
    ldrh w10, [x9, #LN_FLAGS]
    tbz  w10, #2, 2b
    ldr  x10, [x9, #LN_FRONTSECTOR]
    cmp  x10, x4
    b.ne 5f
    ldr  x10, [x9, #LN_BACKSECTOR]
    cbz  x10, 2b
5:  ldrsh w11, [x10, #SEC_LIGHTLEVEL]
    cmp  w11, w6
    csel w6, w11, w6, lt
    b    2b
3:  strh w6, [x4, #SEC_LIGHTLEVEL]
4:  add  x4, x4, #SECTOR_SIZE
    sub  w3, w3, #1
    b    1b
9:  ret

// EV_LightTurnOn(x0 line, w1 bright): 0 = like the brightest neighbour (kept once found, as the original)
func EV_LightTurnOn
    ldrsh w2, [x0, #LN_TAG]
    ldrw w3, numsectors
    adrp x4, sectors
    ldr  x4, [x4, :lo12:sectors]
1:  cbz  w3, 9f
    ldrsh w5, [x4, #SEC_TAG]
    cmp  w5, w2
    b.ne 4f
    cbnz w1, 3f
    ldr  w7, [x4, #SEC_LINECOUNT]
    ldr  x8, [x4, #SEC_LINES]
2:  cbz  w7, 3f
    ldr  x9, [x8], #8
    sub  w7, w7, #1
    ldrh w10, [x9, #LN_FLAGS]
    tbz  w10, #2, 2b
    ldr  x10, [x9, #LN_FRONTSECTOR]
    cmp  x10, x4
    b.ne 5f
    ldr  x10, [x9, #LN_BACKSECTOR]
    cbz  x10, 2b
5:  ldrsh w11, [x10, #SEC_LIGHTLEVEL]
    cmp  w11, w1
    csel w1, w11, w1, gt
    b    2b
3:  strh w1, [x4, #SEC_LIGHTLEVEL]
4:  add  x4, x4, #SECTOR_SIZE
    sub  w3, w3, #1
    b    1b
9:  mov  w0, #1
    ret
