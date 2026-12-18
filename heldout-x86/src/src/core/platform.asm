; ===========================================================================
; platform.asm - bare-metal PC layer (the "i_*" system interface)
;   kernel entry, IDT, PIC, PIT (1000 Hz), keyboard (IRQ1), serial (COM1),
;   VGA mode 13h output, palette, BIOS disk thunk for saves.
; ===========================================================================

COM1 equ 0x3f8
PM_DISK_THUNK equ 0x7e04
BOUNCE_BUF equ 0x10000
LOADTAB equ 0x7c00+0x1a0

section .text
bits 32

kernel_entry:
    cli
    mov [boot_drive], eax
    mov esp, kernel_stack_top
    ; clear BSS
    mov edi, section..bss.start
    mov ecx, __bss_end
    sub ecx, edi
    shr ecx, 2
    xor eax, eax
    cld
    rep stosd
    lgdt [k_gdt_desc]
    jmp 0x08:.reload
.reload:
    mov ax, 0x10
    mov ds, ax
    mov es, ax
    mov fs, ax
    mov gs, ax
    mov ss, ax
    ; FPU off-limits for game logic, but init anyway (harmless)
    fninit
    call serial_init32
    call idt_init
    call pic_init
    call pit_init
    in al, 0x61                 ; speaker off
    and al, 0xfc
    out 0x61, al
    ; unmask IRQ0 (timer), IRQ1 (keyboard), IRQ2 (cascade)
    mov al, 0xf8
    out 0x21, al
    mov al, 0xff
    out 0xa1, al
    sti
    push msg_kernel_up
    call I_Print
    add esp, 4
%ifdef FASTTIME
    mov dword [nodrawers], 1
%endif
    call D_DoomMain
    push msg_main_returned
    call I_Error

; ---------------------------------------------------------------- serial
serial_init32:
    mov dx, COM1+1
    xor al, al
    out dx, al
    mov dx, COM1+3
    mov al, 0x80
    out dx, al
    mov dx, COM1
    mov al, 1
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

; I_PutChar(int c) - serial output (LF becomes CR LF)
FUNC I_PutChar
    mov eax, [esp+4]
    cmp al, 10
    jne .one
    push eax
    mov al, 13
    call serial_byte
    pop eax
.one:
    call serial_byte
    ret

serial_byte:                    ; al
    push edx
    push eax
    mov dx, COM1+5
    mov ecx, 100000
.w: in al, dx
    test al, 0x20
    jnz .ok
    dec ecx
    jnz .w
.ok:
    pop eax
    mov dx, COM1
    out dx, al
    pop edx
    ret

; I_Print(char *s) - writes a zero-terminated string to the serial port
FUNC I_Print
    push esi
    mov esi, [esp+8]
.l: movzx eax, byte [esi]
    test al, al
    jz .d
    push eax
    call I_PutChar
    add esp, 4
    inc esi
    jmp .l
.d: pop esi
    ret

; I_Printf(fmt, ...) - formatted serial output (see M_Sprintf for formats)
FUNC I_Printf
    push ebp
    mov ebp, esp
    lea eax, [ebp+12]
    push eax
    push dword [ebp+8]
    push printf_buf
    call M_VSprintf
    add esp, 12
    push printf_buf
    call I_Print
    add esp, 4
    pop ebp
    ret

; I_Error(fmt, ...) - prints "Error: ..." and halts the machine
FUNC I_Error
    push ebp
    mov ebp, esp
    push msg_error
    call I_Print
    add esp, 4
    lea eax, [ebp+12]
    push eax
    push dword [ebp+8]
    push printf_buf
    call M_VSprintf
    add esp, 12
    push printf_buf
    call I_Print
    add esp, 4
    push msg_nl
    call I_Print
    add esp, 4
    ; show it on screen too: text mode is gone, so just halt
.h: cli
    hlt
    jmp .h

; I_Quit() - end of program: print and halt
FUNC I_Quit
    call M_SaveDefaults
    push msg_quit
    call I_Print
    add esp, 4
    ; try ACPI-less QEMU shutdown (isa-debug-exit not present by default)
    mov dx, 0x604
    mov ax, 0x2000
    out dx, ax
.h: cli
    hlt
    jmp .h

; ---------------------------------------------------------------- IDT
idt_init:
    ; exceptions 0..31 -> exc_common with number
    xor ecx, ecx
.e: mov eax, [exc_stubs + ecx*4]
    call idt_set
    inc ecx
    cmp ecx, 32
    jb .e
    ; IRQs 0x20..0x2f -> spurious EOI handler
.i: mov eax, irq_spurious
    call idt_set
    inc ecx
    cmp ecx, 48
    jb .i
    mov ecx, 0x20
    mov eax, irq0_handler
    call idt_set
    mov ecx, 0x21
    mov eax, irq1_handler
    call idt_set
    lidt [idt_desc]
    ret
idt_set:                        ; ecx = vector, eax = handler
    mov [idt + ecx*8], ax
    mov word [idt + ecx*8 + 2], 0x08
    mov word [idt + ecx*8 + 4], 0x8e00
    shr eax, 16
    mov [idt + ecx*8 + 6], ax
    ret

%assign i 0
%rep 32
exc_stub_ %+ i:
    push dword [esp]            ; (error code or eip) - just for display
    push i
    jmp exc_common
%assign i i+1
%endrep

exc_common:
    pop eax
    mov [exc_num], eax
    pop eax
    mov [exc_eip], eax
    push dword [exc_eip]
    push dword [exc_num]
    push msg_exception
    call I_Error

irq_spurious:
    push eax
    mov al, 0x20
    out 0xa0, al
    out 0x20, al
    pop eax
    iret

; ---------------------------------------------------------------- PIC/PIT
pic_init:
    mov al, 0x11
    out 0x20, al
    out 0xa0, al
    mov al, 0x20
    out 0x21, al
    mov al, 0x28
    out 0xa1, al
    mov al, 4
    out 0x21, al
    mov al, 2
    out 0xa1, al
    mov al, 1
    out 0x21, al
    out 0xa1, al
    ret

pit_init:
    mov al, 0x34                ; ch0, lo/hi, mode 2
    out 0x43, al
    mov ax, 1193                ; ~1000 Hz
    out 0x40, al
    mov al, ah
    out 0x40, al
    ret

irq0_handler:
    pushad
    inc dword [ms_count]
    mov eax, [timer_hook]
    test eax, eax
    jz .n
    cld
    call eax
.n: mov al, 0x20
    out 0x20, al
    popad
    iret

irq1_handler:
    push eax
    push ebx
    in al, 0x60
    mov ebx, [kbd_head]
    mov [kbd_ring + ebx], al
    inc ebx
    and ebx, 255
    mov [kbd_head], ebx
    mov al, 0x20
    out 0x20, al
    pop ebx
    pop eax
    iret

; I_GetTime() - tics (1/35 s) since start: ms * 35 / 1000
FUNC I_GetTime
%ifdef FASTTIME
    inc dword [fake_time]
    mov eax, [fake_time]
    shr eax, 2
    ret
%endif
    mov eax, [ms_count]
    mov ecx, 35
    mul ecx
    mov ecx, 1000
    div ecx
    ret

; I_GetMs() - milliseconds since start
FUNC I_GetMs
    mov eax, [ms_count]
    ret

; I_WaitVBL(count) - waits count/70 s (approx)
FUNC I_WaitVBL
    mov eax, [esp+4]
    imul eax, 14
    add eax, [ms_count]
.w: hlt
    cmp [ms_count], eax
    jb .w
    ret

; I_Sleep() - wait for the next interrupt
FUNC I_Sleep
    sti
    hlt
    ret

; ---------------------------------------------------------------- keyboard
; I_StartTic() - turns waiting keyboard bytes into events (D_PostEvent)
FUNC I_StartTic
    push ebx
    push esi
.loop:
    mov ebx, [kbd_tail]
    cmp ebx, [kbd_head]
    je .done
    movzx eax, byte [kbd_ring + ebx]
    inc ebx
    and ebx, 255
    mov [kbd_tail], ebx
    ; prefixes
    cmp al, 0xe0
    jne .n1
    mov byte [kbd_e0], 1
    jmp .loop
.n1:
    cmp al, 0xe1
    jne .n2
    mov byte [kbd_e1], 2        ; pause: E1 1D 45 E1 9D C5
    mov dword [kbd_ev+event_t.type], ev_keydown
    mov dword [kbd_ev+event_t.data1], KEY_PAUSE
    push kbd_ev
    call D_PostEvent
    add esp, 4
    jmp .loop
.n2:
    cmp byte [kbd_e1], 0
    je .n3
    dec byte [kbd_e1]
    jmp .loop
.n3:
    mov ecx, ev_keydown
    test al, 0x80
    jz .down
    mov ecx, ev_keyup
    and al, 0x7f
.down:
    mov [kbd_ev+event_t.type], ecx
    cmp byte [kbd_e0], 0
    mov byte [kbd_e0], 0
    je .plain
    ; extended keys
    cmp al, 0x2a                ; fake shift
    je .loop
    cmp al, 0x36
    je .loop
    movzx esi, byte [scan_ext + eax]
    test esi, esi
    jnz .post
.plain:
    movzx esi, byte [scan_xlat + eax]
    test esi, esi
    jz .loop
.post:
    mov [kbd_ev+event_t.data1], esi
    mov dword [kbd_ev+event_t.data2], 0
    mov dword [kbd_ev+event_t.data3], 0
    push kbd_ev
    call D_PostEvent
    add esp, 4
    jmp .loop
.done:
    pop esi
    pop ebx
    ret

; ---------------------------------------------------------------- video
; I_SetPalette(byte *palette) - 768 bytes RGB, gamma applied (usegamma)
FUNC I_SetPalette
    push esi
    push ebx
    mov esi, [esp+12]
    mov ebx, [usegamma]
    shl ebx, 8
    add ebx, gammatable
    mov dx, 0x3c8
    xor al, al
    out dx, al
    mov dx, 0x3c9
    mov ecx, 768
.l: movzx eax, byte [esi]
    mov al, [ebx + eax]
    shr al, 2
    out dx, al
    inc esi
    dec ecx
    jnz .l
    pop ebx
    pop esi
    ret

; I_FinishUpdate() - copies screens[0] to the VGA framebuffer
FUNC I_FinishUpdate
    push esi
    push edi
%ifdef SHOWFPS
    inc dword [fps_frames]
    mov eax, [ms_count]
    sub eax, [fps_last]
    cmp eax, 10000
    jb .nofps
    mov eax, [ms_count]
    mov [fps_last], eax
    mov eax, [fps_frames]
    mov dword [fps_frames], 0
    xor edx, edx
    mov ecx, 10
    div ecx
    ccall I_Printf, fps_msg, eax
.nofps:
%endif
    mov esi, [screens]
    mov edi, 0xa0000
    mov ecx, 64000/4
    rep movsd
    pop edi
    pop esi
    ret

; I_ReadScreen(byte *dest) - copies screens[0] to dest
FUNC I_ReadScreen
    push esi
    push edi
    mov esi, [screens]
    mov edi, [esp+12]
    mov ecx, 64000/4
    rep movsd
    pop edi
    pop esi
    ret

FUNC I_InitGraphics
    ret

FUNC I_UpdateNoBlit
    ret

; ---------------------------------------------------------------- disk
; I_DiskIO(int write, int lba, int count, void *buf) - count <= 128 sectors.
; Returns 0 on success.
FUNC I_DiskIO
    push ebp
    mov ebp, esp
    push esi
    push edi
    push ebx
    cmp dword [ebp+8], 0
    je .rd
    mov esi, [ebp+20]
    mov edi, BOUNCE_BUF
    mov ecx, [ebp+16]
    shl ecx, 7
    rep movsd
    mov eax, 0x43
    jmp .go
.rd:
    mov eax, 0x42
.go:
    mov ecx, [ebp+16]
    mov edx, [ebp+12]
    call PM_DISK_THUNK
    mov ebx, eax
    cmp dword [ebp+8], 0
    jne .out
    mov esi, BOUNCE_BUF
    mov edi, [ebp+20]
    mov ecx, [ebp+16]
    shl ecx, 7
    rep movsd
.out:
    mov eax, ebx
    pop ebx
    pop edi
    pop esi
    pop ebp
    ret

; I_SaveAreaLBA() - first LBA of the save area (6 slots of 0x2C000 bytes
; plus one 64 KB settings block after them)
FUNC I_SaveAreaLBA
    mov eax, [LOADTAB+20]
    ret

section .data
align 8
k_gdt:
    dq 0
    dq 0x00cf9a000000ffff
    dq 0x00cf92000000ffff
    dq 0x00009a000000ffff
    dq 0x000092000000ffff
k_gdt_desc:
    dw 5*8-1
    dd k_gdt
idt_desc:
    dw 48*8-1
    dd idt
exc_stubs:
%assign i 0
%rep 32
    dd exc_stub_ %+ i
%assign i i+1
%endrep

msg_kernel_up:     db "Kernel started", 10, 0
msg_main_returned: db "D_DoomMain returned", 0
msg_error:         db 10, "Error: ", 0
msg_nl:            db 10, 0
msg_quit:          db "Quit.", 10, 0
fps_msg:           db "fps: %d", 10, 0
msg_exception:     db "CPU exception %d at %x", 0

; set-1 scancode -> Doom key code
scan_xlat:
    db 0, KEY_ESCAPE, '1','2','3','4','5','6','7','8','9','0','-','=', KEY_BACKSPACE, KEY_TAB   ; 00-0f
    db 'q','w','e','r','t','y','u','i','o','p','[',']', KEY_ENTER, KEY_RCTRL, 'a','s'          ; 10-1f
    db 'd','f','g','h','j','k','l',';',39,'`', KEY_RSHIFT, '\','z','x','c','v'                  ; 20-2f
    db 'b','n','m',',','.','/', KEY_RSHIFT, '*', KEY_RALT, ' ', 0, KEY_F1, KEY_F2, KEY_F3, KEY_F4, KEY_F5 ; 30-3f
    db KEY_F6, KEY_F7, KEY_F8, KEY_F9, KEY_F10, 0, 0, KEY_HOME, KEY_UPARROW, KEY_PGUP, '-', KEY_LEFTARROW, '5', KEY_RIGHTARROW, '+', KEY_END ; 40-4f
    db KEY_DOWNARROW, KEY_PGDN, KEY_INS, KEY_DEL, 0, 0, 0, KEY_F11, KEY_F12, 0, 0, 0, 0, 0, 0, 0 ; 50-5f
    times 128-($-scan_xlat) db 0
scan_ext:
    times 0x1c db 0
    db KEY_ENTER, KEY_RCTRL                     ; 1c,1d
    times 0x35-0x1e db 0
    db '/'                                      ; 35
    times 0x38-0x36 db 0
    db KEY_RALT                                 ; 38
    times 0x47-0x39 db 0
    db KEY_HOME, KEY_UPARROW, KEY_PGUP, 0, KEY_LEFTARROW, 0, KEY_RIGHTARROW, 0, KEY_END  ; 47-4f
    db KEY_DOWNARROW, KEY_PGDN, KEY_INS, KEY_DEL                                         ; 50-53
    times 128-($-scan_ext) db 0

align 4
GLOBAL_DATA usegamma
    dd 0
timer_hook: dd 0                ; optional routine called every ms from IRQ0

section .bss
alignb 16
idt:         resq 48
boot_drive:  resd 1
ms_count:    resd 1
fake_time:   resd 1
fps_frames:  resd 1
fps_last:    resd 1
exc_num:     resd 1
exc_eip:     resd 1
kbd_head:    resd 1
kbd_tail:    resd 1
kbd_ring:    resb 256
kbd_e0:      resb 1
kbd_e1:      resb 1
alignb 4
kbd_ev:      resb event_t_size
printf_buf:  resb 1024
alignb 16
kernel_stack: resb 1024*1024
kernel_stack_top:
