// p_map.S - position check, moving, teleport placement, sliding, aiming, shots,
// using, blasts, moving floors/ceilings.  (Play 2, agent B2)
// Spec: chapter 05 §0.2, §3-§12, §14.1; 13.2 decisions #4, #6, #27.
.include "doom.inc"

.equ SPECHIT_MAX, 4096          // all touched lines are kept (05 §14.1)
.equ GV_1_2_LOCAL, 1            // version 1.2 (chapter 16 table number 1)

// ---------------------------------------------------------------- module variable block
// Results that later rules read (05 §0.2) and the trace state.  Exported names are set
// to their place inside the block.  tmbbox, crushchange and nofit follow each other so that
// the 9th..14th touched line overwrite them in this order (05 §14.1, 13.2 #4).
.equ V_TMTHING,       0         // x
.equ V_CEILINGLINE,   8         // x
.equ V_LINETARGET,   16         // x
.equ V_SHOOTTHING,   24         // x
.equ V_USETHING,     32         // x
.equ V_BOMBSPOT,     40         // x
.equ V_BOMBSOURCE,   48         // x
.equ V_SLIDEMO,      56         // x
.equ V_BESTSLIDELINE,64         // x
.equ V_TMFLAGS,      72
.equ V_TMX,          76
.equ V_TMY,          80
.equ V_TMFLOORZ,     84
.equ V_TMCEILINGZ,   88
.equ V_TMDROPOFF,    92
.equ V_FLOATOK,      96
.equ V_NUMSPECHIT,  100
.equ V_ATTACKRANGE, 104
.equ V_SHOOTZ,      108
.equ V_AIMSLOPE,    112
.equ V_TOPSLOPE,    116
.equ V_BOTTOMSLOPE, 120
.equ V_LADAMAGE,    124
.equ V_BOMBDAMAGE,  128
.equ V_BESTSLIDEFRAC,132
.equ V_TMXMOVE,     136
.equ V_TMYMOVE,     140
.equ V_TMBBOX,      144         // 4 x w: top, bottom, left, right
.equ V_CRUSHCHANGE, 160         // = tmbbox + 4*4  (13th touched line)
.equ V_NOFIT,       164         // = tmbbox + 5*4  (14th touched line)
.equ V_SPECHIT,     176         // SPECHIT_MAX x quad
.equ V_SIZE,        V_SPECHIT + 8*SPECHIT_MAX

    .bss
    .balign 16
pm_vars: .skip V_SIZE

    .global tmthing, ceilingline, linetarget, tmfloorz, tmceilingz, tmdropoff, floatok
    .global numspechit, attackrange, tmbbox, crushchange, nofit, spechit
    .set tmthing,     pm_vars + V_TMTHING
    .set ceilingline, pm_vars + V_CEILINGLINE
    .set linetarget,  pm_vars + V_LINETARGET
    .set tmfloorz,    pm_vars + V_TMFLOORZ
    .set tmceilingz,  pm_vars + V_TMCEILINGZ
    .set tmdropoff,   pm_vars + V_TMDROPOFF
    .set floatok,     pm_vars + V_FLOATOK
    .set numspechit,  pm_vars + V_NUMSPECHIT
    .set attackrange, pm_vars + V_ATTACKRANGE
    .set tmbbox,      pm_vars + V_TMBBOX
    .set crushchange, pm_vars + V_CRUSHCHANGE
    .set nofit,       pm_vars + V_NOFIT
    .set spechit,     pm_vars + V_SPECHIT

    .section .rodata
.Lsh_err: .asciz "P_CheckPosition: too many touched lines"

    .text

// small frame helpers
.macro fenter2
    stp     x29, x30, [sp, #-48]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    stp     x21, x22, [sp, #32]
.endm
.macro fexit2
    ldp     x19, x20, [sp, #16]
    ldp     x21, x22, [sp, #32]
    ldp     x29, x30, [sp], #48
    ret
.endm

// ===================================================================== 05 §3.1 step 1 (also §5 step 1)
// pm_Setup(x0 mo, w1 x, w2 y)
    .balign 4
pm_Setup:
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    str     x19, [sp, #16]
    adrl    x19, pm_vars
    str     x0, [x19, #V_TMTHING]
    ldr     w9, [x0, #MO_FLAGS]
    str     w9, [x19, #V_TMFLAGS]
    str     w1, [x19, #V_TMX]
    str     w2, [x19, #V_TMY]
    ldr     w10, [x0, #MO_RADIUS]
    add     w11, w2, w10
    str     w11, [x19, #V_TMBBOX + BOXTOP*4]
    sub     w11, w2, w10
    str     w11, [x19, #V_TMBBOX + BOXBOTTOM*4]
    sub     w11, w1, w10
    str     w11, [x19, #V_TMBBOX + BOXLEFT*4]
    add     w11, w1, w10
    str     w11, [x19, #V_TMBBOX + BOXRIGHT*4]
    mov     w0, w1
    mov     w1, w2
    bl      R_PointInSubsector
    ldr     x9, [x0, #SS_SECTOR]
    ldr     w10, [x9, #SEC_FLOORHEIGHT]
    ldr     w11, [x9, #SEC_CEILINGHEIGHT]
    str     w10, [x19, #V_TMFLOORZ]
    str     w10, [x19, #V_TMDROPOFF]
    str     w11, [x19, #V_TMCEILINGZ]
    str     xzr, [x19, #V_CEILINGLINE]
    adrl    x9, validcount
    ldr     w10, [x9]
    add     w10, w10, #1
    str     w10, [x9]
    str     wzr, [x19, #V_NUMSPECHIT]
    ldr     x19, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret

// pm_IterBox(w0 margin, x1 iterator, x2 callback) -> w0 (0 = a callback stopped)
// cells of tmbbox widened by margin: columns low to high, within each the rows low to high
    .balign 4
pm_IterBox:
    fenter
    mov     x25, x1
    mov     x26, x2
    adrl    x9, pm_vars
    ldrw    w10, bmaporgx
    ldrw    w11, bmaporgy
    ldr     w12, [x9, #V_TMBBOX + BOXLEFT*4]
    sub     w12, w12, w10
    sub     w12, w12, w0
    asr     w19, w12, #MAPBLOCKSHIFT        // xl
    ldr     w12, [x9, #V_TMBBOX + BOXRIGHT*4]
    sub     w12, w12, w10
    add     w12, w12, w0
    asr     w20, w12, #MAPBLOCKSHIFT        // xh
    ldr     w12, [x9, #V_TMBBOX + BOXBOTTOM*4]
    sub     w12, w12, w11
    sub     w12, w12, w0
    asr     w21, w12, #MAPBLOCKSHIFT        // yl
    ldr     w12, [x9, #V_TMBBOX + BOXTOP*4]
    sub     w12, w12, w11
    add     w12, w12, w0
    asr     w22, w12, #MAPBLOCKSHIFT        // yh
    mov     w23, w19
1:  cmp     w23, w20
    b.gt    3f
    mov     w24, w21
2:  cmp     w24, w22
    b.gt    4f
    mov     w0, w23
    mov     w1, w24
    mov     x2, x26
    blr     x25
    cbz     w0, 5f
    add     w24, w24, #1
    b       2b
4:  add     w23, w23, #1
    b       1b
3:  mov     w0, #1
5:  fexit

// ===================================================================== 05 §3 position check
// P_CheckPosition(x0 mo, w1 x, w2 y) -> w0
func P_CheckPosition
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    bl      pm_Setup                        // 1
    adrl    x9, pm_vars
    ldr     w10, [x9, #V_TMFLAGS]
    tst     w10, #MF_NO_CLIPPING            // 2
    b.ne    1f
    mov     w0, #MAXRADIUS                  // 3. objects
    adrl    x1, P_BlockThingsIterator
    adrl    x2, pm_PIT_CheckThing
    bl      pm_IterBox
    cbz     w0, 2f
    mov     w0, #0                          // 4. lines
    adrl    x1, P_BlockLinesIterator
    adrl    x2, pm_PIT_CheckLine
    bl      pm_IterBox
    b       2f
1:  mov     w0, #1
2:  ldp     x29, x30, [sp], #16
    ret

// ---------------------------------------------------------------- 05 §3.2 touching an object
// pm_PIT_CheckThing(x0 thing) -> w0 (0 = blocked)
    .balign 4
pm_PIT_CheckThing:
    ldr     w9, [x0, #MO_FLAGS]
    tst     w9, #(MF_SOLID|MF_PICKUP|MF_SHOOTABLE)
    b.eq    .Lct_ret1_leaf
    adrp    x15, pm_vars
    add     x15, x15, :lo12:pm_vars
    ldr     x10, [x15, #V_TMTHING]
    ldr     w11, [x0, #MO_RADIUS]
    ldr     w12, [x10, #MO_RADIUS]
    add     w11, w11, w12                   // blockdist
    ldr     w12, [x0, #MO_X]
    ldr     w13, [x15, #V_TMX]
    sub     w12, w12, w13
    cmp     w12, #0
    cneg    w12, w12, lt
    cmp     w12, w11
    b.ge    .Lct_ret1_leaf
    ldr     w12, [x0, #MO_Y]
    ldr     w13, [x15, #V_TMY]
    sub     w12, w12, w13
    cmp     w12, #0
    cneg    w12, w12, lt
    cmp     w12, w11
    b.ge    .Lct_ret1_leaf
    cmp     x0, x10
    b.eq    .Lct_ret1_leaf
    fenter2
    mov     x19, x0                         // thing
    mov     x20, x10                        // tmthing
    mov     x21, x15
    ldr     w12, [x20, #MO_FLAGS]
    tst     w12, #MF_CHARGING
    b.ne    .Lct_skull
    tst     w12, #MF_MISSILE
    b.ne    .Lct_missile
    tst     w9, #MF_PICKUP
    b.eq    .Lct_solid
    // pickup
    and     w22, w9, #MF_SOLID
    ldr     w12, [x21, #V_TMFLAGS]
    tst     w12, #MF_PICKS_UP_ITEMS
    b.eq    1f
    mov     x0, x19
    mov     x1, x20
    bl      P_TouchSpecialThing
1:  cmp     w22, #0
    cset    w0, eq
    fexit2
.Lct_solid:
    tst     w9, #MF_SOLID
    cset    w0, eq
    fexit2
.Lct_skull:
    // charging: roll 8 x damage, lost soul is cause and attacker
    bl      P_Random
    and     w0, w0, #7
    add     w0, w0, #1
    ldr     x9, [x20, #MO_INFO]
    ldr     w9, [x9, #MI_DAMAGE]
    mul     w3, w0, w9
    mov     x0, x19
    mov     x1, x20
    mov     x2, x20
    bl      P_DamageMobj
    ldr     x0, [x21, #V_TMTHING]           // the checked object NOW (§0.2)
    ldr     w9, [x0, #MO_FLAGS]
    and     w9, w9, #~MF_CHARGING
    str     w9, [x0, #MO_FLAGS]
    str     wzr, [x0, #MO_MOMX]
    str     wzr, [x0, #MO_MOMY]
    str     wzr, [x0, #MO_MOMZ]
    ldr     x9, [x0, #MO_INFO]
    ldr     w1, [x9, #MI_SPAWNSTATE]
    bl      P_SetMobjState
    mov     w0, #0
    fexit2
.Lct_missile:
    ldr     w10, [x20, #MO_Z]               // 1. heights
    ldr     w11, [x19, #MO_Z]
    ldr     w12, [x19, #MO_HEIGHT]
    add     w12, w11, w12
    cmp     w10, w12
    b.gt    .Lct_ret1
    ldr     w12, [x20, #MO_HEIGHT]
    add     w12, w10, w12
    cmp     w12, w11
    b.lt    .Lct_ret1
    ldr     x10, [x20, #MO_TARGET]          // 2. same kind as the shooter
    cbz     x10, 3f
    ldr     w11, [x10, #MO_TYPE]
    ldr     w12, [x19, #MO_TYPE]
    cmp     w11, w12
    b.eq    2f
    cmp     w11, #MT_HELL_KNIGHT
    b.ne    1f
    cmp     w12, #MT_BARON
    b.eq    2f
1:  cmp     w11, #MT_BARON
    b.ne    3f
    cmp     w12, #MT_HELL_KNIGHT
    b.ne    3f
2:  cmp     x19, x10
    b.eq    .Lct_ret1
    cmp     w12, #MT_PLAYER
    b.ne    .Lct_ret0
3:  ldr     w9, [x19, #MO_FLAGS]            // 3.
    tst     w9, #MF_SHOOTABLE
    b.eq    .Lct_solid
    bl      P_Random                        // 4.
    and     w0, w0, #7
    add     w0, w0, #1
    ldr     x9, [x20, #MO_INFO]
    ldr     w9, [x9, #MI_DAMAGE]
    mul     w3, w0, w9
    mov     x0, x19
    mov     x1, x20
    ldr     x2, [x20, #MO_TARGET]
    bl      P_DamageMobj
.Lct_ret0:
    mov     w0, #0
    fexit2
.Lct_ret1:
    mov     w0, #1
    fexit2
.Lct_ret1_leaf:
    mov     w0, #1
    ret

// ---------------------------------------------------------------- 05 §3.3 touching a line
// pm_PIT_CheckLine(x0 line) -> w0 (0 = blocked)
    .balign 4
pm_PIT_CheckLine:
    adrp    x15, pm_vars
    add     x15, x15, :lo12:pm_vars
    ldr     w9, [x15, #V_TMBBOX + BOXRIGHT*4]
    ldr     w10, [x0, #LN_BBOX + BOXLEFT*4]
    cmp     w9, w10
    b.le    .Lcl_ret1_leaf
    ldr     w9, [x15, #V_TMBBOX + BOXLEFT*4]
    ldr     w10, [x0, #LN_BBOX + BOXRIGHT*4]
    cmp     w9, w10
    b.ge    .Lcl_ret1_leaf
    ldr     w9, [x15, #V_TMBBOX + BOXTOP*4]
    ldr     w10, [x0, #LN_BBOX + BOXBOTTOM*4]
    cmp     w9, w10
    b.le    .Lcl_ret1_leaf
    ldr     w9, [x15, #V_TMBBOX + BOXBOTTOM*4]
    ldr     w10, [x0, #LN_BBOX + BOXTOP*4]
    cmp     w9, w10
    b.ge    .Lcl_ret1_leaf
    fenter2
    mov     x19, x0
    mov     x20, x15
    add     x0, x20, #V_TMBBOX
    mov     x1, x19
    bl      P_BoxOnLineSide
    cmn     w0, #1
    b.ne    .Lcl_ret1
    ldr     x9, [x19, #LN_BACKSECTOR]       // 1. no back side
    cbz     x9, .Lcl_ret0
    ldr     x10, [x20, #V_TMTHING]          // 2.
    ldr     w11, [x10, #MO_FLAGS]
    tst     w11, #MF_MISSILE
    b.ne    1f
    ldrsh   w12, [x19, #LN_FLAGS]
    tst     w12, #ML_BLOCKING
    b.ne    .Lcl_ret0
    tst     w12, #ML_BLOCKMONSTERS
    b.eq    1f
    ldr     x13, [x10, #MO_PLAYER]
    cbz     x13, .Lcl_ret0
1:  mov     x0, x19                         // 3. opening
    bl      P_LineOpening
    ldrw    w9, opentop
    ldr     w10, [x20, #V_TMCEILINGZ]
    cmp     w9, w10
    b.ge    2f
    str     w9, [x20, #V_TMCEILINGZ]
    str     x19, [x20, #V_CEILINGLINE]
2:  ldrw    w9, openbottom
    ldr     w10, [x20, #V_TMFLOORZ]
    cmp     w9, w10
    b.le    3f
    str     w9, [x20, #V_TMFLOORZ]
3:  ldrw    w9, lowfloor
    ldr     w10, [x20, #V_TMDROPOFF]
    cmp     w9, w10
    b.ge    4f
    str     w9, [x20, #V_TMDROPOFF]
4:  ldrsh   w9, [x19, #LN_SPECIAL]          // 4. touched lines
    cbz     w9, .Lcl_ret1
    ldr     w21, [x20, #V_NUMSPECHIT]
    mov     w9, #SPECHIT_MAX
    cmp     w21, w9
    b.hs    .Lcl_toomany
    add     x9, x20, #V_SPECHIT
    str     x19, [x9, w21, uxtw #3]
    cmp     w21, #8
    b.lt    5f
    cmp     w21, #13
    b.gt    5f
    // §14.1: the 9th..14th one writes 0x01C09C98 + 62 * line number to
    // tmbbox[top,bottom,left,right], crushchange, nofit (consecutive words)
    ldrw    x9, lines
    sub     x9, x19, x9
    mov     x10, #LINE_SIZE
    udiv    x9, x9, x10
    mov     w10, #62
    mov     w11, #0x9C98
    movk    w11, #0x01C0, lsl #16
    madd    w9, w9, w10, w11
    add     x10, x20, #V_TMBBOX
    sub     w11, w21, #8
    str     w9, [x10, w11, uxtw #2]
5:  add     w21, w21, #1
    str     w21, [x20, #V_NUMSPECHIT]
.Lcl_ret1:
    mov     w0, #1
    fexit2
.Lcl_ret0:
    mov     w0, #0
    fexit2
.Lcl_toomany:
    adrl    x0, .Lsh_err
    bl      I_Error
.Lcl_ret1_leaf:
    mov     w0, #1
    ret

// ===================================================================== 05 §4 moving
// P_TryMove(x0 mo, w1 x, w2 y) -> w0
func P_TryMove
    fenter
    mov     x19, x0
    mov     w20, w1
    mov     w21, w2
    adrl    x28, pm_vars
    str     wzr, [x28, #V_FLOATOK]          // 1
    bl      P_CheckPosition                 // 2
    cbz     w0, .Ltm_ret0
    ldr     w9, [x19, #MO_FLAGS]
    tst     w9, #MF_NO_CLIPPING             // 3
    b.ne    .Ltm_move
    ldr     w10, [x28, #V_TMCEILINGZ]
    ldr     w11, [x28, #V_TMFLOORZ]
    ldr     w12, [x19, #MO_HEIGHT]
    sub     w13, w10, w11                   // 4
    cmp     w13, w12
    b.lt    .Ltm_ret0
    mov     w13, #1                         // 5
    str     w13, [x28, #V_FLOATOK]
    tst     w9, #MF_TELEPORTING
    b.ne    1f
    ldr     w14, [x19, #MO_Z]
    sub     w13, w10, w14                   // 6
    cmp     w13, w12
    b.lt    .Ltm_ret0
    sub     w13, w11, w14                   // 7
    mov     w15, #(24*FRACUNIT)
    cmp     w13, w15
    b.gt    .Ltm_ret0
1:  mov     w13, #(MF_CROSSES_LEDGES|MF_FLOATS)   // 8
    tst     w9, w13
    b.ne    .Ltm_move
    ldr     w13, [x28, #V_TMDROPOFF]
    sub     w13, w11, w13
    mov     w15, #(24*FRACUNIT)
    cmp     w13, w15
    b.gt    .Ltm_ret0
.Ltm_move:
    // §4.2 the move
    mov     x0, x19
    bl      P_UnsetThingPosition
    ldr     w22, [x19, #MO_X]               // old position
    ldr     w23, [x19, #MO_Y]
    ldr     w9, [x28, #V_TMFLOORZ]
    str     w9, [x19, #MO_FLOORZ]
    ldr     w9, [x28, #V_TMCEILINGZ]
    str     w9, [x19, #MO_CEILINGZ]
    str     w20, [x19, #MO_X]
    str     w21, [x19, #MO_Y]
    mov     x0, x19
    bl      P_SetThingPosition
    // §4.3 crossing lines, last touched first
    ldr     w9, [x19, #MO_FLAGS]
    mov     w10, #(MF_TELEPORTING|MF_NO_CLIPPING)
    tst     w9, w10
    b.ne    .Ltm_ret1
.Ltm_cross:
    ldr     w9, [x28, #V_NUMSPECHIT]
    sub     w10, w9, #1
    str     w10, [x28, #V_NUMSPECHIT]
    cmp     w9, #0
    b.le    .Ltm_ret1
    add     x11, x28, #V_SPECHIT
    ldr     x24, [x11, w10, uxtw #3]
    ldr     w0, [x19, #MO_X]
    ldr     w1, [x19, #MO_Y]
    mov     x2, x24
    bl      P_PointOnLineSide
    mov     w25, w0
    mov     w0, w22
    mov     w1, w23
    mov     x2, x24
    bl      P_PointOnLineSide
    cmp     w0, w25
    b.eq    .Ltm_cross
    ldrsh   w9, [x24, #LN_SPECIAL]
    cbz     w9, .Ltm_cross
    mov     w1, w0                          // side it came from
    ldrw    x9, lines
    sub     x9, x24, x9
    mov     x10, #LINE_SIZE
    udiv    x0, x9, x10
    mov     x2, x19
    bl      P_CrossSpecialLine
    b       .Ltm_cross
.Ltm_ret1:
    mov     w0, #1
    fexit
.Ltm_ret0:
    mov     w0, #0
    fexit

// ===================================================================== 05 §5 teleport placement
// P_TeleportMove(x0 mo, w1 x, w2 y) -> w0
func P_TeleportMove
    fenter
    mov     x19, x0
    mov     w20, w1
    mov     w21, w2
    bl      pm_Setup                        // 1
    mov     w0, #MAXRADIUS                  // 2
    adrl    x1, P_BlockThingsIterator
    adrl    x2, pm_PIT_StompThing
    bl      pm_IterBox
    cbz     w0, 1f
    mov     x0, x19                         // 3
    bl      P_UnsetThingPosition
    adrl    x28, pm_vars
    ldr     w9, [x28, #V_TMFLOORZ]
    str     w9, [x19, #MO_FLOORZ]
    ldr     w9, [x28, #V_TMCEILINGZ]
    str     w9, [x19, #MO_CEILINGZ]
    str     w20, [x19, #MO_X]
    str     w21, [x19, #MO_Y]
    mov     x0, x19
    bl      P_SetThingPosition
    mov     w0, #1
1:  fexit

// pm_PIT_StompThing(x0 thing) -> w0
    .balign 4
pm_PIT_StompThing:
    ldr     w9, [x0, #MO_FLAGS]
    tst     w9, #MF_SHOOTABLE
    b.eq    .Lst_ret1_leaf
    adrp    x15, pm_vars
    add     x15, x15, :lo12:pm_vars
    ldr     x10, [x15, #V_TMTHING]
    ldr     w11, [x0, #MO_RADIUS]
    ldr     w12, [x10, #MO_RADIUS]
    add     w11, w11, w12
    ldr     w12, [x0, #MO_X]
    ldr     w13, [x15, #V_TMX]
    sub     w12, w12, w13
    cmp     w12, #0
    cneg    w12, w12, lt
    cmp     w12, w11
    b.ge    .Lst_ret1_leaf
    ldr     w12, [x0, #MO_Y]
    ldr     w13, [x15, #V_TMY]
    sub     w12, w12, w13
    cmp     w12, #0
    cneg    w12, w12, lt
    cmp     w12, w11
    b.ge    .Lst_ret1_leaf
    cmp     x0, x10
    b.eq    .Lst_ret1_leaf
    ldr     x11, [x10, #MO_PLAYER]
    cbnz    x11, 1f
    adrp    x16, gamemap
    ldr     w12, [x16, :lo12:gamemap]
    cmp     w12, #30
    b.eq    1f
    mov     w0, #0
    ret
1:  stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    mov     x1, x10
    mov     x2, x10
    mov     w3, #10000
    bl      P_DamageMobj
    ldp     x29, x30, [sp], #16
.Lst_ret1_leaf:
    mov     w0, #1
    ret

// ===================================================================== 05 §6 sliding
// P_SlideMove(x0 mo)
func P_SlideMove
    fenter
    mov     x19, x0
    adrl    x28, pm_vars
    str     x19, [x28, #V_SLIDEMO]
    mov     w27, #0                         // tries
.Lsl_retry:
    add     w27, w27, #1
    cmp     w27, #3
    b.eq    .Lsl_stairstep
    // 1. find the wall
    ldr     w9, [x19, #MO_X]
    ldr     w10, [x19, #MO_Y]
    ldr     w11, [x19, #MO_RADIUS]
    ldr     w23, [x19, #MO_MOMX]
    ldr     w24, [x19, #MO_MOMY]
    add     w12, w9, w11
    sub     w13, w9, w11
    cmp     w23, #0
    csel    w20, w12, w13, gt               // leadx
    csel    w21, w13, w12, gt               // trailx
    add     w12, w10, w11
    sub     w13, w10, w11
    cmp     w24, #0
    csel    w22, w12, w13, gt               // leady
    csel    w25, w13, w12, gt               // traily
    mov     w9, #(FRACUNIT+1)
    str     w9, [x28, #V_BESTSLIDEFRAC]
    mov     w0, w20
    mov     w1, w22
    add     w2, w20, w23
    add     w3, w22, w24
    mov     w4, #1
    adrl    x5, pm_PTR_SlideTraverse
    bl      P_PathTraverse
    mov     w0, w21
    mov     w1, w22
    add     w2, w21, w23
    add     w3, w22, w24
    mov     w4, #1
    adrl    x5, pm_PTR_SlideTraverse
    bl      P_PathTraverse
    mov     w0, w20
    mov     w1, w25
    add     w2, w20, w23
    add     w3, w25, w24
    mov     w4, #1
    adrl    x5, pm_PTR_SlideTraverse
    bl      P_PathTraverse
    // 2. no wall
    ldr     w26, [x28, #V_BESTSLIDEFRAC]
    mov     w9, #(FRACUNIT+1)
    cmp     w26, w9
    b.eq    .Lsl_stairstep
    // 3. move up to the wall
    sub     w26, w26, #0x800
    str     w26, [x28, #V_BESTSLIDEFRAC]
    cmp     w26, #0
    b.le    1f
    ldr     w9, [x19, #MO_MOMX]
    ldr     w10, [x19, #MO_MOMY]
    fmul    w9, w9, w26
    fmul    w10, w10, w26
    ldr     w1, [x19, #MO_X]
    ldr     w2, [x19, #MO_Y]
    add     w1, w1, w9
    add     w2, w2, w10
    mov     x0, x19
    bl      P_TryMove
    cbz     w0, .Lsl_stairstep
1:  // 4. remainder
    ldr     w26, [x28, #V_BESTSLIDEFRAC]
    add     w26, w26, #0x800
    mov     w9, #FRACUNIT
    sub     w26, w9, w26
    cmp     w26, w9
    csel    w26, w9, w26, gt
    cmp     w26, #0
    b.le    .Lsl_ret
    // 5. turn along the wall
    ldr     w9, [x19, #MO_MOMX]
    ldr     w10, [x19, #MO_MOMY]
    fmul    w9, w9, w26
    fmul    w10, w10, w26
    str     w9, [x28, #V_TMXMOVE]
    str     w10, [x28, #V_TMYMOVE]
    ldr     x0, [x28, #V_BESTSLIDELINE]
    bl      pm_HitSlideLine
    // 6. new momentum, try it
    ldr     w9, [x28, #V_TMXMOVE]
    ldr     w10, [x28, #V_TMYMOVE]
    str     w9, [x19, #MO_MOMX]
    str     w10, [x19, #MO_MOMY]
    ldr     w1, [x19, #MO_X]
    ldr     w2, [x19, #MO_Y]
    add     w1, w1, w9
    add     w2, w2, w10
    mov     x0, x19
    bl      P_TryMove
    cbz     w0, .Lsl_retry                  // 7
    b       .Lsl_ret
.Lsl_stairstep:
    ldr     w1, [x19, #MO_X]
    ldr     w2, [x19, #MO_Y]
    ldr     w9, [x19, #MO_MOMY]
    add     w2, w2, w9
    mov     x0, x19
    bl      P_TryMove
    cbnz    w0, .Lsl_ret
    ldr     w1, [x19, #MO_X]
    ldr     w2, [x19, #MO_Y]
    ldr     w9, [x19, #MO_MOMX]
    add     w1, w1, w9
    mov     x0, x19
    bl      P_TryMove
.Lsl_ret:
    fexit

// pm_PTR_SlideTraverse(x0 intercept) -> w0
    .balign 4
pm_PTR_SlideTraverse:
    fenter2
    ldr     w19, [x0, #0]                   // frac
    ldr     x20, [x0, #8]                   // line
    adrl    x21, pm_vars
    ldr     x22, [x21, #V_SLIDEMO]
    ldrsh   w9, [x20, #LN_FLAGS]
    tst     w9, #ML_TWOSIDED
    b.ne    1f
    ldr     w0, [x22, #MO_X]                // one-sided: blocks only seen from the front
    ldr     w1, [x22, #MO_Y]
    mov     x2, x20
    bl      P_PointOnLineSide
    cbnz    w0, .Lsd_ret1
    b       .Lsd_block
1:  mov     x0, x20
    bl      P_LineOpening
    ldr     w9, [x22, #MO_HEIGHT]
    ldr     w10, [x22, #MO_Z]
    ldrw    w11, openrange
    cmp     w11, w9
    b.lt    .Lsd_block
    ldrw    w11, opentop
    sub     w11, w11, w10
    cmp     w11, w9
    b.lt    .Lsd_block
    ldrw    w11, openbottom
    sub     w11, w11, w10
    mov     w12, #(24*FRACUNIT)
    cmp     w11, w12
    b.gt    .Lsd_block
.Lsd_ret1:
    mov     w0, #1
    fexit2
.Lsd_block:
    ldr     w9, [x21, #V_BESTSLIDEFRAC]
    cmp     w19, w9
    b.ge    2f
    str     w19, [x21, #V_BESTSLIDEFRAC]
    str     x20, [x21, #V_BESTSLIDELINE]
2:  mov     w0, #0
    fexit2

// pm_HitSlideLine(x0 line): turn tmxmove/tmymove along the wall (05 §6 step 5)
    .balign 4
pm_HitSlideLine:
    fenter
    mov     x19, x0
    adrl    x28, pm_vars
    ldr     w9, [x19, #LN_SLOPETYPE]
    cmp     w9, #ST_HORIZONTAL
    b.ne    1f
    str     wzr, [x28, #V_TMYMOVE]
    b       .Lhs_ret
1:  cmp     w9, #ST_VERTICAL
    b.ne    2f
    str     wzr, [x28, #V_TMXMOVE]
    b       .Lhs_ret
2:  ldr     x9, [x28, #V_SLIDEMO]
    ldr     w0, [x9, #MO_X]
    ldr     w1, [x9, #MO_Y]
    mov     x2, x19
    bl      P_PointOnLineSide
    mov     w20, w0                         // side
    mov     w0, #0
    mov     w1, #0
    ldr     w2, [x19, #LN_DX]
    ldr     w3, [x19, #LN_DY]
    bl      R_PointToAngle2
    mov     w21, w0                         // wall angle
    cmp     w20, #1
    b.ne    3f
    mov     w9, #ANG180
    add     w21, w21, w9
3:  mov     w0, #0
    mov     w1, #0
    ldr     w2, [x28, #V_TMXMOVE]
    ldr     w3, [x28, #V_TMYMOVE]
    bl      R_PointToAngle2
    sub     w22, w0, w21                    // turn
    mov     w9, #ANG180
    cmp     w22, w9
    b.ls    4f
    add     w22, w22, w9
4:  ldr     w0, [x28, #V_TMXMOVE]
    ldr     w1, [x28, #V_TMYMOVE]
    bl      P_AproxDistance
    lsr     w22, w22, #ANGLETOFINESHIFT
    lsr     w21, w21, #ANGLETOFINESHIFT
    adrl    x10, finecosine
    adrl    x11, finesine
    ldr     w9, [x10, w22, uxtw #2]
    fmul    w0, w0, w9                      // new length
    ldr     w9, [x10, w21, uxtw #2]
    fmul    w9, w0, w9
    str     w9, [x28, #V_TMXMOVE]
    ldr     w9, [x11, w21, uxtw #2]
    fmul    w9, w0, w9
    str     w9, [x28, #V_TMYMOVE]
.Lhs_ret:
    fexit

// ===================================================================== 05 §8/§9 aiming and shots
// pm_ShotSetup(x0 t1, w1 angle, w2 distance) -> w0..w3 trace start and end
// sets shootthing, shootz, attackrange.  A missing shooter counts as height 0 at 0,0,0.
    .balign 4
pm_ShotSetup:
    adrp    x15, pm_vars
    add     x15, x15, :lo12:pm_vars
    str     x0, [x15, #V_SHOOTTHING]
    str     w2, [x15, #V_ATTACKRANGE]
    mov     w9, #0
    mov     w10, #0
    mov     w11, #0
    mov     w12, #0
    cbz     x0, 1f
    ldr     w9, [x0, #MO_X]
    ldr     w10, [x0, #MO_Y]
    ldr     w11, [x0, #MO_Z]
    ldr     w12, [x0, #MO_HEIGHT]
1:  add     w11, w11, w12, asr #1
    add     w11, w11, #(8*FRACUNIT)
    str     w11, [x15, #V_SHOOTZ]
    lsr     w1, w1, #ANGLETOFINESHIFT
    asr     w2, w2, #FRACBITS
    adrl    x13, finecosine
    ldr     w13, [x13, w1, uxtw #2]
    mul     w13, w13, w2
    add     w13, w9, w13
    adrl    x14, finesine
    ldr     w14, [x14, w1, uxtw #2]
    mul     w14, w14, w2
    add     w3, w10, w14
    mov     w2, w13
    mov     w0, w9
    mov     w1, w10
    ret

// P_AimLineAttack(x0 t1, w1 angle, w2 distance) -> w0 slope
func P_AimLineAttack
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    bl      pm_ShotSetup
    adrp    x15, pm_vars
    add     x15, x15, :lo12:pm_vars
    mov     w9, #40960
    str     w9, [x15, #V_TOPSLOPE]
    neg     w9, w9
    str     w9, [x15, #V_BOTTOMSLOPE]
    str     xzr, [x15, #V_LINETARGET]
    mov     w4, #3
    adrl    x5, pm_PTR_AimTraverse
    bl      P_PathTraverse
    adrp    x15, pm_vars
    add     x15, x15, :lo12:pm_vars
    ldr     x9, [x15, #V_LINETARGET]
    mov     w0, #0
    cbz     x9, 1f
    ldr     w0, [x15, #V_AIMSLOPE]
1:  ldp     x29, x30, [sp], #16
    ret

// pm_PTR_AimTraverse(x0 intercept) -> w0
    .balign 4
pm_PTR_AimTraverse:
    fenter
    adrl    x28, pm_vars
    ldr     w19, [x0, #0]                   // frac
    ldr     w9, [x0, #4]
    ldr     x20, [x0, #8]
    cbz     w9, .Lat_thing
    // a line
    ldrsh   w9, [x20, #LN_FLAGS]
    tst     w9, #ML_TWOSIDED
    b.eq    .Lat_ret0
    mov     x0, x20
    bl      P_LineOpening
    ldrw    w21, openbottom
    ldrw    w22, opentop
    cmp     w21, w22
    b.ge    .Lat_ret0
    ldr     w0, [x28, #V_ATTACKRANGE]
    fmul    w23, w0, w19                    // dist
    ldr     x24, [x20, #LN_FRONTSECTOR]
    ldr     x25, [x20, #LN_BACKSECTOR]
    cbz     x25, 1f                         // no back side: as if they differ
    ldr     w9, [x24, #SEC_FLOORHEIGHT]
    ldr     w10, [x25, #SEC_FLOORHEIGHT]
    cmp     w9, w10
    b.eq    2f
1:  ldr     w9, [x28, #V_SHOOTZ]
    sub     w0, w21, w9
    mov     w1, w23
    bl      FixedDiv
    ldr     w9, [x28, #V_BOTTOMSLOPE]
    cmp     w0, w9
    b.le    2f
    str     w0, [x28, #V_BOTTOMSLOPE]
2:  cbz     x25, 3f
    ldr     w9, [x24, #SEC_CEILINGHEIGHT]
    ldr     w10, [x25, #SEC_CEILINGHEIGHT]
    cmp     w9, w10
    b.eq    4f
3:  ldr     w9, [x28, #V_SHOOTZ]
    sub     w0, w22, w9
    mov     w1, w23
    bl      FixedDiv
    ldr     w9, [x28, #V_TOPSLOPE]
    cmp     w0, w9
    b.ge    4f
    str     w0, [x28, #V_TOPSLOPE]
4:  ldr     w9, [x28, #V_TOPSLOPE]
    ldr     w10, [x28, #V_BOTTOMSLOPE]
    cmp     w9, w10
    b.le    .Lat_ret0
    b       .Lat_ret1
.Lat_thing:
    ldr     x9, [x28, #V_SHOOTTHING]
    cmp     x20, x9
    b.eq    .Lat_ret1
    ldr     w9, [x20, #MO_FLAGS]
    tst     w9, #MF_SHOOTABLE
    b.eq    .Lat_ret1
    ldr     w0, [x28, #V_ATTACKRANGE]
    fmul    w23, w0, w19                    // dist
    ldr     w9, [x20, #MO_Z]
    ldr     w10, [x20, #MO_HEIGHT]
    add     w0, w9, w10
    ldr     w11, [x28, #V_SHOOTZ]
    sub     w0, w0, w11
    mov     w1, w23
    bl      FixedDiv
    mov     w21, w0                         // top slope
    ldr     w9, [x28, #V_BOTTOMSLOPE]
    cmp     w21, w9
    b.lt    .Lat_ret1
    ldr     w0, [x20, #MO_Z]
    ldr     w11, [x28, #V_SHOOTZ]
    sub     w0, w0, w11
    mov     w1, w23
    bl      FixedDiv                        // bottom slope
    ldr     w9, [x28, #V_TOPSLOPE]
    cmp     w0, w9
    b.gt    .Lat_ret1
    cmp     w21, w9
    csel    w21, w9, w21, gt
    ldr     w10, [x28, #V_BOTTOMSLOPE]
    cmp     w0, w10
    csel    w0, w10, w0, lt
    add     w0, w0, w21
    add     w0, w0, w0, lsr #31             // divide by 2 toward zero
    asr     w0, w0, #1
    str     w0, [x28, #V_AIMSLOPE]
    str     x20, [x28, #V_LINETARGET]
.Lat_ret0:
    mov     w0, #0
    fexit
.Lat_ret1:
    mov     w0, #1
    fexit

// P_LineAttack(x0 t1, w1 angle, w2 distance, w3 slope, w4 damage)
func P_LineAttack
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    adrp    x15, pm_vars
    add     x15, x15, :lo12:pm_vars
    str     w3, [x15, #V_AIMSLOPE]
    str     w4, [x15, #V_LADAMAGE]
    bl      pm_ShotSetup
    mov     w4, #3
    adrl    x5, pm_PTR_ShootTraverse
    bl      P_PathTraverse
    ldp     x29, x30, [sp], #16
    ret

// pm_PTR_ShootTraverse(x0 intercept) -> w0
    .balign 4
pm_PTR_ShootTraverse:
    fenter
    adrl    x28, pm_vars
    ldr     w19, [x0, #0]                   // frac
    ldr     w9, [x0, #4]
    ldr     x20, [x0, #8]
    cbz     w9, .Lsh_thing
    // a line: 1. shooting lines
    ldrsh   w9, [x20, #LN_SPECIAL]
    cbz     w9, 1f
    ldr     x0, [x28, #V_SHOOTTHING]
    mov     x1, x20
    bl      P_ShootSpecialLine
1:  ldrsh   w9, [x20, #LN_FLAGS]            // 2.
    tst     w9, #ML_TWOSIDED
    b.eq    .Lsh_hitline
    mov     x0, x20
    bl      P_LineOpening
    ldr     w0, [x28, #V_ATTACKRANGE]
    fmul    w23, w0, w19                    // dist
    ldr     x24, [x20, #LN_FRONTSECTOR]
    ldr     x25, [x20, #LN_BACKSECTOR]
    cbz     x25, 2f
    ldr     w9, [x24, #SEC_FLOORHEIGHT]
    ldr     w10, [x25, #SEC_FLOORHEIGHT]
    cmp     w9, w10
    b.eq    3f
2:  ldrw    w0, openbottom
    ldr     w9, [x28, #V_SHOOTZ]
    sub     w0, w0, w9
    mov     w1, w23
    bl      FixedDiv
    ldr     w9, [x28, #V_AIMSLOPE]
    cmp     w0, w9
    b.gt    .Lsh_hitline
3:  cbz     x25, 4f
    ldr     w9, [x24, #SEC_CEILINGHEIGHT]
    ldr     w10, [x25, #SEC_CEILINGHEIGHT]
    cmp     w9, w10
    b.eq    .Lsh_ret1
4:  ldrw    w0, opentop
    ldr     w9, [x28, #V_SHOOTZ]
    sub     w0, w0, w9
    mov     w1, w23
    bl      FixedDiv
    ldr     w9, [x28, #V_AIMSLOPE]
    cmp     w0, w9
    b.lt    .Lsh_hitline
    b       .Lsh_ret1                       // 3. flies on
.Lsh_hitline:
    // 4. hit point 4 units closer
    mov     w0, #(4*FRACUNIT)
    bl      pm_HitPoint                     // w21 x, w22 y, w23 z
    ldr     x24, [x20, #LN_FRONTSECTOR]
    ldrh    w9, [x24, #SEC_CEILINGPIC]
    ldrw    w10, skyflatnum
    cmp     w9, w10
    b.ne    5f
    ldr     w11, [x24, #SEC_CEILINGHEIGHT]
    cmp     w23, w11
    b.gt    .Lsh_ret0
    ldr     x25, [x20, #LN_BACKSECTOR]
    cbz     x25, 5f
    ldrh    w9, [x25, #SEC_CEILINGPIC]
    cmp     w9, w10
    b.eq    .Lsh_ret0
5:  mov     w0, w21
    mov     w1, w22
    mov     w2, w23
    bl      P_SpawnPuff
    b       .Lsh_ret0
.Lsh_thing:
    ldr     x9, [x28, #V_SHOOTTHING]
    cmp     x20, x9
    b.eq    .Lsh_ret1
    ldr     w9, [x20, #MO_FLAGS]
    tst     w9, #MF_SHOOTABLE
    b.eq    .Lsh_ret1
    ldr     w0, [x28, #V_ATTACKRANGE]
    fmul    w23, w0, w19                    // dist
    ldr     w9, [x20, #MO_Z]
    ldr     w10, [x20, #MO_HEIGHT]
    add     w0, w9, w10
    ldr     w11, [x28, #V_SHOOTZ]
    sub     w0, w0, w11
    mov     w1, w23
    bl      FixedDiv
    ldr     w9, [x28, #V_AIMSLOPE]
    cmp     w0, w9
    b.lt    .Lsh_ret1
    ldr     w0, [x20, #MO_Z]
    ldr     w11, [x28, #V_SHOOTZ]
    sub     w0, w0, w11
    mov     w1, w23
    bl      FixedDiv
    ldr     w9, [x28, #V_AIMSLOPE]
    cmp     w0, w9
    b.gt    .Lsh_ret1
    // 1. hit point 10 units closer: puff or blood
    mov     w0, #(10*FRACUNIT)
    bl      pm_HitPoint
    mov     w0, w21
    mov     w1, w22
    mov     w2, w23
    ldr     w9, [x20, #MO_FLAGS]
    tst     w9, #MF_NO_BLOOD
    b.eq    6f
    bl      P_SpawnPuff
    b       7f
6:  ldr     w3, [x28, #V_LADAMAGE]
    bl      P_SpawnBlood
7:  ldr     w3, [x28, #V_LADAMAGE]          // 2. damage
    cbz     w3, .Lsh_ret0
    mov     x0, x20
    ldr     x1, [x28, #V_SHOOTTHING]
    mov     x2, x1
    bl      P_DamageMobj
.Lsh_ret0:
    mov     w0, #0
    fexit
.Lsh_ret1:
    mov     w0, #1
    fexit

// pm_HitPoint(w0 back-off) with w19 = crossing fraction, x28 = pm_vars
// -> w21 x, w22 y, w23 z   (05 §9 "Hit point").  Clobbers w24.
    .balign 4
pm_HitPoint:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    ldr     w1, [x28, #V_ATTACKRANGE]
    bl      FixedDiv
    sub     w24, w19, w0                    // fraction
    adrl    x9, trace
    ldr     w10, [x9, #0]
    ldr     w11, [x9, #8]
    fmul    w11, w11, w24
    add     w21, w10, w11
    ldr     w10, [x9, #4]
    ldr     w11, [x9, #12]
    fmul    w11, w11, w24
    add     w22, w10, w11
    ldr     w10, [x28, #V_ATTACKRANGE]
    fmul    w10, w24, w10
    ldr     w11, [x28, #V_AIMSLOPE]
    fmul    w10, w11, w10
    ldr     w11, [x28, #V_SHOOTZ]
    add     w23, w11, w10
    ldp     x29, x30, [sp], #16
    ret

// ===================================================================== 05 §10 using
// P_UseLines(x0 player)
func P_UseLines
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    ldr     x9, [x0, #PL_MO]
    adrl    x15, pm_vars
    str     x9, [x15, #V_USETHING]
    ldr     w10, [x9, #MO_ANGLE]
    lsr     w10, w10, #ANGLETOFINESHIFT
    ldr     w0, [x9, #MO_X]
    ldr     w1, [x9, #MO_Y]
    adrl    x11, finecosine
    ldr     w11, [x11, w10, uxtw #2]
    add     w2, w0, w11, lsl #6             // (USERANGE >> FRACBITS) * cosine
    adrl    x11, finesine
    ldr     w11, [x11, w10, uxtw #2]
    add     w3, w1, w11, lsl #6
    mov     w4, #1
    adrl    x5, pm_PTR_UseTraverse
    bl      P_PathTraverse
    ldp     x29, x30, [sp], #16
    ret

// pm_PTR_UseTraverse(x0 intercept) -> w0
    .balign 4
pm_PTR_UseTraverse:
    fenter2
    ldr     x19, [x0, #8]
    adrl    x20, pm_vars
    ldrsh   w9, [x19, #LN_SPECIAL]
    cbnz    w9, 1f
    mov     x0, x19
    bl      P_LineOpening
    ldrw    w9, openrange
    cmp     w9, #0
    b.gt    2f
    ldr     x0, [x20, #V_USETHING]
    mov     w1, #sfx_noway
    bl      S_StartSound
    mov     w0, #0
    fexit2
2:  mov     w0, #1
    fexit2
1:  ldr     x9, [x20, #V_USETHING]
    ldr     w0, [x9, #MO_X]
    ldr     w1, [x9, #MO_Y]
    mov     x2, x19
    bl      P_PointOnLineSide
    cmp     w0, #1
    cset    w2, eq
    ldr     x0, [x20, #V_USETHING]
    mov     x1, x19
    bl      P_UseSpecialLine
    mov     w0, #0
    fexit2

// ===================================================================== 05 §11 blasts
// P_RadiusAttack(x0 spot, x1 source, w2 damage)
func P_RadiusAttack
    fenter
    adrl    x28, pm_vars
    str     x0, [x28, #V_BOMBSPOT]
    str     x1, [x28, #V_BOMBSOURCE]
    str     w2, [x28, #V_BOMBDAMAGE]
    lsl     w9, w2, #FRACBITS               // no margin for the victims' size (13.2 #6)
    ldrw    w10, bmaporgx
    ldrw    w11, bmaporgy
    ldr     w12, [x0, #MO_X]
    ldr     w13, [x0, #MO_Y]
    sub     w14, w12, w9
    sub     w14, w14, w10
    asr     w19, w14, #MAPBLOCKSHIFT        // xl
    add     w14, w12, w9
    sub     w14, w14, w10
    asr     w20, w14, #MAPBLOCKSHIFT        // xh
    sub     w14, w13, w9
    sub     w14, w14, w11
    asr     w21, w14, #MAPBLOCKSHIFT        // yl
    add     w14, w13, w9
    sub     w14, w14, w11
    asr     w22, w14, #MAPBLOCKSHIFT        // yh
    mov     w24, w21                        // rows outer
1:  cmp     w24, w22
    b.gt    4f
    mov     w23, w19
2:  cmp     w23, w20
    b.gt    3f
    mov     w0, w23
    mov     w1, w24
    adrl    x2, pm_PIT_RadiusAttack
    bl      P_BlockThingsIterator
    add     w23, w23, #1
    b       2b
3:  add     w24, w24, #1
    b       1b
4:  fexit

// pm_PIT_RadiusAttack(x0 thing) -> w0 (always 1)
    .balign 4
pm_PIT_RadiusAttack:
    fenter2
    mov     x19, x0
    adrl    x20, pm_vars
    ldr     w9, [x19, #MO_FLAGS]
    tst     w9, #MF_SHOOTABLE
    b.eq    1f
    ldr     w9, [x19, #MO_TYPE]
    cmp     w9, #MT_CYBERDEMON
    b.eq    1f
    cmp     w9, #MT_SPIDER_MASTERMIND
    b.eq    1f
    ldr     x10, [x20, #V_BOMBSPOT]
    ldr     w11, [x19, #MO_X]
    ldr     w12, [x10, #MO_X]
    sub     w11, w11, w12
    cmp     w11, #0
    cneg    w11, w11, lt
    ldr     w12, [x19, #MO_Y]
    ldr     w13, [x10, #MO_Y]
    sub     w12, w12, w13
    cmp     w12, #0
    cneg    w12, w12, lt
    cmp     w11, w12
    csel    w11, w11, w12, gt
    ldr     w12, [x19, #MO_RADIUS]
    sub     w11, w11, w12
    asr     w11, w11, #FRACBITS
    cmp     w11, #0
    csel    w21, wzr, w11, lt               // blast distance
    ldr     w22, [x20, #V_BOMBDAMAGE]
    cmp     w21, w22
    b.ge    1f
    mov     x0, x19
    mov     x1, x10
    bl      P_CheckSight
    cbz     w0, 1f
    mov     x0, x19
    ldr     x1, [x20, #V_BOMBSPOT]
    ldr     x2, [x20, #V_BOMBSOURCE]
    sub     w3, w22, w21
    bl      P_DamageMobj
1:  mov     w0, #1
    fexit2

// ===================================================================== 05 §12 floors and ceilings that move
// P_ChangeSector(x0 sector, w1 crunch) -> w0 (1 = something doesn't fit)
func P_ChangeSector
    fenter
    adrl    x28, pm_vars
    str     wzr, [x28, #V_NOFIT]
    str     w1, [x28, #V_CRUSHCHANGE]
    ldr     w19, [x0, #SEC_BLOCKBOX + BOXLEFT*4]
    ldr     w20, [x0, #SEC_BLOCKBOX + BOXRIGHT*4]
    ldr     w21, [x0, #SEC_BLOCKBOX + BOXBOTTOM*4]
    ldr     w22, [x0, #SEC_BLOCKBOX + BOXTOP*4]
    mov     w23, w19                        // columns outer
1:  cmp     w23, w20
    b.gt    4f
    mov     w24, w21
2:  cmp     w24, w22
    b.gt    3f
    mov     w0, w23
    mov     w1, w24
    adrl    x2, pm_PIT_ChangeSector
    bl      P_BlockThingsIterator
    add     w24, w24, #1
    b       2b
3:  add     w23, w23, #1
    b       1b
4:  ldr     w9, [x28, #V_NOFIT]             // a value left by §14.1 isn't "true"
    cmp     w9, #1
    cset    w0, eq
    fexit

// pm_PIT_ChangeSector(x0 thing) -> w0 (always 1)
    .balign 4
pm_PIT_ChangeSector:
    fenter
    mov     x19, x0
    adrl    x28, pm_vars
    // 1. height clip
    ldr     w9, [x19, #MO_Z]
    ldr     w10, [x19, #MO_FLOORZ]
    cmp     w9, w10
    cset    w20, eq                         // stood on the floor
    ldr     w1, [x19, #MO_X]
    ldr     w2, [x19, #MO_Y]
    bl      P_CheckPosition
    ldr     w9, [x28, #V_TMFLOORZ]
    ldr     w10, [x28, #V_TMCEILINGZ]
    str     w9, [x19, #MO_FLOORZ]
    str     w10, [x19, #MO_CEILINGZ]
    ldr     w11, [x19, #MO_HEIGHT]
    cbz     w20, 1f                         // 2.
    str     w9, [x19, #MO_Z]
    b       2f
1:  ldr     w12, [x19, #MO_Z]
    add     w12, w12, w11
    cmp     w12, w10
    b.le    2f
    sub     w12, w10, w11
    str     w12, [x19, #MO_Z]
2:  sub     w12, w10, w9                    // 3. fits
    cmp     w12, w11
    b.ge    .Lcs_ret
    ldr     w9, [x19, #MO_HEALTH]           // 4. squashed
    cmp     w9, #0
    b.gt    3f
    mov     x0, x19
    mov     w1, #S_CRUSHED_REMAINS
    bl      P_SetMobjState
    ldrw    w9, gameversion
    cmp     w9, #GV_1_2_LOCAL
    b.eq    5f
    ldr     w9, [x19, #MO_FLAGS]
    and     w9, w9, #~MF_SOLID
    str     w9, [x19, #MO_FLAGS]
5:  str     wzr, [x19, #MO_HEIGHT]
    str     wzr, [x19, #MO_RADIUS]
    b       .Lcs_ret
3:  ldr     w9, [x19, #MO_FLAGS]
    tst     w9, #MF_DROPPED                 // 5.
    b.eq    4f
    mov     x0, x19
    bl      P_RemoveMobj
    b       .Lcs_ret
4:  tst     w9, #MF_SHOOTABLE               // 6.
    b.eq    .Lcs_ret
    mov     w9, #1                          // 7. doesn't fit
    str     w9, [x28, #V_NOFIT]
    ldr     w9, [x28, #V_CRUSHCHANGE]
    cbz     w9, .Lcs_ret
    ldrw    w9, leveltime
    tst     w9, #3
    b.ne    .Lcs_ret
    mov     x0, x19
    mov     x1, #0
    mov     x2, #0
    mov     w3, #10
    bl      P_DamageMobj
    ldr     w0, [x19, #MO_X]
    ldr     w1, [x19, #MO_Y]
    ldr     w2, [x19, #MO_Z]
    ldr     w9, [x19, #MO_HEIGHT]
    add     w9, w9, w9, lsr #31             // half, toward zero
    add     w2, w2, w9, asr #1
    mov     w3, #MT_BLOOD
    bl      P_SpawnMobj
    mov     x20, x0
    bl      P_Random
    mov     w21, w0
    bl      P_Random
    sub     w9, w21, w0
    lsl     w9, w9, #12
    str     w9, [x20, #MO_MOMX]
    bl      P_Random
    mov     w21, w0
    bl      P_Random
    sub     w9, w21, w0
    lsl     w9, w9, #12
    str     w9, [x20, #MO_MOMY]
.Lcs_ret:
    mov     w0, #1
    fexit
