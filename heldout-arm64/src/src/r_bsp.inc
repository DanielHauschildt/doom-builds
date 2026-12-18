// r_bsp.inc - the way through the level (chapter 09 §5.1), included by r_main.S
    .text

// r_pointonline(w0 x, w1 y, w3 lx, w4 ly, w5 ldx, w6 ldy) -> w0 side (0 front, 1 back)
// chapter 05 §1.3 test (§1.1 for vertical/horizontal, sign shortcut, then the products of §1.1)
r_pointonline:
    cbnz    w5, 1f
    cmp     w0, w3
    b.gt    2f
    cmp     w6, #0
    cset    w0, gt
    ret
2:  cmp     w6, #0
    cset    w0, lt
    ret
1:  cbnz    w6, 3f
    cmp     w1, w4
    b.gt    4f
    cmp     w5, #0
    cset    w0, lt
    ret
4:  cmp     w5, #0
    cset    w0, gt
    ret
3:  sub     w0, w0, w3                  // dx
    sub     w1, w1, w4                  // dy
    eor     w7, w6, w5
    eor     w7, w7, w0
    eor     w7, w7, w1
    tbz     w7, #31, 5f
    eor     w7, w6, w0
    lsr     w0, w7, #31
    ret
5:  asr     w6, w6, #16
    smull   x7, w6, w0
    asr     x7, x7, #16                 // left
    asr     w5, w5, #16
    smull   x8, w1, w5
    asr     x8, x8, #16                 // right
    cmp     w8, w7
    cset    w0, ge
    ret

// r_renderbspnode(w0 bspnum)
r_renderbspnode:
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
1:  tbnz    w0, #15, 8f
    adrl    x1, nodes
    ldr     x1, [x1]
    mov     w2, #NODE_SIZE
    umaddl  x19, w0, w2, x1
    ldrw    w0, r_viewx
    ldrw    w1, r_viewy
    ldr     w3, [x19, #ND_X]
    ldr     w4, [x19, #ND_Y]
    ldr     w5, [x19, #ND_DX]
    ldr     w6, [x19, #ND_DY]
    bl      r_pointonline
    mov     w20, w0
    add     x1, x19, #ND_CHILDREN
    ldr     w0, [x1, x20, lsl #2]
    bl      r_renderbspnode
    eor     w20, w20, #1
    add     x0, x19, #ND_BBOX
    add     x0, x0, x20, lsl #4
    bl      r_checkbbox
    cbz     w0, 9f
    add     x1, x19, #ND_CHILDREN
    ldr     w0, [x1, x20, lsl #2]
    b       1b
8:  cmn     w0, #1
    and     w0, w0, #0x7fff
    csel    w0, wzr, w0, eq
    bl      r_subsector
9:  ldp     x19, x20, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret

// r_checkbbox(x0 box) -> w0: may the box be visible
r_checkbbox:
    stp     x29, x30, [sp, #-64]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    stp     x21, x22, [sp, #32]
    mov     x19, x0
    ldrw    w1, r_viewx
    ldrw    w2, r_viewy
    ldr     w3, [x19, #BOXLEFT*4]
    ldr     w4, [x19, #BOXRIGHT*4]
    mov     w5, #0
    cmp     w1, w3
    b.le    1f
    mov     w5, #1
    cmp     w1, w4
    b.lt    1f
    mov     w5, #2
1:  ldr     w3, [x19, #BOXTOP*4]
    ldr     w4, [x19, #BOXBOTTOM*4]
    mov     w6, #0
    cmp     w2, w3
    b.ge    2f
    mov     w6, #1
    cmp     w2, w4
    b.gt    2f
    mov     w6, #2
2:  add     w5, w5, w6, lsl #2
    cmp     w5, #5
    b.eq    .Lcb_yes
    adrl    x6, .Lcheckcoord
    add     x20, x6, x5, lsl #2
    ldrb    w7, [x20]
    ldr     w0, [x19, x7, lsl #2]
    ldrb    w7, [x20, #1]
    ldr     w1, [x19, x7, lsl #2]
    bl      R_PointToAngle
    ldrw    w1, r_viewangle
    sub     w21, w0, w1                 // angle1
    ldrb    w7, [x20, #2]
    ldr     w0, [x19, x7, lsl #2]
    ldrb    w7, [x20, #3]
    ldr     w1, [x19, x7, lsl #2]
    bl      R_PointToAngle
    ldrw    w1, r_viewangle
    sub     w22, w0, w1                 // angle2
    sub     w3, w21, w22                // span
    mov     w4, #ANG180
    cmp     w3, w4
    b.hs    .Lcb_yes
    ldrw    w5, r_clipangle
    lsl     w6, w5, #1
    add     w7, w21, w5
    cmp     w7, w6
    b.ls    3f
    sub     w7, w7, w6
    cmp     w7, w3
    b.hs    .Lcb_no
    mov     w21, w5
3:  sub     w7, w5, w22
    cmp     w7, w6
    b.ls    4f
    sub     w7, w7, w6
    cmp     w7, w3
    b.hs    .Lcb_no
    neg     w22, w5
4:  mov     w4, #ANG90
    add     w21, w21, w4
    lsr     w21, w21, #ANGLETOFINESHIFT
    add     w22, w22, w4
    lsr     w22, w22, #ANGLETOFINESHIFT
    adrl    x4, r_viewangletox
    ldr     w0, [x4, x21, lsl #2]       // sx1
    ldr     w1, [x4, x22, lsl #2]       // sx2
    cmp     w0, w1
    b.eq    .Lcb_no
    sub     w1, w1, #1
    adrl    x2, r_solidsegs
5:  ldr     w3, [x2, #4]
    cmp     w3, w1
    b.ge    6f
    add     x2, x2, #8
    b       5b
6:  ldr     w4, [x2]
    cmp     w0, w4
    b.lt    .Lcb_yes
    cmp     w1, w3
    b.le    .Lcb_no
.Lcb_yes:
    mov     w0, #1
    b       7f
.Lcb_no:
    mov     w0, #0
7:  ldp     x19, x20, [sp, #16]
    ldp     x21, x22, [sp, #32]
    ldp     x29, x30, [sp], #64
    ret

// r_subsector(w0 num): surfaces, objects, wall pieces (§5.1)
r_subsector:
    stp     x29, x30, [sp, #-48]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    stp     x21, x22, [sp, #32]
    adrl    x1, subsectors
    ldr     x1, [x1]
    add     x19, x1, w0, uxtw #4
    ldr     x20, [x19, #SS_SECTOR]
    adrl    x21, r_ws
    str     x20, [x21, #WS_FRONTSEC]
    ldrw    w22, r_viewz
    // floor surface
    mov     x0, #0
    ldr     w1, [x20, #SEC_FLOORHEIGHT]
    cmp     w1, w22
    b.ge    1f
    mov     w0, w1
    ldrsh   w1, [x20, #SEC_FLOORPIC]
    ldrsh   w2, [x20, #SEC_LIGHTLEVEL]
    bl      r_findplane
1:  str     x0, [x21, #WS_FLOORPLANE]
    // ceiling surface
    mov     x0, #0
    ldr     w1, [x20, #SEC_CEILINGHEIGHT]
    ldrsh   w2, [x20, #SEC_CEILINGPIC]
    ldrw    w3, skyflatnum
    cmp     w1, w22
    b.gt    2f
    cmp     w2, w3
    b.ne    3f
2:  mov     w0, w1
    mov     w1, w2
    ldrsh   w2, [x20, #SEC_LIGHTLEVEL]
    bl      r_findplane
3:  str     x0, [x21, #WS_CEILPLANE]
    // objects
    mov     x0, x20
    bl      r_addsprites
    // wall pieces
    ldr     w20, [x19, #SS_NUMLINES]
    ldr     w0, [x19, #SS_FIRSTLINE]
    adrl    x1, segs
    ldr     x1, [x1]
    mov     w2, #SEG_SIZE
    umaddl  x19, w0, w2, x1
4:  subs    w20, w20, #1
    b.lt    5f
    mov     x0, x19
    bl      r_addline
    add     x19, x19, #SEG_SIZE
    b       4b
5:  // §15 closed areas
    ldrw    x0, r_newend
    adrl    x1, r_solidsegs
    sub     x0, x0, x1
    cmp     x0, #32*8
    b.le    6f
    adrl    x0, .Lstr_solidsegs
    bl      I_Error
6:  ldp     x19, x20, [sp, #16]
    ldp     x21, x22, [sp, #32]
    ldp     x29, x30, [sp], #48
    ret

// r_addline(x0 seg): columns of a wall piece and its kind (§5.1)
r_addline:
    stp     x29, x30, [sp, #-48]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    stp     x21, x22, [sp, #32]
    mov     x19, x0
    adrl    x1, r_ws
    str     x19, [x1, #WS_CURLINE]
    ldr     x2, [x19, #SG_V1]
    ldr     w0, [x2, #VX_X]
    ldr     w1, [x2, #VX_Y]
    bl      R_PointToAngle
    mov     w20, w0                     // angle1
    ldr     x2, [x19, #SG_V2]
    ldr     w0, [x2, #VX_X]
    ldr     w1, [x2, #VX_Y]
    bl      R_PointToAngle
    mov     w21, w0                     // angle2
    sub     w3, w20, w21                // span
    mov     w4, #ANG180
    cmp     w3, w4
    b.hs    9f                          // seen from behind
    adrl    x1, r_ws
    str     w20, [x1, #WS_ANGLE1]
    ldrw    w1, r_viewangle
    sub     w20, w20, w1
    sub     w21, w21, w1
    ldrw    w5, r_clipangle
    lsl     w6, w5, #1
    add     w7, w20, w5
    cmp     w7, w6
    b.ls    1f
    sub     w7, w7, w6
    cmp     w7, w3
    b.hs    9f
    mov     w20, w5
1:  sub     w7, w5, w21
    cmp     w7, w6
    b.ls    2f
    sub     w7, w7, w6
    cmp     w7, w3
    b.hs    9f
    neg     w21, w5
2:  mov     w4, #ANG90
    add     w20, w20, w4
    lsr     w20, w20, #ANGLETOFINESHIFT
    add     w21, w21, w4
    lsr     w21, w21, #ANGLETOFINESHIFT
    adrl    x4, r_viewangletox
    ldr     w20, [x4, x20, lsl #2]      // x1
    ldr     w21, [x4, x21, lsl #2]      // x2
    cmp     w20, w21
    b.eq    9f
    // kind of the wall piece
    ldr     x2, [x19, #SG_BACKSECTOR]
    adrl    x1, r_ws
    str     x2, [x1, #WS_BACKSEC]
    cbz     x2, 7f
    ldr     x3, [x1, #WS_FRONTSEC]
    ldr     w4, [x2, #SEC_CEILINGHEIGHT]
    ldr     w5, [x3, #SEC_FLOORHEIGHT]
    cmp     w4, w5
    b.le    7f
    ldr     w6, [x2, #SEC_FLOORHEIGHT]
    ldr     w7, [x3, #SEC_CEILINGHEIGHT]
    cmp     w6, w7
    b.ge    7f
    cmp     w4, w7
    b.ne    6f
    cmp     w6, w5
    b.ne    6f
    ldrh    w4, [x2, #SEC_CEILINGPIC]
    ldrh    w5, [x3, #SEC_CEILINGPIC]
    cmp     w4, w5
    b.ne    6f
    ldrh    w4, [x2, #SEC_FLOORPIC]
    ldrh    w5, [x3, #SEC_FLOORPIC]
    cmp     w4, w5
    b.ne    6f
    ldrh    w4, [x2, #SEC_LIGHTLEVEL]
    ldrh    w5, [x3, #SEC_LIGHTLEVEL]
    cmp     w4, w5
    b.ne    6f
    ldr     x4, [x19, #SG_SIDEDEF]
    ldrh    w4, [x4, #SD_MIDTEXTURE]
    cbz     w4, 9f                      // nothing to see
6:  mov     w0, w20
    sub     w1, w21, #1
    bl      r_clippass
    b       9f
7:  mov     w0, w20
    sub     w1, w21, #1
    bl      r_clipsolid
9:  ldp     x19, x20, [sp, #16]
    ldp     x21, x22, [sp, #32]
    ldp     x29, x30, [sp], #48
    ret

// r_clipsolid(w0 first, w1 last): stretches of a solid or shut piece, then close its columns
r_clipsolid:
    stp     x29, x30, [sp, #-48]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    stp     x21, x22, [sp, #32]
    mov     w19, w0
    mov     w20, w1
    adrl    x21, r_solidsegs
    sub     w3, w19, #1
1:  ldr     w2, [x21, #4]
    cmp     w2, w3
    b.ge    2f
    add     x21, x21, #8
    b       1b
2:  ldr     w2, [x21]
    cmp     w19, w2
    b.ge    .Lcs_bottom
    sub     w3, w2, #1
    cmp     w20, w3
    b.ge    .Lcs_frag
    // entirely visible: insert a new closed area
    mov     w0, w19
    mov     w1, w20
    bl      r_storewallrange
    ldrw    x4, r_newend
    add     x3, x4, #8
    adrl    x5, r_solidsegs_cap_end
    cmp     x3, x5
    b.lo    3f
    adrl    x0, .Lstr_solidsegs
    bl      I_Error
3:  strw    x3, r_newend
4:  cmp     x4, x21
    b.eq    5f
    ldur    x5, [x4, #-8]
    str     x5, [x4]
    sub     x4, x4, #8
    b       4b
5:  stp     w19, w20, [x4]
    b       .Lcs_ret
.Lcs_frag:
    mov     w0, w19
    sub     w1, w2, #1
    bl      r_storewallrange
    str     w19, [x21]
.Lcs_bottom:
    ldr     w2, [x21, #4]
    cmp     w20, w2
    b.le    .Lcs_ret
    mov     x22, x21
6:  ldr     w3, [x22, #8]
    sub     w3, w3, #1
    cmp     w20, w3
    b.lt    7f
    ldr     w0, [x22, #4]
    add     w0, w0, #1
    mov     w1, w3
    bl      r_storewallrange
    add     x22, x22, #8
    ldr     w2, [x22, #4]
    cmp     w20, w2
    b.gt    6b
    str     w2, [x21, #4]
    b       .Lcs_crunch
7:  ldr     w0, [x22, #4]
    add     w0, w0, #1
    mov     w1, w20
    bl      r_storewallrange
    str     w20, [x21, #4]
.Lcs_crunch:
    // removes merged areas; copies one entry too many (§15: one more remains)
    cmp     x22, x21
    b.eq    .Lcs_ret
    ldrw    x3, r_newend
8:  cmp     x22, x3
    add     x22, x22, #8
    b.eq    9f
    ldr     x5, [x22]
    add     x21, x21, #8
    str     x5, [x21]
    b       8b
9:  add     x21, x21, #8
    strw    x21, r_newend
.Lcs_ret:
    ldp     x19, x20, [sp, #16]
    ldp     x21, x22, [sp, #32]
    ldp     x29, x30, [sp], #48
    ret

// r_clippass(w0 first, w1 last): stretches of an open piece; closes nothing
r_clippass:
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    str     x21, [sp, #-16]!
    mov     w19, w0
    mov     w20, w1
    adrl    x21, r_solidsegs
    sub     w3, w19, #1
1:  ldr     w2, [x21, #4]
    cmp     w2, w3
    b.ge    2f
    add     x21, x21, #8
    b       1b
2:  ldr     w2, [x21]
    cmp     w19, w2
    b.ge    4f
    sub     w3, w2, #1
    cmp     w20, w3
    b.ge    3f
    mov     w0, w19
    mov     w1, w20
    bl      r_storewallrange
    b       9f
3:  mov     w0, w19
    sub     w1, w2, #1
    bl      r_storewallrange
4:  ldr     w2, [x21, #4]
    cmp     w20, w2
    b.le    9f
5:  ldr     w3, [x21, #8]
    sub     w3, w3, #1
    cmp     w20, w3
    b.lt    6f
    ldr     w0, [x21, #4]
    add     w0, w0, #1
    mov     w1, w3
    bl      r_storewallrange
    add     x21, x21, #8
    ldr     w2, [x21, #4]
    cmp     w20, w2
    b.le    9f
    b       5b
6:  ldr     w0, [x21, #4]
    add     w0, w0, #1
    mov     w1, w20
    bl      r_storewallrange
9:  ldr     x21, [sp], #16
    ldp     x19, x20, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret

    .section .rodata
.Lcheckcoord:
    .byte 3,0,2,1, 3,0,2,0, 3,1,2,0, 0,0,0,0
    .byte 2,0,2,1, 0,0,0,0, 3,1,3,0, 0,0,0,0
    .byte 2,0,3,1, 2,1,3,1, 2,1,3,0, 0,0,0,0
.Lstr_solidsegs:    .asciz "R_Subsector: solidsegs overflow"
    .text
