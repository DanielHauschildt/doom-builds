# r_sky.s - sky (spec 09 §6.3)
.include "defs.inc"

.section .text
# R_InitSkyMap: sky flat number and texture middle
.globl R_InitSkyMap
R_InitSkyMap:
    FENTER 0
    la a0, rsk_fsky
    call R_FlatNumForName
    la t0, skyflatnum
    sw a0, 0(t0)
    li t0, 100*FRACUNIT
    la t1, skytexturemid
    sw t0, 0(t1)
    FLEAVE 0

.section .rodata
rsk_fsky: .asciz "F_SKY1"

.section .bss
.balign 8
.globl skyflatnum
skyflatnum: .word 0
.globl skytexture
skytexture: .word 0
.globl skytexturemid
skytexturemid: .word 0
