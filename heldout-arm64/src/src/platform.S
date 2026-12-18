// platform.S - PL011 serial, generic timer, ramfb display (fw_cfg), virtio-mmio keyboard, power off.
.include "doom.inc"

.equ UART_BASE,   0x09000000
.equ FWCFG_BASE,  0x09020000
.equ VIRTIO_BASE, 0x0a000000
.ifndef TIMESCALE
.equ TIMESCALE, 1
.endif
.equ FB_W, 640
.equ FB_H, 480

// ================================================================ init
func platform_init
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    bl      Z_Init
    mrs     x0, cntvct_el0
    adrl    x1, timer_start
    str     x0, [x1]
    mrs     x0, cntfrq_el0
    adrl    x1, timer_freq
    str     x0, [x1]
    adrl    x0, hello_msg
    bl      uart_puts
    bl      W_Init
    bl      V_Init
    bl      fb_init
    bl      kbd_init
    ldp     x29, x30, [sp], #16
    ret

// ================================================================ serial
func uart_putc
    ldr     x1, =UART_BASE
1:  ldr     w2, [x1, #0x18]
    tbnz    w2, #5, 1b
    str     w0, [x1]
    ret

// uart_puts(x0 str) - clobbers only x0..x3
func uart_puts
    ldr     x1, =UART_BASE
1:  ldrb    w3, [x0], #1
    cbz     w3, 9f
    cmp     w3, #10
    b.ne    2f
3:  ldr     w2, [x1, #0x18]
    tbnz    w2, #5, 3b
    mov     w2, #13
    str     w2, [x1]
2:  ldr     w2, [x1, #0x18]
    tbnz    w2, #5, 2b
    str     w3, [x1]
    b       1b
9:  ret

func I_Print
    b       uart_puts

// ================================================================ time
func I_GetTime
    mrs     x0, cntvct_el0
    adrl    x1, timer_start
    ldr     x1, [x1]
    sub     x0, x0, x1
    mov     x2, #35*TIMESCALE
    mul     x0, x0, x2
    adrl    x1, timer_freq
    ldr     x1, [x1]
    udiv    x0, x0, x1
    ret

func I_GetTimeMS
    mrs     x0, cntvct_el0
    adrl    x1, timer_start
    ldr     x1, [x1]
    sub     x0, x0, x1
    mov     x2, #1000
    mul     x0, x0, x2
    adrl    x1, timer_freq
    ldr     x1, [x1]
    udiv    x0, x0, x1
    ret

func I_Sleep
    yield
    ret

// ================================================================ power
func I_Quit
    ldr     x0, =0x84000008         // PSCI SYSTEM_OFF
    hvc     #0
1:  wfi
    b       1b

// ================================================================ ramfb through fw_cfg DMA
// returns w0 = selector of "etc/ramfb" or -1
fwcfg_find_ramfb:
    ldr     x1, =FWCFG_BASE
    mov     w2, #0x1900             // key 0x0019 big-endian
    strh    w2, [x1, #8]
    ldr     w3, [x1]                // count (big endian, 4 bytes read as 4 byte-reads in a 32 bit access)
    rev     w3, w3
    mov     w4, #0
1:  cmp     w4, w3
    b.hs    8f
    // entry: size(4) select(2) reserved(2) name(56)
    ldr     w5, [x1]                // size
    ldrh    w6, [x1]                // select (BE)
    rev16   w6, w6
    ldrh    w7, [x1]                // reserved
    adrl    x8, fw_name
    mov     w9, #0
2:  ldrb    w10, [x1]
    strb    w10, [x8, x9]
    add     w9, w9, #1
    cmp     w9, #56
    b.lo    2b
    // compare with "etc/ramfb"
    adrl    x10, ramfb_name
    mov     x9, #0
3:  ldrb    w11, [x10, x9]
    ldrb    w12, [x8, x9]
    cmp     w11, w12
    b.ne    4f
    cbz     w11, 7f
    add     x9, x9, #1
    b       3b
4:  add     w4, w4, #1
    b       1b
7:  mov     w0, w6
    ret
8:  mov     w0, #-1
    ret

fb_init:
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    str     x19, [sp, #16]
    ldr     x0, =FB_W*FB_H*4
    bl      Z_Malloc
    adrl    x1, fb_ptr
    str     x0, [x1]
    mov     x19, x0
    bl      fwcfg_find_ramfb
    cmn     w0, #1
    b.eq    9f
    // RAMFBCfg (big-endian): addr(8) fourcc(4) flags(4) width(4) height(4) stride(4)
    adrl    x2, ramfb_cfg
    rev     x3, x19
    str     x3, [x2]
    ldr     w3, =0x34325258         // 'XR24'
    rev     w3, w3
    str     w3, [x2, #8]
    str     wzr, [x2, #12]
    mov     w3, #FB_W
    rev     w3, w3
    str     w3, [x2, #16]
    mov     w3, #FB_H
    rev     w3, w3
    str     w3, [x2, #20]
    mov     w3, #FB_W*4
    rev     w3, w3
    str     w3, [x2, #24]
    // FWCfgDmaAccess: control(4) length(4) address(8), big-endian
    adrl    x4, fw_dma
    lsl     w5, w0, #16
    orr     w5, w5, #0x18           // SELECT | WRITE
    rev     w5, w5
    str     w5, [x4]
    mov     w5, #28
    rev     w5, w5
    str     w5, [x4, #4]
    rev     x5, x2
    str     x5, [x4, #8]
    dsb     sy
    ldr     x1, =FWCFG_BASE
    rev     x5, x4
    str     x5, [x1, #16]
    // wait for completion (control becomes 0 or error bit)
1:  ldr     w5, [x4]
    rev     w5, w5
    tst     w5, #~1
    b.ne    1b
    mov     w0, #1
    adrl    x1, fb_ok
    str     w0, [x1]
9:  ldr     x19, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret

// I_SetPalette(x0 = 768 bytes rgb): builds the 32-bit lookup with the gamma curve
func I_SetPalette
    adrl    x1, gammatable
    ldrw    w2, usegamma
    lsl     w2, w2, #8
    add     x1, x1, x2
    adrl    x3, pal32
    mov     x4, #256
1:  ldrb    w5, [x0], #1
    ldrb    w6, [x0], #1
    ldrb    w7, [x0], #1
    ldrb    w5, [x1, x5]
    ldrb    w6, [x1, x6]
    ldrb    w7, [x1, x7]
    lsl     w5, w5, #16
    orr     w5, w5, w6, lsl #8
    orr     w5, w5, w7
    str     w5, [x3], #4
    subs    x4, x4, #1
    b.ne    1b
    ret

// I_FinishUpdate: scale screens[0] (320x200) to 640x480 (x2, x2.4)
func I_FinishUpdate
    stp     x29, x30, [sp, #-48]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    stp     x21, x22, [sp, #32]
    adrl    x19, fb_ptr
    ldr     x19, [x19]              // dest row pointer
    adrl    x20, screens
    ldr     x20, [x20]              // source
    adrl    x21, pal32
    mov     w22, #0                 // dest row
    mov     w9, #-1                 // previous source row
.Lfu_row:
    mov     w10, #5
    mul     w10, w22, w10
    mov     w11, #12
    udiv    w10, w10, w11           // source row = r*200/480
    cmp     w10, w9
    b.ne    1f
    // same as previous dest row: copy 2560 bytes
    sub     x1, x19, #FB_W*4
    mov     x2, x19
    mov     x3, #FB_W*4/64
2:  ldp     q0, q1, [x1], #32
    ldp     q2, q3, [x1], #32
    stp     q0, q1, [x2], #32
    stp     q2, q3, [x2], #32
    subs    x3, x3, #1
    b.ne    2b
    b       3f
1:  mov     w9, w10
    mov     w11, #SCREENWIDTH
    mul     w11, w10, w11
    add     x1, x20, x11
    mov     x2, x19
    mov     x3, #SCREENWIDTH
4:  ldrb    w4, [x1], #1
    ldr     w5, [x21, x4, lsl #2]
    orr     x5, x5, x5, lsl #32
    str     x5, [x2], #8
    subs    x3, x3, #1
    b.ne    4b
3:  add     x19, x19, #FB_W*4
    add     w22, w22, #1
    cmp     w22, #FB_H
    b.lo    .Lfu_row
    ldp     x19, x20, [sp, #16]
    ldp     x21, x22, [sp, #32]
    ldp     x29, x30, [sp], #48
    ret

func I_ReadScreen
    adrl    x1, screens
    ldr     x1, [x1]
    mov     x2, #SCREENWIDTH*SCREENHEIGHT
    b       memcpy

// ================================================================ virtio-mmio keyboard
.equ VQ_N, 64
.equ VIO_MAGIC, 0x000
.equ VIO_VERSION, 0x004
.equ VIO_DEVID, 0x008
.equ VIO_DEVFEAT, 0x010
.equ VIO_DEVFEATSEL, 0x014
.equ VIO_DRVFEAT, 0x020
.equ VIO_DRVFEATSEL, 0x024
.equ VIO_QSEL, 0x030
.equ VIO_QNUMMAX, 0x034
.equ VIO_QNUM, 0x038
.equ VIO_QREADY, 0x044
.equ VIO_QNOTIFY, 0x050
.equ VIO_INTSTAT, 0x060
.equ VIO_INTACK, 0x064
.equ VIO_STATUS, 0x070
.equ VIO_QDESCLO, 0x080
.equ VIO_QDESCHI, 0x084
.equ VIO_QDRVLO, 0x090
.equ VIO_QDRVHI, 0x094
.equ VIO_QDEVLO, 0x0a0
.equ VIO_QDEVHI, 0x0a4

// queue memory layout inside kbd_q (4096-aligned): desc at 0 (16*64=1024), avail at 1024 (4+2*64+2), used at 2048 (4+8*64+2)
kbd_init:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    ldr     x1, =VIRTIO_BASE
    mov     w3, #0
1:  ldr     w2, [x1, #VIO_MAGIC]
    ldr     w4, =0x74726976
    cmp     w2, w4
    b.ne    2f
    ldr     w2, [x1, #VIO_DEVID]
    cmp     w2, #18
    b.eq    3f
2:  add     x1, x1, #0x200
    add     w3, w3, #1
    cmp     w3, #32
    b.lo    1b
    adrl    x0, nokbd_msg
    bl      uart_puts
    b       9f
3:  adrl    x0, kbd_base
    str     x1, [x0]
    ldr     w2, [x1, #VIO_VERSION]
    cmp     w2, #2
    b.ne    8f
    str     wzr, [x1, #VIO_STATUS]
    mov     w2, #1
    str     w2, [x1, #VIO_STATUS]
    mov     w2, #3
    str     w2, [x1, #VIO_STATUS]
    mov     w2, #1
    str     w2, [x1, #VIO_DRVFEATSEL]
    mov     w2, #1                  // VIRTIO_F_VERSION_1
    str     w2, [x1, #VIO_DRVFEAT]
    str     wzr, [x1, #VIO_DRVFEATSEL]
    str     wzr, [x1, #VIO_DRVFEAT]
    mov     w2, #11
    str     w2, [x1, #VIO_STATUS]
    str     wzr, [x1, #VIO_QSEL]
    mov     w2, #VQ_N
    str     w2, [x1, #VIO_QNUM]
    adrl    x4, kbd_q
    str     w4, [x1, #VIO_QDESCLO]
    lsr     x5, x4, #32
    str     w5, [x1, #VIO_QDESCHI]
    add     x5, x4, #1024
    str     w5, [x1, #VIO_QDRVLO]
    lsr     x5, x5, #32
    str     w5, [x1, #VIO_QDRVHI]
    add     x5, x4, #2048
    str     w5, [x1, #VIO_QDEVLO]
    lsr     x5, x5, #32
    str     w5, [x1, #VIO_QDEVHI]
    // descriptors: each points at an 8-byte event buffer, device-writable
    adrl    x6, kbd_events
    mov     x7, #0
4:  add     x8, x6, x7, lsl #3
    add     x9, x4, x7, lsl #4
    str     x8, [x9]
    mov     w10, #8
    str     w10, [x9, #8]
    mov     w10, #2                 // VIRTQ_DESC_F_WRITE
    strh    w10, [x9, #12]
    strh    wzr, [x9, #14]
    // avail ring entry
    add     x9, x4, #1024+4
    strh    w7, [x9, x7, lsl #1]
    add     x7, x7, #1
    cmp     x7, #VQ_N
    b.lo    4b
    add     x9, x4, #1024
    strh    wzr, [x9]               // flags
    mov     w10, #VQ_N
    strh    w10, [x9, #2]           // idx
    mov     w2, #1
    str     w2, [x1, #VIO_QREADY]
    mov     w2, #15
    str     w2, [x1, #VIO_STATUS]
    dsb     sy
    str     wzr, [x1, #VIO_QNOTIFY]
    mov     w2, #1
    adrl    x0, kbd_ok
    str     w2, [x0]
    b       9f
8:  adrl    x0, legacy_msg
    bl      uart_puts
9:  ldp     x29, x30, [sp], #16
    ret

// I_StartTic: deliver keyboard events
func I_StartTic
    stp     x29, x30, [sp, #-64]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    stp     x21, x22, [sp, #32]
    bl      S_Pump
    adrl    x0, kbd_ok
    ldr     w0, [x0]
    cbz     w0, 9f
    adrl    x19, kbd_q
    adrl    x20, kbd_lastused
.Lst_loop:
    dmb     sy
    add     x1, x19, #2048
    ldrh    w2, [x1, #2]            // used idx
    ldr     w3, [x20]
    and     w4, w3, #0xffff
    cmp     w2, w4
    b.eq    .Lst_done
    and     w5, w3, #VQ_N-1
    add     x6, x1, #4
    lsl     x5, x5, #3
    ldr     w7, [x6, x5]            // id
    add     w3, w3, #1
    str     w3, [x20]
    adrl    x8, kbd_events
    add     x8, x8, x7, lsl #3
    ldrh    w9, [x8]                // type
    ldrh    w10, [x8, #2]           // code
    ldr     w11, [x8, #4]           // value
    mov     w21, w7
    cmp     w9, #1                  // EV_KEY
    b.ne    .Lst_requeue
    cmp     w11, #2                 // auto-repeat: ignored
    b.eq    .Lst_requeue
    cmp     w10, #128
    b.hs    .Lst_requeue
    adrl    x12, keymap
    ldrb    w12, [x12, x10]
    cbz     w12, .Lst_requeue
    adrl    x0, kbd_event
    cmp     w11, #0
    mov     w13, #ev_keydown
    mov     w14, #ev_keyup
    csel    w13, w14, w13, eq
    str     w13, [x0, #EV_TYPE]
    str     w12, [x0, #EV_DATA1]
    str     wzr, [x0, #EV_DATA2]
    str     wzr, [x0, #EV_DATA3]
    bl      D_PostEvent
.Lst_requeue:
    add     x1, x19, #1024
    ldrh    w2, [x1, #2]
    and     w3, w2, #VQ_N-1
    add     x4, x1, #4
    strh    w21, [x4, x3, lsl #1]
    dmb     sy
    add     w2, w2, #1
    strh    w2, [x1, #2]
    adrl    x0, kbd_base
    ldr     x0, [x0]
    dsb     sy
    str     wzr, [x0, #VIO_QNOTIFY]
    b       .Lst_loop
.Lst_done:
9:  ldp     x19, x20, [sp, #16]
    ldp     x21, x22, [sp, #32]
    ldp     x29, x30, [sp], #64
    ret

// ================================================================ data
    .section .rodata
hello_msg:  .asciz "DOOM (bare-metal aarch64) starting\n"
nokbd_msg:  .asciz "no virtio keyboard found\n"
legacy_msg: .asciz "virtio keyboard is legacy; start QEMU with -global virtio-mmio.force-legacy=false\n"
ramfb_name: .asciz "etc/ramfb"
// Linux input key code -> doom key
keymap:
    .byte 0, 27, '1', '2', '3', '4', '5', '6', '7', '8', '9', '0', '-', '=', 0x7f, 9          // 0-15
    .byte 'q', 'w', 'e', 'r', 't', 'y', 'u', 'i', 'o', 'p', '[', ']', 13, 0x9d, 'a', 's'      // 16-31
    .byte 'd', 'f', 'g', 'h', 'j', 'k', 'l', ';', 0x27, '`', 0xb6, 0x5c, 'z', 'x', 'c', 'v'   // 32-47
    .byte 'b', 'n', 'm', ',', '.', '/', 0xb6, '*', 0xb8, ' ', 0xba, 0xbb, 0xbc, 0xbd, 0xbe, 0xbf // 48-63
    .byte 0xc0, 0xc1, 0xc2, 0xc3, 0xc4, 0xc5, 0xc6, 0xc7, 0xad, 0xc9, '-', 0xac, 0, 0xae, '+', 0xcf // 64-79
    .byte 0xaf, 0xd1, 0xd2, 0xd3, 0, 0, 0, 0xd7, 0xd8, 0, 0, 0, 0, 0, 0, 0                   // 80-95
    .byte 13, 0x9d, '/', 0, 0xb8, 0, 0xc7, 0xad, 0xc9, 0xac, 0xae, 0xcf, 0xaf, 0xd1, 0xd2, 0xd3 // 96-111
    .byte 0, 0, 0, 0, 0, 0, 0, 0xff, 0, 0, 0, 0, 0, 0, 0, 0                                  // 112-127

    .data
    .balign 8
timer_start: .quad 0
timer_freq:  .quad 1
fb_ptr:      .quad 0
kbd_base:    .quad 0
fb_ok:       .word 0
kbd_ok:      .word 0
kbd_lastused: .word 0

    .bss
    .balign 4096
kbd_q:      .space 4096
kbd_events: .space 8*VQ_N
    .balign 16
ramfb_cfg:  .space 32
fw_dma:     .space 16
fw_name:    .space 64
kbd_event:  .space 16
pal32:      .space 1024
