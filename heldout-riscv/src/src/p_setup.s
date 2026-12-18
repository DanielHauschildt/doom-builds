# p_setup.s - level loading (spec 03 §2, §3)
.include "defs.inc"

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

.section .bss
.balign 8
.globl numvertexes
numvertexes: .space 4
.globl numsegs
numsegs: .space 4
.globl numsectors
numsectors: .space 4
.globl numsubsectors
numsubsectors: .space 4
.globl numnodes
numnodes: .space 4
.globl numlines
numlines: .space 4
.globl numsides
numsides: .space 4
.globl bmapwidth
bmapwidth: .space 4
.globl bmapheight
bmapheight: .space 4
.globl bmaporgx
bmaporgx: .space 4
.globl bmaporgy
bmaporgy: .space 4
.globl p1_numblockcells
p1_numblockcells: .space 4
p_totallines: .space 4
.balign 8
.globl vertexes
vertexes: .space 8
.globl segs
segs: .space 8
.globl sectors
sectors: .space 8
.globl subsectors
subsectors: .space 8
.globl nodes
nodes: .space 8
.globl lines
lines: .space 8
.globl sides
sides: .space 8
.globl blockmaplump
blockmaplump: .space 8
.globl blockmap
blockmap: .space 8
.globl blocklinks
blocklinks: .space 8
.globl rejectmatrix
rejectmatrix: .space 8
.globl linebuffer
linebuffer: .space 8
.globl p1_fakesector
p1_fakesector: .space 8
p_namebuf: .space 16
p_mapname: .space 16

.section .text

# p_lumpcopy(a0 = lump number) -> a0 = aligned zeroed+copied buffer, a1 = length
p_lumpcopy:
    FENTER 3
    mv s0, a0
    call W_LumpLength
    mv s1, a0
    addi a0, a0, 32
    call Z_LevelAlloc
    mv s2, a0
    mv a0, s0
    call W_CacheLumpNum
    mv a1, a0
    mv a0, s2
    mv a2, s1
    call memcpy
    mv a0, s2
    mv a1, s1
    FLEAVE 3

# p_name8(a0 = 8-byte name) -> a0 = zero terminated copy
p_name8:
    la t0, p_namebuf
    li t1, 0
1:  add t2, a0, t1
    lbu t3, 0(t2)
    add t2, t0, t1
    sb t3, 0(t2)
    addi t1, t1, 1
    li t2, 8
    blt t1, t2, 1b
    sb zero, 8(t0)
    mv a0, t0
    ret

# ---------------------------------------------------------------- blockmap
p_loadblockmap:
    FENTER 2
    call p_lumpcopy
    la t0, blockmaplump
    sd a0, 0(t0)
    addi t1, a0, 8
    la t0, blockmap
    sd t1, 0(t0)
    lh t1, 0(a0)
    slliw t1, t1, 16
    la t0, bmaporgx
    sw t1, 0(t0)
    lh t1, 2(a0)
    slliw t1, t1, 16
    la t0, bmaporgy
    sw t1, 0(t0)
    lh t1, 4(a0)
    la t0, bmapwidth
    sw t1, 0(t0)
    lh t2, 6(a0)
    la t0, bmapheight
    sw t2, 0(t0)
    mulw s0, t1, t2
    bgez s0, 1f
    li s0, 0
1:  la t0, p1_numblockcells
    sw s0, 0(t0)
    slli a0, s0, 3
    addi a0, a0, 8
    call Z_LevelAlloc
    la t0, blocklinks
    sd a0, 0(t0)
    FLEAVE 2

# ---------------------------------------------------------------- vertexes
p_loadvertexes:
    FENTER 3
    call p_lumpcopy
    mv s0, a0
    srli s1, a1, 2
    la t0, numvertexes
    sw s1, 0(t0)
    slli a0, s1, 3
    addi a0, a0, 8
    call Z_LevelAlloc
    la t0, vertexes
    sd a0, 0(t0)
1:  beqz s1, 9f
    lh t1, 0(s0)
    slliw t1, t1, 16
    sw t1, VX_X(a0)
    lh t1, 2(s0)
    slliw t1, t1, 16
    sw t1, VX_Y(a0)
    addi s0, s0, 4
    addi a0, a0, SIZEOF_VERTEX
    addi s1, s1, -1
    j 1b
9:  FLEAVE 3

# ---------------------------------------------------------------- sectors
p_loadsectors:
    FENTER 3
    call p_lumpcopy
    mv s0, a0
    li t0, 26
    divu s1, a1, t0
    la t0, numsectors
    sw s1, 0(t0)
    addi a0, s1, 1
    slli a0, a0, 7             # one extra: the made-up back sector
    call Z_LevelAlloc
    la t0, sectors
    sd a0, 0(t0)
    mv s2, a0
    # made-up sector (spec 03 §2.5)
    slli t1, s1, 7
    add t1, t1, a0
    la t0, p1_fakesector
    sd t1, 0(t0)
    li t2, 1675863
    sw t2, SEC_FLOORHEIGHT(t1)
    li t2, 7341812
    sw t2, SEC_CEILINGHEIGHT(t1)
1:  beqz s1, 9f
    lh t1, 0(s0)
    slliw t1, t1, 16
    sw t1, SEC_FLOORHEIGHT(s2)
    lh t1, 2(s0)
    slliw t1, t1, 16
    sw t1, SEC_CEILINGHEIGHT(s2)
    addi a0, s0, 4
    call p_name8
    call R_FlatNumForName
    sw a0, SEC_FLOORPIC(s2)
    addi a0, s0, 12
    call p_name8
    call R_FlatNumForName
    sw a0, SEC_CEILINGPIC(s2)
    lh t1, 20(s0)
    sh t1, SEC_LIGHTLEVEL(s2)
    lh t1, 22(s0)
    sh t1, SEC_SPECIAL(s2)
    lh t1, 24(s0)
    sh t1, SEC_TAG(s2)
    addi s0, s0, 26
    addi s2, s2, SIZEOF_SECTOR
    addi s1, s1, -1
    j 1b
9:  FLEAVE 3

# ---------------------------------------------------------------- sides
p_loadsidedefs:
    FENTER 3
    call p_lumpcopy
    mv s0, a0
    li t0, 30
    divu s1, a1, t0
    la t0, numsides
    sw s1, 0(t0)
    slli a0, s1, 5
    addi a0, a0, 8
    call Z_LevelAlloc
    la t0, sides
    sd a0, 0(t0)
    mv s2, a0
1:  beqz s1, 9f
    lh t1, 0(s0)
    slliw t1, t1, 16
    sw t1, SD_TEXTUREOFFSET(s2)
    lh t1, 2(s0)
    slliw t1, t1, 16
    sw t1, SD_ROWOFFSET(s2)
    addi a0, s0, 4
    call p_name8
    call R_TextureNumForName
    sw a0, SD_TOPTEXTURE(s2)
    addi a0, s0, 12
    call p_name8
    call R_TextureNumForName
    sw a0, SD_BOTTOMTEXTURE(s2)
    addi a0, s0, 20
    call p_name8
    call R_TextureNumForName
    sw a0, SD_MIDTEXTURE(s2)
    lhu t1, 28(s0)
    slli t1, t1, 7
    la t0, sectors
    ld t0, 0(t0)
    add t0, t0, t1
    sd t0, SD_SECTOR(s2)
    addi s0, s0, 30
    addi s2, s2, SIZEOF_SIDE
    addi s1, s1, -1
    j 1b
9:  FLEAVE 3

# ---------------------------------------------------------------- lines
p_loadlinedefs:
    FENTER 4
    call p_lumpcopy
    mv s0, a0
    li t0, 14
    divu s1, a1, t0
    la t0, numlines
    sw s1, 0(t0)
    li t0, SIZEOF_LINE
    mul a0, s1, t0
    addi a0, a0, 8
    call Z_LevelAlloc
    la t0, lines
    sd a0, 0(t0)
    mv s2, a0
1:  beqz s1, 9f
    lhu t1, 4(s0)
    sh t1, LN_FLAGS(s2)
    lh t1, 6(s0)
    sh t1, LN_SPECIAL(s2)
    lh t1, 8(s0)
    sh t1, LN_TAG(s2)
    la t0, vertexes
    ld t0, 0(t0)
    lhu t1, 0(s0)
    slli t1, t1, 3
    add t1, t1, t0             # v1
    lhu t2, 2(s0)
    slli t2, t2, 3
    add t2, t2, t0             # v2
    sd t1, LN_V1(s2)
    sd t2, LN_V2(s2)
    lw t3, VX_X(t1)
    lw t4, VX_Y(t1)
    lw t5, VX_X(t2)
    lw t6, VX_Y(t2)
    subw a0, t5, t3
    sw a0, LN_DX(s2)
    subw a1, t6, t4
    sw a1, LN_DY(s2)
    # bounding box
    bge t3, t5, 2f
    sw t3, LN_BBOX+BOXLEFT(s2)
    sw t5, LN_BBOX+BOXRIGHT(s2)
    j 3f
2:  sw t5, LN_BBOX+BOXLEFT(s2)
    sw t3, LN_BBOX+BOXRIGHT(s2)
3:  bge t4, t6, 4f
    sw t4, LN_BBOX+BOXBOTTOM(s2)
    sw t6, LN_BBOX+BOXTOP(s2)
    j 5f
4:  sw t6, LN_BBOX+BOXBOTTOM(s2)
    sw t4, LN_BBOX+BOXTOP(s2)
5:  # slope type
    li t0, ST_VERTICAL
    beqz a0, 6f
    li t0, ST_HORIZONTAL
    beqz a1, 6f
    mv t1, a0
    mv a0, a1
    mv a1, t1
    call FixedDiv
    li t0, ST_POSITIVE
    bgtz a0, 6f
    li t0, ST_NEGATIVE
6:  sw t0, LN_SLOPETYPE(s2)
    lh t1, 10(s0)
    sw t1, LN_SIDENUM0(s2)
    lh t2, 12(s0)
    sw t2, LN_SIDENUM1(s2)
    li t3, -1
    beq t1, t3, 8f
    la t0, sides
    ld t0, 0(t0)
    slli t4, t1, 5
    add t4, t4, t0
    ld t4, SD_SECTOR(t4)
    sd t4, LN_FRONTSECTOR(s2)
    beq t2, t3, 7f
    slli t4, t2, 5
    add t4, t4, t0
    ld t4, SD_SECTOR(t4)
    sd t4, LN_BACKSECTOR(s2)
7:  addi s0, s0, 14
    addi s2, s2, SIZEOF_LINE
    addi s1, s1, -1
    j 1b
8:  FATAL "P_LoadLineDefs: line without front side"
9:  FLEAVE 4

# ---------------------------------------------------------------- subsectors
p_loadsubsectors:
    FENTER 3
    call p_lumpcopy
    mv s0, a0
    srli s1, a1, 2
    la t0, numsubsectors
    sw s1, 0(t0)
    slli a0, s1, 4
    addi a0, a0, 16
    call Z_LevelAlloc
    la t0, subsectors
    sd a0, 0(t0)
1:  beqz s1, 9f
    lhu t1, 0(s0)
    sw t1, SS_NUMLINES(a0)
    lhu t1, 2(s0)
    sw t1, SS_FIRSTLINE(a0)
    addi s0, s0, 4
    addi a0, a0, SIZEOF_SUBSECTOR
    addi s1, s1, -1
    j 1b
9:  FLEAVE 3

# ---------------------------------------------------------------- nodes
p_loadnodes:
    FENTER 3
    call p_lumpcopy
    mv s0, a0
    li t0, 28
    divu s1, a1, t0
    la t0, numnodes
    sw s1, 0(t0)
    li t0, SIZEOF_NODE
    mul a0, s1, t0
    addi a0, a0, 8
    call Z_LevelAlloc
    la t0, nodes
    sd a0, 0(t0)
1:  beqz s1, 9f
    li t2, 0
2:  slli t3, t2, 1
    add t3, t3, s0
    lh t1, 0(t3)
    slliw t1, t1, 16
    slli t3, t2, 2
    add t3, t3, a0
    sw t1, 0(t3)               # x, y, dx, dy, bbox[2][4] (12 values)
    addi t2, t2, 1
    li t3, 12
    blt t2, t3, 2b
    lhu t1, 24(s0)
    sw t1, ND_CHILDREN(a0)
    lhu t1, 26(s0)
    sw t1, ND_CHILDREN+4(a0)
    addi s0, s0, 28
    addi a0, a0, SIZEOF_NODE
    addi s1, s1, -1
    j 1b
9:  FLEAVE 3

# ---------------------------------------------------------------- segs
p_loadsegs:
    FENTER 3
    call p_lumpcopy
    mv s0, a0
    li t0, 12
    divu s1, a1, t0
    la t0, numsegs
    sw s1, 0(t0)
    li t0, SIZEOF_SEG
    mul a0, s1, t0
    addi a0, a0, 8
    call Z_LevelAlloc
    la t0, segs
    sd a0, 0(t0)
    mv s2, a0
1:  beqz s1, 9f
    la t0, vertexes
    ld t0, 0(t0)
    lhu t1, 0(s0)
    slli t1, t1, 3
    add t1, t1, t0
    sd t1, SG_V1(s2)
    lhu t1, 2(s0)
    slli t1, t1, 3
    add t1, t1, t0
    sd t1, SG_V2(s2)
    lhu t1, 4(s0)
    slliw t1, t1, 16
    sw t1, SG_ANGLE(s2)
    lh t1, 10(s0)
    slliw t1, t1, 16
    sw t1, SG_OFFSET(s2)
    lhu t1, 6(s0)
    li t0, SIZEOF_LINE
    mul t1, t1, t0
    la t0, lines
    ld t0, 0(t0)
    add t1, t1, t0             # linedef
    sd t1, SG_LINEDEF(s2)
    lh t2, 8(s0)
    andi t2, t2, 1             # side
    slli t3, t2, 2
    add t3, t3, t1
    lw t4, LN_SIDENUM0(t3)     # sidenum[side]
    li t5, -1
    beq t4, t5, 8f
    la t0, sides
    ld t0, 0(t0)
    slli t4, t4, 5
    add t4, t4, t0
    sd t4, SG_SIDEDEF(s2)
    ld t4, SD_SECTOR(t4)
    sd t4, SG_FRONTSECTOR(s2)
    sd zero, SG_BACKSECTOR(s2)
    lhu t3, LN_FLAGS(t1)
    andi t3, t3, ML_TWOSIDED
    beqz t3, 7f
    xori t2, t2, 1
    slli t3, t2, 2
    add t3, t3, t1
    lw t4, LN_SIDENUM0(t3)
    beq t4, t5, 6f
    slli t4, t4, 5
    add t4, t4, t0
    ld t4, SD_SECTOR(t4)
    sd t4, SG_BACKSECTOR(s2)
    j 7f
6:  la t4, p1_fakesector
    ld t4, 0(t4)
    sd t4, SG_BACKSECTOR(s2)
7:  addi s0, s0, 12
    addi s2, s2, SIZEOF_SEG
    addi s1, s1, -1
    j 1b
8:  FATAL "P_LoadSegs: wall piece without side"
9:  FLEAVE 3

# ---------------------------------------------------------------- group lines
# subsector sectors, sector line lists, centers and block ranges (spec 03 §2.8)
p_grouplines:
    FENTER 10
    # subsector -> sector of its first seg's side
    la t0, subsectors
    ld t0, 0(t0)
    la t1, numsubsectors
    lw t1, 0(t1)
    la t2, segs
    ld t2, 0(t2)
1:  beqz t1, 2f
    lw t3, SS_FIRSTLINE(t0)
    li t4, SIZEOF_SEG
    mul t3, t3, t4
    add t3, t3, t2
    ld t3, SG_SIDEDEF(t3)
    ld t3, SD_SECTOR(t3)
    sd t3, SS_SECTOR(t0)
    addi t0, t0, SIZEOF_SUBSECTOR
    addi t1, t1, -1
    j 1b
2:  # count
    li s0, 0                   # total
    la t0, lines
    ld t0, 0(t0)
    la t1, numlines
    lw t1, 0(t1)
3:  beqz t1, 4f
    ld t2, LN_FRONTSECTOR(t0)
    lw t3, SEC_LINECOUNT(t2)
    addiw t3, t3, 1
    sw t3, SEC_LINECOUNT(t2)
    addi s0, s0, 1
    ld t3, LN_BACKSECTOR(t0)
    beqz t3, 31f
    beq t3, t2, 31f
    lw t4, SEC_LINECOUNT(t3)
    addiw t4, t4, 1
    sw t4, SEC_LINECOUNT(t3)
    addi s0, s0, 1
31: addi t0, t0, SIZEOF_LINE
    addi t1, t1, -1
    j 3b
4:  la t0, p_totallines
    sw s0, 0(t0)
    slli a0, s0, 3
    addi a0, a0, 16
    call Z_LevelAlloc
    la t0, linebuffer
    sd a0, 0(t0)
    mv s1, a0                  # write pointer
    la t0, sectors
    ld s2, 0(t0)               # sector
    la t0, numsectors
    lw s3, 0(t0)               # count
5:  beqz s3, 20f
    li s4, MININT              # top
    li s5, MAXINT              # bottom
    li s6, MAXINT              # left
    li s7, MININT              # right
    sd s1, SEC_LINES(s2)
    la t0, lines
    ld t0, 0(t0)
    la t1, numlines
    lw t1, 0(t1)
6:  beqz t1, 10f
    ld t2, LN_FRONTSECTOR(t0)
    beq t2, s2, 7f
    ld t2, LN_BACKSECTOR(t0)
    bne t2, s2, 9f
7:  sd t0, 0(s1)
    addi s1, s1, 8
    ld t2, LN_V1(t0)
    li t5, 2
8:  lw t3, VX_X(t2)
    bge t3, s6, 81f
    mv s6, t3
    j 82f
81: ble t3, s7, 82f
    mv s7, t3
82: lw t3, VX_Y(t2)
    bge t3, s5, 83f
    mv s5, t3
    j 84f
83: ble t3, s4, 84f
    mv s4, t3
84: ld t2, LN_V2(t0)
    addi t5, t5, -1
    bnez t5, 8b
9:  addi t0, t0, SIZEOF_LINE
    addi t1, t1, -1
    j 6b
10: # sound origin
    addw t0, s7, s6
    srliw t1, t0, 31
    addw t0, t0, t1
    sraiw t0, t0, 1
    sw t0, SEC_SOUNDORG+MO_X(s2)
    addw t0, s4, s5
    srliw t1, t0, 31
    addw t0, t0, t1
    sraiw t0, t0, 1
    sw t0, SEC_SOUNDORG+MO_Y(s2)
    sw zero, SEC_SOUNDORG+MO_Z(s2)
    # block box
    la t0, bmaporgx
    lw t5, 0(t0)
    la t0, bmaporgy
    lw t6, 0(t0)
    li t4, MAXRADIUS
    subw t0, s4, t6
    addw t0, t0, t4
    sraiw t0, t0, MAPBLOCKSHIFT
    la t1, bmapheight
    lw t1, 0(t1)
    blt t0, t1, 11f
    addiw t0, t1, -1
11: sw t0, SEC_BLOCKBOX+BOXTOP(s2)
    subw t0, s5, t6
    subw t0, t0, t4
    sraiw t0, t0, MAPBLOCKSHIFT
    bgez t0, 12f
    li t0, 0
12: sw t0, SEC_BLOCKBOX+BOXBOTTOM(s2)
    subw t0, s7, t5
    addw t0, t0, t4
    sraiw t0, t0, MAPBLOCKSHIFT
    la t1, bmapwidth
    lw t1, 0(t1)
    blt t0, t1, 13f
    addiw t0, t1, -1
13: sw t0, SEC_BLOCKBOX+BOXRIGHT(s2)
    subw t0, s6, t5
    subw t0, t0, t4
    sraiw t0, t0, MAPBLOCKSHIFT
    bgez t0, 14f
    li t0, 0
14: sw t0, SEC_BLOCKBOX+BOXLEFT(s2)
    addi s2, s2, SIZEOF_SECTOR
    addi s3, s3, -1
    j 5b
20: FLEAVE 10

# ---------------------------------------------------------------- reject (with the padding of spec 13 #22)
p_loadreject:
    FENTER 4
    call p_lumpcopy
    mv s0, a0                  # lump copy
    mv s1, a1                  # length
    la t0, numsectors
    lw t0, 0(t0)
    mul t0, t0, t0
    addi t0, t0, 7
    srli s2, t0, 3             # needed bytes
    mv a0, s2
    bgeu a0, s1, 1f
    mv a0, s1
1:  addi a0, a0, 32
    call Z_LevelAlloc
    mv s3, a0
    mv a1, s0
    mv a2, s1
    call memcpy
    la t0, rejectmatrix
    sd s3, 0(t0)
    bgeu s1, s2, 9f
    add t0, s3, s1
    la t1, p_totallines
    lw t1, 0(t1)
    slliw t1, t1, 2
    addiw t1, t1, 24
    sb t1, 0(t0)
    srli t2, t1, 8
    sb t2, 1(t0)
    srli t2, t1, 16
    sb t2, 2(t0)
    srli t2, t1, 24
    sb t2, 3(t0)
    li t2, 50
    sb t2, 8(t0)
    li t2, 0x11
    sb t2, 12(t0)
    li t2, 0x4A
    sb t2, 13(t0)
    li t2, 0x1D
    sb t2, 14(t0)
9:  FLEAVE 4

# ---------------------------------------------------------------- things
p_loadthings:
    FENTER 3
    addi sp, sp, -16
    call p_lumpcopy
    mv s0, a0
    li t0, 10
    divu s1, a1, t0
1:  beqz s1, 9f
    lh t1, 6(s0)
    la t0, gamemode
    lw t0, 0(t0)
    li t2, GM_COMMERCIAL
    beq t0, t2, 3f
    li t2, 64
    blt t1, t2, 3f
    li t2, 69
    ble t1, t2, 9f             # 64..69
    li t2, 71
    beq t1, t2, 9f
    li t2, 84
    beq t1, t2, 9f
    li t2, 88
    beq t1, t2, 9f
    li t2, 89
    beq t1, t2, 9f
3:  lh t1, 0(s0)
    sh t1, 0(sp)
    lh t1, 2(s0)
    sh t1, 2(sp)
    lh t1, 4(s0)
    sh t1, 4(sp)
    lh t1, 6(s0)
    sh t1, 6(sp)
    lh t1, 8(s0)
    sh t1, 8(sp)
    mv a0, sp
    call P_SpawnMapThing
    addi s0, s0, 10
    addi s1, s1, -1
    j 1b
9:  addi sp, sp, 16
    FLEAVE 3

# ---------------------------------------------------------------- P_SetupLevel(a0 = episode, a1 = map)
.globl P_SetupLevel
P_SetupLevel:
    FENTER 4
    mv s0, a0
    mv s1, a1
    la t0, totalkills
    sw zero, 0(t0)
    la t0, totalitems
    sw zero, 0(t0)
    la t0, totalsecret
    sw zero, 0(t0)
    la t0, wminfo
    sw zero, WB_MAXFRAGS(t0)
    li t1, 180*TICRATE
    sw t1, WB_PARTIME(t0)
    la t0, players
    li t1, MAXPLAYERS
1:  sw zero, PL_KILLCOUNT(t0)
    sw zero, PL_SECRETCOUNT(t0)
    sw zero, PL_ITEMCOUNT(t0)
    addi t0, t0, SIZEOF_PLAYER
    addi t1, t1, -1
    bnez t1, 1b
    la t0, consoleplayer
    lw t0, 0(t0)
    li t1, SIZEOF_PLAYER
    mul t0, t0, t1
    la t1, players
    add t0, t0, t1
    li t1, 1
    sw t1, PL_VIEWZ(t0)
    call S_Start
    call Z_LevelReset
    call P_InitThinkers
    # map name
    la a0, p_mapname
    sd zero, 0(a0)
    sd zero, 8(a0)
    la t0, gamemode
    lw t0, 0(t0)
    li t1, GM_COMMERCIAL
    bne t0, t1, 2f
    li t1, 'M'
    sb t1, 0(a0)
    li t1, 'A'
    sb t1, 1(a0)
    li t1, 'P'
    sb t1, 2(a0)
    li t1, 10
    divuw t2, s1, t1
    remuw t3, s1, t1
    addi t2, t2, '0'
    sb t2, 3(a0)
    addi t3, t3, '0'
    sb t3, 4(a0)
    j 3f
2:  li t1, 'E'
    sb t1, 0(a0)
    addi t1, s0, '0'
    sb t1, 1(a0)
    li t1, 'M'
    sb t1, 2(a0)
    addi t1, s1, '0'
    sb t1, 3(a0)
3:  call W_GetNumForName
    mv s2, a0
    la t0, leveltime
    sw zero, 0(t0)
    addi a0, s2, ML_BLOCKMAP
    call p_loadblockmap
    addi a0, s2, ML_VERTEXES
    call p_loadvertexes
    addi a0, s2, ML_SECTORS
    call p_loadsectors
    addi a0, s2, ML_SIDEDEFS
    call p_loadsidedefs
    addi a0, s2, ML_LINEDEFS
    call p_loadlinedefs
    addi a0, s2, ML_SSECTORS
    call p_loadsubsectors
    addi a0, s2, ML_NODES
    call p_loadnodes
    addi a0, s2, ML_SEGS
    call p_loadsegs
    call p_grouplines
    addi a0, s2, ML_REJECT
    call p_loadreject
    la t0, bodyqueslot
    sw zero, 0(t0)
    la t0, deathmatch_p
    la t1, deathmatchstarts
    sd t1, 0(t0)
    addi a0, s2, ML_THINGS
    call p_loadthings
    # deathmatch: random starts
    la t0, deathmatch
    lw t0, 0(t0)
    beqz t0, 6f
    li s3, 0
4:  la t0, playeringame
    slli t1, s3, 2
    add t0, t0, t1
    lw t0, 0(t0)
    beqz t0, 5f
    li t1, SIZEOF_PLAYER
    mul t1, t1, s3
    la t0, players
    add t0, t0, t1
    sd zero, PL_MO(t0)
    mv a0, s3
    call G_DeathMatchSpawnPlayer
5:  addi s3, s3, 1
    li t0, MAXPLAYERS
    blt s3, t0, 4b
6:  la t0, iquehead
    sw zero, 0(t0)
    la t0, iquetail
    sw zero, 0(t0)
    call P_SpawnSpecials
    FLEAVE 4

# P_Init(): switch list and animations
.globl P_Init
P_Init:
    FENTER 0
    call P_InitSwitchList
    call P_InitPicAnims
    FLEAVE 0
