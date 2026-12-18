# wi_stuff.s - intermission screen (spec chapter 10 §5).
.include "defs.inc"

.equ WS_STATCOUNT, 0
.equ WS_SHOWNEXTLOC, 1
.equ WS_NOSTATE, 2
.equ ANIM_ALWAYS, 0
.equ ANIM_LEVEL, 2
.equ SHOWNEXTLOCDELAY, 4

# anim_t
.equ AN_TYPE, 0
.equ AN_PERIOD, 4
.equ AN_NANIMS, 8
.equ AN_X, 12
.equ AN_Y, 16
.equ AN_DATA1, 20
.equ AN_NEXTTIC, 24
.equ AN_CTR, 28
.equ AN_P, 32           # 3 patch pointers
.equ SIZEOF_ANIM, 56

.macro SND n
    li a0, 0
    li a1, \n
    call S_StartSound
.endm

.macro ANIM type, period, n, x, y, data1
    .word \type, \period, \n, \x, \y, \data1, 0, -1
    .dword 0, 0, 0
.endm

.section .data
.balign 8
wi_anims0:
    ANIM ANIM_ALWAYS, 11, 3, 224, 104, 0
    ANIM ANIM_ALWAYS, 11, 3, 184, 160, 0
    ANIM ANIM_ALWAYS, 11, 3, 112, 136, 0
    ANIM ANIM_ALWAYS, 11, 3, 72, 112, 0
    ANIM ANIM_ALWAYS, 11, 3, 88, 96, 0
    ANIM ANIM_ALWAYS, 11, 3, 64, 48, 0
    ANIM ANIM_ALWAYS, 11, 3, 192, 40, 0
    ANIM ANIM_ALWAYS, 11, 3, 136, 16, 0
    ANIM ANIM_ALWAYS, 11, 3, 80, 16, 0
    ANIM ANIM_ALWAYS, 11, 3, 64, 24, 0
wi_anims1:
    ANIM ANIM_LEVEL, 11, 1, 128, 136, 1
    ANIM ANIM_LEVEL, 11, 1, 128, 136, 2
    ANIM ANIM_LEVEL, 11, 1, 128, 136, 3
    ANIM ANIM_LEVEL, 11, 1, 128, 136, 4
    ANIM ANIM_LEVEL, 11, 1, 128, 136, 5
    ANIM ANIM_LEVEL, 11, 1, 128, 136, 6
    ANIM ANIM_LEVEL, 11, 1, 128, 136, 7
    ANIM ANIM_LEVEL, 11, 3, 192, 144, 8
    ANIM ANIM_LEVEL, 11, 1, 128, 136, 8
wi_anims2:
    ANIM ANIM_ALWAYS, 11, 3, 104, 168, 0
    ANIM ANIM_ALWAYS, 11, 3, 40, 136, 0
    ANIM ANIM_ALWAYS, 11, 3, 160, 96, 0
    ANIM ANIM_ALWAYS, 11, 3, 104, 80, 0
    ANIM ANIM_ALWAYS, 11, 3, 120, 32, 0
    ANIM ANIM_ALWAYS, 8, 3, 40, 0, 0

.balign 8
wi_animtab: .dword wi_anims0, wi_anims1, wi_anims2
wi_numanims: .word 10, 9, 6

wi_lnodes:
    .word 185,164, 148,143, 69,122, 209,102, 116,89, 166,55, 71,56, 135,29, 71,24
    .word 254,25, 97,50, 188,64, 128,78, 214,92, 133,130, 208,136, 148,140, 235,158
    .word 156,168, 48,154, 174,95, 265,75, 130,48, 279,23, 198,48, 140,25, 281,136

wi_dofrags: .word 0
wi_snl_pointeron: .word 0

.section .bss
.balign 8
wi_wbs: .dword 0
wi_num: .space 8*10
wi_minus: .dword 0
wi_percent: .dword 0
wi_colon: .dword 0
wi_state: .word 0
wi_accel: .word 0
wi_me: .word 0
wi_bcnt: .word 0
wi_cnt: .word 0
wi_sp_state: .word 0
wi_cnt_pause: .word 0
wi_cnt_time: .word 0
wi_cnt_par: .word 0
wi_cnt_kills: .space 16
wi_cnt_items: .space 16
wi_cnt_secret: .space 16
wi_cnt_frags: .space 16
wi_dm_frags: .space 64
wi_dm_totals: .space 16
wi_namebuf: .space 16

.section .rodata
s_wiurh0: .asciz "WIURH0"
s_wiurh1: .asciz "WIURH1"
s_wisplat: .asciz "WISPLAT"
s_wiminus: .asciz "WIMINUS"
s_winum: .asciz "WINUM"
s_wipcnt: .asciz "WIPCNT"
s_wicolon: .asciz "WICOLON"
s_wif: .asciz "WIF"
s_wienter: .asciz "WIENTER"
s_wiostk: .asciz "WIOSTK"
s_wiosti: .asciz "WIOSTI"
s_wiobj: .asciz "WIOBJ"
s_wiosts: .asciz "WIOSTS"
s_wiscrt2: .asciz "WISCRT2"
s_wifrgs: .asciz "WIFRGS"
s_witime: .asciz "WITIME"
s_wisucks: .asciz "WISUCKS"
s_wipar: .asciz "WIPAR"
s_wikilrs: .asciz "WIKILRS"
s_wivctms: .asciz "WIVCTMS"
s_wimstt: .asciz "WIMSTT"
s_stfst01: .asciz "STFST01"
s_stfdead0: .asciz "STFDEAD0"
s_stpb: .asciz "STPB"
s_interpic: .asciz "INTERPIC"
s_wimap: .asciz "WIMAP"
s_cwilv: .asciz "CWILV"
s_wilv: .asciz "WILV"
s_wia: .asciz "WIA"

.section .text

# ======================================================================== helpers
# wi_cat(a0 = dst, a1 = src) -> a0 = end of dst (at the 0)
wi_cat:
1:  lbu t0, 0(a1)
    sb t0, 0(a0)
    beqz t0, 2f
    addi a0, a0, 1
    addi a1, a1, 1
    j 1b
2:  ret

# wi_digits(a0 = dst, a1 = value >= 0, a2 = number of digits) -> a0 = end
wi_digits:
    add t0, a0, a2
    sb zero, 0(t0)
    mv t1, t0
    li t3, 10
1:  beqz a2, 2f
    addi t1, t1, -1
    remu t2, a1, t3
    divu a1, a1, t3
    addi t2, t2, '0'
    sb t2, 0(t1)
    addi a2, a2, -1
    j 1b
2:  mv a0, t0
    ret

# wi_drawname(a0 = x, a1 = y, a2 = name)
wi_drawname:
    FENTER 2
    mv s0, a0
    mv s1, a1
    mv a0, a2
    call W_CacheLumpName
    mv a2, a0
    mv a0, s0
    mv a1, s1
    call V_DrawPatch
    FLEAVE 2

# wi_drawcentered(a0 = y, a1 = patch): x = (320 - width) / 2
wi_drawcentered:
    mv a2, a1
    mv a1, a0
    lh t0, PATCH_WIDTH(a2)
    li t1, SCREENWIDTH
    subw t0, t1, t0
    li t1, 2
    divw a0, t0, t1
    tail V_DrawPatch

# wi_lname(a0 = map, 0-based) -> a0 = patch of the map's name
wi_lname:
    FENTER 2
    mv s0, a0
    la a0, wi_namebuf
    lw t0, gamemode
    li t1, GM_COMMERCIAL
    bne t0, t1, 1f
    la a1, s_cwilv
    call wi_cat
    mv a1, s0
    li a2, 2
    call wi_digits
    j 2f
1:  la a1, s_wilv
    call wi_cat
    ld t0, wi_wbs
    lw a1, WB_EPSD(t0)
    li a2, 1
    call wi_digits
    mv a1, s0
    li a2, 1
    call wi_digits
2:  la a0, wi_namebuf
    call W_CacheLumpName
    FLEAVE 2

# wi_plyr(a0 = player) -> a0 = wbplayer pointer
wi_plyr:
    ld t0, wi_wbs
    li t1, SIZEOF_WBPLAYER
    mul t1, t1, a0
    add a0, t0, t1
    addi a0, a0, WB_PLYR
    ret

# wi_goal(a0 = player, a1 = field offset in wbplayer, a2 = offset of max in wbs) -> field*100/max
wi_goal:
    ld t0, wi_wbs
    li t1, SIZEOF_WBPLAYER
    mul t1, t1, a0
    add t1, t1, t0
    add t1, t1, a1
    lw t1, WB_PLYR(t1)
    li t2, 100
    mulw t1, t1, t2
    add t2, t0, a2
    lw t2, 0(t2)
    divw a0, t1, t2
    ret

# wi_ingame(a0 = player) -> a0 = playeringame[player]
wi_ingame:
    la t0, playeringame
    slli a0, a0, 2
    add t0, t0, a0
    lw a0, 0(t0)
    ret

# WI_fragSum(a0 = player) -> frags on others minus frags on self
WI_fragSum:
    ld t0, wi_wbs
    li t1, SIZEOF_WBPLAYER
    mul t1, t1, a0
    add t0, t0, t1
    addi t0, t0, WB_PLYR+WBP_FRAGS      # frags[0]
    la t1, playeringame
    li t2, 0                # j
    li t3, 0                # sum
1:  slli t4, t2, 2
    add t5, t1, t4
    lw t5, 0(t5)
    beqz t5, 2f
    beq t2, a0, 2f
    add t5, t0, t4
    lw t5, 0(t5)
    addw t3, t3, t5
2:  addi t2, t2, 1
    li t4, MAXPLAYERS
    blt t2, t4, 1b
    slli t4, a0, 2
    add t5, t0, t4
    lw t5, 0(t5)
    subw a0, t3, t5
    ret

# ======================================================================== drawing primitives
# WI_drawNum(a0 = x, a1 = y, a2 = n, a3 = digits or -1) -> a0 = x
WI_drawNum:
    FENTER 6
    mv s0, a0
    mv s1, a1
    mv s2, a2
    mv s3, a3
    ld t0, wi_num
    lh s5, PATCH_WIDTH(t0)
    bgez s3, 3f
    li s3, 1
    beqz s2, 3f
    li s3, 0
    mv t0, s2
    li t1, 10
1:  beqz t0, 3f
    divw t0, t0, t1
    addiw s3, s3, 1
    j 1b
3:  sltz s4, s2             # neg
    beqz s4, 4f
    negw s2, s2
4:  li t0, 1994
    bne s2, t0, 5f
    li a0, 0
    j 9f
5:  blez s3, 6f
    subw s0, s0, s5
    li t1, 10
    remuw t0, s2, t1
    divuw s2, s2, t1
    slli t0, t0, 3
    la t1, wi_num
    add t0, t0, t1
    ld a2, 0(t0)
    mv a0, s0
    mv a1, s1
    call V_DrawPatch
    addiw s3, s3, -1
    j 5b
6:  beqz s4, 8f
    ld a2, wi_minus
    beqz a2, 8f
    addiw s0, s0, -8
    mv a0, s0
    mv a1, s1
    call V_DrawPatch
8:  mv a0, s0
9:  FLEAVE 6

# WI_drawPercent(a0 = x, a1 = y, a2 = p)
WI_drawPercent:
    bltz a2, 9f
    FENTER 3
    mv s0, a0
    mv s1, a1
    mv s2, a2
    ld a2, wi_percent
    call V_DrawPatch
    mv a0, s0
    mv a1, s1
    mv a2, s2
    li a3, -1
    call WI_drawNum
    FLEAVE 3
9:  ret

# WI_drawTime(a0 = x, a1 = y, a2 = seconds)
WI_drawTime:
    bltz a2, 99f
    FENTER 5
    mv s0, a0
    mv s1, a1
    mv s2, a2
    li t0, 3599
    bgt s2, t0, 50f
    li s3, 1                # div
1:  divw t0, s2, s3
    li t1, 60
    remw a2, t0, t1
    mv a0, s0
    mv a1, s1
    li a3, 2
    call WI_drawNum
    ld t0, wi_colon
    lh t0, PATCH_WIDTH(t0)
    subw s0, a0, t0
    li t1, 60
    mulw s3, s3, t1
    beq s3, t1, 2f
    divw t0, s2, s3
    beqz t0, 3f
2:  mv a0, s0
    mv a1, s1
    ld a2, wi_colon
    call V_DrawPatch
3:  divw t0, s2, s3
    bnez t0, 1b
    j 90f
50: la a0, s_wisucks
    call W_CacheLumpName
    mv a2, a0
    lh t0, PATCH_WIDTH(a2)
    subw a0, s0, t0
    mv a1, s1
    call V_DrawPatch
90: FLEAVE 5
99: ret

# WI_drawOnLnode(a0 = map n, a1 = patch c0, a2 = patch c1 or 0)
WI_drawOnLnode:
    FENTER 4
    ld t0, wi_wbs
    lw t0, WB_EPSD(t0)
    li t1, 9
    mulw t0, t0, t1
    addw t0, t0, a0
    slli t0, t0, 3
    la t1, wi_lnodes
    add t0, t0, t1
    lw s0, 0(t0)            # x
    lw s1, 4(t0)            # y
    mv s2, a1
    mv s3, a2
1:  beqz s2, 9f
    lh t0, PATCH_LEFTOFS(s2)
    subw t0, s0, t0         # left
    lh t1, PATCH_TOPOFS(s2)
    subw t1, s1, t1         # top
    bltz t0, 2f
    bltz t1, 2f
    lh t2, PATCH_WIDTH(s2)
    addw t2, t2, t0
    li t3, SCREENWIDTH
    bge t2, t3, 2f
    lh t2, PATCH_HEIGHT(s2)
    addw t2, t2, t1
    li t3, SCREENHEIGHT
    bge t2, t3, 2f
    mv a0, s0
    mv a1, s1
    mv a2, s2
    call V_DrawPatch
    j 9f
2:  mv s2, s3
    li s3, 0
    j 1b
9:  FLEAVE 4

# ======================================================================== background, titles
WI_slamBackground:
    FENTER 0
    lw t0, gamemode
    li t1, GM_COMMERCIAL
    beq t0, t1, 1f
    ld t0, wi_wbs
    lw a1, WB_EPSD(t0)
    li t1, 2
    bgtu a1, t1, 1f
    la a0, wi_namebuf
    la t0, s_wimap
    lw t1, 0(t0)
    sw t1, 0(a0)
    lbu t1, 4(t0)
    sb t1, 4(a0)
    addi a0, a0, 5
    li a2, 1
    call wi_digits
    la a2, wi_namebuf
    j 2f
1:  la a2, s_interpic
2:  li a0, 0
    li a1, 0
    call wi_drawname
    FLEAVE 0

# "finished": name of the completed map and WIF
WI_drawLF:
    FENTER 2
    ld t0, wi_wbs
    lw s0, WB_LAST(t0)
    lw t1, gamemode
    li t2, GM_COMMERCIAL
    bne t1, t2, 2f
    li t2, 32
    blt s0, t2, 2f
    beq s0, t2, 1f
    FATAL "WI_drawLF: map above MAP33"
1:  la a0, s_wif
    call W_CacheLumpName
    mv a1, a0
    li a0, 2
    call wi_drawcentered
    j 9f
2:  mv a0, s0
    call wi_lname
    mv s1, a0
    li a0, 2
    mv a1, s1
    call wi_drawcentered
    lh t0, PATCH_HEIGHT(s1)
    li t1, 5
    mulw t0, t0, t1
    li t1, 4
    divw t0, t0, t1
    addiw s0, t0, 2
    la a0, s_wif
    call W_CacheLumpName
    mv a1, a0
    mv a0, s0
    call wi_drawcentered
9:  FLEAVE 2

# "entering": WIENTER and the name of the next map
WI_drawEL:
    FENTER 2
    la a0, s_wienter
    call W_CacheLumpName
    mv a1, a0
    li a0, 2
    call wi_drawcentered
    ld t0, wi_wbs
    lw a0, WB_NEXT(t0)
    lw t1, gamemode
    li t2, GM_COMMERCIAL
    bne t1, t2, 1f
    li t2, 32
    bge a0, t2, 9f          # no name graphic beyond MAP32
1:  call wi_lname
    mv s1, a0
    lh t0, PATCH_HEIGHT(s1)
    li t1, 5
    mulw t0, t0, t1
    li t1, 4
    divw t0, t0, t1
    addiw a0, t0, 2
    mv a1, s1
    call wi_drawcentered
9:  FLEAVE 2

# ======================================================================== animations
# wi_animbase -> a0 = anim array of the episode, a1 = count; a0 = 0 if none
wi_animbase:
    lw t0, gamemode
    li t1, GM_COMMERCIAL
    beq t0, t1, 1f
    ld t0, wi_wbs
    lw t0, WB_EPSD(t0)
    li t1, 2
    bgtu t0, t1, 1f
    slli t1, t0, 3
    la t2, wi_animtab
    add t1, t1, t2
    ld a0, 0(t1)
    slli t1, t0, 2
    la t2, wi_numanims
    add t1, t1, t2
    lw a1, 0(t1)
    ret
1:  li a0, 0
    li a1, 0
    ret

WI_initAnimatedBack:
    FENTER 3
    call wi_animbase
    beqz a0, 9f
    mv s0, a0
    mv s1, a1
1:  li t0, -1
    sw t0, AN_CTR(s0)
    lw t0, AN_TYPE(s0)
    bnez t0, 2f
    call M_Random
    lw t0, AN_PERIOD(s0)
    remw a0, a0, t0
    lw t1, wi_bcnt
    addw a0, a0, t1
    addiw a0, a0, 1
    sw a0, AN_NEXTTIC(s0)
    j 3f
2:  lw t1, wi_bcnt
    addiw t1, t1, 1
    sw t1, AN_NEXTTIC(s0)
3:  addi s0, s0, SIZEOF_ANIM
    addiw s1, s1, -1
    bnez s1, 1b
9:  FLEAVE 3

WI_updateAnimatedBack:
    FENTER 3
    call wi_animbase
    beqz a0, 9f
    mv s0, a0
    li s2, 0                # i
    mv s1, a1
1:  lw t0, AN_NEXTTIC(s0)
    lw t1, wi_bcnt
    bne t0, t1, 5f
    lw t0, AN_TYPE(s0)
    bnez t0, 3f
    # always
    lw t2, AN_CTR(s0)
    addiw t2, t2, 1
    lw t3, AN_NANIMS(s0)
    blt t2, t3, 2f
    li t2, 0
2:  sw t2, AN_CTR(s0)
    lw t3, AN_PERIOD(s0)
    addw t3, t3, t1
    sw t3, AN_NEXTTIC(s0)
    j 5f
3:  # level: not animation 7 during the statistics
    lw t2, wi_state
    bnez t2, 4f
    li t2, 7
    beq s2, t2, 5f
4:  ld t2, wi_wbs
    lw t2, WB_NEXT(t2)
    lw t3, AN_DATA1(s0)
    bne t2, t3, 5f
    lw t2, AN_CTR(s0)
    addiw t2, t2, 1
    lw t3, AN_NANIMS(s0)
    bne t2, t3, 6f
    addiw t2, t2, -1
6:  sw t2, AN_CTR(s0)
    lw t3, AN_PERIOD(s0)
    addw t3, t3, t1
    sw t3, AN_NEXTTIC(s0)
5:  addi s0, s0, SIZEOF_ANIM
    addiw s2, s2, 1
    blt s2, s1, 1b
9:  FLEAVE 3

WI_drawAnimatedBack:
    FENTER 2
    call wi_animbase
    beqz a0, 9f
    mv s0, a0
    mv s1, a1
1:  lw t0, AN_CTR(s0)
    bltz t0, 2f
    slli t0, t0, 3
    add t0, t0, s0
    ld a2, AN_P(t0)
    lw a0, AN_X(s0)
    lw a1, AN_Y(s0)
    call V_DrawPatch
2:  addi s0, s0, SIZEOF_ANIM
    addiw s1, s1, -1
    bnez s1, 1b
9:  FLEAVE 2

# ======================================================================== phases
WI_initNoState:
    li t0, WS_NOSTATE
    sw t0, wi_state, t1
    sw zero, wi_accel, t1
    li t0, 10
    sw t0, wi_cnt, t1
    ret

WI_initShowNextLoc:
    li t0, WS_SHOWNEXTLOC
    sw t0, wi_state, t1
    sw zero, wi_accel, t1
    li t0, SHOWNEXTLOCDELAY*TICRATE
    sw t0, wi_cnt, t1
    j WI_initAnimatedBack

# after the statistics: map phase in Doom 1, end phase in Doom II
wi_endstats:
    lw t0, gamemode
    li t1, GM_COMMERCIAL
    beq t0, t1, WI_initNoState
    j WI_initShowNextLoc

WI_updateNoState:
    FENTER 0
    call WI_updateAnimatedBack
    lw t0, wi_cnt
    addiw t0, t0, -1
    sw t0, wi_cnt, t1
    bnez t0, 9f
    call G_WorldDone
9:  FLEAVE 0

WI_updateShowNextLoc:
    FENTER 0
    call WI_updateAnimatedBack
    lw t0, wi_cnt
    addiw t0, t0, -1
    sw t0, wi_cnt, t1
    beqz t0, 1f
    lw t1, wi_accel
    bnez t1, 1f
    andi t0, t0, 31
    sltiu t0, t0, 20
    sw t0, wi_snl_pointeron, t1
    j 9f
1:  call WI_initNoState
9:  FLEAVE 0

# pause step: if --cnt_pause == 0, next state and cnt_pause = 35
wi_pause:
    lw t0, wi_cnt_pause
    addiw t0, t0, -1
    sw t0, wi_cnt_pause, t1
    bnez t0, 1f
    lw t0, wi_sp_state
    addiw t0, t0, 1
    sw t0, wi_sp_state, t1
    li t0, TICRATE
    sw t0, wi_cnt_pause, t1
1:  ret

# pistol every 4th intermission tic
wi_pistol:
    lw t0, wi_bcnt
    andi t0, t0, 3
    bnez t0, 1f
    li a0, 0
    li a1, SFX_PISTOL
    tail S_StartSound
1:  ret

# ---------------------------------------------------------------- single player
WI_initStats:
    li t0, WS_STATCOUNT
    sw t0, wi_state, t1
    sw zero, wi_accel, t1
    li t0, 1
    sw t0, wi_sp_state, t1
    li t0, -1
    sw t0, wi_cnt_kills, t1
    sw t0, wi_cnt_items, t1
    sw t0, wi_cnt_secret, t1
    sw t0, wi_cnt_time, t1
    sw t0, wi_cnt_par, t1
    li t0, TICRATE
    sw t0, wi_cnt_pause, t1
    j WI_initAnimatedBack

# wi_spgoal(a0 = which 0 kills / 1 items / 2 secret) -> goal of the local player
wi_spgoal:
    li a1, WBP_SKILLS
    li a2, WB_MAXKILLS
    beqz a0, 1f
    li a1, WBP_SITEMS
    li a2, WB_MAXITEMS
    li t0, 1
    beq a0, t0, 1f
    li a1, WBP_SSECRET
    li a2, WB_MAXSECRET
1:  lw a0, wi_me
    j wi_goal

wi_timegoal:
    FENTER 0
    lw a0, wi_me
    call wi_plyr
    lw a0, WBP_STIME(a0)
    li t0, TICRATE
    divw a0, a0, t0
    FLEAVE 0

wi_pargoal:
    ld t0, wi_wbs
    lw a0, WB_PARTIME(t0)
    li t0, TICRATE
    divw a0, a0, t0
    ret

WI_updateStats:
    FENTER 3
    call WI_updateAnimatedBack
    lw t0, wi_accel
    beqz t0, 1f
    lw t0, wi_sp_state
    li t1, 10
    beq t0, t1, 1f
    sw zero, wi_accel, t1
    li a0, 0
    call wi_spgoal
    sw a0, wi_cnt_kills, t1
    li a0, 1
    call wi_spgoal
    sw a0, wi_cnt_items, t1
    li a0, 2
    call wi_spgoal
    sw a0, wi_cnt_secret, t1
    call wi_timegoal
    sw a0, wi_cnt_time, t1
    call wi_pargoal
    sw a0, wi_cnt_par, t1
    SND SFX_BAREXP
    li t0, 10
    sw t0, wi_sp_state, t1
1:  lw t0, wi_sp_state
    li t1, 2
    li s1, 0
    la s0, wi_cnt_kills
    beq t0, t1, 20f
    li t1, 4
    li s1, 1
    la s0, wi_cnt_items
    beq t0, t1, 20f
    li t1, 6
    li s1, 2
    la s0, wi_cnt_secret
    beq t0, t1, 20f
    li t1, 8
    beq t0, t1, 30f
    li t1, 10
    beq t0, t1, 40f
    andi t1, t0, 1
    beqz t1, 9f
    call wi_pause
    j 9f
20: # percentage
    lw t0, 0(s0)
    addiw t0, t0, 2
    sw t0, 0(s0)
    call wi_pistol
    mv a0, s1
    call wi_spgoal
    lw t0, 0(s0)
    blt t0, a0, 9f
    sw a0, 0(s0)
    SND SFX_BAREXP
    j 50f
30: # times
    call wi_pistol
    call wi_timegoal
    lw t0, wi_cnt_time
    addiw t0, t0, 3
    blt t0, a0, 31f
    mv t0, a0
31: sw t0, wi_cnt_time, t1
    call wi_pargoal
    lw t0, wi_cnt_par
    addiw t0, t0, 3
    sw t0, wi_cnt_par, t1
    blt t0, a0, 9f
    sw a0, wi_cnt_par, t1
    call wi_timegoal
    lw t0, wi_cnt_time
    blt t0, a0, 9f
    SND SFX_BAREXP
    j 50f
40: lw t0, wi_accel
    beqz t0, 9f
    SND SFX_SGCOCK
    call wi_endstats
    j 9f
50: lw t0, wi_sp_state
    addiw t0, t0, 1
    sw t0, wi_sp_state, t1
9:  FLEAVE 3

# ---------------------------------------------------------------- cooperative
WI_initNetgameStats:
    FENTER 2
    li t0, WS_STATCOUNT
    sw t0, wi_state, t1
    sw zero, wi_accel, t1
    li t0, 1
    sw t0, wi_sp_state, t1
    li t0, TICRATE
    sw t0, wi_cnt_pause, t1
    li s0, 0
    lw s1, wi_dofrags
1:  mv a0, s0
    call wi_ingame
    beqz a0, 2f
    slli t0, s0, 2
    la t1, wi_cnt_kills
    add t1, t1, t0
    sw zero, 0(t1)
    la t1, wi_cnt_items
    add t1, t1, t0
    sw zero, 0(t1)
    la t1, wi_cnt_secret
    add t1, t1, t0
    sw zero, 0(t1)
    la t1, wi_cnt_frags
    add t1, t1, t0
    sw zero, 0(t1)
    mv a0, s0
    call WI_fragSum
    addw s1, s1, a0
2:  addi s0, s0, 1
    li t0, MAXPLAYERS
    blt s0, t0, 1b
    snez s1, s1
    sw s1, wi_dofrags, t0
    call WI_initAnimatedBack
    FLEAVE 2

# wi_nggoal(a0 = player, a1 = which 0/1/2)
wi_nggoal:
    mv t0, a1
    li a1, WBP_SKILLS
    li a2, WB_MAXKILLS
    beqz t0, 1f
    li a1, WBP_SITEMS
    li a2, WB_MAXITEMS
    li t1, 1
    beq t0, t1, 1f
    li a1, WBP_SSECRET
    li a2, WB_MAXSECRET
1:  j wi_goal

WI_updateNetgameStats:
    FENTER 5
    call WI_updateAnimatedBack
    lw t0, wi_accel
    beqz t0, 10f
    lw t0, wi_sp_state
    li t1, 10
    beq t0, t1, 10f
    sw zero, wi_accel, t1
    li s0, 0
1:  mv a0, s0
    call wi_ingame
    beqz a0, 2f
    slli s2, s0, 2
    mv a0, s0
    li a1, 0
    call wi_nggoal
    la t0, wi_cnt_kills
    add t0, t0, s2
    sw a0, 0(t0)
    mv a0, s0
    li a1, 1
    call wi_nggoal
    la t0, wi_cnt_items
    add t0, t0, s2
    sw a0, 0(t0)
    mv a0, s0
    li a1, 2
    call wi_nggoal
    la t0, wi_cnt_secret
    add t0, t0, s2
    sw a0, 0(t0)
    lw t0, wi_dofrags
    beqz t0, 2f
    mv a0, s0
    call WI_fragSum
    la t0, wi_cnt_frags
    add t0, t0, s2
    sw a0, 0(t0)
2:  addi s0, s0, 1
    li t0, MAXPLAYERS
    blt s0, t0, 1b
    SND SFX_BAREXP
    li t0, 10
    sw t0, wi_sp_state, t1
10: lw t0, wi_sp_state
    li t1, 2
    li s1, 0
    la s3, wi_cnt_kills
    beq t0, t1, 20f
    li t1, 4
    li s1, 1
    la s3, wi_cnt_items
    beq t0, t1, 20f
    li t1, 6
    li s1, 2
    la s3, wi_cnt_secret
    beq t0, t1, 20f
    li t1, 8
    beq t0, t1, 30f
    li t1, 10
    beq t0, t1, 40f
    andi t1, t0, 1
    beqz t1, 9f
    call wi_pause
    j 9f
20: # percentages of all players
    call wi_pistol
    li s4, 0                # stillticking
    li s0, 0
21: mv a0, s0
    call wi_ingame
    beqz a0, 23f
    slli t0, s0, 2
    add s2, s3, t0
    lw t0, 0(s2)
    addiw t0, t0, 2
    sw t0, 0(s2)
    mv a0, s0
    mv a1, s1
    call wi_nggoal
    lw t0, 0(s2)
    blt t0, a0, 22f
    sw a0, 0(s2)
    j 23f
22: li s4, 1
23: addi s0, s0, 1
    li t0, MAXPLAYERS
    blt s0, t0, 21b
    bnez s4, 9f
    SND SFX_BAREXP
    lw t0, wi_sp_state
    addiw t0, t0, 1
    li t1, 2
    bne s1, t1, 24f
    lw t1, wi_dofrags
    bnez t1, 24f
    addiw t0, t0, 2
24: sw t0, wi_sp_state, t1
    j 9f
30: # frags
    call wi_pistol
    li s4, 0
    li s0, 0
31: mv a0, s0
    call wi_ingame
    beqz a0, 33f
    slli t0, s0, 2
    la s2, wi_cnt_frags
    add s2, s2, t0
    lw t0, 0(s2)
    addiw t0, t0, 1
    sw t0, 0(s2)
    mv a0, s0
    call WI_fragSum
    lw t0, 0(s2)
    blt t0, a0, 32f
    sw a0, 0(s2)
    j 33f
32: li s4, 1
33: addi s0, s0, 1
    li t0, MAXPLAYERS
    blt s0, t0, 31b
    bnez s4, 9f
    SND SFX_PLDETH
    lw t0, wi_sp_state
    addiw t0, t0, 1
    sw t0, wi_sp_state, t1
    j 9f
40: lw t0, wi_accel
    beqz t0, 9f
    SND SFX_SGCOCK
    call wi_endstats
9:  FLEAVE 5

# ---------------------------------------------------------------- deathmatch
WI_initDeathmatchStats:
    FENTER 0
    li t0, WS_STATCOUNT
    sw t0, wi_state, t1
    sw zero, wi_accel, t1
    li t0, 1
    sw t0, wi_sp_state, t1
    li t0, TICRATE
    sw t0, wi_cnt_pause, t1
    la a0, wi_dm_frags
    li a1, 0
    li a2, 64+16
    call memset
    call WI_initAnimatedBack
    FLEAVE 0

# wi_clamp99(a0) -> limited to -99..99
wi_clamp99:
    li t0, 99
    ble a0, t0, 1f
    mv a0, t0
1:  li t0, -99
    bge a0, t0, 2f
    mv a0, t0
2:  ret

WI_updateDeathmatchStats:
    FENTER 6
    call WI_updateAnimatedBack
    lw t0, wi_accel
    beqz t0, 10f
    lw t0, wi_sp_state
    li t1, 4
    beq t0, t1, 10f
    sw zero, wi_accel, t1
    li s0, 0
1:  mv a0, s0
    call wi_ingame
    beqz a0, 4f
    li s1, 0
2:  mv a0, s1
    call wi_ingame
    beqz a0, 3f
    mv a0, s0
    call wi_plyr
    slli t0, s1, 2
    add t0, t0, a0
    lw t1, WBP_FRAGS(t0)
    slli t0, s0, 4
    slli t2, s1, 2
    add t0, t0, t2
    la t2, wi_dm_frags
    add t0, t0, t2
    sw t1, 0(t0)
3:  addi s1, s1, 1
    li t0, MAXPLAYERS
    blt s1, t0, 2b
    mv a0, s0
    call WI_fragSum
    slli t0, s0, 2
    la t1, wi_dm_totals
    add t0, t0, t1
    sw a0, 0(t0)
4:  addi s0, s0, 1
    li t0, MAXPLAYERS
    blt s0, t0, 1b
    SND SFX_BAREXP
    li t0, 4
    sw t0, wi_sp_state, t1
10: lw t0, wi_sp_state
    li t1, 2
    beq t0, t1, 20f
    li t1, 4
    beq t0, t1, 40f
    andi t1, t0, 1
    beqz t1, 9f
    call wi_pause
    j 9f
20: call wi_pistol
    li s4, 0
    li s0, 0
21: mv a0, s0
    call wi_ingame
    beqz a0, 26f
    mv a0, s0
    call wi_plyr
    mv s5, a0
    li s1, 0
22: mv a0, s1
    call wi_ingame
    beqz a0, 25f
    slli t0, s1, 2
    add t0, t0, s5
    lw t1, WBP_FRAGS(t0)        # goal
    slli t0, s0, 4
    slli t2, s1, 2
    add t0, t0, t2
    la t2, wi_dm_frags
    add s2, t0, t2
    lw a0, 0(s2)
    beq a0, t1, 25f
    bltz t1, 23f
    addiw a0, a0, 1
    j 24f
23: addiw a0, a0, -1
24: call wi_clamp99
    sw a0, 0(s2)
    li s4, 1
25: addi s1, s1, 1
    li t0, MAXPLAYERS
    blt s1, t0, 22b
    mv a0, s0
    call WI_fragSum
    call wi_clamp99
    slli t0, s0, 2
    la t1, wi_dm_totals
    add t0, t0, t1
    sw a0, 0(t0)
26: addi s0, s0, 1
    li t0, MAXPLAYERS
    blt s0, t0, 21b
    bnez s4, 9f
    SND SFX_BAREXP
    lw t0, wi_sp_state
    addiw t0, t0, 1
    sw t0, wi_sp_state, t1
    j 9f
40: lw t0, wi_accel
    beqz t0, 9f
    SND SFX_SLOP
    call wi_endstats
9:  FLEAVE 6

# ======================================================================== ticker
WI_checkForAccelerate:
    la t0, players
    la t1, playeringame
    li t2, 0
1:  lw t3, 0(t1)
    beqz t3, 4f
    lbu t3, PL_CMD_BUTTONS(t0)
    andi t4, t3, BT_ATTACK
    beqz t4, 2f
    lw t5, PL_ATTACKDOWN(t0)
    bnez t5, 11f
    li t5, 1
    sw t5, wi_accel, t6
11: li t5, 1
    sw t5, PL_ATTACKDOWN(t0)
    j 3f
2:  sw zero, PL_ATTACKDOWN(t0)
3:  andi t4, t3, BT_USE
    beqz t4, 31f
    lw t5, PL_USEDOWN(t0)
    bnez t5, 32f
    li t5, 1
    sw t5, wi_accel, t6
32: li t5, 1
    sw t5, PL_USEDOWN(t0)
    j 4f
31: sw zero, PL_USEDOWN(t0)
4:  addi t0, t0, SIZEOF_PLAYER
    addi t1, t1, 4
    addi t2, t2, 1
    li t3, MAXPLAYERS
    blt t2, t3, 1b
    ret

.globl WI_Ticker
WI_Ticker:
    FENTER 0
    lw t0, wi_bcnt
    addiw t0, t0, 1
    sw t0, wi_bcnt, t1
    li t1, 1
    bne t0, t1, 1f
    lw t0, gamemode
    li t1, GM_COMMERCIAL
    li a0, MUS_INTER
    bne t0, t1, 2f
    li a0, MUS_DM2INT
2:  li a1, 1
    call S_ChangeMusic
1:  call WI_checkForAccelerate
    lw t0, wi_state
    li t1, WS_SHOWNEXTLOC
    beq t0, t1, 20f
    li t1, WS_NOSTATE
    beq t0, t1, 30f
    lw t0, deathmatch
    beqz t0, 11f
    call WI_updateDeathmatchStats
    j 9f
11: lw t0, netgame
    beqz t0, 12f
    call WI_updateNetgameStats
    j 9f
12: call WI_updateStats
    j 9f
20: call WI_updateShowNextLoc
    j 9f
30: call WI_updateNoState
9:  FLEAVE 0

# ======================================================================== drawers
WI_drawShowNextLoc:
    FENTER 3
    call WI_slamBackground
    call WI_drawAnimatedBack
    lw t0, gamemode
    li t1, GM_COMMERCIAL
    beq t0, t1, 50f
    ld t0, wi_wbs
    lw t1, WB_EPSD(t0)
    li t2, 2
    ble t1, t2, 1f
    call WI_drawEL
    j 9f
1:  lw s0, WB_LAST(t0)
    li t1, 8
    bne s0, t1, 2f
    lw s0, WB_NEXT(t0)
    addiw s0, s0, -1
2:  la a0, s_wisplat
    call W_CacheLumpName
    mv s2, a0
    li s1, 0
3:  bgt s1, s0, 4f
    mv a0, s1
    mv a1, s2
    li a2, 0
    call WI_drawOnLnode
    addiw s1, s1, 1
    j 3b
4:  ld t0, wi_wbs
    lw t0, WB_DIDSECRET(t0)
    beqz t0, 5f
    li a0, 8
    mv a1, s2
    li a2, 0
    call WI_drawOnLnode
5:  lw t0, wi_snl_pointeron
    beqz t0, 6f
    la a0, s_wiurh1
    call W_CacheLumpName
    mv s1, a0
    la a0, s_wiurh0
    call W_CacheLumpName
    mv a1, a0
    mv a2, s1
    ld t0, wi_wbs
    lw a0, WB_NEXT(t0)
    call WI_drawOnLnode
6:  call WI_drawEL
    j 9f
50: ld t0, wi_wbs
    lw t0, WB_NEXT(t0)
    li t1, 30
    beq t0, t1, 9f
    call WI_drawEL
9:  FLEAVE 3

WI_drawStats:
    FENTER 2
    ld t0, wi_num
    lh t0, PATCH_HEIGHT(t0)
    li t1, 3
    mulw t0, t0, t1
    li t1, 2
    divw s0, t0, t1         # lh
    call WI_slamBackground
    call WI_drawAnimatedBack
    call WI_drawLF
    li a0, 50
    li a1, 50
    la a2, s_wiostk
    call wi_drawname
    li a0, 270
    li a1, 50
    lw a2, wi_cnt_kills
    call WI_drawPercent
    addiw s1, s0, 50
    li a0, 50
    mv a1, s1
    la a2, s_wiosti
    call wi_drawname
    li a0, 270
    mv a1, s1
    lw a2, wi_cnt_items
    call WI_drawPercent
    addw s1, s1, s0
    li a0, 50
    mv a1, s1
    la a2, s_wiscrt2
    call wi_drawname
    li a0, 270
    mv a1, s1
    lw a2, wi_cnt_secret
    call WI_drawPercent
    li a0, 16
    li a1, 168
    la a2, s_witime
    call wi_drawname
    li a0, 144
    li a1, 168
    lw a2, wi_cnt_time
    call WI_drawTime
    ld t0, wi_wbs
    lw t0, WB_EPSD(t0)
    li t1, 3
    bge t0, t1, 9f
    li a0, 176
    li a1, 168
    la a2, s_wipar
    call wi_drawname
    li a0, 304
    li a1, 168
    lw a2, wi_cnt_par
    call WI_drawTime
9:  FLEAVE 2

# wi_stpb(a0 = player) -> a0 = STPBn patch
wi_stpb:
    FENTER 1
    mv s0, a0
    la a0, wi_namebuf
    la a1, s_stpb
    call wi_cat
    mv a1, s0
    li a2, 1
    call wi_digits
    la a0, wi_namebuf
    call W_CacheLumpName
    FLEAVE 1

# wi_drawright(a0 = right x, a1 = y, a2 = name): graphic ending at x
wi_drawright:
    FENTER 2
    mv s0, a0
    mv s1, a1
    mv a0, a2
    call W_CacheLumpName
    mv a2, a0
    lh t0, PATCH_WIDTH(a2)
    subw a0, s0, t0
    mv a1, s1
    call V_DrawPatch
    FLEAVE 2

WI_drawNetgameStats:
    FENTER 8
    call WI_slamBackground
    call WI_drawAnimatedBack
    call WI_drawLF
    la a0, s_stfst01
    call W_CacheLumpName
    mv s6, a0               # star
    lh t0, PATCH_WIDTH(s6)
    srliw t0, t0, 1
    addiw s0, t0, 32        # NG_STATSX
    lw t1, wi_dofrags
    bnez t1, 1f
    addiw s0, s0, 32
1:  ld t0, wi_percent
    lh s7, PATCH_WIDTH(t0)  # pwidth
    addiw a0, s0, 64
    li a1, 50
    la a2, s_wiostk
    call wi_drawright
    la a0, s_wiobj
    call W_CheckNumForName
    la a2, s_wiosti
    bltz a0, 2f
    la a2, s_wiobj
2:  addiw a0, s0, 128
    li a1, 50
    call wi_drawright
    addiw a0, s0, 192
    li a1, 50
    la a2, s_wiosts
    call wi_drawright
    lw t0, wi_dofrags
    beqz t0, 3f
    addiw a0, s0, 256
    li a1, 50
    la a2, s_wifrgs
    call wi_drawright
3:  la a0, s_wiostk
    call W_CacheLumpName
    lh s1, PATCH_HEIGHT(a0)
    addiw s1, s1, 50        # y
    li s2, 0                # i
4:  mv a0, s2
    call wi_ingame
    beqz a0, 8f
    mv a0, s2
    call wi_stpb
    mv a2, a0
    lh t0, PATCH_WIDTH(a2)
    subw s3, s0, t0         # x - width
    mv a0, s3
    mv a1, s1
    call V_DrawPatch
    lw t0, wi_me
    bne t0, s2, 5f
    mv a0, s3
    mv a1, s1
    mv a2, s6
    call V_DrawPatch
5:  slli s4, s2, 2
    addiw s5, s1, 10
    addiw a0, s0, 64
    subw a0, a0, s7
    mv a1, s5
    la t0, wi_cnt_kills
    add t0, t0, s4
    lw a2, 0(t0)
    call WI_drawPercent
    addiw a0, s0, 128
    subw a0, a0, s7
    mv a1, s5
    la t0, wi_cnt_items
    add t0, t0, s4
    lw a2, 0(t0)
    call WI_drawPercent
    addiw a0, s0, 192
    subw a0, a0, s7
    mv a1, s5
    la t0, wi_cnt_secret
    add t0, t0, s4
    lw a2, 0(t0)
    call WI_drawPercent
    lw t0, wi_dofrags
    beqz t0, 6f
    addiw a0, s0, 256
    mv a1, s5
    la t0, wi_cnt_frags
    add t0, t0, s4
    lw a2, 0(t0)
    li a3, -1
    call WI_drawNum
6:  addiw s1, s1, 33
8:  addi s2, s2, 1
    li t0, MAXPLAYERS
    blt s2, t0, 4b
    FLEAVE 8

WI_drawDeathmatchStats:
    FENTER 8
    call WI_slamBackground
    call WI_drawAnimatedBack
    call WI_drawLF
    la a0, s_wimstt
    call W_CacheLumpName
    mv a2, a0
    lh t0, PATCH_WIDTH(a2)
    srliw t0, t0, 1
    li a0, 269
    subw a0, a0, t0
    li a1, 45
    call V_DrawPatch
    li a0, 10
    li a1, 100
    la a2, s_wikilrs
    call wi_drawname
    li a0, 5
    li a1, 50
    la a2, s_wivctms
    call wi_drawname
    la a0, s_stfst01
    call W_CacheLumpName
    mv s6, a0
    la a0, s_stfdead0
    call W_CacheLumpName
    mv s7, a0
    li s0, 82               # x
    li s1, 68               # y
    li s2, 0
1:  mv a0, s2
    call wi_ingame
    beqz a0, 3f
    mv a0, s2
    call wi_stpb
    mv s3, a0
    lh t0, PATCH_WIDTH(s3)
    srliw s4, t0, 1         # half width
    subw a0, s0, s4
    li a1, 35
    mv a2, s3
    call V_DrawPatch
    li a0, 42
    subw a0, a0, s4
    mv a1, s1
    mv a2, s3
    call V_DrawPatch
    lw t0, wi_me
    bne t0, s2, 3f
    subw a0, s0, s4
    li a1, 35
    mv a2, s7
    call V_DrawPatch
    li a0, 42
    subw a0, a0, s4
    mv a1, s1
    mv a2, s6
    call V_DrawPatch
3:  addiw s0, s0, 40
    addiw s1, s1, 33
    addi s2, s2, 1
    li t0, MAXPLAYERS
    blt s2, t0, 1b
    # numbers
    ld t0, wi_num
    lh s5, PATCH_WIDTH(t0)  # w
    li s1, 78               # y
    li s2, 0                # i
4:  mv a0, s2
    call wi_ingame
    beqz a0, 7f
    li s0, 82
    li s3, 0                # j
5:  mv a0, s3
    call wi_ingame
    beqz a0, 6f
    addw a0, s0, s5
    mv a1, s1
    slli t0, s2, 4
    slli t1, s3, 2
    add t0, t0, t1
    la t1, wi_dm_frags
    add t0, t0, t1
    lw a2, 0(t0)
    li a3, 2
    call WI_drawNum
6:  addiw s0, s0, 40
    addi s3, s3, 1
    li t0, MAXPLAYERS
    blt s3, t0, 5b
    li a0, 269
    addw a0, a0, s5
    mv a1, s1
    slli t0, s2, 2
    la t1, wi_dm_totals
    add t0, t0, t1
    lw a2, 0(t0)
    li a3, 2
    call WI_drawNum
7:  addiw s1, s1, 33
    addi s2, s2, 1
    li t0, MAXPLAYERS
    blt s2, t0, 4b
    FLEAVE 8

.globl WI_Drawer
WI_Drawer:
    FENTER 0
    lw t0, wi_state
    li t1, WS_SHOWNEXTLOC
    beq t0, t1, 20f
    li t1, WS_NOSTATE
    beq t0, t1, 30f
    lw t0, deathmatch
    beqz t0, 11f
    call WI_drawDeathmatchStats
    j 9f
11: lw t0, netgame
    beqz t0, 12f
    call WI_drawNetgameStats
    j 9f
12: call WI_drawStats
    j 9f
30: li t0, 1
    sw t0, wi_snl_pointeron, t1
20: call WI_drawShowNextLoc
9:  FLEAVE 0

# ======================================================================== start
# WI_loadData: numbers, percent, colon, minus and the animation pictures
WI_loadData:
    FENTER 6
    li s0, 0
1:  la a0, wi_namebuf
    la a1, s_winum
    call wi_cat
    mv a1, s0
    li a2, 1
    call wi_digits
    la a0, wi_namebuf
    call W_CacheLumpName
    la t0, wi_num
    slli t1, s0, 3
    add t0, t0, t1
    sd a0, 0(t0)
    addi s0, s0, 1
    li t0, 10
    blt s0, t0, 1b
    la a0, s_wipcnt
    call W_CacheLumpName
    sd a0, wi_percent, t0
    la a0, s_wicolon
    call W_CacheLumpName
    sd a0, wi_colon, t0
    sd zero, wi_minus, t0
    la a0, s_wiminus
    call W_CheckNumForName
    bltz a0, 2f
    call W_CacheLumpNum
    sd a0, wi_minus, t0
2:  # animations
    call wi_animbase
    beqz a0, 9f
    mv s0, a0               # anim
    mv s1, a1               # count
    ld t0, wi_wbs
    lw s4, WB_EPSD(t0)
    li s2, 0                # j
3:  li s3, 0                # i
4:  lw t0, AN_NANIMS(s0)
    bge s3, t0, 7f
    li t0, 1
    bne s4, t0, 5f
    li t0, 8
    bne s2, t0, 5f
    # episode 2, animation 8 uses the pictures of animation 4
    la t0, wi_anims1+4*SIZEOF_ANIM
    slli t1, s3, 3
    add t0, t0, t1
    ld a0, AN_P(t0)
    j 6f
5:  la a0, wi_namebuf
    la a1, s_wia
    call wi_cat
    mv a1, s4
    li a2, 1
    call wi_digits
    mv a1, s2
    li a2, 2
    call wi_digits
    mv a1, s3
    li a2, 2
    call wi_digits
    la a0, wi_namebuf
    call W_CacheLumpName
6:  slli t1, s3, 3
    add t1, t1, s0
    sd a0, AN_P(t1)
    addi s3, s3, 1
    j 4b
7:  addi s0, s0, SIZEOF_ANIM
    addi s2, s2, 1
    blt s2, s1, 3b
9:  FLEAVE 6

# WI_Start(a0 = wbstartstruct)
.globl WI_Start
WI_Start:
    FENTER 0
    sd a0, wi_wbs, t0
    sw zero, wi_accel, t0
    sw zero, wi_cnt, t0
    sw zero, wi_bcnt, t0
    lw t1, WB_PNUM(a0)
    sw t1, wi_me, t0
    li t1, 1
    lw t2, WB_MAXKILLS(a0)
    bnez t2, 1f
    sw t1, WB_MAXKILLS(a0)
1:  lw t2, WB_MAXITEMS(a0)
    bnez t2, 2f
    sw t1, WB_MAXITEMS(a0)
2:  lw t2, WB_MAXSECRET(a0)
    bnez t2, 3f
    sw t1, WB_MAXSECRET(a0)
3:  lw t0, gamemode
    li t1, GM_RETAIL
    beq t0, t1, 4f
    lw t2, WB_EPSD(a0)
    li t1, 2
    ble t2, t1, 4f
    addiw t2, t2, -3
    sw t2, WB_EPSD(a0)
4:  call WI_loadData
    lw t0, deathmatch
    beqz t0, 5f
    call WI_initDeathmatchStats
    j 9f
5:  lw t0, netgame
    beqz t0, 6f
    call WI_initNetgameStats
    j 9f
6:  call WI_initStats
9:  FLEAVE 0
