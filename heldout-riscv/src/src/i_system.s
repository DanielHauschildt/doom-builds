# i_system.s - boot, traps, serial port, exit, time, memory, command line.
.include "defs.inc"

.equ UART0, 0x10000000
.equ SIFIVE_TEST, 0x100000
.equ CLINT_MTIME, 0x0200BFF8
.equ MTIME_HZ, 10000000
.equ PERM_HEAP_END, 0x8C000000
.equ LEVEL_ARENA_START, 0x8C000000
.equ LEVEL_ARENA_END, 0x9F000000
.equ STACK_SIZE, 0x100000

# ------------------------------------------------------------------ boot
.section .text.boot
.globl _start
_start:
    csrr t0, mhartid
    bnez t0, park
    la sp, stack_top
    mv s0, a1                   # device tree from QEMU
    # clear bss
    la t0, __bss_start
    la t1, __bss_end
1:  bgeu t0, t1, 2f
    sd zero, 0(t0)
    addi t0, t0, 8
    j 1b
2:  la t0, trap_entry
    csrw mtvec, t0
    csrw mie, zero
    la t0, dtb_ptr
    sd s0, 0(t0)
    call I_InitSystem
    call D_DoomMain
    li a0, 0
    call I_Exit
park:
    wfi
    j park

.section .text
# ------------------------------------------------------------------ trap
.balign 4
trap_entry:
    la sp, stack_top
    la a0, msg_trap
    call I_Print
    csrr a0, mcause
    call I_PrintHex
    la a0, msg_mepc
    call I_Print
    csrr a0, mepc
    call I_PrintHex
    la a0, msg_mtval
    call I_Print
    csrr a0, mtval
    call I_PrintHex
    li a0, 10
    call I_PutChar
    li a0, 3
    call I_Exit

# ------------------------------------------------------------------ init
.globl I_InitSystem
I_InitSystem:
    FENTER 0
    li t0, CLINT_MTIME
    ld t1, 0(t0)
    la t2, basetime
    sd t1, 0(t2)
    la t0, heap_ptr
    la t1, __heap_start
    sd t1, 0(t0)
    la t0, level_ptr
    li t1, LEVEL_ARENA_START
    sd t1, 0(t0)
    call I_ParseBootargs
    FLEAVE 0

# ------------------------------------------------------------------ exit
# I_Exit(a0 = status): ends QEMU with this exit status
.globl I_Exit
I_Exit:
    li t0, SIFIVE_TEST
    beqz a0, 1f
    slli a0, a0, 16
    li t1, 0x3333
    or a0, a0, t1
    sw a0, 0(t0)
    j 2f
1:  li t1, 0x5555
    sw t1, 0(t0)
2:  wfi
    j 2b

# I_Error(a0 = message, a1..a5 = printf args): fatal error
.globl I_Error
I_Error:
    addi sp, sp, -64
    sd a0, 0(sp)
    sd a1, 8(sp)
    sd a2, 16(sp)
    sd a3, 24(sp)
    sd a4, 32(sp)
    sd a5, 40(sp)
    la a0, msg_error
    call I_Print
    ld a0, 0(sp)
    ld a1, 8(sp)
    ld a2, 16(sp)
    ld a3, 24(sp)
    ld a4, 32(sp)
    ld a5, 40(sp)
    call I_Printf
    li a0, 10
    call I_PutChar
    call I_ErrorHook            # weak: game may write a recording etc.
    li a0, 1
    call I_Exit

.weak I_ErrorHook
I_ErrorHook:
    ret

# ------------------------------------------------------------------ serial
.globl I_PutChar
I_PutChar:
    li t0, UART0
1:  lbu t1, 5(t0)
    andi t1, t1, 0x20
    beqz t1, 1b
    sb a0, 0(t0)
    ret

# I_Print(a0 = zero terminated string)
.globl I_Print
I_Print:
    li t0, UART0
1:  lbu t2, 0(a0)
    beqz t2, 3f
2:  lbu t1, 5(t0)
    andi t1, t1, 0x20
    beqz t1, 2b
    sb t2, 0(t0)
    addi a0, a0, 1
    j 1b
3:  ret

# I_PrintHex(a0): prints 0x + 16 hex digits
.globl I_PrintHex
I_PrintHex:
    FENTER 2
    mv s0, a0
    li a0, '0'
    call I_PutChar
    li a0, 'x'
    call I_PutChar
    li s1, 60
1:  srl a0, s0, s1
    andi a0, a0, 15
    la t0, hexdigits
    add t0, t0, a0
    lbu a0, 0(t0)
    call I_PutChar
    addi s1, s1, -4
    bgez s1, 1b
    FLEAVE 2

# I_PrintDec(a0 = signed 64-bit)
.globl I_PrintDec
I_PrintDec:
    FENTER 2
    addi sp, sp, -32
    mv s0, a0
    bgez s0, 1f
    li a0, '-'
    call I_PutChar
    neg s0, s0
1:  mv s1, sp
    addi s1, s1, 31
    sb zero, 0(s1)
    li t1, 10
2:  remu t0, s0, t1
    divu s0, s0, t1
    addi t0, t0, '0'
    addi s1, s1, -1
    sb t0, 0(s1)
    bnez s0, 2b
    mv a0, s1
    call I_Print
    addi sp, sp, 32
    FLEAVE 2

# I_Printf(a0 = format, a1..a5 args): supports %s %d %x %c %%
.globl I_Printf
I_Printf:
    FENTER 4
    addi sp, sp, -48
    sd a1, 0(sp)
    sd a2, 8(sp)
    sd a3, 16(sp)
    sd a4, 24(sp)
    sd a5, 32(sp)
    mv s0, a0
    mv s1, sp                   # next argument
1:  lbu s2, 0(s0)
    beqz s2, 9f
    addi s0, s0, 1
    li t0, '%'
    beq s2, t0, 2f
    mv a0, s2
    call I_PutChar
    j 1b
2:  lbu s2, 0(s0)
    addi s0, s0, 1
    li t0, 's'
    beq s2, t0, 3f
    li t0, 'd'
    beq s2, t0, 4f
    li t0, 'x'
    beq s2, t0, 5f
    li t0, 'c'
    beq s2, t0, 6f
    mv a0, s2
    call I_PutChar
    j 1b
3:  ld a0, 0(s1)
    addi s1, s1, 8
    beqz a0, 1b
    call I_Print
    j 1b
4:  ld a0, 0(s1)
    addi s1, s1, 8
    sext.w a0, a0
    call I_PrintDec
    j 1b
5:  ld a0, 0(s1)
    addi s1, s1, 8
    slli a0, a0, 32
    srli a0, a0, 32
    call I_PrintHexShort
    j 1b
6:  ld a0, 0(s1)
    addi s1, s1, 8
    call I_PutChar
    j 1b
9:  addi sp, sp, 48
    FLEAVE 4

# lower-case hex without leading zeros
I_PrintHexShort:
    FENTER 3
    mv s0, a0
    li s1, 60
    li s2, 0                    # printed something
1:  srl a0, s0, s1
    andi a0, a0, 15
    bnez a0, 2f
    bnez s2, 2f
    bnez s1, 3f
2:  li s2, 1
    la t0, hexdigits
    add t0, t0, a0
    lbu a0, 0(t0)
    call I_PutChar
3:  addi s1, s1, -4
    bgez s1, 1b
    FLEAVE 3

# ------------------------------------------------------------------ time
# I_GetTime(): tics (1/35 s) since start = ms*35/1000
.globl I_GetTime
I_GetTime:
    li t0, CLINT_MTIME
    ld a0, 0(t0)
    la t1, basetime
    ld t1, 0(t1)
    sub a0, a0, t1
    li t1, 10000               # mtime ticks per ms
    divu a0, a0, t1
    li t1, 35
    mul a0, a0, t1
    li t1, 1000
    divu a0, a0, t1
    ret

# I_GetTimeMS(): milliseconds since start
.globl I_GetTimeMS
I_GetTimeMS:
    li t0, CLINT_MTIME
    ld a0, 0(t0)
    la t1, basetime
    ld t1, 0(t1)
    sub a0, a0, t1
    li t1, 10000
    divu a0, a0, t1
    ret

# I_GetTimeUS(): microseconds since start
.globl I_GetTimeUS
I_GetTimeUS:
    li t0, CLINT_MTIME
    ld a0, 0(t0)
    la t1, basetime
    ld t1, 0(t1)
    sub a0, a0, t1
    li t1, 10
    divu a0, a0, t1
    ret

# I_WaitUS(a0 = microseconds)
.globl I_WaitUS
I_WaitUS:
    li t0, CLINT_MTIME
    ld t1, 0(t0)
    li t2, 10
    mul a0, a0, t2
    add t1, t1, a0
1:  ld t2, 0(t0)
    bltu t2, t1, 1b
    ret

# ------------------------------------------------------------------ memory
# Z_Malloc(a0 = size): permanent memory, zeroed, 16-byte aligned
.globl Z_Malloc
Z_Malloc:
    la t0, heap_ptr
    ld t1, 0(t0)
    addi a0, a0, 15
    andi a0, a0, -16
    add t2, t1, a0
    li t3, PERM_HEAP_END
    bgtu t2, t3, 1f
    sd t2, 0(t0)
    mv a2, a0
    mv a0, t1
    li a1, 0
    j memset
1:  FATAL "Z_Malloc: out of memory"

# Z_LevelAlloc(a0 = size): memory freed at the next Z_LevelReset, zeroed
.globl Z_LevelAlloc
Z_LevelAlloc:
    la t0, level_ptr
    ld t1, 0(t0)
    addi a0, a0, 15
    andi a0, a0, -16
    add t2, t1, a0
    li t3, LEVEL_ARENA_END
    bgtu t2, t3, 1f
    sd t2, 0(t0)
    mv a2, a0
    mv a0, t1
    li a1, 0
    j memset
1:  FATAL "Z_LevelAlloc: out of level memory"

.globl Z_LevelReset
Z_LevelReset:
    la t0, level_ptr
    li t1, LEVEL_ARENA_START
    sd t1, 0(t0)
    ret

# memset(a0 = dst, a1 = byte, a2 = n) -> a0
.globl memset
memset:
    mv t0, a0
    andi a1, a1, 0xff
    beqz a2, 9f
    # small or unaligned: bytewise until aligned
1:  andi t1, t0, 7
    beqz t1, 2f
    sb a1, 0(t0)
    addi t0, t0, 1
    addi a2, a2, -1
    beqz a2, 9f
    j 1b
2:  li t2, 0x0101010101010101
    mul t2, t2, a1
3:  li t1, 8
    bltu a2, t1, 4f
    sd t2, 0(t0)
    addi t0, t0, 8
    addi a2, a2, -8
    j 3b
4:  beqz a2, 9f
    sb a1, 0(t0)
    addi t0, t0, 1
    addi a2, a2, -1
    j 4b
9:  ret

# memcpy(a0 = dst, a1 = src, a2 = n) -> a0  (no overlap)
.globl memcpy
memcpy:
    mv t0, a0
    or t1, a0, a1
    andi t1, t1, 7
    bnez t1, 4f
1:  li t1, 8
    bltu a2, t1, 4f
    ld t2, 0(a1)
    sd t2, 0(t0)
    addi a1, a1, 8
    addi t0, t0, 8
    addi a2, a2, -8
    j 1b
4:  beqz a2, 9f
    lbu t2, 0(a1)
    sb t2, 0(t0)
    addi a1, a1, 1
    addi t0, t0, 1
    addi a2, a2, -1
    j 4b
9:  ret

# memmove(a0 = dst, a1 = src, a2 = n) -> a0
.globl memmove
memmove:
    bleu a0, a1, memcpy
    add t0, a0, a2
    add t1, a1, a2
1:  beqz a2, 9f
    addi t0, t0, -1
    addi t1, t1, -1
    lbu t2, 0(t1)
    sb t2, 0(t0)
    addi a2, a2, -1
    j 1b
9:  ret

# strlen(a0) -> a0
.globl strlen
strlen:
    mv t0, a0
1:  lbu t1, 0(t0)
    beqz t1, 2f
    addi t0, t0, 1
    j 1b
2:  sub a0, t0, a0
    ret

# strcasecmp(a0, a1) -> 0 if equal (ASCII, ignoring case)
.globl strcasecmp
strcasecmp:
1:  lbu t0, 0(a0)
    lbu t1, 0(a1)
    addi t2, t0, -'A'
    li t3, 26
    bgeu t2, t3, 2f
    addi t0, t0, 32
2:  addi t2, t1, -'A'
    bgeu t2, t3, 3f
    addi t1, t1, 32
3:  bne t0, t1, 4f
    beqz t0, 5f
    addi a0, a0, 1
    addi a1, a1, 1
    j 1b
4:  sub a0, t0, t1
    ret
5:  li a0, 0
    ret

# ------------------------------------------------------------------ command line
# The device tree's /chosen/bootargs (qemu -append "...") becomes
# myargv[1..], myargv[0] = "doom".
I_ParseBootargs:
    FENTER 6
    la t0, myargv
    la t1, str_doom
    sd t1, 0(t0)
    li t1, 1
    la t0, myargc
    sw t1, 0(t0)
    la t0, dtb_ptr
    ld s0, 0(t0)
    beqz s0, 90f
    lwu t0, 0(s0)
    li t1, 0xedfe0dd0           # 0xd00dfeed big endian read little
    bne t0, t1, 90f
    lwu a0, 8(s0)               # off_dt_struct
    call bswap32
    add s1, s0, a0
    lwu a0, 12(s0)              # off_dt_strings
    call bswap32
    add s2, s0, a0
10: lwu a0, 0(s1)
    call bswap32
    addi s1, s1, 4
    li t0, 1
    beq a0, t0, 20f             # BEGIN_NODE
    li t0, 3
    beq a0, t0, 30f             # PROP
    li t0, 9
    beq a0, t0, 90f             # END
    j 10b                       # END_NODE, NOP
20: lbu t0, 0(s1)               # skip name
    addi s1, s1, 1
    bnez t0, 20b
    addi s1, s1, 3
    andi s1, s1, -4
    j 10b
30: lwu a0, 0(s1)
    call bswap32
    mv s3, a0                   # len
    lwu a0, 4(s1)
    call bswap32
    add a0, a0, s2              # name
    addi s4, s1, 8              # value
    la a1, str_bootargs
    call strcasecmp
    bnez a0, 35f
    # copy value into argbuf (max 511)
    la t0, argbuf
    mv t1, s4
    li t2, 511
    bltu s3, t2, 31f
    mv s3, t2
31: beqz s3, 32f
    lbu t3, 0(t1)
    sb t3, 0(t0)
    addi t0, t0, 1
    addi t1, t1, 1
    addi s3, s3, -1
    j 31b
32: sb zero, 0(t0)
    call I_SplitArgs
    j 90f
35: add s1, s4, s3
    addi s1, s1, 3
    andi s1, s1, -4
    j 10b
90: FLEAVE 6

I_SplitArgs:
    la t0, argbuf
    la t1, myargv
    la t5, myargc
    lw t2, 0(t5)
1:  lbu t3, 0(t0)
    beqz t3, 9f
    li t4, ' '
    bgtu t3, t4, 2f
    addi t0, t0, 1
    j 1b
2:  li t4, 63
    bge t2, t4, 9f
    slli t4, t2, 3
    add t4, t4, t1
    sd t0, 0(t4)
    addi t2, t2, 1
3:  lbu t3, 0(t0)
    beqz t3, 9f
    li t4, ' '
    bleu t3, t4, 4f
    addi t0, t0, 1
    j 3b
4:  sb zero, 0(t0)
    addi t0, t0, 1
    j 1b
9:  sw t2, 0(t5)
    ret

.globl bswap32
bswap32:
    srli t0, a0, 24
    andi t0, t0, 0xff
    srli t1, a0, 8
    li t2, 0xff00
    and t1, t1, t2
    or t0, t0, t1
    slli t1, a0, 8
    li t2, 0xff0000
    and t1, t1, t2
    or t0, t0, t1
    andi t1, a0, 0xff
    slli t1, t1, 24
    or a0, t0, t1
    ret

# M_CheckParm(a0 = option string) -> index in myargv (1..) or 0
.globl M_CheckParm
M_CheckParm:
    FENTER 3
    mv s0, a0
    li s1, 1
1:  la t0, myargc
    lw t0, 0(t0)
    bge s1, t0, 8f
    la t0, myargv
    slli t1, s1, 3
    add t0, t0, t1
    ld a1, 0(t0)
    mv a0, s0
    call strcasecmp
    beqz a0, 9f
    addi s1, s1, 1
    j 1b
8:  li s1, 0
9:  mv a0, s1
    FLEAVE 3

.section .rodata
msg_trap:   .asciz "\nTRAP mcause="
msg_mepc:   .asciz " mepc="
msg_mtval:  .asciz " mtval="
msg_error:  .asciz "Error: "
hexdigits:  .ascii "0123456789abcdef"
str_doom:   .asciz "doom"
str_bootargs: .asciz "bootargs"

.section .data
.balign 8
.globl myargc
myargc: .word 0
.balign 8
.globl myargv
myargv: .fill 64, 8, 0

.section .bss
.balign 16
stack_bottom: .space STACK_SIZE
stack_top:
.balign 8
dtb_ptr: .dword 0
basetime: .dword 0
heap_ptr: .dword 0
level_ptr: .dword 0
argbuf: .space 512
