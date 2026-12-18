// boot.S - entry point (arm64 Image header), EL setup, MMU, exception vectors.
.include "doom.inc"

.equ STACK_TOP, 0x50000000

    .section .text.boot, "ax"
    .global _start
_start:
    b       real_start          // code0
    .word   0                   // code1
    .quad   0x80000             // text_offset
    .quad   __image_size        // image_size
    .quad   0x0a                // flags: LE, 4K pages, anywhere
    .quad   0, 0, 0
    .ascii  "ARM\x64"
    .word   0

real_start:
    msr     daifset, #0xf
    mrs     x0, CurrentEL
    lsr     x0, x0, #2
    cmp     x0, #2
    b.ne    1f
    // EL2 -> EL1
    mov     x0, #(1 << 31)              // HCR_EL2.RW
    msr     hcr_el2, x0
    mov     x0, #0x3c5                  // EL1h, masked
    msr     spsr_el2, x0
    adr     x0, 1f
    msr     elr_el2, x0
    mov     x0, #3
    msr     cnthctl_el2, x0
    msr     cntvoff_el2, xzr
    eret
1:
    ldr     x0, =STACK_TOP
    mov     sp, x0
    // FP/SIMD on
    mov     x0, #(3 << 20)
    msr     cpacr_el1, x0
    isb
    // vectors
    adrl    x0, vectors
    msr     vbar_el1, x0
    // clear bss
    adrl    x0, __bss_start
    adrl    x1, __bss_end
2:  cmp     x0, x1
    b.hs    3f
    stp     xzr, xzr, [x0], #16
    b       2b
3:
    // page table: L1 with 1 GiB blocks, 39-bit VA
    adrl    x0, boot_l1
    ldr     x1, =0x00000000000000000 + (1 << 10) + (0 << 2) + 1 + (3 << 53)   // device, AF, XN
    str     x1, [x0]
    ldr     x1, =0x40000000 + (1 << 10) + (3 << 8) + (1 << 2) + 1            // normal WB, inner shareable
    str     x1, [x0, #8]
    ldr     x1, =0x80000000 + (1 << 10) + (3 << 8) + (1 << 2) + 1
    str     x1, [x0, #16]
    ldr     x1, =0xC0000000 + (1 << 10) + (3 << 8) + (1 << 2) + 1
    str     x1, [x0, #24]
    ldr     x1, =0xFF00                 // attr0 device nGnRnE, attr1 normal WB
    msr     mair_el1, x1
    ldr     x1, =(25) | (1 << 8) | (1 << 10) | (3 << 12) | (1 << 23) | (2 << 32)
    msr     tcr_el1, x1
    msr     ttbr0_el1, x0
    dsb     sy
    tlbi    vmalle1
    dsb     sy
    isb
    mrs     x1, sctlr_el1
    orr     x1, x1, #1                  // M
    orr     x1, x1, #(1 << 2)           // C
    orr     x1, x1, #(1 << 12)          // I
    bic     x1, x1, #(1 << 1)           // no alignment checks
    bic     x1, x1, #(1 << 3)           // SA
    bic     x1, x1, #(1 << 4)           // SA0
    msr     sctlr_el1, x1
    isb
    bl      platform_init
    bl      D_DoomMain
4:  wfi
    b       4b

// ---------------------------------------------------------------- exceptions
    .text
    .balign 2048
vectors:
    .rept 16
    .balign 128
    b       exc_handler
    .endr

exc_handler:
    // save x0..x30 to exc_regs, then print them
    stp     x0, x1, [sp, #-16]!
    adrl    x0, exc_regs
    ldp     x1, x16, [sp], #16
    str     x1, [x0]
    str     x16, [x0, #8]
    stp     x2, x3, [x0, #16]
    stp     x4, x5, [x0, #32]
    stp     x6, x7, [x0, #48]
    stp     x8, x9, [x0, #64]
    stp     x10, x11, [x0, #80]
    stp     x12, x13, [x0, #96]
    stp     x14, x15, [x0, #112]
    stp     x16, x17, [x0, #128]
    stp     x18, x19, [x0, #144]
    stp     x20, x21, [x0, #160]
    stp     x22, x23, [x0, #176]
    stp     x24, x25, [x0, #192]
    stp     x26, x27, [x0, #208]
    stp     x28, x29, [x0, #224]
    str     x30, [x0, #240]
    mov     x1, sp
    str     x1, [x0, #248]
    ldr     x0, =STACK_TOP - 0x1000
    mov     sp, x0
    mov     x19, #0
1:  adrl    x0, exc_regmsg
    mov     x1, x19
    adrl    x2, exc_regs
    ldr     x3, [x2, x19, lsl #3]
    lsr     x2, x3, #32
    bl      I_Printf
    add     x19, x19, #1
    cmp     x19, #32
    b.lo    1b
    adrl    x0, exc_msg
    mrs     x1, esr_el1
    mrs     x2, elr_el1
    mrs     x3, far_el1
    adrl    x4, exc_regs
    ldr     x4, [x4, #240]
    bl      I_Error

    .section .rodata
exc_regmsg: .asciz "x%d=%x%08x\n"
exc_msg: .asciz "CPU exception: ESR=%x ELR=%x FAR=%x LR=%x\n"

    .bss
    .balign 4096
boot_l1: .space 4096
exc_regs: .space 256

