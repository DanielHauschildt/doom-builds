; MBR: loads stage2 (LBA 1..16) to 0x7E00 and jumps to it with dl = drive.
; Offset 0x1A0 holds the load table, filled in by tools/mkimage.py:
;   +0 kernel LBA, +4 kernel sectors, +8 wad LBA, +12 wad sectors, +16 wad bytes
bits 16
org 0x7c00

STAGE2_SECTORS equ 16

start:
    jmp short .go
    nop
    times 0x5a-($-$$) db 0      ; room for a BPB, some BIOSes patch it
.go:
    cli
    xor ax, ax
    mov ds, ax
    mov es, ax
    mov ss, ax
    mov sp, 0x7c00
    sti
    jmp 0:.flush
.flush:
    mov [drive], dl
    ; check EDD extensions
    mov ah, 0x41
    mov bx, 0x55aa
    int 0x13
    jc .noext
    cmp bx, 0xaa55
    jne .noext
    ; read stage2
    mov si, dap
    mov dl, [drive]
    mov ah, 0x42
    int 0x13
    jc .err
    mov dl, [drive]
    jmp 0:0x7e00
.noext:
    mov si, msg_noext
    jmp .print
.err:
    mov si, msg_err
.print:
    lodsb
    or al, al
    jz .halt
    mov ah, 0x0e
    mov bx, 7
    int 0x10
    jmp .print
.halt:
    hlt
    jmp .halt

drive: db 0
align 4
dap:
    db 16, 0
    dw STAGE2_SECTORS
    dw 0x7e00, 0
    dq 1
msg_noext: db "No EDD BIOS", 0
msg_err:   db "Disk error", 0

    times 0x1a0-($-$$) db 0
loadtable:
    dd 0, 0, 0, 0, 0
    times 0x1b8-($-$$) db 0
    dd 0x444f4f4d              ; disk signature
    dw 0
    ; partition 1: active, covers the image (filled by mkimage.py)
    db 0x80, 0, 2, 0, 0xda, 0xfe, 0xff, 0xff
    dd 1, 0
    times 510-($-$$) db 0
    dw 0xaa55
