// lib.S - memory/string helpers, formatted printing, fixed-point math, random numbers, angles, memory arenas.
.include "doom.inc"

// ================================================================ memory / strings
func memcpy
    mov     x3, x0
    cbz     x2, 9f
    cmp     x2, #16
    b.lo    2f
1:  ldp     x4, x5, [x1], #16
    stp     x4, x5, [x3], #16
    sub     x2, x2, #16
    cmp     x2, #16
    b.hs    1b
    cbz     x2, 9f
2:  ldrb    w4, [x1], #1
    strb    w4, [x3], #1
    subs    x2, x2, #1
    b.ne    2b
9:  ret

func memmove
    cmp     x0, x1
    b.ls    memcpy
    add     x3, x1, x2
    cmp     x3, x0
    b.ls    memcpy
    // overlapping, dest above src: copy backwards
    add     x1, x1, x2
    add     x3, x0, x2
    cbz     x2, 9f
1:  ldrb    w4, [x1, #-1]!
    strb    w4, [x3, #-1]!
    subs    x2, x2, #1
    b.ne    1b
9:  ret

func memset
    mov     x3, x0
    cbz     x2, 9f
    and     w1, w1, #0xff
    mov     x4, #0x0101010101010101
    mul     x4, x4, x1
1:  cmp     x2, #16
    b.lo    2f
    stp     x4, x4, [x3], #16
    sub     x2, x2, #16
    b       1b
2:  cbz     x2, 9f
3:  strb    w4, [x3], #1
    subs    x2, x2, #1
    b.ne    3b
9:  ret

func strlen
    mov     x1, x0
1:  ldrb    w2, [x1], #1
    cbnz    w2, 1b
    sub     x0, x1, x0
    sub     x0, x0, #1
    ret

func strcpy
    mov     x3, x0
1:  ldrb    w2, [x1], #1
    strb    w2, [x3], #1
    cbnz    w2, 1b
    ret

// strncpy(dst, src, n): copies up to n bytes, pads with 0
func strncpy
    mov     x3, x0
    cbz     x2, 9f
1:  ldrb    w4, [x1]
    strb    w4, [x3], #1
    cbz     w4, 2f
    add     x1, x1, #1
2:  subs    x2, x2, #1
    b.ne    1b
9:  ret

func strcmp
1:  ldrb    w2, [x0], #1
    ldrb    w3, [x1], #1
    subs    w4, w2, w3
    b.ne    2f
    cbnz    w2, 1b
2:  mov     w0, w4
    ret

func toupper
    sub     w1, w0, #'a'
    cmp     w1, #25
    b.hi    1f
    sub     w0, w0, #32
1:  ret

func strcasecmp
    mov     x2, #-1
    b       strncasecmp

// strncasecmp(a, b, n)
func strncasecmp
    mov     w5, #0
1:  cbz     x2, 8f
    ldrb    w3, [x0], #1
    ldrb    w4, [x1], #1
    sub     w6, w3, #'a'
    cmp     w6, #25
    b.hi    2f
    sub     w3, w3, #32
2:  sub     w6, w4, #'a'
    cmp     w6, #25
    b.hi    3f
    sub     w4, w4, #32
3:  subs    w5, w3, w4
    b.ne    8f
    cbz     w3, 8f
    sub     x2, x2, #1
    b       1b
8:  mov     w0, w5
    ret

// ================================================================ formatted output
// M_Sprintf(x0 buf, x1 fmt, x2..x7 args) -> w0 length
func M_Sprintf
    stp     x29, x30, [sp, #-112]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    stp     x21, x22, [sp, #32]
    stp     x23, x24, [sp, #48]
    stp     x25, x26, [sp, #64]
    // args array on stack
    stp     x2, x3, [sp, #80]
    stp     x4, x5, [sp, #96]
    sub     sp, sp, #32
    stp     x6, x7, [sp]
    // copy so args are contiguous: [x29+80] x2,x3,[+96] x4,x5, then x6,x7 at sp -> rearrange
    sub     sp, sp, #64
    ldp     x9, x10, [x29, #80]
    stp     x9, x10, [sp]
    ldp     x9, x10, [x29, #96]
    stp     x9, x10, [sp, #16]
    ldp     x9, x10, [sp, #64]
    stp     x9, x10, [sp, #32]
    mov     x19, x0                 // out
    mov     x20, x1                 // fmt
    mov     x21, sp                 // arg pointer
    mov     x26, x0                 // start
.Lpf_loop:
    ldrb    w9, [x20], #1
    cbz     w9, .Lpf_end
    cmp     w9, #'%'
    b.eq    .Lpf_fmt
    strb    w9, [x19], #1
    b       .Lpf_loop
.Lpf_fmt:
    mov     w22, #0                 // left justify
    mov     w23, #' '               // pad char
    mov     w24, #0                 // width
1:  ldrb    w9, [x20], #1
    cmp     w9, #'-'
    b.ne    2f
    mov     w22, #1
    b       1b
2:  cmp     w9, #'0'
    b.ne    3f
    cbnz    w24, 3f
    mov     w23, #'0'
    b       1b
3:  sub     w10, w9, #'0'
    cmp     w10, #9
    b.hi    4f
    mov     w11, #10
    madd    w24, w24, w11, w10
    ldrb    w9, [x20], #1
    b       3b
4:  cmp     w9, #'l'
    b.ne    5f
    ldrb    w9, [x20], #1
5:  cmp     w9, #'%'
    b.ne    6f
    strb    w9, [x19], #1
    b       .Lpf_loop
6:  cbz     w9, .Lpf_end
    // produce the converted text into a temp buffer (on stack, 48 bytes below args)
    sub     x25, x29, #0            // unused
    ldr     x10, [x21], #8          // the argument
    adrl    x11, pf_tmp
    add     x12, x11, #40           // write backwards from x12
    mov     x13, x12
    cmp     w9, #'s'
    b.eq    .Lpf_str
    cmp     w9, #'c'
    b.eq    .Lpf_chr
    cmp     w9, #'x'
    b.eq    .Lpf_hex
    cmp     w9, #'X'
    b.eq    .Lpf_hexu
    cmp     w9, #'u'
    b.eq    .Lpf_udec
    // d / i: signed 32-bit
    sxtw    x10, w10
    mov     w14, #0
    cmp     x10, #0
    b.ge    7f
    neg     x10, x10
    mov     w14, #1
7:  mov     x15, #10
8:  udiv    x16, x10, x15
    msub    x17, x16, x15, x10
    add     w17, w17, #'0'
    strb    w17, [x13, #-1]!
    mov     x10, x16
    cbnz    x10, 8b
    cbz     w14, .Lpf_emit
    cmp     w23, #'0'
    b.ne    9f
    // zero padding with sign: emit sign first
    mov     w17, #'-'
    strb    w17, [x19], #1
    sub     w24, w24, #1
    b       .Lpf_emit
9:  mov     w17, #'-'
    strb    w17, [x13, #-1]!
    b       .Lpf_emit
.Lpf_udec:
    mov     w10, w10
    mov     w14, #0
    b       7b
.Lpf_hexu:
    mov     w15, #'A' - 10
    b       10f
.Lpf_hex:
    mov     w15, #'a' - 10
10: mov     w10, w10
11: and     w16, w10, #15
    cmp     w16, #10
    add     w17, w16, #'0'
    add     w16, w16, w15
    csel    w16, w17, w16, lo
    strb    w16, [x13, #-1]!
    lsr     w10, w10, #4
    cbnz    w10, 11b
    b       .Lpf_emit
.Lpf_chr:
    strb    w10, [x13, #-1]!
    b       .Lpf_emit
.Lpf_str:
    // string: x10 = pointer
    mov     x13, x10
    mov     x12, x10
    cbz     x10, .Lpf_loop
12: ldrb    w16, [x12]
    cbz     w16, .Lpf_emit
    add     x12, x12, #1
    b       12b
.Lpf_emit:
    // text is [x13, x12)
    sub     x14, x12, x13           // length
    sxtw    x24, w24
    sub     x15, x24, x14           // padding count
    cbnz    w22, 14f
13: cmp     x15, #0
    b.le    14f
    strb    w23, [x19], #1
    sub     x15, x15, #1
    b       13b
14: cmp     x13, x12
    b.hs    15f
    ldrb    w16, [x13], #1
    strb    w16, [x19], #1
    b       14b
15: cbz     w22, .Lpf_loop
16: cmp     x15, #0
    b.le    .Lpf_loop
    mov     w16, #' '
    strb    w16, [x19], #1
    sub     x15, x15, #1
    b       16b
.Lpf_end:
    strb    wzr, [x19]
    sub     x0, x19, x26
    add     sp, sp, #96
    ldp     x19, x20, [sp, #16]
    ldp     x21, x22, [sp, #32]
    ldp     x23, x24, [sp, #48]
    ldp     x25, x26, [sp, #64]
    ldp     x29, x30, [sp], #112
    ret

// I_Printf(fmt, x1..x7)
func I_Printf
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    mov     x7, x6
    mov     x6, x5
    mov     x5, x4
    mov     x4, x3
    mov     x3, x2
    mov     x2, x1
    mov     x1, x0
    adrl    x0, printbuf
    bl      M_Sprintf
    adrl    x0, printbuf
    bl      uart_puts
    ldp     x29, x30, [sp], #16
    ret

// I_Error(fmt, ...)  fatal: print, power off
func I_Error
    stp     x29, x30, [sp, #-48]!
    mov     x29, sp
    stp     x0, x1, [sp, #16]
    stp     x2, x3, [sp, #32]
    adrl    x0, err_prefix
    bl      uart_puts
    ldp     x0, x1, [sp, #16]
    ldp     x2, x3, [sp, #32]
    bl      I_Printf
    adrl    x0, err_suffix
    bl      uart_puts
    bl      I_Quit

// ================================================================ fixed point
func FixedMul
    smull   x0, w0, w1
    asr     x0, x0, #16
    ret

func FixedDiv
    // step 1: (abs(a) >> 14) >= abs(b) ?
    cmp     w0, #0
    cneg    w2, w0, lt
    asr     w2, w2, #14
    cmp     w1, #0
    cneg    w3, w1, lt
    cmp     w2, w3
    b.lt    1f
    eor     w2, w0, w1
    mov     w0, #0x7fffffff
    mov     w3, #0x80000000
    cmp     w2, #0
    csel    w0, w3, w0, lt
    ret
1:  cbz     w1, 2f
    sxtw    x2, w0
    lsl     x2, x2, #16
    sxtw    x3, w1
    sdiv    x0, x2, x3
    ret
2:  adrl    x0, divzero_msg
    b       I_Error

// ================================================================ random
func P_Random
    adrp    x1, prndindex
    ldr     w0, [x1, :lo12:prndindex]
    add     w0, w0, #1
    and     w0, w0, #0xff
    str     w0, [x1, :lo12:prndindex]
    adrl    x2, rndtable
    ldrb    w0, [x2, x0]
    ret

func M_Random
    adrp    x1, rndindex
    ldr     w0, [x1, :lo12:rndindex]
    add     w0, w0, #1
    and     w0, w0, #0xff
    str     w0, [x1, :lo12:rndindex]
    adrl    x2, rndtable
    ldrb    w0, [x2, x0]
    ret

func M_ClearRandom
    adrp    x1, rndindex
    str     wzr, [x1, :lo12:rndindex]
    adrp    x1, prndindex
    str     wzr, [x1, :lo12:prndindex]
    ret

// ================================================================ angles / distance
// SlopeDiv(w0 num, w1 den) unsigned -> w0 (0..2048)
lib_slopediv:
    cmp     w1, #512
    b.lo    1f
    lsl     w0, w0, #3
    lsr     w1, w1, #8
    udiv    w0, w0, w1
    mov     w1, #2048
    cmp     w0, w1
    csel    w0, w0, w1, ls
    ret
1:  mov     w0, #2048
    ret

// R_PointToAngle2(x1, y1, x2, y2)
func R_PointToAngle2
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    sub     w4, w2, w0              // x
    sub     w5, w3, w1              // y
    orr     w6, w4, w5
    cbz     w6, .Lpa_zero
    adrl    x7, tantoangle
    cmp     w4, #0
    b.lt    .Lpa_xneg
    cmp     w5, #0
    b.lt    .Lpa_q4
    // x>=0, y>=0
    cmp     w4, w5
    b.le    1f
    mov     w0, w5
    mov     w1, w4
    bl      lib_slopediv
    ldr     w0, [x7, w0, uxtw #2]
    b       .Lpa_ret
1:  mov     w0, w4
    mov     w1, w5
    bl      lib_slopediv
    ldr     w0, [x7, w0, uxtw #2]
    mov     w1, #0x3fffffff
    sub     w0, w1, w0
    b       .Lpa_ret
.Lpa_q4:    // x>=0, y<0
    neg     w5, w5
    cmp     w4, w5
    b.le    1f
    mov     w0, w5
    mov     w1, w4
    bl      lib_slopediv
    ldr     w0, [x7, w0, uxtw #2]
    neg     w0, w0
    b       .Lpa_ret
1:  mov     w0, w4
    mov     w1, w5
    bl      lib_slopediv
    ldr     w0, [x7, w0, uxtw #2]
    mov     w1, #0xc0000000
    add     w0, w1, w0
    b       .Lpa_ret
.Lpa_xneg:
    neg     w4, w4
    cmp     w5, #0
    b.lt    .Lpa_q3
    cmp     w4, w5
    b.le    1f
    mov     w0, w5
    mov     w1, w4
    bl      lib_slopediv
    ldr     w0, [x7, w0, uxtw #2]
    mov     w1, #0x7fffffff
    sub     w0, w1, w0
    b       .Lpa_ret
1:  mov     w0, w4
    mov     w1, w5
    bl      lib_slopediv
    ldr     w0, [x7, w0, uxtw #2]
    mov     w1, #0x40000000
    add     w0, w1, w0
    b       .Lpa_ret
.Lpa_q3:
    neg     w5, w5
    cmp     w4, w5
    b.le    1f
    mov     w0, w5
    mov     w1, w4
    bl      lib_slopediv
    ldr     w0, [x7, w0, uxtw #2]
    mov     w1, #0x80000000
    add     w0, w1, w0
    b       .Lpa_ret
1:  mov     w0, w4
    mov     w1, w5
    bl      lib_slopediv
    ldr     w0, [x7, w0, uxtw #2]
    mov     w1, #0xbfffffff
    sub     w0, w1, w0
    b       .Lpa_ret
.Lpa_zero:
    mov     w0, #0
.Lpa_ret:
    ldp     x29, x30, [sp], #16
    ret

func P_AproxDistance
    cmp     w0, #0
    cneg    w0, w0, lt
    cmp     w1, #0
    cneg    w1, w1, lt
    cmp     w0, w1
    csel    w2, w0, w1, lt          // smaller
    add     w0, w0, w1
    sub     w0, w0, w2, asr #1
    ret

// ================================================================ memory arenas
.equ PERM_SIZE, 64*1024*1024
.equ HEAP_LIMIT, 0x4FE00000

func Z_Init
    adrl    x0, __heap_start
    add     x0, x0, #15
    and     x0, x0, #~15
    adrl    x1, z_perm
    str     x0, [x1]
    ldr     x2, =PERM_SIZE
    add     x0, x0, x2
    adrl    x1, z_level_base
    str     x0, [x1]
    adrl    x1, z_level
    str     x0, [x1]
    ret

// Z_Malloc(size) -> zeroed permanent block
func Z_Malloc
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    str     x19, [sp, #16]
    add     x2, x0, #15
    and     x2, x2, #~15
    adrl    x1, z_perm
    ldr     x0, [x1]
    add     x3, x0, x2
    adrl    x4, z_level_base
    ldr     x4, [x4]
    cmp     x3, x4
    b.hi    1f
    str     x3, [x1]
    mov     x19, x0
    mov     w1, #0
    bl      memset
    mov     x0, x19
    ldr     x19, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret
1:  adrl    x0, nomem_msg
    bl      I_Error

func Z_LevelMalloc
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    str     x19, [sp, #16]
    add     x2, x0, #15
    and     x2, x2, #~15
    adrl    x1, z_level
    ldr     x0, [x1]
    add     x3, x0, x2
    ldr     x4, =HEAP_LIMIT
    cmp     x3, x4
    b.hi    1f
    str     x3, [x1]
    mov     x19, x0
    mov     w1, #0
    bl      memset
    mov     x0, x19
    ldr     x19, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret
1:  adrl    x0, nomem_msg
    bl      I_Error

func Z_FreeLevel
    adrl    x1, z_level_base
    ldr     x0, [x1]
    adrl    x1, z_level
    str     x0, [x1]
    ret

// ================================================================ data
    .section .rodata
err_prefix:  .asciz "\nI_Error: "
err_suffix:  .asciz "\n"
divzero_msg: .asciz "FixedDiv: division by zero"
nomem_msg:   .asciz "out of memory"

    .data
    .balign 8
    .global prndindex, rndindex, validcount
prndindex:  .word 0
rndindex:   .word 0
validcount: .word 1
    .balign 8
z_perm:       .quad 0
z_level:      .quad 0
z_level_base: .quad 0

    .bss
    .balign 16
pf_tmp:   .space 48
printbuf: .space 1024
