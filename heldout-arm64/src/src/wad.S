// wad.S - lumps of the embedded IWAD (chapter 03 §1)
.include "doom.inc"

// W_Init: checks the header, builds the upper-cased 8-byte name table
func W_Init
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    adrl    x0, wad_start
    ldr     w1, [x0]
    ldr     w2, =0x44415749         // "IWAD"
    cmp     w1, w2
    b.eq    1f
    ldr     w2, =0x44415750         // "PWAD"
    cmp     w1, w2
    b.eq    1f
    adrl    x0, badwad_msg
    bl      I_Error
1:  ldr     w1, [x0, #4]
    adrl    x2, numlumps
    str     w1, [x2]
    ldrsw   x3, [x0, #8]
    add     x3, x0, x3
    adrl    x2, w_dir
    str     x3, [x2]
    // names: numlumps * 8
    lsl     x0, x1, #3
    bl      Z_Malloc
    adrl    x2, w_names
    str     x0, [x2]
    ldrw    w1, numlumps
    adrl    x3, w_dir
    ldr     x3, [x3]
    mov     x4, #0
2:  cmp     w4, w1
    b.hs    9f
    add     x5, x3, x4, lsl #4
    add     x5, x5, #8
    mov     x6, #0
    mov     x7, #0                  // packed name
    mov     w9, #0                  // ended
3:  ldrb    w8, [x5, x6]
    cbz     w8, 4f
    cbnz    w9, 5f
    sub     w10, w8, #'a'
    cmp     w10, #25
    b.hi    6f
    sub     w8, w8, #32
6:  lsl     x10, x6, #3
    lsl     x8, x8, x10
    orr     x7, x7, x8
    b       5f
4:  mov     w9, #1
5:  add     x6, x6, #1
    cmp     x6, #8
    b.lo    3b
    str     x7, [x0, x4, lsl #3]
    add     x4, x4, #1
    b       2b
9:  ldp     x29, x30, [sp], #16
    ret

// pack name at x0 into x0 (upper-cased, stops at NUL, max 8)
w_pack:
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

func W_CheckNumForName
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    bl      w_pack
    adrl    x1, w_names
    ldr     x1, [x1]
    ldrw    w2, numlumps
1:  subs    w2, w2, #1
    b.lt    8f
    ldr     x3, [x1, x2, lsl #3]
    cmp     x3, x0
    b.ne    1b
    mov     w0, w2
    ldp     x29, x30, [sp], #16
    ret
8:  mov     w0, #-1
    ldp     x29, x30, [sp], #16
    ret

func W_GetNumForName
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    str     x0, [sp, #16]
    bl      W_CheckNumForName
    cmn     w0, #1
    b.eq    1f
    ldp     x29, x30, [sp], #32
    ret
1:  // name may lack a NUL within 8 chars: copy
    ldr     x1, [sp, #16]
    adrl    x0, w_tmpname
    mov     x2, #8
    bl      strncpy
    adrl    x0, notfound_msg
    adrl    x1, w_tmpname
    bl      I_Error

func W_CacheLumpNum
    adrl    x1, w_dir
    ldr     x1, [x1]
    add     x1, x1, w0, uxtw #4
    ldrsw   x2, [x1]
    adrl    x0, wad_start
    add     x0, x0, x2
    ret

func W_CacheLumpName
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    bl      W_GetNumForName
    bl      W_CacheLumpNum
    ldp     x29, x30, [sp], #16
    ret

func W_LumpLength
    adrl    x1, w_dir
    ldr     x1, [x1]
    add     x1, x1, w0, uxtw #4
    ldr     w0, [x1, #4]
    ret

func W_LumpName
    adrl    x1, w_dir
    ldr     x1, [x1]
    add     x0, x1, w0, uxtw #4
    add     x0, x0, #8
    ret

    .section .rodata
badwad_msg:   .asciz "game file is not a WAD"
notfound_msg: .asciz "W_GetNumForName: %s not found!"

    .data
    .balign 8
    .global numlumps
numlumps: .word 0
    .balign 8
w_dir:    .quad 0
w_names:  .quad 0
w_tmpname: .space 16
