# r_data.s - textures, flats, sprite lumps, colormaps (spec 03 §4, 09 §7)
.include "defs.inc"

# private texture structure (allocated per texture)
.equ TX_NAME, 0         # 8 bytes as in the lump
.equ TX_KEY, 8          # d  W_NameKey of the name
.equ TX_WIDTH, 16       # w
.equ TX_HEIGHT, 20      # w
.equ TX_PATCHCOUNT, 24  # w
.equ TX_WIDTHMASK, 28   # w
.equ TX_COLPTRS, 32     # d  -> width pointers to column bytes
.equ TX_COMPOSITE, 40   # d  -> put-together columns (+ fake bytes)
.equ TX_COMPSIZE, 48    # w  size of the put-together columns
.equ TX_COLLUMP, 56     # d  -> width halves
.equ TX_COLOFS, 64      # d  -> width halves (unsigned)
.equ TX_PATCHES, 72     # 16 bytes each: originx w, originy w, lump w
.equ SIZEOF_TXPATCH, 16

# t0 <- data pointer of lump in register \r (clobbers t1)
.macro LUMPDATA rd, r
    la \rd, lumpinfo
    ld \rd, 0(\rd)
    li t1, SIZEOF_LUMPINFO
    mul t1, t1, \r
    add \rd, \rd, t1
    ld \rd, LI_DATA(\rd)
.endm

.section .text

.globl R_InitData
R_InitData:
    FENTER 1
    call R_InitTextures
    call R_InitFlats
    call R_InitSpriteLumps
    la a0, rdt_colormap
    call W_CacheLumpName
    la t0, colormaps
    sd a0, 0(t0)
    call R_InitSprites
    FLEAVE 1

# ---------------------------------------------------------------- textures
R_InitTextures:
    FENTER 12
    addi sp, sp, -48
    # PNAMES
    la a0, rdt_pnames
    call W_CacheLumpName
    mv s0, a0
    lw s1, 0(s0)                # nummappatches
    sw s1, 0(sp)
    slli a0, s1, 2
    addi a0, a0, 4
    call Z_Malloc
    mv s2, a0                   # patchlookup
    sd s2, 8(sp)
    li s3, 0
1:  bge s3, s1, 2f
    slli a0, s3, 3
    add a0, a0, s0
    addi a0, a0, 4
    call W_CheckNumForName
    slli t0, s3, 2
    add t0, t0, s2
    sw a0, 0(t0)
    addiw s3, s3, 1
    j 1b
2:  # TEXTURE1
    la a0, rdt_texture1
    call W_GetNumForName
    mv s3, a0
    call W_CacheLumpNum
    mv s4, a0                   # maptex1
    mv a0, s3
    call W_LumpLength
    mv s5, a0                   # maxoff1
    lw s6, 0(s4)                # numtextures1
    li s7, 0                    # maptex2
    li s8, 0                    # maxoff2
    li s9, 0                    # numtextures2
    la a0, rdt_texture2
    call W_CheckNumForName
    bltz a0, 3f
    mv s3, a0
    call W_CacheLumpNum
    mv s7, a0
    mv a0, s3
    call W_LumpLength
    mv s8, a0
    lw s9, 0(s7)
3:  addw s10, s6, s9            # numtextures
    la t0, numtextures
    sw s10, 0(t0)
    slli a0, s10, 3
    addi a0, a0, 8
    call Z_Malloc
    la t0, textures
    sd a0, 0(t0)
    slli a0, s10, 2
    addi a0, a0, 4
    call Z_Malloc
    la t0, textureheight
    sd a0, 0(t0)
    slli a0, s10, 2
    addi a0, a0, 8
    call Z_Malloc
    la t0, texturetranslation
    sd a0, 0(t0)
    li t1, 0
4:  bgt t1, s10, 5f
    slli t2, t1, 2
    add t2, t2, a0
    sw t1, 0(t2)
    addiw t1, t1, 1
    j 4b
5:  li s11, 0                   # i
6:  bge s11, s10, 20f
    # directory entry
    mv s0, s4                   # maptex
    mv s1, s5                   # maxoff
    mv t0, s11
    blt s11, s6, 7f
    mv s0, s7
    mv s1, s8
    subw t0, s11, s6
7:  slli t0, t0, 2
    add t0, t0, s0
    lw t0, 4(t0)                # offset
    ble t0, s1, 8f
    FATAL "R_InitTextures: bad texture directory"
8:  add s3, s0, t0              # mtexture
    lh s2, 20(s3)               # patchcount
    slli a0, s2, 4
    addi a0, a0, TX_PATCHES
    call Z_Malloc
    mv s1, a0                   # texture
    la t0, textures
    ld t0, 0(t0)
    slli t1, s11, 3
    add t0, t0, t1
    sd s1, 0(t0)
    ld t0, 0(s3)
    sd t0, TX_NAME(s1)
    mv a0, s3
    call W_NameKey
    sd a0, TX_KEY(s1)
    lh t0, 12(s3)
    sw t0, TX_WIDTH(s1)
    lh t0, 14(s3)
    sw t0, TX_HEIGHT(s1)
    sw s2, TX_PATCHCOUNT(s1)
    slliw t0, t0, 16
    la t1, textureheight
    ld t1, 0(t1)
    slli t2, s11, 2
    add t1, t1, t2
    sw t0, 0(t1)
    # patches
    li t3, 0
    addi t4, s3, 22
    addi t5, s1, TX_PATCHES
    lw a2, 0(sp)                # nummappatches
    ld a3, 8(sp)                # patchlookup
9:  bge t3, s2, 11f
    lh t0, 0(t4)
    sw t0, 0(t5)
    lh t0, 2(t4)
    sw t0, 4(t5)
    lh t0, 4(t4)
    li t1, -1
    bltz t0, 10f
    bge t0, a2, 10f
    slli t0, t0, 2
    add t0, t0, a3
    lw t1, 0(t0)
10: sw t1, 8(t5)
    bgez t1, 12f
    addi a1, sp, 16
    ld t0, TX_NAME(s1)
    sd t0, 0(a1)
    sb zero, 8(a1)
    la a0, rdt_msg_missing
    call I_Error
12: addi t4, t4, 10
    addi t5, t5, SIZEOF_TXPATCH
    addiw t3, t3, 1
    j 9b
11: # column arrays
    lw a0, TX_WIDTH(s1)
    bgtz a0, 13f
    li a0, 1
13: slli a0, a0, 1
    addi a0, a0, 8
    call Z_Malloc
    sd a0, TX_COLLUMP(s1)
    lw a0, TX_WIDTH(s1)
    bgtz a0, 14f
    li a0, 1
14: slli a0, a0, 1
    addi a0, a0, 8
    call Z_Malloc
    sd a0, TX_COLOFS(s1)
    lw t0, TX_WIDTH(s1)
    li t1, 1
15: slliw t2, t1, 1
    bgt t2, t0, 16f
    mv t1, t2
    j 15b
16: addiw t1, t1, -1
    sw t1, TX_WIDTHMASK(s1)
    addiw s11, s11, 1
    j 6b
20: # lookups, composites and column pointers
    li s11, 0
21: bge s11, s10, 22f
    mv a0, s11
    call R_GenerateLookup
    mv a0, s11
    call R_GenerateComposite
    addiw s11, s11, 1
    j 21b
22: addi sp, sp, 48
    FLEAVE 12

# R_GenerateLookup(texnum)
R_GenerateLookup:
    FENTER 9
    addi sp, sp, -16
    mv s8, a0
    la t0, textures
    ld t0, 0(t0)
    slli t1, a0, 3
    add t0, t0, t1
    ld s0, 0(t0)                # texture
    lw s1, TX_WIDTH(s0)
    ld s2, TX_COLLUMP(s0)
    ld s3, TX_COLOFS(s0)
    # clear patch counts
    la a0, rdt_patchcount
    li a1, 0
    mv a2, s1
    bgtz a2, 1f
    li a2, 0
1:  call memset
    lw s4, TX_PATCHCOUNT(s0)
    addi s5, s0, TX_PATCHES
2:  blez s4, 6f
    lw t2, 8(s5)                # lump
    LUMPDATA t0, t2
    lw t3, 0(s5)                # x1
    lh t4, 0(t0)
    addw t4, t4, t3             # x2
    ble t4, s1, 3f
    mv t4, s1
3:  mv t5, t3                   # x
    bgez t5, 4f
    li t5, 0
4:  bge t5, t4, 5f
    la a0, rdt_patchcount
    add a0, a0, t5
    lbu a1, 0(a0)
    addi a1, a1, 1
    sb a1, 0(a0)
    slli a0, t5, 1
    add a1, a0, s2
    sh t2, 0(a1)
    subw a1, t5, t3
    slli a1, a1, 2
    add a1, a1, t0
    lw a1, 8(a1)
    addiw a1, a1, 3
    add a0, a0, s3
    sh a1, 0(a0)
    addiw t5, t5, 1
    j 4b
5:  addi s5, s5, SIZEOF_TXPATCH
    addiw s4, s4, -1
    j 2b
6:  li s6, 0                    # compositesize
    li s7, 0                    # x
    lw s4, TX_HEIGHT(s0)
7:  bge s7, s1, 9f
    la t0, rdt_patchcount
    add t0, t0, s7
    lbu t0, 0(t0)
    bnez t0, 8f
    ld t0, TX_NAME(s0)
    sd t0, 0(sp)
    sb zero, 8(sp)
    la a0, rdt_msg_nopatch
    mv a1, sp
    call I_Printf
    j 9f
8:  li t1, 1
    beq t0, t1, 10f
    slli t0, s7, 1
    add t1, t0, s2
    li t2, -1
    sh t2, 0(t1)
    add t1, t0, s3
    sh s6, 0(t1)
    li t0, 0x10000
    subw t0, t0, s4
    ble s6, t0, 11f
    la a0, rdt_msg_64k
    mv a1, s8
    call I_Error
11: addw s6, s6, s4
10: addiw s7, s7, 1
    j 7b
9:  sw s6, TX_COMPSIZE(s0)
    addi sp, sp, 16
    FLEAVE 9

# R_GenerateComposite(texnum): put-together columns, fake bytes after them, column pointers
R_GenerateComposite:
    FENTER 12
    la t0, textures
    ld t0, 0(t0)
    slli t1, a0, 3
    add t0, t0, t1
    ld s0, 0(t0)                # texture
    lw s1, TX_WIDTH(s0)
    ld s2, TX_COLLUMP(s0)
    ld s3, TX_COLOFS(s0)
    lw s4, TX_HEIGHT(s0)
    lw t0, TX_COMPSIZE(s0)
    addiw s5, t0, 7
    andi s5, s5, -8             # n
    addi a0, s5, 1024
    call Z_Malloc
    sd a0, TX_COMPOSITE(s0)
    mv s6, a0
    add t0, s6, s5
    addiw t1, s5, 40
    sw t1, 0(t0)
    li t1, 1
    sw t1, 16(t0)
    li t1, 0x1D4A11
    sw t1, 20(t0)
    lw s7, TX_PATCHCOUNT(s0)
    addi s8, s0, TX_PATCHES
1:  blez s7, 7f
    lw t2, 8(s8)
    LUMPDATA s9, t2             # realpatch
    lw s10, 0(s8)               # x1
    lh s11, 0(s9)
    addw s11, s11, s10          # x2
    ble s11, s1, 2f
    mv s11, s1
2:  mv s5, s10                  # x
    bgez s5, 3f
    li s5, 0
3:  bge s5, s11, 6f
    slli t0, s5, 1
    add t1, t0, s2
    lh t1, 0(t1)
    bgez t1, 5f
    add t1, t0, s3
    lhu t1, 0(t1)
    add a1, s6, t1              # cache
    subw t0, s5, s10
    slli t0, t0, 2
    add t0, t0, s9
    lwu t0, 8(t0)
    add a0, s9, t0              # patch column
    lw a2, 4(s8)                # originy
    mv a3, s4                   # cacheheight
    call rdt_DrawColumnInCache
5:  addiw s5, s5, 1
    j 3b
6:  addi s8, s8, SIZEOF_TXPATCH
    addiw s7, s7, -1
    j 1b
7:  # column pointers
    mv a0, s1
    bgtz a0, 8f
    li a0, 1
8:  slli a0, a0, 3
    call Z_Malloc
    sd a0, TX_COLPTRS(s0)
    mv s7, a0
    li s5, 0
9:  bge s5, s1, 12f
    slli t0, s5, 1
    add t1, t0, s2
    lh t2, 0(t1)
    add t1, t0, s3
    lhu t3, 0(t1)
    blez t2, 10f
    LUMPDATA t4, t2
    add t4, t4, t3
    j 11f
10: add t4, s6, t3
11: slli t0, s5, 3
    add t0, t0, s7
    sd t4, 0(t0)
    addiw s5, s5, 1
    j 9b
12: FLEAVE 12

# rdt_DrawColumnInCache(patchcol, cache, originy, cacheheight)
rdt_DrawColumnInCache:
    FENTER 5
    mv s0, a0
    mv s1, a1
    mv s2, a2
    mv s3, a3
1:  lbu t0, 0(s0)
    li t1, 0xff
    beq t0, t1, 9f
    lbu s4, 1(s0)               # length
    mv t2, s4                   # count
    addw t3, s2, t0             # position
    bgez t3, 2f
    addw t2, t2, t3
    li t3, 0
2:  addw t4, t3, t2
    ble t4, s3, 3f
    subw t2, s3, t3
3:  blez t2, 4f
    add a0, s1, t3
    addi a1, s0, 3
    mv a2, t2
    call memcpy
4:  add s0, s0, s4
    addi s0, s0, 4
    j 1b
9:  FLEAVE 5

# R_GetColumn(tex, col) -> pointer to the column bytes (leaf, clobbers t0..t2)
.globl R_GetColumn
R_GetColumn:
    la t0, textures
    ld t0, 0(t0)
    slli t1, a0, 3
    add t0, t0, t1
    ld t0, 0(t0)
    lw t1, TX_WIDTHMASK(t0)
    and a1, a1, t1
    ld t0, TX_COLPTRS(t0)
    slli a1, a1, 3
    add t0, t0, a1
    ld a0, 0(t0)
    ret

# R_GetTexture(tex) -> texture structure (for r_segs)
.globl R_GetTexture
R_GetTexture:
    la t0, textures
    ld t0, 0(t0)
    slli t1, a0, 3
    add t0, t0, t1
    ld a0, 0(t0)
    ret

# R_CheckTextureNumForName(name) -> number or -1
.globl R_CheckTextureNumForName
R_CheckTextureNumForName:
    lbu t0, 0(a0)
    li t1, '-'
    bne t0, t1, 1f
    li a0, 0
    ret
1:  addi sp, sp, -16
    sd ra, 0(sp)
    call W_NameKey
    ld ra, 0(sp)
    addi sp, sp, 16
    la t0, numtextures
    lw t1, 0(t0)
    la t0, textures
    ld t0, 0(t0)
    li t2, 0
2:  bge t2, t1, 3f
    ld t3, 0(t0)
    ld t3, TX_KEY(t3)
    beq t3, a0, 4f
    addi t0, t0, 8
    addiw t2, t2, 1
    j 2b
3:  li a0, -1
    ret
4:  mv a0, t2
    ret

# R_TextureNumForName(name) -> number; fatal if missing
.globl R_TextureNumForName
R_TextureNumForName:
    FENTER 1
    mv s0, a0
    call R_CheckTextureNumForName
    bltz a0, 1f
    FLEAVE 1
1:  addi sp, sp, -16
    mv a1, sp
    li t0, 0
2:  add t1, s0, t0
    lbu t1, 0(t1)
    add t2, a1, t0
    sb t1, 0(t2)
    addi t0, t0, 1
    li t1, 8
    blt t0, t1, 2b
    sb zero, 8(a1)
    la a0, rdt_msg_texnf
    call I_Error

# ---------------------------------------------------------------- flats
R_InitFlats:
    FENTER 2
    la a0, rdt_fstart
    call W_GetNumForName
    addiw s0, a0, 1
    la t0, firstflat
    sw s0, 0(t0)
    la a0, rdt_fend
    call W_GetNumForName
    addiw a0, a0, -1
    subw s1, a0, s0
    addiw s1, s1, 1
    la t0, numflats
    sw s1, 0(t0)
    slli a0, s1, 2
    addi a0, a0, 8
    call Z_Malloc
    la t0, flattranslation
    sd a0, 0(t0)
    li t1, 0
1:  bgt t1, s1, 2f
    slli t2, t1, 2
    add t2, t2, a0
    sw t1, 0(t2)
    addiw t1, t1, 1
    j 1b
2:  FLEAVE 2

# R_FlatNumForName(name) -> flat number; fatal if missing
.globl R_FlatNumForName
R_FlatNumForName:
    FENTER 1
    mv s0, a0
    call W_CheckNumForName
    bltz a0, 1f
    la t0, firstflat
    lw t0, 0(t0)
    subw a0, a0, t0
    FLEAVE 1
1:  addi sp, sp, -16
    mv a1, sp
    li t0, 0
2:  add t1, s0, t0
    lbu t1, 0(t1)
    add t2, a1, t0
    sb t1, 0(t2)
    addi t0, t0, 1
    li t1, 8
    blt t0, t1, 2b
    sb zero, 8(a1)
    la a0, rdt_msg_flatnf
    call I_Error

# ---------------------------------------------------------------- sprite lumps
R_InitSpriteLumps:
    FENTER 6
    la a0, rdt_sstart
    call W_GetNumForName
    addiw s0, a0, 1
    la t0, firstspritelump
    sw s0, 0(t0)
    la a0, rdt_send
    call W_GetNumForName
    addiw a0, a0, -1
    la t0, lastspritelump
    sw a0, 0(t0)
    subw s1, a0, s0
    addiw s1, s1, 1
    la t0, numspritelumps
    sw s1, 0(t0)
    slli a0, s1, 2
    addi a0, a0, 8
    call Z_Malloc
    mv s2, a0
    la t0, spritewidth
    sd a0, 0(t0)
    slli a0, s1, 2
    addi a0, a0, 8
    call Z_Malloc
    mv s3, a0
    la t0, spriteoffset
    sd a0, 0(t0)
    slli a0, s1, 2
    addi a0, a0, 8
    call Z_Malloc
    mv s4, a0
    la t0, spritetopoffset
    sd a0, 0(t0)
    li s5, 0
1:  bge s5, s1, 2f
    addw t2, s0, s5
    LUMPDATA t0, t2
    slli t2, s5, 2
    lh t1, 0(t0)
    slliw t1, t1, 16
    add t3, s2, t2
    sw t1, 0(t3)
    lh t1, 4(t0)
    slliw t1, t1, 16
    add t3, s3, t2
    sw t1, 0(t3)
    lh t1, 6(t0)
    slliw t1, t1, 16
    add t3, s4, t2
    sw t1, 0(t3)
    addiw s5, s5, 1
    j 1b
2:  FLEAVE 6

.section .rodata
rdt_colormap: .asciz "COLORMAP"
rdt_pnames: .asciz "PNAMES"
rdt_texture1: .asciz "TEXTURE1"
rdt_texture2: .asciz "TEXTURE2"
rdt_fstart: .asciz "F_START"
rdt_fend: .asciz "F_END"
rdt_sstart: .asciz "S_START"
rdt_send: .asciz "S_END"
rdt_msg_missing: .asciz "R_InitTextures: Missing patch in texture %s"
rdt_msg_nopatch: .asciz "R_GenerateLookup: column without a patch (%s)\n"
rdt_msg_64k: .asciz "R_GenerateLookup: texture %d is >64k"
rdt_msg_texnf: .asciz "R_TextureNumForName: %s not found"
rdt_msg_flatnf: .asciz "R_FlatNumForName: %s not found"

.section .bss
.balign 8
.globl numtextures
numtextures: .word 0
.globl firstflat
firstflat: .word 0
.globl numflats
numflats: .word 0
.globl firstspritelump
firstspritelump: .word 0
.globl lastspritelump
lastspritelump: .word 0
.globl numspritelumps
numspritelumps: .word 0
.balign 8
.globl textures
textures: .dword 0
.globl textureheight
textureheight: .dword 0
.globl texturetranslation
texturetranslation: .dword 0
.globl flattranslation
flattranslation: .dword 0
.globl colormaps
colormaps: .dword 0
.globl spritewidth
spritewidth: .dword 0
.globl spriteoffset
spriteoffset: .dword 0
.globl spritetopoffset
spritetopoffset: .dword 0
rdt_patchcount: .space 32768
