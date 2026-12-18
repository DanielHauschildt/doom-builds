# i_input.s - virtio-mmio (version 2) helpers and the virtio keyboard.
.include "defs.inc"

.equ VIRTIO_BASE, 0x10001000
.equ VIRTIO_SLOTS, 8
.equ VQ_NUM, 64

# virtio-mmio registers
.equ VM_MAGIC, 0x000
.equ VM_VERSION, 0x004
.equ VM_DEVICEID, 0x008
.equ VM_DEVFEATURES, 0x010
.equ VM_DEVFEATSEL, 0x014
.equ VM_DRVFEATURES, 0x020
.equ VM_DRVFEATSEL, 0x024
.equ VM_QUEUESEL, 0x030
.equ VM_QUEUENUMMAX, 0x034
.equ VM_QUEUENUM, 0x038
.equ VM_QUEUEREADY, 0x044
.equ VM_QUEUENOTIFY, 0x050
.equ VM_INTSTATUS, 0x060
.equ VM_INTACK, 0x064
.equ VM_STATUS, 0x070
.equ VM_QDESCLO, 0x080
.equ VM_QDESCHI, 0x084
.equ VM_QDRVLO, 0x090
.equ VM_QDRVHI, 0x094
.equ VM_QDEVLO, 0x0a0
.equ VM_QDEVHI, 0x0a4

.section .text

# virtio_find(a0 = device id) -> a0 = mmio base or 0
.globl virtio_find
virtio_find:
    li t0, VIRTIO_BASE
    li t1, VIRTIO_SLOTS
    li t5, 0x74726976
1:  beqz t1, 8f
    lwu t2, VM_MAGIC(t0)
    bne t2, t5, 2f
    lwu t2, VM_VERSION(t0)
    li t3, 2
    bne t2, t3, 2f
    lwu t2, VM_DEVICEID(t0)
    beq t2, a0, 9f
2:  li t2, 0x1000
    add t0, t0, t2
    addi t1, t1, -1
    j 1b
8:  li a0, 0
    ret
9:  mv a0, t0
    ret

# virtio_begin(a0 = base): reset, ACK, DRIVER, features = VERSION_1 only,
# FEATURES_OK. Returns a0 = 1 on success.
.globl virtio_begin
virtio_begin:
    sw zero, VM_STATUS(a0)
    fence
    li t0, 1
    sw t0, VM_STATUS(a0)
    li t0, 3
    sw t0, VM_STATUS(a0)
    li t0, 1
    sw t0, VM_DRVFEATSEL(a0)
    sw t0, VM_DRVFEATURES(a0)   # bit 32: VIRTIO_F_VERSION_1
    sw zero, VM_DRVFEATSEL(a0)
    sw zero, VM_DRVFEATURES(a0)
    li t0, 11
    sw t0, VM_STATUS(a0)
    fence
    lwu t0, VM_STATUS(a0)
    andi t0, t0, 8
    snez a0, t0
    ret

# virtio_queue(a0 = base, a1 = queue index, a2 = desc, a3 = avail, a4 = used, a5 = num)
.globl virtio_queue
virtio_queue:
    sw a1, VM_QUEUESEL(a0)
    fence
    sw a5, VM_QUEUENUM(a0)
    sw a2, VM_QDESCLO(a0)
    srli t0, a2, 32
    sw t0, VM_QDESCHI(a0)
    sw a3, VM_QDRVLO(a0)
    srli t0, a3, 32
    sw t0, VM_QDRVHI(a0)
    sw a4, VM_QDEVLO(a0)
    srli t0, a4, 32
    sw t0, VM_QDEVHI(a0)
    fence
    li t0, 1
    sw t0, VM_QUEUEREADY(a0)
    fence
    ret

# virtio_ready(a0 = base): DRIVER_OK
.globl virtio_ready
virtio_ready:
    li t0, 15
    sw t0, VM_STATUS(a0)
    fence
    ret

# I_InitInput(): sets up the virtio keyboard, if there is one
.globl I_InitInput
I_InitInput:
    FENTER 2
    li a0, 18
    call virtio_find
    beqz a0, 9f
    mv s0, a0
    call virtio_begin
    beqz a0, 9f
    # descriptors: each points to one 8-byte event, device-writable
    la t0, kbd_desc
    la t1, kbd_events
    li t2, 0
1:  li t3, VQ_NUM
    bge t2, t3, 2f
    slli t4, t2, 4
    add t4, t4, t0
    slli t5, t2, 3
    add t5, t5, t1
    sd t5, 0(t4)
    li t5, 8
    sw t5, 8(t4)
    li t5, 2                    # VIRTQ_DESC_F_WRITE
    sh t5, 12(t4)
    sh zero, 14(t4)
    la t4, kbd_avail
    slli t5, t2, 1
    add t5, t5, t4
    sh t2, 4(t5)
    addi t2, t2, 1
    j 1b
2:  la t4, kbd_avail
    li t5, VQ_NUM
    sh t5, 2(t4)
    mv a0, s0
    li a1, 0
    la a2, kbd_desc
    la a3, kbd_avail
    la a4, kbd_used
    li a5, VQ_NUM
    call virtio_queue
    mv a0, s0
    call virtio_ready
    sw zero, VM_QUEUENOTIFY(s0)
    la t0, kbd_base
    sd s0, 0(t0)
9:  FLEAVE 2

# I_StartTic(): posts the key events that arrived (D_PostEvent)
.globl I_StartTic
I_StartTic:
    FENTER 4
    la t0, kbd_base
    ld s0, 0(t0)
    beqz s0, 9f
    lw t1, VM_INTSTATUS(s0)
    sw t1, VM_INTACK(s0)
1:  fence
    la t0, kbd_used
    lhu t1, 2(t0)               # used idx
    la t2, kbd_lastused
    lhu t3, 0(t2)
    beq t1, t3, 8f
    andi t4, t3, VQ_NUM-1
    slli t4, t4, 3
    add t4, t4, t0
    lwu s1, 4(t4)               # descriptor id
    addi t3, t3, 1
    sh t3, 0(t2)
    la t0, kbd_events
    slli t1, s1, 3
    add t0, t0, t1
    lhu t1, 0(t0)               # type
    lhu t2, 2(t0)               # code
    lw t3, 4(t0)                # value
    li t5, 1
    bne t1, t5, 5f              # only EV_KEY
    li t5, 256
    bgeu t2, t5, 5f
    la t5, keymap
    add t5, t5, t2
    lbu t5, 0(t5)
    beqz t5, 5f
    la t0, kbd_event
    li t1, EV_KEYDOWN
    bnez t3, 4f
    li t1, EV_KEYUP
4:  sw t1, EVT_TYPE(t0)
    sw t5, EVT_DATA1(t0)
    sw zero, EVT_DATA2(t0)
    sw zero, EVT_DATA3(t0)
    mv a0, t0
    call D_PostEvent
5:  # give the buffer back
    la t0, kbd_avail
    lhu t1, 2(t0)
    andi t2, t1, VQ_NUM-1
    slli t2, t2, 1
    add t2, t2, t0
    sh s1, 4(t2)
    fence
    addi t1, t1, 1
    sh t1, 2(t0)
    fence
    sw zero, VM_QUEUENOTIFY(s0)
    j 1b
8:
9:  FLEAVE 4

.section .rodata
# Linux input key code -> internal key code (0 = ignored)
keymap:
    .byte 0, 27, '1', '2', '3', '4', '5', '6', '7', '8', '9', '0', '-', '=', 127, 9          # 0-15
    .byte 'q','w','e','r','t','y','u','i','o','p','[',']', 13, 0x80+0x1d, 'a', 's'          # 16-31
    .byte 'd','f','g','h','j','k','l',';', 39, '`', 0x80+0x36, 92, 'z','x','c','v'          # 32-47
    .byte 'b','n','m',',','.','/', 0x80+0x36, '*', 0x80+0x38, ' ', 0xba, 0x80+0x3b, 0x80+0x3c, 0x80+0x3d, 0x80+0x3e, 0x80+0x3f   # 48-63
    .byte 0x80+0x40, 0x80+0x41, 0x80+0x42, 0x80+0x43, 0x80+0x44, 0, 0x80+0x46, 0x80+0x47, KEY_UPARROW, 0x80+0x49, '-', KEY_LEFTARROW, 0x80+0x4c, KEY_RIGHTARROW, '=', 0x80+0x4f  # 64-79
    .byte KEY_DOWNARROW, 0x80+0x51, 0x80+0x52, 0x80+0x53, 0, 0, 0, KEY_F11, KEY_F12, 0, 0, 0, 0, 0, 0, 0   # 80-95
    .byte 13, 0x80+0x1d, '/', 0, 0x80+0x38, 0, 0x80+0x47, KEY_UPARROW, 0x80+0x49, KEY_LEFTARROW, KEY_RIGHTARROW, 0x80+0x4f, KEY_DOWNARROW, 0x80+0x51, 0x80+0x52, 0x80+0x53   # 96-111
    .byte 0, 0, 0, 0, 0, 0, 0, KEY_PAUSE, 0, 0, 0, 0, 0, 0, 0, 0   # 112-127
    .fill 128, 1, 0

.section .bss
.balign 4096
kbd_desc: .space 16*VQ_NUM
.balign 4096
kbd_avail: .space 6+2*VQ_NUM
.balign 4096
kbd_used: .space 6+8*VQ_NUM
.balign 8
kbd_events: .space 8*VQ_NUM
kbd_base: .dword 0
kbd_event: .space 16
kbd_lastused: .half 0
