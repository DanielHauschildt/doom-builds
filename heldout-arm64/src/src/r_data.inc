// r_data.inc - picture data (chapter 03 §4), included by r_main.S

// sprite definition table entry
.equ SPD_NUMFRAMES, 0
.equ SPD_FRAMES, 8
.equ SPRITEDEF_SIZE, 16
// sprite frame
.equ FR_ROTATE, 0        // w: -1 none, 0 one view, 1 eight views
.equ FR_LUMP, 4          // 8 x w (lump - firstspritelump)
.equ FR_FLIP, 36         // 8 x b
.equ SPRITEFRAME_SIZE, 48
.equ PATCH_PAD, 512      // zero bytes after copied patches and composites (§7: "use 0")

    .text
// ------------------------------------------------------------------ helpers
// r_packname(x0 name) -> x0: 8 chars, upper case, ending at a zero byte (03 §4.3 comparison)
r_packname:
    mov     x1, #0
    mov     x2, #0
1:  ldrb    w3, [x0, x1]
    cbz     w3, 9f
    sub     w4, w3, #'a'
    cmp     w4, #25
    b.hi    2f
    sub     w3, w3, #32
2:  lsl     x4, x1, #3
    lsl     x3, x3, x4
    orr     x2, x2, x3
    add     x1, x1, #1
    cmp     x1, #8
    b.lo    1b
9:  mov     x0, x2
    ret

// r_copyname(x0 src) -> x0 = r_namebuf holding up to 8 chars and a zero byte
r_copyname:
    adrl    x1, r_namebuf
    mov     x2, #0
1:  ldrb    w3, [x0, x2]
    strb    w3, [x1, x2]
    cbz     w3, 2f
    add     x2, x2, #1
    cmp     x2, #8
    b.lo    1b
2:  strb    wzr, [x1, x2]
    mov     x0, x1
    ret

// ------------------------------------------------------------------ R_InitData
r_initdata:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    bl      r_inittextures
    // flats (03 §4.4)
    adrl    x0, .Lstr_fstart
    bl      W_GetNumForName
    add     w0, w0, #1
    strw    w0, firstflat
    adrl    x0, .Lstr_fend
    bl      W_GetNumForName
    sub     w0, w0, #1
    ldrw    w1, firstflat
    sub     w0, w0, w1
    add     w0, w0, #1
    strw    w0, numflats
    add     w0, w0, #1
    lsl     x0, x0, #2
    bl      Z_Malloc
    strw    x0, flattranslation
    ldrw    w1, numflats
    mov     w2, #0
1:  cmp     w2, w1
    b.gt    2f
    str     w2, [x0, x2, lsl #2]
    add     w2, w2, #1
    b       1b
    // sprite lumps (03 §1.3)
2:  adrl    x0, .Lstr_sstart
    bl      W_GetNumForName
    add     w0, w0, #1
    strw    w0, r_firstspritelump
    adrl    x0, .Lstr_send
    bl      W_GetNumForName
    sub     w0, w0, #1
    strw    w0, r_lastspritelump
    // light tables (03 §4.6)
    adrl    x0, .Lstr_colormap
    bl      W_CacheLumpName
    strw    x0, colormaps
    ldp     x29, x30, [sp], #16
    ret

// ------------------------------------------------------------------ wall textures (03 §4.2)
r_inittextures:
    fenter
    // PNAMES
    adrl    x0, .Lstr_pnames
    bl      W_CacheLumpName
    mov     x21, x0
    ldr     w20, [x21]                  // number of patch names
    strw    w20, r_numpatches
    add     x21, x21, #4
    lsl     x0, x20, #2
    add     x0, x0, #16
    bl      Z_Malloc
    mov     x19, x0
    strw    x19, r_patchlookup
    lsl     x0, x20, #3
    add     x0, x0, #16
    bl      Z_Malloc
    strw    x0, r_patchcopies
    mov     w22, #0
1:  cmp     w22, w20
    b.ge    2f
    add     x0, x21, x22, lsl #3
    bl      W_CheckNumForName
    str     w0, [x19, x22, lsl #2]
    add     w22, w22, #1
    b       1b
2:  // TEXTURE1 and TEXTURE2
    adrl    x0, .Lstr_texture1
    bl      W_GetNumForName
    mov     w22, w0
    bl      W_CacheLumpNum
    strw    x0, r_maptex1
    ldr     w23, [x0]                   // numtextures1
    mov     w0, w22
    bl      W_LumpLength
    strw    w0, r_maxoff1
    mov     w24, #0                     // numtextures2
    adrl    x0, .Lstr_texture2
    bl      W_CheckNumForName
    cmn     w0, #1
    b.eq    3f
    mov     w22, w0
    bl      W_CacheLumpNum
    strw    x0, r_maptex2
    ldr     w24, [x0]
    mov     w0, w22
    bl      W_LumpLength
    strw    w0, r_maxoff2
3:  add     w25, w23, w24
    strw    w25, numtextures
    // arrays
    add     w0, w25, #1
    lsl     x0, x0, #2
    bl      Z_Malloc
    strw    x0, textureheight
    add     w0, w25, #1
    lsl     x0, x0, #2
    bl      Z_Malloc
    strw    x0, texturetranslation
    add     w0, w25, #1
    lsl     x0, x0, #2
    bl      Z_Malloc
    strw    x0, r_texwidthmask
    add     w0, w25, #1
    lsl     x0, x0, #3
    bl      Z_Malloc
    strw    x0, r_texcols
    add     w0, w25, #1
    lsl     x0, x0, #3
    bl      Z_Malloc
    strw    x0, r_texcomp
    add     w0, w25, #1
    lsl     x0, x0, #3
    bl      Z_Malloc
    strw    x0, r_texcompend
    add     w0, w25, #1
    lsl     x0, x0, #3
    bl      Z_Malloc
    strw    x0, r_texnames
    add     w0, w25, #1
    lsl     x0, x0, #3
    bl      Z_Malloc
    strw    x0, r_texdef
    // each texture
    ldrw    x26, r_maptex1
    ldrw    w27, r_maxoff1
    add     x28, x26, #4                // directory
    mov     w22, #0                     // i
4:  cmp     w22, w25
    b.ge    8f
    cmp     w22, w23
    b.ne    5f
    ldrw    x26, r_maptex2
    ldrw    w27, r_maxoff2
    add     x28, x26, #4
5:  ldr     w0, [x28], #4               // offset
    cmp     w0, w27
    b.le    6f
    adrl    x0, .Lstr_baddir
    bl      I_Error
6:  add     x20, x26, w0, sxtw          // maptexture
    ldrw    x1, r_texdef
    str     x20, [x1, x22, lsl #3]
    mov     x0, x20
    bl      r_packname
    ldrw    x1, r_texnames
    str     x0, [x1, x22, lsl #3]
    // every patch must exist
    ldrsh   w24, [x20, #20]
    mov     w21, #0
7:  cmp     w21, w24
    b.ge    71f
    mov     w0, #10
    madd    w0, w21, w0, w0
    add     x0, x20, x0
    ldrsh   w0, [x0, #22-10+4]
    ldr     w0, [x19, w0, sxtw #2]
    cmn     w0, #1
    b.ne    70f
    mov     x0, x20
    bl      r_copyname
    mov     x1, x0
    adrl    x0, .Lstr_missingpatch
    bl      I_Error
70: add     w21, w21, #1
    b       7b
71: // width mask: largest power of two not above the width, minus 1
    ldrsh   w0, [x20, #12]
    mov     w1, #1
72: lsl     w2, w1, #1
    cmp     w2, w0
    b.gt    73f
    mov     w1, w2
    b       72b
73: sub     w1, w1, #1
    ldrw    x2, r_texwidthmask
    str     w1, [x2, x22, lsl #2]
    ldrsh   w0, [x20, #14]
    lsl     w0, w0, #16
    ldrw    x2, textureheight
    str     w0, [x2, x22, lsl #2]
    add     w22, w22, #1
    b       4b
8:  // columns of every texture
    mov     w22, #0
9:  cmp     w22, w25
    b.ge    10f
    mov     w0, w22
    bl      r_generatelookup
    add     w22, w22, #1
    b       9b
10: ldrw    x0, texturetranslation
    mov     w1, #0
11: str     w1, [x0, x1, lsl #2]
    add     w1, w1, #1
    cmp     w1, w25
    b.le    11b
    fexit

// r_getpatch(w0 index in PNAMES) -> x0: copy of the patch lump followed by PATCH_PAD zero bytes
r_getpatch:
    stp     x29, x30, [sp, #-48]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    stp     x21, x22, [sp, #32]
    ldrw    x1, r_patchcopies
    add     x19, x1, w0, sxtw #3
    sxtw    x2, w0
    ldr     x0, [x19]
    cbnz    x0, 9f
    ldrw    x1, r_patchlookup
    ldr     w20, [x1, x2, lsl #2]
    mov     w0, w20
    bl      W_LumpLength
    mov     w21, w0
    add     x0, x21, #PATCH_PAD
    bl      Z_Malloc
    mov     x22, x0
    mov     w0, w20
    bl      W_CacheLumpNum
    mov     x1, x0
    mov     x0, x22
    mov     x2, x21
    bl      memcpy
    str     x22, [x19]
    mov     x0, x22
9:  ldp     x19, x20, [sp, #16]
    ldp     x21, x22, [sp, #32]
    ldp     x29, x30, [sp], #48
    ret

// r_generatelookup(w0 texture): how the columns are made (03 §4.2), the put-together columns,
// and the table of column pointers that walls read (09 §7)
r_generatelookup:
    fenter
    sub     sp, sp, #16
    mov     w19, w0
    ldrw    x1, r_texdef
    ldr     x20, [x1, x19, lsl #3]
    ldrsh   w21, [x20, #12]             // width
    ldrsh   w22, [x20, #14]             // height
    ldrsh   w23, [x20, #20]             // patch count
    adrl    x24, r_lk_count
    adrl    x25, r_lk_kind
    adrl    x26, r_lk_ofs
    adrl    x27, r_lk_ptr
    mov     w0, #0
1:  cmp     w0, w21
    b.ge    2f
    strb    wzr, [x24, x0]
    strb    wzr, [x25, x0]
    str     wzr, [x26, x0, lsl #2]
    add     w0, w0, #1
    b       1b
2:  // every patch: count and last patch of each column
    mov     w28, #0
3:  cmp     w28, w23
    b.ge    6f
    mov     w0, #10
    mul     w0, w28, w0
    add     x0, x0, #22
    add     x1, x20, x0
    str     x1, [sp]                    // mpatch
    ldrsh   w0, [x1, #4]
    bl      r_getpatch
    ldr     x1, [sp]
    ldrsh   w2, [x1]                    // x1 = originx
    ldrsh   w3, [x0]                    // patch width
    add     w3, w3, w2                  // x2
    cmp     w3, w21
    csel    w3, w21, w3, gt
    cmp     w2, #0
    csel    w4, wzr, w2, lt             // x
    mov     w9, #1
4:  cmp     w4, w3
    b.ge    5f
    ldrb    w5, [x24, x4]
    add     w5, w5, #1                  // 8 bits: 256 patches count as none
    strb    w5, [x24, x4]
    strb    w9, [x25, x4]               // kind 1: one patch
    sub     w5, w4, w2
    add     x6, x0, #8
    ldr     w5, [x6, w5, sxtw #2]
    add     w5, w5, #3
    and     w5, w5, #0xffff             // only 16 bits of the position are kept
    add     x5, x0, x5
    str     x5, [x27, x4, lsl #3]
    add     w4, w4, #1
    b       4b
5:  add     w28, w28, #1
    b       3b
6:  // put-together columns
    mov     w28, #0                     // composite size
    mov     w0, #0
7:  cmp     w0, w21
    b.ge    9f
    ldrb    w1, [x24, x0]
    cbnz    w1, 71f
    // a column without a patch: message, and the rest of the steps stop
    mov     x0, x20
    bl      r_copyname
    mov     x1, x0
    adrl    x0, .Lstr_nopatch
    bl      I_Printf
    b       9f
71: cmp     w1, #1
    b.ls    8f
    mov     w2, #2
    strb    w2, [x25, x0]
    str     w28, [x26, x0, lsl #2]
    mov     w2, #0x10000
    sub     w2, w2, w22
    cmp     w28, w2
    b.le    72f
    mov     w1, w19
    adrl    x0, .Lstr_toobig
    bl      I_Error
72: add     w28, w28, w22
8:  add     w0, w0, #1
    b       7b
9:  // composite block: columns, then the values that follow it (09 §7)
    add     w0, w28, #7
    and     w0, w0, #~7                 // n
    str     w0, [sp, #8]
    add     w0, w0, #16+PATCH_PAD
    bl      Z_Malloc
    add     x0, x0, #16                 // cb
    ldr     w1, [sp, #8]
    add     x2, x0, x1
    add     w3, w1, #40
    str     w3, [x2]
    mov     w3, #1
    str     w3, [x2, #16]
    mov     w3, #0x4A11
    movk    w3, #0x1D, lsl #16
    str     w3, [x2, #20]
    ldrw    x1, r_texcomp
    str     x0, [x1, x19, lsl #3]
    add     x2, x0, x28
    ldrw    x1, r_texcompend
    str     x2, [x1, x19, lsl #3]
    str     x0, [sp, #8]                // cb
    // draw the patches into the put-together columns, in the order of the texture
    mov     w28, #0
10: cmp     w28, w23
    b.ge    14f
    mov     w0, #10
    mul     w0, w28, w0
    add     x0, x0, #22
    add     x1, x20, x0
    str     x1, [sp]
    ldrsh   w0, [x1, #4]
    bl      r_getpatch
    ldr     x1, [sp]
    ldrsh   w2, [x1]                    // originx
    ldrsh   w6, [x1, #2]                // originy
    ldrsh   w3, [x0]
    add     w3, w3, w2
    cmp     w3, w21
    csel    w3, w21, w3, gt
    cmp     w2, #0
    csel    w4, wzr, w2, lt
11: cmp     w4, w3
    b.ge    13f
    ldrb    w5, [x25, x4]
    cmp     w5, #2
    b.ne    12f
    // R_DrawColumnInCache
    sub     w5, w4, w2
    add     x7, x0, #8
    ldrsw   x5, [x7, w5, sxtw #2]
    add     x5, x0, x5                  // patch column
    ldr     x7, [sp, #8]
    ldr     w8, [x26, x4, lsl #2]
    add     x7, x7, x8                  // cache
111:ldrb    w8, [x5]                    // row of the strip
    cmp     w8, #255
    b.eq    12f
    ldrb    w9, [x5, #1]                // count
    add     w10, w6, w8                 // position
    mov     w11, w9
    cmp     w10, #0
    b.ge    112f
    add     w11, w11, w10
    mov     w10, #0
112:add     w12, w10, w11
    cmp     w12, w22
    b.le    113f
    sub     w11, w22, w10
113:cmp     w11, #0
    b.le    115f
    add     x12, x5, #3
    add     x13, x7, w10, sxtw
114:ldrb    w14, [x12], #1
    strb    w14, [x13], #1
    subs    w11, w11, #1
    b.gt    114b
115:add     x5, x5, x9
    add     x5, x5, #4
    b       111b
12: add     w4, w4, #1
    b       11b
13: add     w28, w28, #1
    b       10b
14: // column pointers
    cmp     w21, #1
    csinc   w0, w21, wzr, ge
    lsl     x0, x0, #3
    bl      Z_Malloc
    ldrw    x1, r_texcols
    str     x0, [x1, x19, lsl #3]
    ldr     x1, [sp, #8]                // cb
    str     x1, [x0]
    mov     w2, #0
15: cmp     w2, w21
    b.ge    17f
    ldrb    w3, [x25, x2]
    cmp     w3, #1
    b.ne    16f
    ldr     x4, [x27, x2, lsl #3]
    str     x4, [x0, x2, lsl #3]
    b       161f
16: ldr     w4, [x26, x2, lsl #2]
    add     x4, x1, x4
    str     x4, [x0, x2, lsl #3]
161:add     w2, w2, #1
    b       15b
17: add     sp, sp, #16
    fexit

// ------------------------------------------------------------------ texture numbers (03 §4.3)
func R_CheckTextureNumForName
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    ldrb    w1, [x0]
    cmp     w1, #'-'
    b.eq    8f
    bl      r_packname
    ldrw    x1, r_texnames
    ldrw    w2, numtextures
    mov     w3, #0
1:  cmp     w3, w2
    b.ge    9f
    ldr     x4, [x1, x3, lsl #3]
    cmp     x4, x0
    b.eq    2f
    add     w3, w3, #1
    b       1b
2:  mov     w0, w3
    ldp     x29, x30, [sp], #16
    ret
8:  mov     w0, #0
    ldp     x29, x30, [sp], #16
    ret
9:  mov     w0, #-1
    ldp     x29, x30, [sp], #16
    ret

func R_TextureNumForName
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    str     x0, [sp, #16]
    bl      R_CheckTextureNumForName
    cmn     w0, #1
    b.eq    1f
    ldp     x29, x30, [sp], #32
    ret
1:  ldr     x0, [sp, #16]
    bl      r_copyname
    mov     x1, x0
    adrl    x0, .Lstr_texnotfound
    bl      I_Error

// flats (03 §4.4): last lump with the name, minus the first flat
func R_FlatNumForName
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    str     x0, [sp, #16]
    bl      W_CheckNumForName
    cmn     w0, #1
    b.eq    1f
    ldrw    w1, firstflat
    sub     w0, w0, w1
    ldp     x29, x30, [sp], #32
    ret
1:  ldr     x0, [sp, #16]
    bl      r_copyname
    mov     x1, x0
    adrl    x0, .Lstr_flatnotfound
    bl      I_Error

// ------------------------------------------------------------------ player colors (03 §4.7, 09 §12.2)
r_inittranslationtables:
    adrl    x0, r_translationtables
    mov     w1, #0
1:  mov     w2, w1
    mov     w3, w1
    mov     w4, w1
    sub     w5, w1, #0x70
    cmp     w5, #0x0f
    b.hi    2f
    add     w2, w5, #0x60
    add     w3, w5, #0x40
    add     w4, w5, #0x20
2:  strb    w2, [x0, x1]
    add     x6, x0, #256
    strb    w3, [x6, x1]
    add     x6, x0, #512
    strb    w4, [x6, x1]
    add     w1, w1, #1
    cmp     w1, #256
    b.lo    1b
    ret

// ------------------------------------------------------------------ sprites (03 §4.5)
// r_upper4(x0 name) -> w0: first four chars, upper case
r_upper4:
    mov     w1, #0
    mov     w2, #0
1:  ldrb    w3, [x0, x1]
    sub     w4, w3, #'a'
    cmp     w4, #25
    b.hi    2f
    sub     w3, w3, #32
2:  lsl     w4, w1, #3
    lsl     w3, w3, w4
    orr     w2, w2, w3
    add     w1, w1, #1
    cmp     w1, #4
    b.lo    1b
    mov     w0, w2
    ret

r_initsprites:
    fenter
    mov     w20, #0                     // sprite number
1:  cmp     w20, #NUMSPRITES
    b.ge    20f
    adrl    x0, sprnames
    add     x0, x0, x20, lsl #2
    // name for messages
    adrl    x1, r_sprname
    ldr     w2, [x0]
    str     w2, [x1]
    strb    wzr, [x1, #4]
    bl      r_upper4
    mov     w21, w0
    adrl    x0, r_sprtemp
    mov     w1, #0xff
    mov     x2, #29*SPRITEFRAME_SIZE
    bl      memset
    mov     w0, #-1
    strw    w0, r_maxframe
    ldrw    w22, r_firstspritelump
    ldrw    w23, r_lastspritelump
2:  cmp     w22, w23
    b.gt    4f
    mov     w0, w22
    bl      W_LumpName
    mov     x24, x0
    bl      r_upper4
    cmp     w0, w21
    b.ne    3f
    ldrb    w1, [x24, #4]
    sub     w1, w1, #'A'
    ldrb    w2, [x24, #5]
    sub     w2, w2, #'0'
    mov     w0, w22
    mov     w3, #0
    bl      r_installspritelump
    ldrb    w1, [x24, #6]
    cbz     w1, 3f
    sub     w1, w1, #'A'
    ldrb    w2, [x24, #7]
    sub     w2, w2, #'0'
    mov     w0, w22
    mov     w3, #1
    bl      r_installspritelump
3:  add     w22, w22, #1
    b       2b
4:  adrl    x19, r_sprites
    add     x19, x19, x20, lsl #4
    ldrw    w25, r_maxframe
    cmn     w25, #1
    b.ne    5f
    str     wzr, [x19, #SPD_NUMFRAMES]
    b       19f
5:  add     w25, w25, #1
    // check every frame
    adrl    x26, r_sprtemp
    mov     w27, #0
6:  cmp     w27, w25
    b.ge    10f
    mov     w0, #SPRITEFRAME_SIZE
    umaddl  x0, w27, w0, x26
    ldr     w1, [x0, #FR_ROTATE]
    cmn     w1, #1
    b.ne    7f
    adrl    x0, .Lstr_nopatches
    b       11f
7:  cmp     w1, #1
    b.ne    9f
    mov     w2, #0
8:  add     x3, x0, #FR_LUMP
    ldr     w3, [x3, x2, lsl #2]
    cmn     w3, #1
    b.ne    81f
    adrl    x0, .Lstr_missingrot
    b       11f
81: add     w2, w2, #1
    cmp     w2, #8
    b.lo    8b
9:  add     w27, w27, #1
    b       6b
11: adrl    x1, r_sprname
    add     w2, w27, #'A'
    bl      I_Error
10: str     w25, [x19, #SPD_NUMFRAMES]
    mov     w0, #SPRITEFRAME_SIZE
    mul     w0, w25, w0
    mov     w24, w0
    bl      Z_Malloc
    str     x0, [x19, #SPD_FRAMES]
    mov     x1, x26
    mov     x2, x24
    bl      memcpy
19: add     w20, w20, #1
    b       1b
20: fexit

// r_installspritelump(w0 lump, w1 frame, w2 view, w3 mirrored)
r_installspritelump:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    cmp     w1, #29
    b.hs    90f
    cmp     w2, #8
    b.hi    90f
    ldrw    w4, r_maxframe
    cmp     w1, w4
    b.le    1f
    strw    w1, r_maxframe
1:  adrl    x5, r_sprtemp
    mov     w6, #SPRITEFRAME_SIZE
    umaddl  x5, w1, w6, x5
    ldr     w6, [x5, #FR_ROTATE]
    ldrw    w7, r_firstspritelump
    sub     w0, w0, w7
    cbnz    w2, 4f
    // view 0: used for all eight views
    cbz     w6, 91f
    cmp     w6, #1
    b.eq    92f
    str     wzr, [x5, #FR_ROTATE]
    mov     w8, #0
2:  add     x9, x5, #FR_LUMP
    str     w0, [x9, x8, lsl #2]
    add     x9, x5, #FR_FLIP
    strb    w3, [x9, x8]
    add     w8, w8, #1
    cmp     w8, #8
    b.lo    2b
    ldp     x29, x30, [sp], #16
    ret
4:  cbz     w6, 92f
    mov     w8, #1
    str     w8, [x5, #FR_ROTATE]
    sub     w2, w2, #1
    add     x9, x5, #FR_LUMP
    ldr     w8, [x9, x2, lsl #2]
    cmn     w8, #1
    b.ne    93f
    str     w0, [x9, x2, lsl #2]
    add     x9, x5, #FR_FLIP
    strb    w3, [x9, x2]
    ldp     x29, x30, [sp], #16
    ret
90: mov     w1, w0
    adrl    x0, .Lstr_badframe
    bl      I_Error
91: adrl    x0, .Lstr_multirot0
    b       94f
92: adrl    x0, .Lstr_rotand0
    b       94f
93: adrl    x0, .Lstr_tworot
94: add     w2, w1, #'A'
    adrl    x1, r_sprname
    bl      I_Error

    .section .rodata
.Lstr_fstart:       .asciz "F_START"
.Lstr_fend:         .asciz "F_END"
.Lstr_sstart:       .asciz "S_START"
.Lstr_send:         .asciz "S_END"
.Lstr_colormap:     .asciz "COLORMAP"
.Lstr_pnames:       .asciz "PNAMES"
.Lstr_texture1:     .asciz "TEXTURE1"
.Lstr_texture2:     .asciz "TEXTURE2"
.Lstr_baddir:       .asciz "R_InitTextures: bad texture directory"
.Lstr_missingpatch: .asciz "R_InitTextures: Missing patch in texture %s"
.Lstr_nopatch:      .asciz "R_GenerateLookup: column without a patch (%s)\n"
.Lstr_toobig:       .asciz "R_GenerateLookup: texture %i is >64k"
.Lstr_texnotfound:  .asciz "R_TextureNumForName: %s not found"
.Lstr_flatnotfound: .asciz "R_FlatNumForName: %s not found"
.Lstr_badframe:     .asciz "R_InstallSpriteLump: Bad frame characters in lump %i"
.Lstr_multirot0:    .asciz "R_InitSprites: Sprite %s frame %c has multip rot=0 lump"
.Lstr_rotand0:      .asciz "R_InitSprites: Sprite %s frame %c has rotations and a rot=0 lump"
.Lstr_tworot:       .asciz "R_InitSprites: Sprite %s : %c has two lumps mapped to it"
.Lstr_nopatches:    .asciz "R_InitSprites: No patches found for %s frame %c"
.Lstr_missingrot:   .asciz "R_InitSprites: Sprite %s frame %c is missing rotations"

    .bss
    .balign 16
r_patchlookup:      .quad 0
r_patchcopies:      .quad 0
r_maptex1:          .quad 0
r_maptex2:          .quad 0
r_texwidthmask:     .quad 0     // w per texture
r_texcols:          .quad 0     // x per texture: x per column (pointer to the column's first pixel)
r_texcomp:          .quad 0     // x per texture: start of the put-together columns
r_texcompend:       .quad 0     // x per texture: end of the put-together columns
r_texnames:         .quad 0     // packed upper-case names
r_texdef:           .quad 0     // pointer to the TEXTUREx entry
r_numpatches:       .word 0
r_maxoff1:          .word 0
r_maxoff2:          .word 0
r_firstspritelump:  .word 0
r_lastspritelump:   .word 0
r_maxframe:         .word 0
r_namebuf:          .space 16
r_sprname:          .space 8
    .balign 16
r_sprites:          .space SPRITEDEF_SIZE*NUMSPRITES
r_sprtemp:          .space SPRITEFRAME_SIZE*29
    .balign 16
r_lk_count:         .space 32768
r_lk_kind:          .space 32768
r_lk_ofs:           .space 4*32768
r_lk_ptr:           .space 8*32768
    .text
