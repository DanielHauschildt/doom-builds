; stage2: real mode loader.
;  - enables A20, enters unreal mode
;  - loads the kernel to 1 MB and the WAD to WAD_BASE (table in MBR at 0x7DA0)
;  - sets VGA mode 13h, switches to 32-bit protected mode, jumps to the kernel
; Stays resident: offers a real-mode BIOS disk thunk to the kernel at 0x7E04.
bits 16
org 0x7e00

KERNEL_BASE equ 0x00100000
WAD_BASE    equ 0x02000000
BOUNCE_SEG  equ 0x1000           ; 0x10000 .. 0x1FFFF bounce buffer
CHUNK       equ 64               ; sectors per BIOS read (32 KB)
LOADTAB     equ 0x7c00+0x1a0
COM1        equ 0x3f8

entry:
    jmp short stage2_main
    nop
    nop
pm_disk_entry:                    ; 0x7E04, 32-bit callable
    db 0xE9
    dd pm_disk_io_tramp - ($+4)

stage2_main:
    cli
    xor ax, ax
    mov ds, ax
    mov es, ax
    mov ss, ax
    mov sp, 0x7c00
    sti
    mov [bootdrive], dl

    call serial_init
    mov si, msg_hello
    call puts

    ; ---- A20 ----
    mov ax, 0x2401
    int 0x15
    in al, 0x92
    test al, 2
    jnz .a20done
    or al, 2
    and al, 0xfe
    out 0x92, al
.a20done:
    call check_a20
    jnc .a20ok
    call kbc_a20
    call check_a20
    jnc .a20ok
    mov si, msg_a20
    jmp fatal
.a20ok:

    ; ---- load kernel ----
    mov si, msg_kernel
    call puts
    mov eax, [LOADTAB+0]
    mov ecx, [LOADTAB+4]
    mov edi, KERNEL_BASE
    call load_range
    ; ---- load wad ----
    mov si, msg_wad
    call puts
    mov eax, [LOADTAB+8]
    mov ecx, [LOADTAB+12]
    mov edi, WAD_BASE
    call load_range
    mov si, msg_done
    call puts

    ; ---- video mode 13h ----
    mov ax, 0x0013
    int 0x10

    ; ---- protected mode ----
    cli
    lgdt [gdt_desc]
    mov eax, cr0
    or eax, 1
    mov cr0, eax
    jmp 0x08:pm32_start

; check_a20: CF=1 if A20 is off
check_a20:
    push ds
    push es
    xor ax, ax
    mov ds, ax
    not ax
    mov es, ax
    mov si, 0x0500
    mov di, 0x0510
    mov al, [ds:si]
    push ax
    mov al, [es:di]
    push ax
    mov byte [ds:si], 0x00
    mov byte [es:di], 0xff
    cmp byte [ds:si], 0xff
    pop ax
    mov [es:di], al
    pop ax
    mov [ds:si], al
    pop es
    pop ds
    clc
    jne .on
    stc
.on:
    ret

kbc_a20:
    call .wait
    mov al, 0xd1
    out 0x64, al
    call .wait
    mov al, 0xdf
    out 0x60, al
    call .wait
    ret
.wait:
    in al, 0x64
    test al, 2
    jnz .wait
    ret

; enter unreal mode: fs gets a 4 GB limit
unreal:
    cli
    push ds
    lgdt [gdt_desc]
    mov eax, cr0
    or al, 1
    mov cr0, eax
    jmp short .pm
.pm:
    mov bx, 0x10
    mov fs, bx
    and al, 0xfe
    mov cr0, eax
    jmp short .rm
.rm:
    pop ds
    xor bx, bx
    mov fs, bx                  ; base 0, cached limit stays 4 GB
    sti
    ret

; load_range: eax = LBA, ecx = sectors, edi = linear destination
load_range:
    mov [lr_lba], eax
    mov [lr_left], ecx
    mov [lr_dst], edi
.loop:
    mov ecx, [lr_left]
    or ecx, ecx
    jz .done
    cmp ecx, CHUNK
    jbe .n
    mov ecx, CHUNK
.n:
    mov [dap_count], cx
    mov word [dap_off], 0
    mov word [dap_seg], BOUNCE_SEG
    mov eax, [lr_lba]
    mov [dap_lba], eax
    mov dword [dap_lba+4], 0
    mov si, dap
    mov dl, [bootdrive]
    mov ah, 0x42
    int 0x13
    jc .err
    call unreal
    movzx ecx, word [dap_count]
    shl ecx, 7                  ; dwords
    mov esi, BOUNCE_SEG*16
    mov edi, [lr_dst]
.cp:
    mov eax, [fs:esi]
    mov [fs:edi], eax
    add esi, 4
    add edi, 4
    dec ecx
    jnz .cp
    mov [lr_dst], edi
    movzx ecx, word [dap_count]
    add [lr_lba], ecx
    sub [lr_left], ecx
    ; progress dot every 2 MB
    test dword [lr_lba], 0xfff
    jnz .loop
    mov al, '.'
    call putc
    jmp .loop
.done:
    ret
.err:
    mov si, msg_diskerr
    jmp fatal

fatal:
    call puts
.h: hlt
    jmp .h

serial_init:
    mov dx, COM1+1
    xor al, al
    out dx, al
    mov dx, COM1+3
    mov al, 0x80
    out dx, al
    mov dx, COM1+0
    mov al, 1                   ; 115200
    out dx, al
    mov dx, COM1+1
    xor al, al
    out dx, al
    mov dx, COM1+3
    mov al, 3
    out dx, al
    mov dx, COM1+2
    mov al, 0xc7
    out dx, al
    mov dx, COM1+4
    mov al, 0x0b
    out dx, al
    ret

putc:                           ; al = char, to serial and screen
    push dx
    push ax
    mov dx, COM1+5
.w: in al, dx
    test al, 0x20
    jz .w
    pop ax
    mov dx, COM1
    out dx, al
    push ax
    push bx
    mov ah, 0x0e
    mov bx, 7
    int 0x10
    pop bx
    pop ax
    pop dx
    ret

puts:
    lodsb
    or al, al
    jz .d
    call putc
    jmp puts
.d: ret

; ------------------------------------------------------------------
; 32-bit side
; ------------------------------------------------------------------
bits 32
pm32_start:
    mov ax, 0x10
    mov ds, ax
    mov es, ax
    mov fs, ax
    mov gs, ax
    mov ss, ax
    mov esp, 0x7c00
    movzx eax, byte [bootdrive]
    jmp 0x08:KERNEL_BASE

; ------------------------------------------------------------------
; BIOS disk thunk, called from 32-bit protected mode (cdecl-ish):
;   eax = 0x42 read / 0x43 write, ecx = sector count (<=128), edx = LBA
;   data in the bounce buffer at 0x10000.  Returns eax = 0 on success.
; Interrupts must be routable: the kernel's PIC base (0x20/0x28) is
; switched to the BIOS one (0x08/0x70) during the call.
; ------------------------------------------------------------------
pm_disk_io_tramp:
    pushad
    mov [th_fn], al
    mov [th_count], cx
    mov [th_lba], edx
    mov [th_esp], esp
    sidt [th_idt]
    cli
    jmp 0x18:.pm16
bits 16
.pm16:
    mov ax, 0x20
    mov ds, ax
    mov es, ax
    mov ss, ax
    mov eax, cr0
    and al, 0xfe
    mov cr0, eax
    jmp 0:.rm
.rm:
    xor ax, ax
    mov ds, ax
    mov es, ax
    mov ss, ax
    mov sp, 0x7000
    lidt [rm_idt]
    mov bx, 0x7008
    call pic_remap
    sti
    mov word [dap_off], 0
    mov word [dap_seg], BOUNCE_SEG
    mov ax, [th_count]
    mov [dap_count], ax
    mov eax, [th_lba]
    mov [dap_lba], eax
    mov dword [dap_lba+4], 0
    mov si, dap
    mov dl, [bootdrive]
    mov ah, [th_fn]
    xor al, al
    int 0x13
    sbb eax, eax
    mov [th_result], eax
    cli
    mov bx, 0x2820
    call pic_remap
    lgdt [gdt_desc]
    mov eax, cr0
    or al, 1
    mov cr0, eax
    jmp dword 0x08:.back32
bits 32
.back32:
    mov ax, 0x10
    mov ds, ax
    mov es, ax
    mov fs, ax
    mov gs, ax
    mov ss, ax
    mov esp, [th_esp]
    lidt [th_idt]
    popad
    mov eax, [th_result]
    sti
    ret
bits 16
; pic_remap: bl = master base, bh = slave base; keeps the masks
pic_remap:
    in al, 0x21
    mov cl, al
    in al, 0xa1
    mov ch, al
    mov al, 0x11
    out 0x20, al
    out 0xa0, al
    mov al, bl
    out 0x21, al
    mov al, bh
    out 0xa1, al
    mov al, 4
    out 0x21, al
    mov al, 2
    out 0xa1, al
    mov al, 1
    out 0x21, al
    out 0xa1, al
    mov al, cl
    out 0x21, al
    mov al, ch
    out 0xa1, al
    ret

align 8
gdt:
    dq 0
    dq 0x00cf9a000000ffff       ; 0x08 code 32
    dq 0x00cf92000000ffff       ; 0x10 data 32
    dq 0x00009a000000ffff       ; 0x18 code 16
    dq 0x000092000000ffff       ; 0x20 data 16
gdt_desc:
    dw gdt_desc - gdt - 1
    dd gdt
rm_idt:
    dw 0x3ff
    dd 0

align 4
dap:
    db 16, 0
dap_count: dw 0
dap_off:   dw 0
dap_seg:   dw 0
dap_lba:   dq 0

bootdrive: db 0
th_fn:     db 0
th_count:  dw 0
th_lba:    dd 0
th_esp:    dd 0
th_result: dd 0
th_idt:    dw 0
           dd 0
lr_lba:  dd 0
lr_left: dd 0
lr_dst:  dd 0

msg_hello:   db "DOOM boot loader", 13, 10, 0
msg_kernel:  db "Loading kernel", 13, 10, 0
msg_wad:     db "Loading WAD", 0
msg_done:    db 13, 10, "Starting", 13, 10, 0
msg_a20:     db "A20 failed", 0
msg_diskerr: db "Disk read error", 0

    times 16*512-($-$$) db 0
