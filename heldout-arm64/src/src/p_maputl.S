// p_maputl.S - map utilities (agent B1, "Play 1")
// Chapter 05 §1 (sides of lines, subsector of a point, crossing fraction, openings),
// §2 (cells and object lists), §7 (traces), §14.2 (more than 130 crossings).
.include "doom.inc"

.equ MAXINTERCEPTS_STORE, 4096     // storage (all crossings are kept, §14.2); far beyond any real map
.equ ICPT_SIZE, 16                 // {w frac, w isaline, x thing/line}

// =====================================================================================
// §1.1 Side of a line.  P_PointOnLineSide(w0 x, w1 y, x2 line) -> w0 (0 front, 1 back)
// Clobbers x0..x9 only.
// =====================================================================================
func P_PointOnLineSide
    ldr     x3, [x2, #LN_V1]
    ldp     w4, w5, [x3]                // line x, y
    ldp     w6, w7, [x2, #LN_DX]        // dx, dy
    cbnz    w6, 1f
    // vertical
    cmp     w0, w4
    b.gt    2f
    cmp     w7, #0
    cset    w0, gt
    ret
2:  cmp     w7, #0
    cset    w0, lt
    ret
1:  cbnz    w7, 3f
    // horizontal
    cmp     w1, w5
    b.gt    4f
    cmp     w6, #0
    cset    w0, lt
    ret
4:  cmp     w6, #0
    cset    w0, gt
    ret
3:  // diagonal: A = (dy whole) (x) xoff ; B = yoff (x) (dx whole); front if B < A
    sub     w0, w0, w4
    sub     w1, w1, w5
    asr     w7, w7, #16
    smull   x8, w7, w0
    asr     x8, x8, #16
    asr     w6, w6, #16
    smull   x9, w1, w6
    asr     x9, x9, #16
    cmp     w9, w8
    cset    w0, ge
    ret

// =====================================================================================
// §1.2 Side of a trace.  P_PointOnDivlineSide(w0 x, w1 y, x2 divline) -> w0
// Clobbers x0..x9 only.
// =====================================================================================
func P_PointOnDivlineSide
    ldp     w4, w5, [x2]                // x, y
    ldp     w6, w7, [x2, #8]            // dx, dy
    cbnz    w6, 1f
    cmp     w0, w4
    b.gt    2f
    cmp     w7, #0
    cset    w0, gt
    ret
2:  cmp     w7, #0
    cset    w0, lt
    ret
1:  cbnz    w7, 3f
    cmp     w1, w5
    b.gt    4f
    cmp     w6, #0
    cset    w0, lt
    ret
4:  cmp     w6, #0
    cset    w0, gt
    ret
3:  sub     w0, w0, w4                  // xoff
    sub     w1, w1, w5                  // yoff
    // odd count of negative numbers -> decided by signs
    eor     w8, w7, w6
    eor     w8, w8, w0
    eor     w8, w8, w1
    tbz     w8, #31, 5f
    eor     w8, w7, w0                  // back if exactly one of dy, xoff negative
    lsr     w0, w8, #31
    ret
5:  asr     w7, w7, #8
    asr     w0, w0, #8
    smull   x8, w7, w0
    asr     x8, x8, #16                 // A
    asr     w1, w1, #8
    asr     w6, w6, #8
    smull   x9, w1, w6
    asr     x9, x9, #16                 // B
    cmp     w9, w8
    cset    w0, ge
    ret

// =====================================================================================
// P_BoxOnLineSide(x0 box, x1 line) -> w0 (0, 1, or -1 if the box crosses)
// =====================================================================================
func P_BoxOnLineSide
    stp     x29, x30, [sp, #-48]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    str     x21, [sp, #32]
    mov     x19, x0
    mov     x20, x1
    ldr     w2, [x1, #LN_SLOPETYPE]
    ldr     x3, [x1, #LN_V1]
    cmp     w2, #ST_HORIZONTAL
    b.ne    1f
    ldr     w4, [x3, #VX_Y]
    ldr     w5, [x0, #BOXTOP*4]
    cmp     w5, w4
    cset    w21, gt
    ldr     w5, [x0, #BOXBOTTOM*4]
    cmp     w5, w4
    cset    w0, gt
    ldr     w6, [x1, #LN_DX]
    tbz     w6, #31, .Lbox_done
    eor     w21, w21, #1
    eor     w0, w0, #1
    b       .Lbox_done
1:  cmp     w2, #ST_VERTICAL
    b.ne    2f
    ldr     w4, [x3, #VX_X]
    ldr     w5, [x0, #BOXRIGHT*4]
    cmp     w5, w4
    cset    w21, lt
    ldr     w5, [x0, #BOXLEFT*4]
    cmp     w5, w4
    cset    w0, lt
    ldr     w6, [x1, #LN_DY]
    tbz     w6, #31, .Lbox_done
    eor     w21, w21, #1
    eor     w0, w0, #1
    b       .Lbox_done
2:  cmp     w2, #ST_POSITIVE
    b.ne    3f
    ldr     w0, [x19, #BOXLEFT*4]
    ldr     w1, [x19, #BOXTOP*4]
    mov     x2, x20
    bl      P_PointOnLineSide
    mov     w21, w0
    ldr     w0, [x19, #BOXRIGHT*4]
    ldr     w1, [x19, #BOXBOTTOM*4]
    mov     x2, x20
    bl      P_PointOnLineSide
    b       .Lbox_done
3:  ldr     w0, [x19, #BOXRIGHT*4]
    ldr     w1, [x19, #BOXTOP*4]
    mov     x2, x20
    bl      P_PointOnLineSide
    mov     w21, w0
    ldr     w0, [x19, #BOXLEFT*4]
    ldr     w1, [x19, #BOXBOTTOM*4]
    mov     x2, x20
    bl      P_PointOnLineSide
.Lbox_done:
    cmp     w0, w21
    mov     w1, #-1
    csel    w0, w21, w1, eq
    ldp     x19, x20, [sp, #16]
    ldr     x21, [sp, #32]
    ldp     x29, x30, [sp], #48
    ret

// =====================================================================================
// §1.3 Subsector of a point.  R_PointInSubsector(w0 x, w1 y) -> x0 subsector*
// Clobbers x0..x13.
// =====================================================================================
func R_PointInSubsector
    adrp    x3, numnodes
    ldr     w2, [x3, :lo12:numnodes]
    adrp    x3, nodes
    ldr     x3, [x3, :lo12:nodes]
    cbz     w2, .Lpis_zero
    sub     w2, w2, #1
    mov     w13, #NODE_SIZE
.Lpis_loop:
    umaddl  x8, w2, w13, x3             // node
    ldp     w4, w5, [x8]                // x, y
    ldp     w6, w7, [x8, #8]            // dx, dy
    cbnz    w6, 1f
    cmp     w0, w4
    b.gt    2f
    cmp     w7, #0
    cset    w9, gt
    b       .Lpis_side
2:  cmp     w7, #0
    cset    w9, lt
    b       .Lpis_side
1:  cbnz    w7, 3f
    cmp     w1, w5
    b.gt    4f
    cmp     w6, #0
    cset    w9, lt
    b       .Lpis_side
4:  cmp     w6, #0
    cset    w9, gt
    b       .Lpis_side
3:  sub     w10, w0, w4                 // xoff
    sub     w11, w1, w5                 // yoff
    eor     w12, w7, w6
    eor     w12, w12, w10
    eor     w12, w12, w11
    tbz     w12, #31, 5f
    eor     w12, w7, w10
    lsr     w9, w12, #31
    b       .Lpis_side
5:  asr     w12, w7, #16                // products of §1.1
    smull   x12, w12, w10
    asr     x12, x12, #16
    asr     w9, w6, #16
    smull   x9, w11, w9
    asr     x9, x9, #16
    cmp     w9, w12
    cset    w9, ge
.Lpis_side:
    add     x8, x8, #ND_CHILDREN
    ldr     w2, [x8, w9, uxtw #2]
    tbz     w2, #15, .Lpis_loop
    and     w2, w2, #0x7fff
    adrp    x3, subsectors
    ldr     x0, [x3, :lo12:subsectors]
    add     x0, x0, x2, lsl #4          // SUBSECTOR_SIZE = 16
    ret
.Lpis_zero:
    adrp    x3, subsectors
    ldr     x0, [x3, :lo12:subsectors]
    ret

// =====================================================================================
// P_MakeDivline(x0 line, x1 divline)
// =====================================================================================
func P_MakeDivline
    ldr     x2, [x0, #LN_V1]
    ldp     w3, w4, [x2]
    ldp     w5, w6, [x0, #LN_DX]
    stp     w3, w4, [x1]
    stp     w5, w6, [x1, #8]
    ret

// =====================================================================================
// §1.4 Crossing fraction.  P_InterceptVector(x0 v2 = trace, x1 v1 = other line) -> w0
// =====================================================================================
func P_InterceptVector
    ldp     w2, w3, [x1]                // u, v
    ldp     w4, w5, [x1, #8]            // r, s
    ldp     w6, w7, [x0]                // x, y
    ldp     w8, w9, [x0, #8]            // p, q
    asr     w10, w5, #8
    smull   x10, w10, w8
    asr     x10, x10, #16
    asr     w11, w4, #8
    smull   x11, w11, w9
    asr     x11, x11, #16
    subs    w1, w10, w11                // den
    b.eq    1f
    sub     w10, w2, w6
    asr     w10, w10, #8
    smull   x10, w10, w5
    asr     x10, x10, #16
    sub     w11, w7, w3
    asr     w11, w11, #8
    smull   x11, w11, w4
    asr     x11, x11, #16
    add     w0, w10, w11                // num
    b       FixedDiv
1:  mov     w0, #0
    ret

// =====================================================================================
// §1.5 Opening of a line.  P_LineOpening(x0 line)
// =====================================================================================
func P_LineOpening
    ldr     w1, [x0, #LN_SIDENUM1]
    cmn     w1, #1
    b.ne    1f
    adrp    x2, openrange
    str     wzr, [x2, :lo12:openrange]
    ret
1:  ldr     x2, [x0, #LN_FRONTSECTOR]
    ldr     x3, [x0, #LN_BACKSECTOR]
    ldr     w4, [x2, #SEC_CEILINGHEIGHT]
    ldr     w5, [x3, #SEC_CEILINGHEIGHT]
    cmp     w4, w5
    csel    w4, w4, w5, lt              // opentop
    ldr     w6, [x2, #SEC_FLOORHEIGHT]
    ldr     w7, [x3, #SEC_FLOORHEIGHT]
    cmp     w6, w7
    csel    w8, w6, w7, gt              // openbottom = front if front > back
    csel    w9, w7, w6, gt              // lowfloor
    adrp    x2, opentop
    str     w4, [x2, :lo12:opentop]
    adrp    x2, openbottom
    str     w8, [x2, :lo12:openbottom]
    adrp    x2, lowfloor
    str     w9, [x2, :lo12:lowfloor]
    sub     w4, w4, w8
    adrp    x2, openrange
    str     w4, [x2, :lo12:openrange]
    ret

// =====================================================================================
// §2 Cells: index of cell (w0 col, w1 row) -> x0 index, or flags "lo" fail.
// Returns with C clear (b.hs taken = outside) ; local helper, clobbers x0..x3.
//   out: x0 = index, condition: b.hs -> outside grid (or outside the allocated cells)
// =====================================================================================
.text
.balign 4
.Lcell_index:
    adrp    x2, bmapwidth
    ldr     w2, [x2, :lo12:bmapwidth]
    adrp    x3, bmapheight
    ldr     w3, [x3, :lo12:bmapheight]
    tbnz    w0, #31, 9f
    tbnz    w1, #31, 9f
    cmp     w0, w2
    b.ge    9f
    cmp     w1, w3
    b.ge    9f
    madd    w0, w1, w2, w0              // row * columns + column
    adrp    x2, p1_blockcells
    ldr     w2, [x2, :lo12:p1_blockcells]
    cmp     w0, w2                      // guard: only cells that exist in memory (after §14.2 changes)
    ret                                 // b.lo = inside
9:  cmp     wzr, wzr                    // set C (hs) -> outside
    ret

// =====================================================================================
// §2 Linking.  P_UnsetThingPosition(x0 mo)
// =====================================================================================
func P_UnsetThingPosition
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    str     x19, [sp, #16]
    mov     x19, x0
    ldr     w4, [x19, #MO_FLAGS]
    tst     w4, #MF_NOT_IN_SECTOR_LIST
    b.ne    1f
    ldr     x5, [x19, #MO_SNEXT]
    ldr     x6, [x19, #MO_SPREV]
    cbz     x5, 2f
    str     x6, [x5, #MO_SPREV]
2:  cbz     x6, 3f
    str     x5, [x6, #MO_SNEXT]
    b       1f
3:  ldr     x7, [x19, #MO_SUBSECTOR]
    ldr     x7, [x7, #SS_SECTOR]
    str     x5, [x7, #SEC_THINGLIST]
1:  tst     w4, #MF_NOT_IN_BLOCKMAP
    b.ne    9f
    ldr     x5, [x19, #MO_BNEXT]
    ldr     x6, [x19, #MO_BPREV]
    cbz     x5, 4f
    str     x6, [x5, #MO_BPREV]
4:  cbz     x6, 5f
    str     x5, [x6, #MO_BNEXT]
    b       9f
5:  // first in its list: the cell of the current position gets the next one (§14.2)
    ldp     w0, w1, [x19, #MO_X]
    adrp    x2, bmaporgx
    ldr     w2, [x2, :lo12:bmaporgx]
    adrp    x3, bmaporgy
    ldr     w3, [x3, :lo12:bmaporgy]
    sub     w0, w0, w2
    asr     w0, w0, #MAPBLOCKSHIFT
    sub     w1, w1, w3
    asr     w1, w1, #MAPBLOCKSHIFT
    bl      .Lcell_index
    b.hs    9f
    adrp    x2, blocklinks
    ldr     x2, [x2, :lo12:blocklinks]
    ldr     x5, [x19, #MO_BNEXT]
    str     x5, [x2, w0, uxtw #3]
9:  ldr     x19, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret

// P_SetThingPosition(x0 mo)
func P_SetThingPosition
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    str     x19, [sp, #16]
    mov     x19, x0
    ldp     w0, w1, [x19, #MO_X]
    bl      R_PointInSubsector
    str     x0, [x19, #MO_SUBSECTOR]
    ldr     w4, [x19, #MO_FLAGS]
    tst     w4, #MF_NOT_IN_SECTOR_LIST
    b.ne    1f
    ldr     x5, [x0, #SS_SECTOR]
    ldr     x6, [x5, #SEC_THINGLIST]
    str     xzr, [x19, #MO_SPREV]
    str     x6, [x19, #MO_SNEXT]
    cbz     x6, 2f
    str     x19, [x6, #MO_SPREV]
2:  str     x19, [x5, #SEC_THINGLIST]
1:  tst     w4, #MF_NOT_IN_BLOCKMAP
    b.ne    9f
    ldp     w0, w1, [x19, #MO_X]
    adrp    x2, bmaporgx
    ldr     w2, [x2, :lo12:bmaporgx]
    adrp    x3, bmaporgy
    ldr     w3, [x3, :lo12:bmaporgy]
    sub     w0, w0, w2
    asr     w0, w0, #MAPBLOCKSHIFT
    sub     w1, w1, w3
    asr     w1, w1, #MAPBLOCKSHIFT
    bl      .Lcell_index
    b.hs    3f
    adrp    x2, blocklinks
    ldr     x2, [x2, :lo12:blocklinks]
    add     x2, x2, w0, uxtw #3
    ldr     x6, [x2]
    str     xzr, [x19, #MO_BPREV]
    str     x6, [x19, #MO_BNEXT]
    cbz     x6, 4f
    str     x19, [x6, #MO_BPREV]
4:  str     x19, [x2]
    b       9f
3:  str     xzr, [x19, #MO_BNEXT]       // outside the grid: in no cell
    str     xzr, [x19, #MO_BPREV]
9:  ldr     x19, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret

// =====================================================================================
// §2 Lines of a cell.  P_BlockLinesIterator(w0 col, w1 row, x2 func) -> w0
// =====================================================================================
func P_BlockLinesIterator
    stp     x29, x30, [sp, #-48]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    stp     x21, x22, [sp, #32]
    mov     x20, x2
    bl      .Lcell_index
    b.hs    .Lbli_true
    adrp    x2, blockmap
    ldr     x2, [x2, :lo12:blockmap]
    ldrsh   x3, [x2, w0, uxtw #1]       // offset of the cell's list (signed 16-bit)
    adrp    x2, blockmaplump
    ldr     x2, [x2, :lo12:blockmaplump]
    add     x19, x2, x3, lsl #1
    adrp    x21, lines
    ldr     x21, [x21, :lo12:lines]
    adrp    x22, validcount
    add     x22, x22, :lo12:validcount
.Lbli_loop:
    ldrsh   x3, [x19], #2
    cmn     x3, #1
    b.eq    .Lbli_true
    mov     x4, #LINE_SIZE
    madd    x0, x3, x4, x21
    ldr     w5, [x0, #LN_VALIDCOUNT]
    ldr     w6, [x22]
    cmp     w5, w6
    b.eq    .Lbli_loop                  // each line once per check
    str     w6, [x0, #LN_VALIDCOUNT]
    blr     x20
    cbnz    w0, .Lbli_loop
    b       .Lbli_ret
.Lbli_true:
    mov     w0, #1
.Lbli_ret:
    ldp     x19, x20, [sp, #16]
    ldp     x21, x22, [sp, #32]
    ldp     x29, x30, [sp], #48
    ret

// §2 Objects of a cell.  P_BlockThingsIterator(w0 col, w1 row, x2 func) -> w0
// The next object is read only after the current one was dealt with.
func P_BlockThingsIterator
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    mov     x20, x2
    bl      .Lcell_index
    b.hs    .Lbti_true
    adrp    x2, blocklinks
    ldr     x2, [x2, :lo12:blocklinks]
    ldr     x19, [x2, w0, uxtw #3]
.Lbti_loop:
    cbz     x19, .Lbti_true
    mov     x0, x19
    blr     x20
    cbz     w0, .Lbti_ret
    ldr     x19, [x19, #MO_BNEXT]
    b       .Lbti_loop
.Lbti_true:
    mov     w0, #1
.Lbti_ret:
    ldp     x19, x20, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret

// =====================================================================================
// §7 / §14.2  Adding a crossing.  x0 = thing or line, w1 = frac, w2 = kind (1 line, 0 object)
// =====================================================================================
.text
.balign 4
.Ladd_intercept:
    adrp    x3, .Lnumintercepts
    ldr     w4, [x3, :lo12:.Lnumintercepts]
    cmp     w4, #MAXINTERCEPTS_STORE
    b.hs    1f
    adrp    x5, .Lintercepts
    add     x5, x5, :lo12:.Lintercepts
    add     x5, x5, x4, lsl #4
    stp     w1, w2, [x5]
    str     x0, [x5, #8]
1:  add     w4, w4, #1                  // number of this crossing (1-based)
    str     w4, [x3, :lo12:.Lnumintercepts]
    cmp     w4, #131
    b.lo    9f
    // §14.2 overwrites
    cmp     w4, #131
    b.ne    2f
    adrp    x5, openbottom
    str     w2, [x5, :lo12:openbottom]
    ret
2:  cmp     w4, #143
    b.ne    3f
    adrp    x5, bulletslope
    str     w2, [x5, :lo12:bulletslope]
    ret
3:  adrp    x5, playerstarts
    add     x5, x5, :lo12:playerstarts
    cmp     w4, #145
    b.ne    4f
    str     w1, [x5, #4]                // p0 angle = low, type = high
    str     w2, [x5, #8]                // p0 options = kind, p1 x = 0
    ret
4:  cmp     w4, #146
    b.ne    5f
    str     w1, [x5, #16]               // p1 type = low, options = high
    str     w2, [x5, #20]               // p2 x = kind, y = 0
    ret
5:  cmp     w4, #147
    b.ne    6f
    str     w1, [x5, #28]               // p2 options = low, p3 x = high
    str     w2, [x5, #32]               // p3 y = kind, angle = 0
    ret
6:  cmp     w4, #148
    b.ne    7f
    adrp    x5, bmapwidth
    str     w2, [x5, :lo12:bmapwidth]
    ret
7:  cmp     w4, #149
    b.ne    8f
    adrp    x5, bmaporgx
    str     w1, [x5, :lo12:bmaporgx]
    adrp    x5, bmaporgy
    str     w2, [x5, :lo12:bmaporgy]
    ret
8:  cmp     w4, #150
    b.ne    9f
    adrp    x5, bmapheight
    str     w1, [x5, :lo12:bmapheight]
9:  ret

// §7.2 a line.  x0 = line -> w0
.balign 4
.Lpit_addline:
    stp     x29, x30, [sp, #-64]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    str     x21, [sp, #32]
    mov     x19, x0
    adrp    x20, trace
    add     x20, x20, :lo12:trace
    ldp     w2, w3, [x20, #8]           // trace dx, dy
    mov     w4, #16*FRACUNIT
    mov     w5, #-16*FRACUNIT
    cmp     w2, w4
    b.gt    .Lal_long
    cmp     w3, w4
    b.gt    .Lal_long
    cmp     w2, w5
    b.lt    .Lal_long
    cmp     w3, w5
    b.lt    .Lal_long
    // short trace: start and end by the side of the line
    ldp     w0, w1, [x20]
    mov     x2, x19
    bl      P_PointOnLineSide
    mov     w21, w0
    ldp     w0, w1, [x20]
    ldp     w2, w3, [x20, #8]
    add     w0, w0, w2
    add     w1, w1, w3
    mov     x2, x19
    bl      P_PointOnLineSide
    b       .Lal_cmp
.Lal_long:
    ldr     x3, [x19, #LN_V1]
    ldp     w0, w1, [x3]
    mov     x2, x20
    bl      P_PointOnDivlineSide
    mov     w21, w0
    ldr     x3, [x19, #LN_V2]
    ldp     w0, w1, [x3]
    mov     x2, x20
    bl      P_PointOnDivlineSide
.Lal_cmp:
    cmp     w0, w21
    b.eq    .Lal_true
    mov     x0, x19
    add     x1, sp, #48
    bl      P_MakeDivline
    mov     x0, x20
    add     x1, sp, #48
    bl      P_InterceptVector
    tbnz    w0, #31, .Lal_true          // negative: dropped
    adrp    x3, .Learlyout
    ldr     w3, [x3, :lo12:.Learlyout]
    cbz     w3, 1f
    cmp     w0, #FRACUNIT
    b.ge    1f
    ldr     x3, [x19, #LN_BACKSECTOR]
    cbnz    x3, 1f
    mov     w0, #0
    b       .Lal_ret
1:  mov     w1, w0
    mov     x0, x19
    mov     w2, #1
    bl      .Ladd_intercept
.Lal_true:
    mov     w0, #1
.Lal_ret:
    ldp     x19, x20, [sp, #16]
    ldr     x21, [sp, #32]
    ldp     x29, x30, [sp], #64
    ret

// §7.2 an object.  x0 = mobj -> w0
.balign 4
.Lpit_addthing:
    stp     x29, x30, [sp, #-80]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    stp     x21, x22, [sp, #32]
    str     x23, [sp, #48]
    mov     x19, x0
    adrp    x20, trace
    add     x20, x20, :lo12:trace
    ldp     w2, w3, [x20, #8]
    ldp     w4, w5, [x19, #MO_X]
    ldr     w6, [x19, #MO_RADIUS]
    sub     w21, w4, w6                 // x1 = x - r
    add     w23, w4, w6                 // x2 = x + r
    add     w7, w5, w6                  // y + r
    sub     w8, w5, w6                  // y - r
    eor     w9, w2, w3
    cmp     w9, #0
    csel    w22, w7, w8, gt             // y1: positive trace -> top left
    csel    w9, w8, w7, gt              // y2
    str     w9, [sp, #56]
    mov     w0, w21
    mov     w1, w22
    mov     x2, x20
    bl      P_PointOnDivlineSide
    str     w0, [sp, #60]
    mov     w0, w23
    ldr     w1, [sp, #56]
    mov     x2, x20
    bl      P_PointOnDivlineSide
    ldr     w1, [sp, #60]
    cmp     w0, w1
    b.eq    .Lat_true
    ldr     w9, [sp, #56]
    sub     w10, w23, w21
    sub     w11, w9, w22
    stp     w21, w22, [sp, #64]
    stp     w10, w11, [sp, #72]
    mov     x0, x20
    add     x1, sp, #64
    bl      P_InterceptVector
    tbnz    w0, #31, .Lat_true
    mov     w1, w0
    mov     x0, x19
    mov     w2, #0
    bl      .Ladd_intercept
.Lat_true:
    mov     w0, #1
    ldp     x19, x20, [sp, #16]
    ldp     x21, x22, [sp, #32]
    ldr     x23, [sp, #48]
    ldp     x29, x30, [sp], #80
    ret

// =====================================================================================
// §7.3 Going through the crossings (rising fraction, first found first, up to 65536).
// x0 = func -> w0
// =====================================================================================
.balign 4
.Ltraverse_intercepts:
    stp     x29, x30, [sp, #-48]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    stp     x21, x22, [sp, #32]
    mov     x21, x0
    adrp    x19, .Lintercepts
    add     x19, x19, :lo12:.Lintercepts
    adrp    x3, .Lnumintercepts
    ldr     w22, [x3, :lo12:.Lnumintercepts]
    cmp     w22, #MAXINTERCEPTS_STORE
    mov     w3, #MAXINTERCEPTS_STORE
    csel    w22, w22, w3, lo
    add     x20, x19, x22, lsl #4       // end
    mov     w7, #0x7fffffff
.Lti_outer:
    cbz     w22, .Lti_true
    sub     w22, w22, #1
    mov     w4, w7                      // dist = MAXINT
    mov     x0, x19                     // in
    mov     x5, x19
1:  cmp     x5, x20
    b.hs    2f
    ldr     w6, [x5]
    cmp     w6, w4
    b.ge    3f
    mov     w4, w6
    mov     x0, x5
3:  add     x5, x5, #ICPT_SIZE
    b       1b
2:  cmp     w4, #FRACUNIT
    b.gt    .Lti_true
    str     x0, [sp, #-16]!
    blr     x21
    ldr     x1, [sp], #16
    cbz     w0, .Lti_ret
    mov     w7, #0x7fffffff
    str     w7, [x1]                    // handled
    b       .Lti_outer
.Lti_true:
    mov     w0, #1
.Lti_ret:
    ldp     x19, x20, [sp, #16]
    ldp     x21, x22, [sp, #32]
    ldp     x29, x30, [sp], #48
    ret

// =====================================================================================
// §7.1 P_PathTraverse(w0 x1, w1 y1, w2 x2, w3 y2, w4 flags, x5 func) -> w0
// flags: 1 lines, 2 objects, 4 early out
// =====================================================================================
func P_PathTraverse
    fenter
    sub     sp, sp, #32
    mov     x19, x5                     // func
    mov     w20, w4                     // flags
    ubfx    w6, w4, #2, #1
    adrp    x7, .Learlyout
    str     w6, [x7, :lo12:.Learlyout]
    adrp    x7, validcount
    ldr     w6, [x7, :lo12:validcount]
    add     w6, w6, #1
    str     w6, [x7, :lo12:validcount]
    adrp    x7, .Lnumintercepts
    str     wzr, [x7, :lo12:.Lnumintercepts]
    adrp    x7, bmaporgx
    ldr     w6, [x7, :lo12:bmaporgx]
    adrp    x7, bmaporgy
    ldr     w7, [x7, :lo12:bmaporgy]
    // start exactly on a cell border moves by 1 unit
    mov     w8, #0x7fffff
    sub     w9, w0, w6
    tst     w9, w8
    b.ne    1f
    add     w0, w0, #FRACUNIT
1:  sub     w9, w1, w7
    tst     w9, w8
    b.ne    2f
    add     w1, w1, #FRACUNIT
2:  adrp    x8, trace
    add     x8, x8, :lo12:trace
    sub     w9, w2, w0
    sub     w10, w3, w1
    stp     w0, w1, [x8]
    stp     w9, w10, [x8, #8]
    sub     w0, w0, w6                  // X1
    sub     w1, w1, w7                  // Y1
    sub     w2, w2, w6                  // X2
    sub     w3, w3, w7                  // Y2
    asr     w23, w0, #MAPBLOCKSHIFT     // mapx = xt1
    asr     w24, w1, #MAPBLOCKSHIFT     // mapy = yt1
    asr     w21, w2, #MAPBLOCKSHIFT     // xt2
    asr     w22, w3, #MAPBLOCKSHIFT     // yt2
    stp     w0, w1, [sp, #16]           // X1, Y1
    stp     w2, w3, [sp, #24]           // X2, Y2
    // ---- x direction: ystep, partial
    sub     w9, w2, w0
    cmp     w9, #0
    cneg    w9, w9, lt                  // |X2 - X1|
    sub     w0, w3, w1                  // Y2 - Y1
    cmp     w21, w23
    b.gt    3f
    b.lt    4f
    mov     w8, #0
    mov     w25, #FRACUNIT              // partial
    mov     w26, #0x1000000             // ystep = 256 units
    b       5f
3:  mov     w8, #1
    ldr     w10, [sp, #16]
    asr     w10, w10, #7
    and     w10, w10, #0xffff
    mov     w25, #FRACUNIT
    sub     w25, w25, w10
    b       6f
4:  mov     w8, #-1
    ldr     w10, [sp, #16]
    asr     w10, w10, #7
    and     w25, w10, #0xffff
6:  str     w8, [sp, #0]                // mapxstep
    mov     w1, w9
    bl      FixedDiv
    mov     w26, w0                     // ystep
    ldr     w8, [sp, #0]
5:  str     w8, [sp, #0]
    ldr     w10, [sp, #20]
    asr     w10, w10, #7
    smull   x11, w25, w26
    asr     x11, x11, #16
    add     w28, w10, w11               // yintercept
    // ---- y direction: xstep, partial
    ldp     w0, w1, [sp, #16]
    ldp     w2, w3, [sp, #24]
    sub     w9, w3, w1
    cmp     w9, #0
    cneg    w9, w9, lt                  // |Y2 - Y1|
    sub     w0, w2, w0                  // X2 - X1
    cmp     w22, w24
    b.gt    3f
    b.lt    4f
    mov     w8, #0
    mov     w25, #FRACUNIT
    mov     w27, #0x1000000             // xstep = 256 units
    b       5f
3:  mov     w8, #1
    ldr     w10, [sp, #20]
    asr     w10, w10, #7
    and     w10, w10, #0xffff
    mov     w25, #FRACUNIT
    sub     w25, w25, w10
    b       6f
4:  mov     w8, #-1
    ldr     w10, [sp, #20]
    asr     w10, w10, #7
    and     w25, w10, #0xffff
6:  str     w8, [sp, #4]
    mov     w1, w9
    bl      FixedDiv
    mov     w27, w0                     // xstep
    ldr     w8, [sp, #4]
5:  str     w8, [sp, #4]                // mapystep
    ldr     w10, [sp, #16]
    asr     w10, w10, #7
    smull   x11, w25, w27
    asr     x11, x11, #16
    add     w25, w10, w11               // xintercept (w25 from now on)
    str     wzr, [sp, #8]               // step count
    // ---- the walk (at most 64 steps)
.Lpt_loop:
    tbz     w20, #0, 1f
    mov     w0, w23
    mov     w1, w24
    adrl    x2, .Lpit_addline
    bl      P_BlockLinesIterator
    cbz     w0, .Lpt_ret                // early out
1:  tbz     w20, #1, 2f
    mov     w0, w23
    mov     w1, w24
    adrl    x2, .Lpit_addthing
    bl      P_BlockThingsIterator
    cbz     w0, .Lpt_ret
2:  cmp     w23, w21
    b.ne    3f
    cmp     w24, w22
    b.eq    .Lpt_done
3:  asr     w9, w28, #16
    cmp     w9, w24
    b.ne    4f
    add     w28, w28, w26
    ldr     w10, [sp, #0]
    add     w23, w23, w10
    b       5f
4:  asr     w9, w25, #16
    cmp     w9, w23
    b.ne    5f
    add     w25, w25, w27
    ldr     w10, [sp, #4]
    add     w24, w24, w10
5:  ldr     w9, [sp, #8]
    add     w9, w9, #1
    str     w9, [sp, #8]
    cmp     w9, #64
    b.lt    .Lpt_loop
.Lpt_done:
    mov     x0, x19
    bl      .Ltraverse_intercepts
.Lpt_ret:
    add     sp, sp, #32
    fexit

// =====================================================================================
.data
.balign 8
.global opentop, openbottom, openrange, lowfloor, trace, p1_blockcells
opentop:        .word 0
openbottom:     .word 0
openrange:      .word 0
lowfloor:       .word 0
trace:          .word 0, 0, 0, 0     // divline x, y, dx, dy
p1_blockcells:  .word 0              // number of cells allocated in blocklinks (module-private, set by p_setup)
.Learlyout:     .word 0
.Lnumintercepts: .word 0

.bss
.balign 16
.Lintercepts:   .space MAXINTERCEPTS_STORE * ICPT_SIZE
