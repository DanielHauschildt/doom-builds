# p_tick.s - thinkers and the level part of a tic (spec 01 §3.1, 04 §1)
.include "defs.inc"

.section .bss
.balign 16
.globl thinkercap
thinkercap: .space SIZEOF_THINKER
.balign 8
.globl leveltime
leveltime: .space 8

.section .text

# P_InitThinkers(): empty thinker list
.globl P_InitThinkers
P_InitThinkers:
    la t0, thinkercap
    sd t0, TH_PREV(t0)
    sd t0, TH_NEXT(t0)
    sd zero, TH_FUNC(t0)
    ret

# P_AddThinker(a0 = thinker): append at the end of the list
.globl P_AddThinker
P_AddThinker:
    la t0, thinkercap
    ld t1, TH_PREV(t0)
    sd a0, TH_NEXT(t1)
    sd t0, TH_NEXT(a0)
    sd t1, TH_PREV(a0)
    sd a0, TH_PREV(t0)
    ret

# P_RemoveThinker(a0 = thinker): mark removed; P_RunThinkers unlinks it
.globl P_RemoveThinker
P_RemoveThinker:
    li t0, -1
    sd t0, TH_FUNC(a0)
    ret

# P_RunThinkers(): every thinker takes its turn in order of creation
.globl P_RunThinkers
P_RunThinkers:
    FENTER 2
    la s1, thinkercap
    ld s0, TH_NEXT(s1)
1:  beq s0, s1, 9f
    ld t0, TH_FUNC(s0)
    li t1, -1
    bne t0, t1, 2f
    # removed: unlink (memory is kept, references stay readable)
    ld t2, TH_NEXT(s0)
    ld t3, TH_PREV(s0)
    sd t3, TH_PREV(t2)
    sd t2, TH_NEXT(t3)
    j 3f
2:  beqz t0, 3f
    mv a0, s0
    jalr t0
3:  ld s0, TH_NEXT(s0)
    j 1b
9:  FLEAVE 2

# P_Ticker(): the level part of a tic (spec 01 §3.1)
.globl P_Ticker
P_Ticker:
    FENTER 2
    la t0, paused
    lw t0, 0(t0)
    bnez t0, 9f
    la t0, netgame
    lw t0, 0(t0)
    bnez t0, 1f
    la t0, menuactive
    lw t0, 0(t0)
    beqz t0, 1f
    la t0, demoplayback
    lw t0, 0(t0)
    bnez t0, 1f
    # menu open, single player, no playback: stand still unless viewz == 1
    la t0, consoleplayer
    lw t0, 0(t0)
    li t1, SIZEOF_PLAYER
    mul t0, t0, t1
    la t1, players
    add t0, t0, t1
    lw t0, PL_VIEWZ(t0)
    li t1, 1
    bne t0, t1, 9f
1:  li s0, 0
    la s1, players
2:  la t0, playeringame
    slli t1, s0, 2
    add t0, t0, t1
    lw t0, 0(t0)
    beqz t0, 3f
    mv a0, s1
    call P_PlayerThink
3:  addi s0, s0, 1
    addi s1, s1, SIZEOF_PLAYER
    li t0, MAXPLAYERS
    blt s0, t0, 2b
    call P_RunThinkers
    call P_UpdateSpecials
    call P_RespawnSpecials
    la t0, leveltime
    lw t1, 0(t0)
    addiw t1, t1, 1
    sw t1, 0(t0)
9:  FLEAVE 2
