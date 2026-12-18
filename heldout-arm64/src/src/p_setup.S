// p_setup.S - level loading and level start (agent B1, "Play 1").
// Chapter 03 §2 (maps), §3 (level start); chapter 04 §5.1 (placing the things).
.include "doom.inc"

// places of the map lumps after the map name (03 §2)
.equ ML_THINGS, 1
.equ ML_LINEDEFS, 2
.equ ML_SIDEDEFS, 3
.equ ML_VERTEXES, 4
.equ ML_SEGS, 5
.equ ML_SSECTORS, 6
.equ ML_NODES, 7
.equ ML_SECTORS, 8
.equ ML_REJECT, 9
.equ ML_BLOCKMAP, 10

// =====================================================================================
// P_Init(): one-time initialisation
// =====================================================================================
func P_Init
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    bl      P_InitSwitchList
    bl      P_InitPicAnims
    ldp     x29, x30, [sp], #16
    ret

// -------------------------------------------------------------------------------------
// helper: w0 = lump, w1 = record size, w2 = structure size
//  -> x0 = new zeroed level memory (count * structure size), x1 = lump data, w2 = count
// -------------------------------------------------------------------------------------
.text
.balign 4
.Llump_prep:
    stp     x29, x30, [sp, #-48]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    stp     x21, x22, [sp, #32]
    mov     w19, w0
    mov     w20, w1
    mov     w21, w2
    bl      W_LumpLength
    udiv    w22, w0, w20                // count, rest ignored
    umull   x0, w22, w21
    add     x0, x0, #16                 // never 0 bytes
    bl      Z_LevelMalloc
    mov     x21, x0
    mov     w0, w19
    bl      W_CacheLumpNum
    mov     x1, x0
    mov     x0, x21
    mov     w2, w22
    ldp     x19, x20, [sp, #16]
    ldp     x21, x22, [sp, #32]
    ldp     x29, x30, [sp], #48
    ret

// helper: x0 = 8-byte name in a lump -> x0 = NUL-terminated copy
.balign 4
.Lname8:
    ldr     x1, [x0]
    adrl    x2, .Lnamebuf
    str     x1, [x2]
    strb    wzr, [x2, #8]
    mov     x0, x2
    ret

// -------------------------------------------------------------------------------------
// 03 §2.10 blockmap.  w0 = lump
// -------------------------------------------------------------------------------------
.balign 4
.Lload_blockmap:
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    bl      W_CacheLumpNum
    mov     x19, x0
    adrp    x1, blockmaplump
    str     x0, [x1, :lo12:blockmaplump]
    add     x2, x0, #8
    adrp    x1, blockmap
    str     x2, [x1, :lo12:blockmap]
    ldrsh   w2, [x19, #0]
    lsl     w2, w2, #FRACBITS
    adrp    x1, bmaporgx
    str     w2, [x1, :lo12:bmaporgx]
    ldrsh   w2, [x19, #2]
    lsl     w2, w2, #FRACBITS
    adrp    x1, bmaporgy
    str     w2, [x1, :lo12:bmaporgy]
    ldrsh   w2, [x19, #4]
    adrp    x1, bmapwidth
    str     w2, [x1, :lo12:bmapwidth]
    ldrsh   w3, [x19, #6]
    adrp    x1, bmapheight
    str     w3, [x1, :lo12:bmapheight]
    // no objects in any cell
    mul     w20, w2, w3
    cmp     w20, #0
    csel    w20, w20, wzr, gt
    adrp    x1, p1_blockcells
    str     w20, [x1, :lo12:p1_blockcells]
    lsl     x0, x20, #3
    add     x0, x0, #16
    bl      Z_LevelMalloc
    adrp    x1, blocklinks
    str     x0, [x1, :lo12:blocklinks]
    ldp     x19, x20, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret

// -------------------------------------------------------------------------------------
// 03 §2.4 points.  w0 = lump
// -------------------------------------------------------------------------------------
.balign 4
.Lload_vertexes:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    mov     w1, #4
    mov     w2, #VERTEX_SIZE
    bl      .Llump_prep
    adrp    x3, vertexes
    str     x0, [x3, :lo12:vertexes]
    adrp    x3, numvertexes
    str     w2, [x3, :lo12:numvertexes]
    cbz     w2, 9f
1:  ldrsh   w3, [x1], #2
    ldrsh   w4, [x1], #2
    lsl     w3, w3, #FRACBITS
    lsl     w4, w4, #FRACBITS
    stp     w3, w4, [x0], #VERTEX_SIZE
    subs    w2, w2, #1
    b.ne    1b
9:  ldp     x29, x30, [sp], #16
    ret

// -------------------------------------------------------------------------------------
// 03 §2.8 sectors.  w0 = lump
// -------------------------------------------------------------------------------------
.balign 4
.Lload_sectors:
    fenter
    mov     w1, #26
    mov     w2, #SECTOR_SIZE
    bl      .Llump_prep
    mov     x19, x0                     // sector
    mov     x20, x1                     // data
    mov     w21, w2
    adrp    x3, sectors
    str     x0, [x3, :lo12:sectors]
    adrp    x3, numsectors
    str     w2, [x3, :lo12:numsectors]
    cbz     w21, 9f
1:  ldrsh   w3, [x20, #0]
    lsl     w3, w3, #FRACBITS
    str     w3, [x19, #SEC_FLOORHEIGHT]
    ldrsh   w3, [x20, #2]
    lsl     w3, w3, #FRACBITS
    str     w3, [x19, #SEC_CEILINGHEIGHT]
    add     x0, x20, #4
    bl      .Lname8
    bl      R_FlatNumForName
    strh    w0, [x19, #SEC_FLOORPIC]
    add     x0, x20, #12
    bl      .Lname8
    bl      R_FlatNumForName
    strh    w0, [x19, #SEC_CEILINGPIC]
    ldrh    w3, [x20, #20]
    strh    w3, [x19, #SEC_LIGHTLEVEL]
    ldrh    w3, [x20, #22]
    strh    w3, [x19, #SEC_SPECIAL]
    ldrh    w3, [x20, #24]
    strh    w3, [x19, #SEC_TAG]
    add     x19, x19, #SECTOR_SIZE
    add     x20, x20, #26
    subs    w21, w21, #1
    b.ne    1b
9:  fexit

// -------------------------------------------------------------------------------------
// 03 §2.3 sides.  w0 = lump
// -------------------------------------------------------------------------------------
.balign 4
.Lload_sides:
    fenter
    mov     w1, #30
    mov     w2, #SIDE_SIZE
    bl      .Llump_prep
    mov     x19, x0
    mov     x20, x1
    mov     w21, w2
    adrp    x3, sides
    str     x0, [x3, :lo12:sides]
    adrp    x3, numsides
    str     w2, [x3, :lo12:numsides]
    adrp    x22, sectors
    ldr     x22, [x22, :lo12:sectors]
    cbz     w21, 9f
1:  ldrsh   w3, [x20, #0]
    lsl     w3, w3, #FRACBITS
    str     w3, [x19, #SD_TEXTUREOFFSET]
    ldrsh   w3, [x20, #2]
    lsl     w3, w3, #FRACBITS
    str     w3, [x19, #SD_ROWOFFSET]
    add     x0, x20, #4
    bl      .Lname8
    bl      R_TextureNumForName
    strh    w0, [x19, #SD_TOPTEXTURE]
    add     x0, x20, #12
    bl      .Lname8
    bl      R_TextureNumForName
    strh    w0, [x19, #SD_BOTTOMTEXTURE]
    add     x0, x20, #20
    bl      .Lname8
    bl      R_TextureNumForName
    strh    w0, [x19, #SD_MIDTEXTURE]
    ldrh    w3, [x20, #28]
    mov     w4, #SECTOR_SIZE
    umaddl  x3, w3, w4, x22
    str     x3, [x19, #SD_SECTOR]
    add     x19, x19, #SIDE_SIZE
    add     x20, x20, #30
    subs    w21, w21, #1
    b.ne    1b
9:  fexit

// -------------------------------------------------------------------------------------
// 03 §2.2 lines.  w0 = lump
// -------------------------------------------------------------------------------------
.balign 4
.Lload_lines:
    fenter
    mov     w1, #14
    mov     w2, #LINE_SIZE
    bl      .Llump_prep
    mov     x19, x0                     // line
    mov     x20, x1                     // data
    mov     w21, w2                     // count
    adrp    x3, lines
    str     x0, [x3, :lo12:lines]
    adrp    x3, numlines
    str     w2, [x3, :lo12:numlines]
    adrp    x22, vertexes
    ldr     x22, [x22, :lo12:vertexes]
    adrp    x23, sides
    ldr     x23, [x23, :lo12:sides]
    mov     w24, #0                     // line number
    cbz     w21, 9f
1:  ldrh    w3, [x20, #4]
    strh    w3, [x19, #LN_FLAGS]
    ldrh    w3, [x20, #6]
    strh    w3, [x19, #LN_SPECIAL]
    ldrh    w3, [x20, #8]
    strh    w3, [x19, #LN_TAG]
    ldrh    w3, [x20, #0]
    add     x25, x22, x3, lsl #3        // v1
    ldrh    w3, [x20, #2]
    add     x26, x22, x3, lsl #3        // v2
    str     x25, [x19, #LN_V1]
    str     x26, [x19, #LN_V2]
    ldp     w4, w5, [x25]               // v1 x, y
    ldp     w6, w7, [x26]               // v2 x, y
    sub     w0, w6, w4                  // dx
    sub     w1, w7, w5                  // dy
    stp     w0, w1, [x19, #LN_DX]
    // box
    cmp     w4, w6
    csel    w8, w4, w6, lt              // left
    csel    w9, w6, w4, lt              // right
    str     w8, [x19, #LN_BBOX + BOXLEFT*4]
    str     w9, [x19, #LN_BBOX + BOXRIGHT*4]
    cmp     w5, w7
    csel    w8, w5, w7, lt              // bottom
    csel    w9, w7, w5, lt              // top
    str     w8, [x19, #LN_BBOX + BOXBOTTOM*4]
    str     w9, [x19, #LN_BBOX + BOXTOP*4]
    // slope
    mov     w2, #ST_VERTICAL
    cbz     w0, 2f
    mov     w2, #ST_HORIZONTAL
    cbz     w1, 2f
    mov     w2, w0
    mov     w0, w1
    mov     w1, w2
    bl      FixedDiv                    // dy / dx
    cmp     w0, #0
    mov     w2, #ST_POSITIVE
    mov     w3, #ST_NEGATIVE
    csel    w2, w2, w3, gt
2:  str     w2, [x19, #LN_SLOPETYPE]
    // sides and sectors
    ldrsh   w3, [x20, #10]
    ldrsh   w4, [x20, #12]
    stp     w3, w4, [x19, #LN_SIDENUM0]
    cmn     w3, #1
    b.eq    .Lll_nofront
    mov     w5, #SIDE_SIZE
    smaddl  x6, w3, w5, x23
    ldr     x6, [x6, #SD_SECTOR]
    str     x6, [x19, #LN_FRONTSECTOR]
    cmn     w4, #1
    b.eq    3f
    smaddl  x6, w4, w5, x23
    ldr     x6, [x6, #SD_SECTOR]
    str     x6, [x19, #LN_BACKSECTOR]
3:  add     x19, x19, #LINE_SIZE
    add     x20, x20, #14
    add     w24, w24, #1
    subs    w21, w21, #1
    b.ne    1b
9:  fexit
.Lll_nofront:
    adrl    x0, .Lmsg_nofront
    mov     w1, w24
    bl      I_Error

// -------------------------------------------------------------------------------------
// 03 §2.6 subsectors.  w0 = lump
// -------------------------------------------------------------------------------------
.balign 4
.Lload_subsectors:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    mov     w1, #4
    mov     w2, #SUBSECTOR_SIZE
    bl      .Llump_prep
    adrp    x3, subsectors
    str     x0, [x3, :lo12:subsectors]
    adrp    x3, numsubsectors
    str     w2, [x3, :lo12:numsubsectors]
    cbz     w2, 9f
1:  ldrh    w3, [x1], #2
    ldrh    w4, [x1], #2
    str     w3, [x0, #SS_NUMLINES]
    str     w4, [x0, #SS_FIRSTLINE]
    add     x0, x0, #SUBSECTOR_SIZE
    subs    w2, w2, #1
    b.ne    1b
9:  ldp     x29, x30, [sp], #16
    ret

// -------------------------------------------------------------------------------------
// 03 §2.7 splits.  w0 = lump
// -------------------------------------------------------------------------------------
.balign 4
.Lload_nodes:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    mov     w1, #28
    mov     w2, #NODE_SIZE
    bl      .Llump_prep
    adrp    x3, nodes
    str     x0, [x3, :lo12:nodes]
    adrp    x3, numnodes
    str     w2, [x3, :lo12:numnodes]
    cbz     w2, 9f
1:  mov     x5, #0
2:  ldrsh   w3, [x1, x5, lsl #1]        // x, y, dx, dy, 8 box values
    lsl     w3, w3, #FRACBITS
    str     w3, [x0, x5, lsl #2]
    add     x5, x5, #1
    cmp     x5, #12
    b.lo    2b
    ldrh    w3, [x1, #24]
    ldrh    w4, [x1, #26]
    stp     w3, w4, [x0, #ND_CHILDREN]
    add     x0, x0, #NODE_SIZE
    add     x1, x1, #28
    subs    w2, w2, #1
    b.ne    1b
9:  ldp     x29, x30, [sp], #16
    ret

// -------------------------------------------------------------------------------------
// 03 §2.5 wall pieces.  w0 = lump
// -------------------------------------------------------------------------------------
.balign 4
.Lload_segs:
    fenter
    mov     w19, w0
    // the made-up sector for two-sided lines without a second side
    mov     x0, #SECTOR_SIZE
    bl      Z_LevelMalloc
    mov     x25, x0
    ldr     w1, =1675863
    str     w1, [x25, #SEC_FLOORHEIGHT]
    ldr     w1, =7341812
    str     w1, [x25, #SEC_CEILINGHEIGHT]
    mov     w0, w19
    mov     w1, #12
    mov     w2, #SEG_SIZE
    bl      .Llump_prep
    mov     x19, x0
    mov     x20, x1
    mov     w21, w2
    adrp    x3, segs
    str     x0, [x3, :lo12:segs]
    adrp    x3, numsegs
    str     w2, [x3, :lo12:numsegs]
    adrp    x22, vertexes
    ldr     x22, [x22, :lo12:vertexes]
    adrp    x23, lines
    ldr     x23, [x23, :lo12:lines]
    adrp    x24, sides
    ldr     x24, [x24, :lo12:sides]
    mov     w26, #0                     // seg number
    cbz     w21, 9f
1:  ldrh    w3, [x20, #0]
    add     x3, x22, x3, lsl #3
    str     x3, [x19, #SG_V1]
    ldrh    w3, [x20, #2]
    add     x3, x22, x3, lsl #3
    str     x3, [x19, #SG_V2]
    ldrh    w3, [x20, #4]
    lsl     w3, w3, #16
    str     w3, [x19, #SG_ANGLE]
    ldrsh   w3, [x20, #10]
    lsl     w3, w3, #FRACBITS
    str     w3, [x19, #SG_OFFSET]
    ldrh    w3, [x20, #6]
    mov     w4, #LINE_SIZE
    umaddl  x6, w3, w4, x23             // line
    str     x6, [x19, #SG_LINEDEF]
    ldrh    w7, [x20, #8]
    and     w7, w7, #1                  // side 0 front, 1 back
    add     x8, x6, #LN_SIDENUM0
    ldr     w9, [x8, w7, uxtw #2]       // its side number
    cmn     w9, #1
    b.eq    .Lls_noside
    mov     w4, #SIDE_SIZE
    smaddl  x10, w9, w4, x24
    str     x10, [x19, #SG_SIDEDEF]
    ldr     x11, [x10, #SD_SECTOR]
    str     x11, [x19, #SG_FRONTSECTOR]
    // back sector depends on the flag two-sided
    ldrh    w12, [x6, #LN_FLAGS]
    tst     w12, #ML_TWOSIDED
    b.eq    2f
    eor     w7, w7, #1
    ldr     w9, [x8, w7, uxtw #2]
    mov     x11, x25                    // made-up sector
    cmn     w9, #1
    b.eq    3f
    smaddl  x10, w9, w4, x24
    ldr     x11, [x10, #SD_SECTOR]
3:  str     x11, [x19, #SG_BACKSECTOR]
2:  add     x19, x19, #SEG_SIZE
    add     x20, x20, #12
    add     w26, w26, #1
    subs    w21, w21, #1
    b.ne    1b
9:  fexit
.Lls_noside:
    adrl    x0, .Lmsg_noside
    mov     w1, w26
    bl      I_Error

// -------------------------------------------------------------------------------------
// 03 §2.6 sector of each subsector, §2.8 lists of lines, centers and block ranges.
// -> w0 = total length of all lists
// -------------------------------------------------------------------------------------
.balign 4
.Lgroup_lines:
    fenter
    // subsector -> front sector of its first wall piece
    adrp    x0, subsectors
    ldr     x0, [x0, :lo12:subsectors]
    adrp    x1, numsubsectors
    ldr     w1, [x1, :lo12:numsubsectors]
    adrp    x2, segs
    ldr     x2, [x2, :lo12:segs]
    mov     w3, #SEG_SIZE
    cbz     w1, 2f
1:  ldr     w4, [x0, #SS_FIRSTLINE]
    umaddl  x5, w4, w3, x2
    ldr     x5, [x5, #SG_SIDEDEF]
    ldr     x5, [x5, #SD_SECTOR]
    str     x5, [x0, #SS_SECTOR]
    add     x0, x0, #SUBSECTOR_SIZE
    subs    w1, w1, #1
    b.ne    1b
2:  // count
    adrp    x19, lines
    ldr     x19, [x19, :lo12:lines]
    adrp    x20, numlines
    ldr     w20, [x20, :lo12:numlines]
    adrp    x21, sectors
    ldr     x21, [x21, :lo12:sectors]
    adrp    x22, numsectors
    ldr     w22, [x22, :lo12:numsectors]
    mov     w23, #0                     // total
    mov     x0, x19
    mov     w1, w20
    cbz     w1, 4f
3:  ldr     x2, [x0, #LN_FRONTSECTOR]
    ldr     x3, [x0, #LN_BACKSECTOR]
    add     w23, w23, #1
    ldr     w4, [x2, #SEC_LINECOUNT]
    add     w4, w4, #1
    str     w4, [x2, #SEC_LINECOUNT]
    cbz     x3, 31f
    cmp     x3, x2
    b.eq    31f
    ldr     w4, [x3, #SEC_LINECOUNT]
    add     w4, w4, #1
    str     w4, [x3, #SEC_LINECOUNT]
    add     w23, w23, #1
31: add     x0, x0, #LINE_SIZE
    subs    w1, w1, #1
    b.ne    3b
4:  // one long buffer, the runs in sector order
    lsl     x0, x23, #3
    add     x0, x0, #16
    bl      Z_LevelMalloc
    mov     x1, x21
    mov     w2, w22
    cbz     w2, 6f
5:  str     x0, [x1, #SEC_LINES]
    str     wzr, [x1, #SEC_VALIDCOUNT]  // used as fill count below
    ldr     w3, [x1, #SEC_LINECOUNT]
    add     x0, x0, x3, lsl #3
    add     x1, x1, #SECTOR_SIZE
    subs    w2, w2, #1
    b.ne    5b
6:  // fill, in line number order
    mov     x0, x19
    mov     w1, w20
    cbz     w1, 8f
7:  ldr     x2, [x0, #LN_FRONTSECTOR]
    ldr     x3, [x0, #LN_BACKSECTOR]
    ldr     x4, [x2, #SEC_LINES]
    ldr     w5, [x2, #SEC_VALIDCOUNT]
    str     x0, [x4, x5, lsl #3]
    add     w5, w5, #1
    str     w5, [x2, #SEC_VALIDCOUNT]
    cbz     x3, 71f
    cmp     x3, x2
    b.eq    71f
    ldr     x4, [x3, #SEC_LINES]
    ldr     w5, [x3, #SEC_VALIDCOUNT]
    str     x0, [x4, x5, lsl #3]
    add     w5, w5, #1
    str     w5, [x3, #SEC_VALIDCOUNT]
71: add     x0, x0, #LINE_SIZE
    subs    w1, w1, #1
    b.ne    7b
8:  // center and block range of each sector
    adrp    x0, bmaporgx
    ldr     w24, [x0, :lo12:bmaporgx]
    adrp    x0, bmaporgy
    ldr     w25, [x0, :lo12:bmaporgy]
    adrp    x0, bmapwidth
    ldr     w26, [x0, :lo12:bmapwidth]
    adrp    x0, bmapheight
    ldr     w27, [x0, :lo12:bmapheight]
    mov     x0, x21
    mov     w1, w22
    cbz     w1, .Lgl_done
.Lgl_sector:
    str     wzr, [x0, #SEC_VALIDCOUNT]
    mov     w8, #0x7fffffff             // west (left)
    mov     w9, #0x80000000             // east (right)
    mov     w10, #0x7fffffff            // south (bottom)
    mov     w11, #0x80000000            // north (top)
    ldr     x2, [x0, #SEC_LINES]
    ldr     w3, [x0, #SEC_LINECOUNT]
    cbz     w3, .Lgl_box
.Lgl_line:
    ldr     x4, [x2], #8
    ldr     x5, [x4, #LN_V1]
    ldp     w6, w7, [x5]
    // the first point, then the second ("only otherwise" kept)
    cmp     w6, w8
    b.ge    1f
    mov     w8, w6
    b       2f
1:  cmp     w6, w9
    csel    w9, w6, w9, gt
2:  cmp     w7, w10
    b.ge    3f
    mov     w10, w7
    b       4f
3:  cmp     w7, w11
    csel    w11, w7, w11, gt
4:  ldr     x5, [x4, #LN_V2]
    ldp     w6, w7, [x5]
    cmp     w6, w8
    b.ge    1f
    mov     w8, w6
    b       2f
1:  cmp     w6, w9
    csel    w9, w6, w9, gt
2:  cmp     w7, w10
    b.ge    3f
    mov     w10, w7
    b       4f
3:  cmp     w7, w11
    csel    w11, w7, w11, gt
4:  subs    w3, w3, #1
    b.ne    .Lgl_line
.Lgl_box:
    // center: (west + east) / 2, cut toward zero; z 0
    add     w12, w9, w8
    add     w12, w12, w12, lsr #31
    asr     w12, w12, #1
    str     w12, [x0, #SEC_SOUND_X]
    add     w12, w11, w10
    add     w12, w12, w12, lsr #31
    asr     w12, w12, #1
    str     w12, [x0, #SEC_SOUND_Y]
    str     wzr, [x0, #SEC_SOUND_Z]
    // block range
    mov     w13, #MAXRADIUS
    sub     w12, w11, w25
    add     w12, w12, w13
    asr     w12, w12, #MAPBLOCKSHIFT
    sub     w14, w27, #1
    cmp     w12, w27
    csel    w12, w14, w12, ge
    str     w12, [x0, #SEC_BLOCKBOX + BOXTOP*4]
    sub     w12, w10, w25
    sub     w12, w12, w13
    asr     w12, w12, #MAPBLOCKSHIFT
    cmp     w12, #0
    csel    w12, wzr, w12, lt
    str     w12, [x0, #SEC_BLOCKBOX + BOXBOTTOM*4]
    sub     w12, w9, w24
    add     w12, w12, w13
    asr     w12, w12, #MAPBLOCKSHIFT
    sub     w14, w26, #1
    cmp     w12, w26
    csel    w12, w14, w12, ge
    str     w12, [x0, #SEC_BLOCKBOX + BOXRIGHT*4]
    sub     w12, w8, w24
    sub     w12, w12, w13
    asr     w12, w12, #MAPBLOCKSHIFT
    cmp     w12, #0
    csel    w12, wzr, w12, lt
    str     w12, [x0, #SEC_BLOCKBOX + BOXLEFT*4]
    add     x0, x0, #SECTOR_SIZE
    subs    w1, w1, #1
    b.ne    .Lgl_sector
.Lgl_done:
    mov     w0, w23
    fexit

// -------------------------------------------------------------------------------------
// 03 §2.9 sight table, with the rule for a table that is too short (13.2 #22).
// w0 = lump, w1 = total length of the lists of lines
// -------------------------------------------------------------------------------------
.balign 4
.Lload_reject:
    fenter
    mov     w19, w0
    mov     w20, w1
    bl      W_LumpLength
    sxtw    x21, w0                     // length
    adrp    x0, numsectors
    ldr     w0, [x0, :lo12:numsectors]
    umull   x22, w0, w0
    add     x22, x22, #7
    lsr     x22, x22, #3                // bytes of a full table
    mov     w0, w19
    bl      W_CacheLumpNum
    mov     x23, x0
    cmp     x21, x22
    b.ge    1f
    // too short: copy, then the 16 bytes, then zeros
    add     x0, x22, #32
    bl      Z_LevelMalloc
    mov     x24, x0
    mov     x1, x23
    mov     x2, x21
    bl      memcpy
    add     x0, x24, x21
    lsl     w1, w20, #2
    add     w1, w1, #24
    str     w1, [x0]
    str     wzr, [x0, #4]
    mov     w1, #50
    str     w1, [x0, #8]
    ldr     w1, =0x1D4A11
    str     w1, [x0, #12]
    mov     x23, x24
1:  adrp    x0, rejectmatrix
    str     x23, [x0, :lo12:rejectmatrix]
    fexit

// =====================================================================================
// P_SetupLevel(w0 episode, w1 map, w2 unused, w3 skill): 03 §3
// =====================================================================================
func P_SetupLevel
    fenter
    sub     sp, sp, #32                 // map name buffer
    mov     w19, w0
    mov     w20, w1
    // 1. totals, players' counts, intermission frags and par time
    adrp    x0, totalkills
    str     wzr, [x0, :lo12:totalkills]
    adrp    x0, totalitems
    str     wzr, [x0, :lo12:totalitems]
    adrp    x0, totalsecret
    str     wzr, [x0, :lo12:totalsecret]
    adrl    x0, wminfo
    str     wzr, [x0, #WB_MAXFRAGS]
    mov     w1, #180
    str     w1, [x0, #WB_PARTIME]
    adrl    x0, players
    mov     w1, #MAXPLAYERS
1:  str     wzr, [x0, #PL_KILLCOUNT]
    str     wzr, [x0, #PL_ITEMCOUNT]
    str     wzr, [x0, #PL_SECRETCOUNT]
    add     x0, x0, #PLAYER_SIZE
    subs    w1, w1, #1
    b.ne    1b
    // 2. eye height of the local player raw 1
    adrp    x0, consoleplayer
    ldr     w0, [x0, :lo12:consoleplayer]
    adrl    x1, players
    mov     w2, #PLAYER_SIZE
    umaddl  x1, w0, w2, x1
    mov     w2, #1
    str     w2, [x1, #PL_VIEWZ]
    // 3. sounds stop, music chosen
    bl      S_Start
    // 4. all objects and movers gone
    bl      Z_FreeLevel
    bl      P_InitThinkers
    // 5. find the map
    adrp    x0, gamemode
    ldr     w0, [x0, :lo12:gamemode]
    cmp     w0, #GM_COMMERCIAL
    b.ne    2f
    mov     x0, sp
    adrl    x1, .Lfmt_map
    mov     w2, w20
    bl      M_Sprintf
    b       3f
2:  mov     x0, sp
    adrl    x1, .Lfmt_exmy
    mov     w2, w19
    mov     w3, w20
    bl      M_Sprintf
3:  mov     x0, sp
    bl      W_CheckNumForName
    cmn     w0, #1
    b.ne    4f
    adrl    x0, .Lmsg_nomap
    mov     x1, sp
    bl      I_Error
4:  mov     w21, w0                     // map lump
    adrp    x0, leveltime
    str     wzr, [x0, :lo12:leveltime]
    // 6. load the map
    add     w0, w21, #ML_BLOCKMAP
    bl      .Lload_blockmap
    add     w0, w21, #ML_VERTEXES
    bl      .Lload_vertexes
    add     w0, w21, #ML_SECTORS
    bl      .Lload_sectors
    add     w0, w21, #ML_SIDEDEFS
    bl      .Lload_sides
    add     w0, w21, #ML_LINEDEFS
    bl      .Lload_lines
    add     w0, w21, #ML_SSECTORS
    bl      .Lload_subsectors
    add     w0, w21, #ML_NODES
    bl      .Lload_nodes
    add     w0, w21, #ML_SEGS
    bl      .Lload_segs
    bl      .Lgroup_lines
    mov     w1, w0
    add     w0, w21, #ML_REJECT
    bl      .Lload_reject
    //    body queue and deathmatch starts emptied
    adrp    x0, bodyqueslot
    str     wzr, [x0, :lo12:bodyqueslot]
    adrl    x0, deathmatchstarts
    adrp    x1, deathmatch_p
    str     x0, [x1, :lo12:deathmatch_p]
    // 7. the things, in the order of the lump (04 §5.1)
    add     w0, w21, #ML_THINGS
    bl      W_LumpLength
    mov     w1, #MAPTHING_SIZE
    udiv    w23, w0, w1                 // count
    add     w0, w21, #ML_THINGS
    bl      W_CacheLumpNum
    mov     x22, x0
    mov     w24, #0                     // player starts seen (bits)
    adrp    x25, gamemode
    ldr     w25, [x25, :lo12:gamemode]
    cbz     w23, .Lsl_things_done
.Lsl_thing:
    ldrsh   w0, [x22, #MT_TYPE_OFS]
    cmp     w25, #GM_COMMERCIAL
    b.eq    5f
    // not Doom II: these numbers end the placing
    sub     w1, w0, #64
    cmp     w1, #5
    b.ls    .Lsl_things_done            // 64..69
    cmp     w0, #71
    b.eq    .Lsl_things_done
    cmp     w0, #84
    b.eq    .Lsl_things_done
    cmp     w0, #88
    b.eq    .Lsl_things_done
    cmp     w0, #89
    b.eq    .Lsl_things_done
5:  sub     w1, w0, #1
    cmp     w1, #3
    b.hi    6f
    mov     w2, #1
    lsl     w2, w2, w1
    orr     w24, w24, w2
6:  mov     x0, x22
    bl      P_SpawnMapThing
    add     x22, x22, #MAPTHING_SIZE
    subs    w23, w23, #1
    b.ne    .Lsl_thing
.Lsl_things_done:
    adrp    x0, deathmatch
    ldr     w0, [x0, :lo12:deathmatch]
    cbnz    w0, .Lsl_dm
    // not deathmatch: a player in the game without a start is a fatal error
    mov     w19, #0
7:  adrl    x0, playeringame
    ldr     w0, [x0, w19, uxtw #2]
    cbz     w0, 8f
    lsr     w1, w24, w19
    tbnz    w1, #0, 8f
    adrl    x0, .Lmsg_nostart
    add     w1, w19, #1
    bl      I_Error
8:  add     w19, w19, #1
    cmp     w19, #MAXPLAYERS
    b.lt    7b
    b       .Lsl_ique
.Lsl_dm:
    // 8. deathmatch: each player in the game gets a body at a random start
    mov     w19, #0
9:  adrl    x0, playeringame
    ldr     w0, [x0, w19, uxtw #2]
    cbz     w0, 10f
    adrl    x0, players
    mov     w2, #PLAYER_SIZE
    umaddl  x0, w19, w2, x0
    str     xzr, [x0, #PL_MO]
    mov     w0, w19
    bl      G_DeathMatchSpawnPlayer
10: add     w19, w19, #1
    cmp     w19, #MAXPLAYERS
    b.lt    9b
.Lsl_ique:
    // 9. items to come back: none
    adrp    x0, iquehead
    str     wzr, [x0, :lo12:iquehead]
    adrp    x0, iquetail
    str     wzr, [x0, :lo12:iquetail]
    // 10. sector and line specials start
    bl      P_SpawnSpecials
    add     sp, sp, #32
    fexit

// =====================================================================================
.section .rodata
.Lfmt_map:      .asciz "MAP%02d"
.Lfmt_exmy:     .asciz "E%dM%d"
.Lmsg_nomap:    .asciz "P_SetupLevel: map %s not found"
.Lmsg_nofront:  .asciz "P_LoadLineDefs: line %d has no front side"
.Lmsg_noside:   .asciz "P_LoadSegs: seg %d has no side"
.Lmsg_nostart:  .asciz "P_SetupLevel: missing player %d start"

.data
.balign 8
.global numvertexes, vertexes, numsegs, segs, numsectors, sectors, numsubsectors, subsectors
.global numnodes, nodes, numlines, lines, numsides, sides
.global bmaporgx, bmaporgy, bmapwidth, bmapheight, blockmap, blockmaplump, blocklinks, rejectmatrix
.global deathmatchstarts, deathmatch_p, playerstarts
vertexes:       .quad 0
segs:           .quad 0
sectors:        .quad 0
subsectors:     .quad 0
nodes:          .quad 0
lines:          .quad 0
sides:          .quad 0
blockmap:       .quad 0
blockmaplump:   .quad 0
blocklinks:     .quad 0
rejectmatrix:   .quad 0
deathmatch_p:   .quad 0
numvertexes:    .word 0
numsegs:        .word 0
numsectors:     .word 0
numsubsectors:  .word 0
numnodes:       .word 0
numlines:       .word 0
numsides:       .word 0
bmaporgx:       .word 0
bmaporgy:       .word 0
bmapwidth:      .word 0
bmapheight:     .word 0
.balign 8
deathmatchstarts: .space 10*MAPTHING_SIZE
.balign 8
playerstarts:   .space MAXPLAYERS*MAPTHING_SIZE
.balign 8
.Lnamebuf:      .space 16
