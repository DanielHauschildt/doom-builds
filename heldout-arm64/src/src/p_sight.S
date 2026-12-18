// p_sight.S - sight (agent B1, "Play 1").  Chapter 05 §13, chapter 03 §2.9.
.include "doom.inc"

// Register use while a sight check runs (set by P_CheckSight, kept by the helpers):
//   w19 sight line x, w20 y, w21 dx, w22 dy, w23 seen x, w24 seen y,
//   w25 eye height, w26 window top, w27 window bottom, x28 nodes
// The helpers below don't save x19..x28; they change only w26/w27.

// =====================================================================================
// P_CheckSight(x0 viewer, x1 seen) -> w0
// =====================================================================================
func P_CheckSight
    fenter
    // §13.1 table of hidden sectors
    ldr     x2, [x0, #MO_SUBSECTOR]
    ldr     x2, [x2, #SS_SECTOR]
    ldr     x3, [x1, #MO_SUBSECTOR]
    ldr     x3, [x3, #SS_SECTOR]
    adrp    x4, sectors
    ldr     x4, [x4, :lo12:sectors]
    sub     x2, x2, x4
    sub     x3, x3, x4
    mov     x5, #SECTOR_SIZE
    udiv    x2, x2, x5                  // viewer's sector number
    udiv    x3, x3, x5                  // seen object's sector number
    adrp    x4, numsectors
    ldr     w4, [x4, :lo12:numsectors]
    madd    w2, w2, w4, w3              // bit number
    asr     w3, w2, #3
    and     w2, w2, #7
    adrp    x4, rejectmatrix
    ldr     x4, [x4, :lo12:rejectmatrix]
    ldrb    w3, [x4, w3, sxtw]
    lsr     w3, w3, w2
    tbnz    w3, #0, .Lcs_no
    // §13.2
    adrp    x4, validcount
    ldr     w5, [x4, :lo12:validcount]
    add     w5, w5, #1
    str     w5, [x4, :lo12:validcount]
    ldr     w4, [x0, #MO_Z]
    ldr     w5, [x0, #MO_HEIGHT]
    add     w25, w4, w5
    sub     w25, w25, w5, asr #2        // eye height
    ldr     w4, [x1, #MO_Z]
    ldr     w5, [x1, #MO_HEIGHT]
    add     w26, w4, w5
    sub     w26, w26, w25               // window top
    sub     w27, w4, w25                // window bottom
    ldp     w19, w20, [x0, #MO_X]
    ldp     w23, w24, [x1, #MO_X]
    sub     w21, w23, w19
    sub     w22, w24, w20
    adrp    x28, nodes
    ldr     x28, [x28, :lo12:nodes]
    adrp    x4, numnodes
    ldr     w0, [x4, :lo12:numnodes]
    sub     w0, w0, #1
    bl      .Lcross_node
    fexit
.Lcs_no:
    mov     w0, #0
    fexit

// -------------------------------------------------------------------------------------
// §13.3 sight side test.  (w0 x, w1 y) against line (w9 x, w10 y, w11 dx, w12 dy)
// -> w0: 0 front, 1 back, 2 on the line.  Clobbers w0, w1, w13, w14 only.
// -------------------------------------------------------------------------------------
.text
.balign 4
.Ldivside:
    cbnz    w11, 1f
    // vertical (also a line of length 0)
    cmp     w0, w9
    b.eq    .Lds_on
    b.gt    2f
    cmp     w12, #0
    cset    w0, gt
    ret
2:  cmp     w12, #0
    cset    w0, lt
    ret
1:  cbnz    w12, 3f
    // horizontal: "on" if the point's x equals the line's y (original mistake)
    cmp     w0, w10
    b.eq    .Lds_on
    cmp     w1, w10
    b.gt    4f
    cmp     w11, #0
    cset    w0, lt
    ret
4:  cmp     w11, #0
    cset    w0, gt
    ret
3:  sub     w0, w0, w9
    asr     w0, w0, #16
    sub     w1, w1, w10
    asr     w1, w1, #16
    asr     w13, w12, #16
    mul     w13, w13, w0                // A
    asr     w14, w11, #16
    mul     w14, w1, w14                // B
    cmp     w14, w13
    b.lt    5f
    b.eq    .Lds_on
    mov     w0, #1
    ret
5:  mov     w0, #0
    ret
.Lds_on:
    mov     w0, #2
    ret

// -------------------------------------------------------------------------------------
// Visit the tree.  w0 = node number (or subsector with flag) -> w0
// -------------------------------------------------------------------------------------
.balign 4
.Lcross_node:
    tst     w0, #NF_SUBSECTOR
    b.eq    1f
    cmn     w0, #1
    and     w0, w0, #0x7fff
    csel    w0, wzr, w0, eq             // no dividing lines: subsector 0
    b       .Lcross_subsector
1:  stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    mov     w9, #NODE_SIZE
    umaddl  x2, w0, w9, x28             // node
    str     x2, [sp, #16]
    ldp     w9, w10, [x2]
    ldp     w11, w12, [x2, #8]
    mov     w0, w19
    mov     w1, w20
    bl      .Ldivside
    cmp     w0, #2
    csel    w0, wzr, w0, eq             // on the line counts as front
    str     w0, [sp, #24]
    ldr     x2, [sp, #16]
    add     x2, x2, #ND_CHILDREN
    ldr     w0, [x2, w0, uxtw #2]
    bl      .Lcross_node
    cbz     w0, 9f
    ldr     x2, [sp, #16]
    ldp     w9, w10, [x2]
    ldp     w11, w12, [x2, #8]
    mov     w0, w23
    mov     w1, w24
    bl      .Ldivside
    ldr     w1, [sp, #24]
    cmp     w0, w1
    b.eq    8f                          // same side: other branch left out
    eor     w1, w1, #1
    ldr     x2, [sp, #16]
    add     x2, x2, #ND_CHILDREN
    ldr     w0, [x2, w1, uxtw #2]
    ldp     x29, x30, [sp], #32
    b       .Lcross_node
8:  mov     w0, #1
9:  ldp     x29, x30, [sp], #32
    ret

// -------------------------------------------------------------------------------------
// The lines of one subsector.  w0 = subsector number -> w0
// Frame: [16] seg ptr, [24] count, [28] validcount, [32] line, [40] fraction,
//        [44] openbottom, [48] opentop, [52] floors differ, [56] ceilings differ
// -------------------------------------------------------------------------------------
.balign 4
.Lcross_subsector:
    stp     x29, x30, [sp, #-64]!
    mov     x29, sp
    adrp    x2, subsectors
    ldr     x2, [x2, :lo12:subsectors]
    add     x2, x2, w0, uxtw #4
    ldr     w5, [x2, #SS_NUMLINES]
    ldr     w3, [x2, #SS_FIRSTLINE]
    adrp    x4, segs
    ldr     x4, [x4, :lo12:segs]
    mov     w6, #SEG_SIZE
    umaddl  x4, w3, w6, x4
    adrp    x7, validcount
    ldr     w7, [x7, :lo12:validcount]
    cbz     w5, .Lcss_true
.Lcss_loop:
    ldr     x6, [x4, #SG_LINEDEF]
    ldr     w2, [x6, #LN_VALIDCOUNT]
    cmp     w2, w7
    b.eq    .Lcss_next                  // each line counts once
    str     w7, [x6, #LN_VALIDCOUNT]
    // 1. both points of the line on the same side of the sight line?
    mov     w9, w19
    mov     w10, w20
    mov     w11, w21
    mov     w12, w22
    ldr     x8, [x6, #LN_V1]
    ldp     w0, w1, [x8]
    bl      .Ldivside
    mov     w3, w0
    ldr     x8, [x6, #LN_V2]
    ldp     w0, w1, [x8]
    bl      .Ldivside
    cmp     w0, w3
    b.eq    .Lcss_next
    //    viewer and seen object on the same side of the line?
    ldr     x8, [x6, #LN_V1]
    ldp     w9, w10, [x8]
    ldr     x8, [x6, #LN_V2]
    ldp     w11, w12, [x8]
    sub     w11, w11, w9
    sub     w12, w12, w10
    mov     w0, w19
    mov     w1, w20
    bl      .Ldivside
    mov     w3, w0
    mov     w0, w23
    mov     w1, w24
    bl      .Ldivside
    cmp     w0, w3
    b.eq    .Lcss_next
    // 2. no back side, or not two-sided: blocks
    ldr     w0, [x6, #LN_SIDENUM1]
    cmn     w0, #1
    b.eq    .Lcss_false
    ldrh    w0, [x6, #LN_FLAGS]
    tst     w0, #ML_TWOSIDED
    b.eq    .Lcss_false
    // 3. same floor and ceiling: doesn't matter
    ldr     x13, [x6, #LN_FRONTSECTOR]
    ldr     x14, [x6, #LN_BACKSECTOR]
    ldr     w0, [x13, #SEC_FLOORHEIGHT]
    ldr     w1, [x14, #SEC_FLOORHEIGHT]
    ldr     w2, [x13, #SEC_CEILINGHEIGHT]
    ldr     w3, [x14, #SEC_CEILINGHEIGHT]
    cmp     w0, w1
    cset    w15, ne
    str     w15, [sp, #52]
    cmp     w2, w3
    cset    w15, ne
    str     w15, [sp, #56]
    cmp     w0, w1
    ccmp    w2, w3, #0, eq
    b.eq    .Lcss_next
    // 4. closed opening blocks
    cmp     w2, w3
    csel    w2, w2, w3, lt              // lower ceiling
    cmp     w0, w1
    csel    w0, w0, w1, gt              // higher floor
    cmp     w0, w2
    b.ge    .Lcss_false
    str     w0, [sp, #44]
    str     w2, [sp, #48]
    // 5. crossing fraction along the sight line (§1.4); line in w9..w12
    asr     w13, w12, #8
    smull   x13, w13, w21
    asr     x13, x13, #16
    asr     w14, w11, #8
    smull   x14, w14, w22
    asr     x14, x14, #16
    subs    w1, w13, w14                // den
    mov     w0, #0
    b.eq    1f
    sub     w13, w9, w19
    asr     w13, w13, #8
    smull   x13, w13, w12
    asr     x13, x13, #16
    sub     w14, w20, w10
    asr     w14, w14, #8
    smull   x14, w14, w11
    asr     x14, x14, #16
    add     w0, w13, w14                // num
    str     x4, [sp, #16]
    stp     w5, w7, [sp, #24]
    bl      FixedDiv
    ldr     x4, [sp, #16]
    ldp     w5, w7, [sp, #24]
1:  str     w0, [sp, #40]
    str     x4, [sp, #16]
    stp     w5, w7, [sp, #24]
    ldr     w2, [sp, #52]
    cbz     w2, 2f
    ldr     w0, [sp, #44]
    sub     w0, w0, w25
    ldr     w1, [sp, #40]
    bl      FixedDiv
    cmp     w0, w27
    csel    w27, w0, w27, gt
2:  ldr     w2, [sp, #56]
    cbz     w2, 3f
    ldr     w0, [sp, #48]
    sub     w0, w0, w25
    ldr     w1, [sp, #40]
    bl      FixedDiv
    cmp     w0, w26
    csel    w26, w0, w26, lt
3:  ldr     x4, [sp, #16]
    ldp     w5, w7, [sp, #24]
    cmp     w26, w27
    b.le    .Lcss_false
.Lcss_next:
    add     x4, x4, #SEG_SIZE
    subs    w5, w5, #1
    b.ne    .Lcss_loop
.Lcss_true:
    mov     w0, #1
    ldp     x29, x30, [sp], #64
    ret
.Lcss_false:
    mov     w0, #0
    ldp     x29, x30, [sp], #64
    ret
