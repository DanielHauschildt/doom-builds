; =====================================================================
; platform.asm -- the machine: interrupts, timer, keyboard, serial port,
; PCI/VGA, QEMU fw_cfg (game files, command line), saves, power off.
; =====================================================================

%define COM1 0x3f8
%define PIT_DIVISOR 8523            ; 1193182 / 8523 = 139.998 Hz (4 per tic)
%define FWCFG_SEL  0x510
%define FWCFG_DATA 0x511
%define FWCFG_DMA  0x514
%define KBDBUF 256

section .bss
alignb 16
plat_stack:     resb 0x100000
plat_stack_top:
alignb 16
plat_idt:       resb 256*16
alignb 16
plat_fxarea:    resb 512
timer_ticks:    resd 1
timer_hook:     resd 2
irq_handlers:   resq 16
kbd_buf:        resb KBDBUF
kbd_head:       resd 1
kbd_tail:       resd 1
kbd_e0:         resd 1
kbd_e1:         resd 1
plat_lfb:       resq 1
plat_pal:       resd 256
plat_event:     resb event_size
plat_dmactl:    resq 2
plat_pmbase:    resd 1
fw_ok:          resd 1
fw_count:       resd 1
fw_dir:         resb 64*256          ; copies of fw_cfg directory entries
iwadname:       resb 64
plat_cmdline:   resb 4096
plat_argvbuf:   resb 4096
myargc:         resd 1
myargv:         resd 128
save_len:       resd 8
save_ptr:       resd 8

section .data
idt_ptr:        dw 256*16-1
                dq plat_idt
plat_wadnames:  db 'doom2.wad',0,'plutonia.wad',0,'tnt.wad',0,'doom.wad',0,'doom1.wad',0
                db 'doom2f.wad',0,'chex.wad',0,'hacx.wad',0,'freedoom2.wad',0,'freedoom1.wad',0
                db 'freedm.wad',0,0
plat_argv0:     db 'doom',0
s_exc:          db 13,10,'*** CPU exception ',0
s_err:          db ' err=',0
s_rip:          db ' rip=',0
s_rsp:          db ' rsp=',0
s_cr2:          db ' cr2=',0
s_regs:         db 13,10,'rax rbx rcx rdx rsi rdi rbp r8..r15:',13,10,0
s_errpfx:       db 13,10,'Error: ',0
s_nl:           db 13,10,0
s_hello:        db 'DOOM firmware starting',13,10,0
s_nofw:         db 'no QEMU fw_cfg device',0
s_nowad:        db 'no game file found (give one with -fw_cfg name=opt/freedoom2.wad,file=...)',0
s_wadtoobig:    db 'game files too large',0
s_novga:        db 'no VGA (std) display found',13,10,0
s_loading:      db 'loading ',0
s_cmdline:      db 'command line:',0
s_optcmd:       db 'opt/cmdline',0
s_iwad:         db '-iwad',0
s_file:         db '-file',0
s_halted:       db 13,10,'System halted.',13,10,0

; ---------------------------------------------------------------------
; scancode (set 1) -> DOOM key
scantokey:
        db 0, 27, '1','2','3','4','5','6','7','8','9','0','-','=', 127, 9
        db 'q','w','e','r','t','y','u','i','o','p','[',']', 13, KEY_RCTRL, 'a','s'
        db 'd','f','g','h','j','k','l',';',39,'`', KEY_RSHIFT, 92, 'z','x','c','v'
        db 'b','n','m',',','.','/', KEY_RSHIFT, '*', KEY_RALT, ' ', 0xba, KEY_F1, KEY_F2, KEY_F3, KEY_F4, KEY_F5
        db KEY_F6, KEY_F7, KEY_F8, KEY_F9, KEY_F10, 0xc5, 0xc6, 0xc7, KEY_UPARROW, 0xc9, '-', KEY_LEFTARROW, 0xcc, KEY_RIGHTARROW, '+', 0xcf
        db KEY_DOWNARROW, 0xd1, 0xd2, 0xd3, 0, 0, 0, KEY_F11, KEY_F12, 0, 0, 0, 0, 0, 0, 0
        times 128-($-scantokey) db 0

section .text

; =====================================================================
; Entry from boot code (long mode, interrupts off)
; =====================================================================
I_Start:
        cli
        cld
        ; zero .bss (the stack is in it, so no calls before this)
        mov     rdi, bss_start
        mov     rcx, bss_end
        sub     rcx, rdi
        shr     rcx, 3
        xor     eax, eax
        rep     stosq
        mov     rsp, plat_stack_top
        call    plat_serial_init
        mov     rdi, s_hello
        call    I_Print
        call    plat_idt_init
        call    plat_pic_init
        call    plat_pit_init
        call    plat_kbd_init
        call    plat_pm_init
        call    plat_video_init
        call    plat_fw_init
        call    plat_cmdline_init
        call    plat_load_wads
        call    plat_ata_init
        sti
        call    dbg_selftest
        call    D_DoomMain
        jmp     I_Quit

; =====================================================================
; Serial port
; =====================================================================
plat_serial_init:
        mov     dx, COM1+1
        xor     al, al
        out     dx, al          ; no interrupts
        mov     dx, COM1+3
        mov     al, 0x80
        out     dx, al          ; DLAB
        mov     dx, COM1
        mov     al, 1
        out     dx, al          ; 115200
        mov     dx, COM1+1
        xor     al, al
        out     dx, al
        mov     dx, COM1+3
        mov     al, 3
        out     dx, al          ; 8N1
        mov     dx, COM1+2
        mov     al, 0xc7
        out     dx, al
        mov     dx, COM1+4
        mov     al, 3
        out     dx, al
        ret

; I_PutChar(edi)
I_PutChar:
        mov     dx, COM1+5
.w:     in      al, dx
        test    al, 0x20
        jz      .w
        mov     dx, COM1
        mov     eax, edi
        out     dx, al
        ret

; I_Print(rdi = zstring)
I_Print:
        push    rbx
        mov     rbx, rdi
.l:     movzx   edi, byte [rbx]
        test    edi, edi
        jz      .d
        cmp     edi, 10
        jne     .c
        mov     edi, 13
        call    I_PutChar
        mov     edi, 10
.c:     call    I_PutChar
        inc     rbx
        jmp     .l
.d:     pop     rbx
        ret

; I_PrintHex(edi)
I_PrintHex:
        push    rbx
        push    rbp
        mov     ebx, edi
        mov     ebp, 8
.l:     rol     ebx, 4
        mov     edi, ebx
        and     edi, 15
        add     edi, '0'
        cmp     edi, '9'
        jbe     .o
        add     edi, 7
.o:     call    I_PutChar
        dec     ebp
        jnz     .l
        pop     rbp
        pop     rbx
        ret

; I_PrintHex64(rdi)
plat_hex64:
        push    rdi
        shr     rdi, 32
        call    I_PrintHex
        pop     rdi
        jmp     I_PrintHex

; I_PrintDec(edi signed)
I_PrintDec:
        push    rbx
        sub     rsp, 32
        mov     eax, edi
        test    eax, eax
        jns     .p
        push    rax
        mov     edi, '-'
        call    I_PutChar
        pop     rax
        neg     eax
.p:     lea     rbx, [rsp+31]
        mov     byte [rbx], 0
        mov     ecx, 10
.l:     xor     edx, edx
        div     ecx
        add     dl, '0'
        dec     rbx
        mov     [rbx], dl
        test    eax, eax
        jnz     .l
        mov     rdi, rbx
        call    I_Print
        add     rsp, 32
        pop     rbx
        ret

; I_Error(rdi = message): fatal error
I_Error:
        cli
        push    rdi
        mov     rdi, s_errpfx
        call    I_Print
        pop     rdi
        call    I_Print
        mov     rdi, s_nl
        call    I_Print
        jmp     I_Quit

; I_Quit: stop the machine (ACPI power off, else halt)
I_Quit:
        cli
        mov     rsp, plat_stack_top
        mov     rdi, s_halted
        call    I_Print
        mov     edx, [plat_pmbase]
        test    edx, edx
        jz      .h
        add     edx, 4
        mov     ax, 0x2800          ; SLP_TYP 2 (S5 in QEMU), SLP_EN
        out     dx, ax
.h:     hlt
        jmp     .h

; =====================================================================
; Interrupts
; =====================================================================
%macro EXC_NOERR 1
plat_isr%1:
        push    0
        push    %1
        jmp     plat_exc_common
%endmacro
%macro EXC_ERR 1
plat_isr%1:
        push    %1
        jmp     plat_exc_common
%endmacro
%macro IRQ 1
plat_isr%1:
        push    %1
        jmp     plat_irq_common
%endmacro

%assign i 0
%rep 32
%if i == 8 || i == 10 || i == 11 || i == 12 || i == 13 || i == 14 || i == 17 || i == 21
EXC_ERR i
%else
EXC_NOERR i
%endif
%assign i i+1
%endrep
%rep 16
IRQ i
%assign i i+1
%endrep

plat_isr_table:
%assign i 0
%rep 48
        dq plat_isr %+ i
%assign i i+1
%endrep

plat_idt_init:
        mov     rdi, plat_idt
        xor     ecx, ecx
.l:     mov     rax, [plat_isr_table + rcx*8]
        mov     [rdi], ax               ; offset 0..15
        mov     word [rdi+2], 0x18      ; 64-bit code selector
        mov     word [rdi+4], 0x8e00    ; present, interrupt gate
        shr     rax, 16
        mov     [rdi+6], ax
        shr     rax, 16
        mov     [rdi+8], eax
        mov     dword [rdi+12], 0
        add     rdi, 16
        inc     ecx
        cmp     ecx, 48
        jb      .l
        lidt    [idt_ptr]
        ret

plat_exc_common:
        ; stack: vector, error, rip, cs, rflags, rsp, ss
        push    r15
        push    r14
        push    r13
        push    r12
        push    r11
        push    r10
        push    r9
        push    r8
        push    rbp
        push    rdi
        push    rsi
        push    rdx
        push    rcx
        push    rbx
        push    rax
        mov     rbx, rsp
        mov     rsp, plat_stack_top - 4096     ; safe stack
        mov     rdi, s_exc
        call    I_Print
        mov     edi, [rbx+15*8]
        call    I_PrintDec
        mov     rdi, s_err
        call    I_Print
        mov     edi, [rbx+16*8]
        call    I_PrintHex
        mov     rdi, s_rip
        call    I_Print
        mov     rdi, [rbx+17*8]
        call    plat_hex64
        mov     rdi, s_rsp
        call    I_Print
        mov     rdi, [rbx+20*8]
        call    plat_hex64
        mov     rdi, s_cr2
        call    I_Print
        mov     rdi, cr2
        call    plat_hex64
        mov     rdi, s_regs
        call    I_Print
        xor     ebp, ebp
.r:     mov     rdi, [rbx+rbp*8]
        call    plat_hex64
        mov     edi, ' '
        call    I_PutChar
        inc     ebp
        cmp     ebp, 15
        jb      .r
        ; return address chain hint: dump 16 qwords of the faulting stack
        mov     rdi, s_nl
        call    I_Print
        mov     r12, [rbx+20*8]
        xor     ebp, ebp
.s:     mov     rdi, [r12+rbp*8]
        call    plat_hex64
        mov     edi, ' '
        call    I_PutChar
        inc     ebp
        cmp     ebp, 24
        jb      .s
        jmp     I_Quit

plat_irq_common:
        push    rax
        push    rcx
        push    rdx
        push    rsi
        push    rdi
        push    r8
        push    r9
        push    r10
        push    r11
        cld
        fxsave  [plat_fxarea]
        mov     rax, [rsp+9*8]          ; vector
        sub     eax, 32
        push    rax
        cmp     eax, 0
        jne     .notimer
        inc     dword [timer_ticks]
        mov     eax, [timer_hook]
        test    eax, eax
        jz      .eoi
        call    rax
        jmp     .eoi
.notimer:
        cmp     eax, 1
        jne     .other
        call    plat_kbd_irq
        jmp     .eoi
.other:
        mov     rax, [irq_handlers + rax*8]
        test    rax, rax
        jz      .eoi
        call    rax
.eoi:   pop     rax
        cmp     eax, 8
        jb      .master
        mov     al, 0x20
        out     0xa0, al
.master:
        mov     al, 0x20
        out     0x20, al
        fxrstor [plat_fxarea]
        pop     r11
        pop     r10
        pop     r9
        pop     r8
        pop     rdi
        pop     rsi
        pop     rdx
        pop     rcx
        pop     rax
        add     rsp, 8
        iretq

; I_SetTimerHook(rdi)
I_SetTimerHook:
        mov     [timer_hook], edi
        ret

; I_SetIrqHandler(edi = irq, rsi = routine): also unmasks the IRQ
I_SetIrqHandler:
        and     edi, 15
        mov     [irq_handlers + rdi*8], rsi
        cmp     edi, 8
        jb      .m
        sub     edi, 8
        mov     ecx, edi
        in      al, 0xa1
        mov     dl, 1
        shl     dl, cl
        not     dl
        and     al, dl
        out     0xa1, al
        ret
.m:     mov     ecx, edi
        in      al, 0x21
        mov     dl, 1
        shl     dl, cl
        not     dl
        and     al, dl
        out     0x21, al
        ret

plat_pic_init:
        ; switch the local APIC off so that the 8259 PIC drives the CPU directly
        mov     ecx, 0x1b
        rdmsr
        and     eax, ~0x800
        wrmsr
        mov     al, 0x11
        out     0x20, al
        out     0xa0, al
        mov     al, 0x20
        out     0x21, al
        mov     al, 0x28
        out     0xa1, al
        mov     al, 4
        out     0x21, al
        mov     al, 2
        out     0xa1, al
        mov     al, 1
        out     0x21, al
        out     0xa1, al
        mov     al, 0xf8            ; IRQ0, 1, 2 (cascade) enabled
        out     0x21, al
        mov     al, 0xff
        out     0xa1, al
        ret

plat_pit_init:
        mov     al, 0x34            ; channel 0, lo/hi, mode 2
        out     0x43, al
        mov     al, PIT_DIVISOR & 0xff
        out     0x40, al
        mov     al, PIT_DIVISOR >> 8
        out     0x40, al
        ret

; I_GetTime -> eax tics (35/s)
I_GetTime:
        mov     eax, [timer_ticks]
        shr     eax, 2
        ret

; I_WaitVBL(edi = count of 1/70 s)
I_WaitVBL:
        push    rbx
        mov     ebx, [timer_ticks]
        lea     ecx, [edi+1]
        shr     ecx, 1
        add     ebx, ecx
.w:     sti
        hlt
        cmp     [timer_ticks], ebx
        jb      .w
        pop     rbx
        ret

; =====================================================================
; ACPI power management (PIIX4 at 00:01.3) for power off
; =====================================================================
plat_pci_read:      ; edi = address (bus/dev/fn/reg) -> eax
        mov     eax, edi
        or      eax, 0x80000000
        mov     dx, 0xcf8
        out     dx, eax
        mov     dx, 0xcfc
        in      eax, dx
        ret
plat_pci_write:     ; edi = address, esi = value
        mov     eax, edi
        or      eax, 0x80000000
        mov     dx, 0xcf8
        out     dx, eax
        mov     dx, 0xcfc
        mov     eax, esi
        out     dx, eax
        ret

plat_pm_init:
        mov     edi, (1 << 11) | (3 << 8)
        call    plat_pci_read
        cmp     eax, 0x71138086     ; PIIX4 PM
        jne     .no
        mov     edi, (1 << 11) | (3 << 8) | 0x40
        mov     esi, 0x601
        call    plat_pci_write
        mov     edi, (1 << 11) | (3 << 8) | 0x80
        call    plat_pci_read
        or      eax, 1
        mov     esi, eax
        mov     edi, (1 << 11) | (3 << 8) | 0x80
        call    plat_pci_write
        mov     dword [plat_pmbase], 0x600
.no:    ret

; =====================================================================
; Keyboard (i8042, scancode set 1 by translation)
; =====================================================================
plat_kbd_wait_in:   ; wait until the controller can take a byte
        mov     ecx, 100000
.w:     in      al, 0x64
        test    al, 2
        jz      .ok
        loop    .w
.ok:    ret
plat_kbd_flush:
        mov     ecx, 64
.f:     in      al, 0x64
        test    al, 1
        jz      .d
        in      al, 0x60
        loop    .f
.d:     ret

plat_kbd_init:
        call    plat_kbd_wait_in
        mov     al, 0xad            ; disable keyboard
        out     0x64, al
        call    plat_kbd_wait_in
        mov     al, 0xa7            ; disable mouse
        out     0x64, al
        call    plat_kbd_flush
        call    plat_kbd_wait_in
        mov     al, 0x60            ; write command byte
        out     0x64, al
        call    plat_kbd_wait_in
        mov     al, 0x45            ; IRQ1 on, system flag, translation, mouse IRQ off
        out     0x60, al
        call    plat_kbd_wait_in
        mov     al, 0xae            ; enable keyboard
        out     0x64, al
        call    plat_kbd_wait_in
        mov     al, 0xf4            ; enable scanning
        out     0x60, al
        call    plat_kbd_flush
        ret

plat_kbd_irq:
        in      al, 0x64
        test    al, 1
        jz      .d
        in      al, 0x60
        mov     ecx, [kbd_head]
        mov     [kbd_buf + rcx], al
        inc     ecx
        and     ecx, KBDBUF-1
        mov     [kbd_head], ecx
.d:     ret

; I_StartTic: post keyboard events
I_StartTic:
        push    rbx
.next:  cli
        mov     ecx, [kbd_tail]
        cmp     ecx, [kbd_head]
        je      .done
        movzx   ebx, byte [kbd_buf + rcx]
        inc     ecx
        and     ecx, KBDBUF-1
        mov     [kbd_tail], ecx
        sti
        cmp     dword [kbd_e1], 0
        jz      .note1
        dec     dword [kbd_e1]
        jnz     .next
        ; end of the pause sequence: key down and up
        mov     dword [plat_event + event.type], ev_keydown
        mov     dword [plat_event + event.data1], KEY_PAUSE
        mov     rdi, plat_event
        call    D_PostEvent
        mov     dword [plat_event + event.type], ev_keyup
        mov     dword [plat_event + event.data1], KEY_PAUSE
        mov     rdi, plat_event
        call    D_PostEvent
        jmp     .next
.note1: cmp     ebx, 0xe1
        jne     .note1b
        mov     dword [kbd_e1], 5
        jmp     .next
.note1b:
        cmp     ebx, 0xe0
        jne     .key
        mov     dword [kbd_e0], 1
        jmp     .next
.key:   mov     eax, ebx
        and     eax, 0x7f
        mov     edx, [kbd_e0]
        mov     dword [kbd_e0], 0
        test    edx, edx
        jz      .plain
        cmp     eax, 0x2a           ; fake shifts of extended keys
        je      .next
        cmp     eax, 0x36
        je      .next
.plain: movzx   eax, byte [scantokey + rax]
        test    eax, eax
        jz      .next
        mov     edx, ev_keydown
        test    ebx, 0x80
        jz      .dn
        mov     edx, ev_keyup
.dn:    mov     [plat_event + event.type], edx
        mov     [plat_event + event.data1], eax
        mov     dword [plat_event + event.data2], 0
        mov     dword [plat_event + event.data3], 0
        mov     rdi, plat_event
        call    D_PostEvent
        jmp     .next
.done:  sti
        pop     rbx
        ret

; =====================================================================
; Video: QEMU std VGA (Bochs VBE), 640x480x32, linear frame buffer
; =====================================================================
plat_vbe_write:     ; edi = index, esi = value
        mov     dx, 0x1ce
        mov     eax, edi
        out     dx, ax
        mov     dx, 0x1cf
        mov     eax, esi
        out     dx, ax
        ret

plat_video_init:
        push    rbx
        xor     ebx, ebx            ; device number on bus 0
.scan:  mov     edi, ebx
        shl     edi, 11
        call    plat_pci_read
        cmp     eax, 0x11111234     ; QEMU std VGA (Bochs)
        je      .found
        inc     ebx
        cmp     ebx, 32
        jb      .scan
        mov     rdi, s_novga
        call    I_Print
        pop     rbx
        ret
.found: shl     ebx, 11
        lea     edi, [ebx+0x10]
        mov     esi, LFB_BASE
        call    plat_pci_write
        lea     edi, [ebx+4]
        call    plat_pci_read
        or      eax, 3
        mov     esi, eax
        lea     edi, [ebx+4]
        call    plat_pci_write
        mov     edi, 4
        xor     esi, esi
        call    plat_vbe_write
        mov     edi, 1
        mov     esi, 640
        call    plat_vbe_write
        mov     edi, 2
        mov     esi, 480
        call    plat_vbe_write
        mov     edi, 3
        mov     esi, 32
        call    plat_vbe_write
        mov     edi, 4
        mov     esi, 0x41
        call    plat_vbe_write
        mov     dx, 0x3da
        in      al, dx
        mov     dx, 0x3c0
        mov     al, 0x20
        out     dx, al
        mov     rax, LFB_BASE
        mov     [plat_lfb], rax
        pop     rbx
        ret

; I_SetPalette(rdi = 768 bytes)
I_SetPalette:
        mov     eax, [usegamma]
        shl     eax, 8
        lea     r8, [gammatable + rax]
        xor     ecx, ecx
.l:     movzx   eax, byte [rdi]
        movzx   eax, byte [r8 + rax]
        shl     eax, 16
        movzx   edx, byte [rdi+1]
        movzx   edx, byte [r8 + rdx]
        shl     edx, 8
        or      eax, edx
        movzx   edx, byte [rdi+2]
        movzx   edx, byte [r8 + rdx]
        or      eax, edx
        mov     [plat_pal + rcx*4], eax
        add     rdi, 3
        inc     ecx
        cmp     ecx, 256
        jb      .l
        ret

; I_FinishUpdate: screens[0] (320x200) -> 640x480 (each pixel 2 wide, rows 2 or 3 high)
I_FinishUpdate:
        push    rbx
        push    r12
        push    r13
        push    r14
        mov     r12, [plat_lfb]
        test    r12, r12
        jz      .out
        mov     esi, [screens]
        xor     r13d, r13d          ; destination row
        xor     ebx, ebx            ; source row
.row:   ; convert one source row into the first destination row
        mov     rdi, r12
        mov     ecx, 320
.px:    movzx   eax, byte [rsi]
        mov     eax, [plat_pal + rax*4]
        mov     [rdi], eax
        mov     [rdi+4], eax
        add     rdi, 8
        inc     rsi
        dec     ecx
        jnz     .px
        ; how many destination rows does this source row cover? rows y with y*5/12 == ebx
        lea     eax, [ebx+1]
        imul    eax, 12
        add     eax, 4
        xor     edx, edx
        mov     ecx, 5
        div     ecx                 ; first dest row of the next source row = ceil((ebx+1)*12/5)
        mov     r14d, eax
        mov     rdx, r12            ; source line for copies
        lea     r8d, [r13d+1]
.dup:   cmp     r8d, r14d
        jae     .nextrow
        push    rsi
        mov     rsi, rdx
        lea     rdi, [rdx + 2560]
        mov     ecx, 320
        rep     movsq
        pop     rsi
        add     rdx, 2560
        inc     r8d
        jmp     .dup
.nextrow:
        mov     eax, r14d
        sub     eax, r13d
        imul    eax, 2560
        add     r12, rax
        mov     r13d, r14d
        inc     ebx
        cmp     ebx, 200
        jb      .row
.out:   pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; I_ReadScreen(rdi = dest 64000 bytes)
I_ReadScreen:
        mov     esi, [screens]
        mov     ecx, 64000/8
        rep     movsq
        ret

; =====================================================================
; QEMU firmware configuration device
; =====================================================================
plat_fw_select:     ; edi = selector
        mov     dx, FWCFG_SEL
        mov     eax, edi
        out     dx, ax
        ret
plat_fw_read:       ; rdi = dest, ecx = count (after select)
        mov     dx, FWCFG_DATA
.l:     test    ecx, ecx
        jz      .d
        in      al, dx
        mov     [rdi], al
        inc     rdi
        dec     ecx
        jmp     .l
.d:     ret

plat_fw_init:
        push    rbx
        xor     edi, edi
        call    plat_fw_select
        sub     rsp, 16
        mov     rdi, rsp
        mov     ecx, 4
        call    plat_fw_read
        mov     eax, [rsp]
        add     rsp, 16
        cmp     eax, 'QEMU'
        jne     .no
        mov     dword [fw_ok], 1
        mov     edi, 0x19
        call    plat_fw_select
        sub     rsp, 16
        mov     rdi, rsp
        mov     ecx, 4
        call    plat_fw_read
        mov     eax, [rsp]
        add     rsp, 16
        bswap   eax
        cmp     eax, 256
        jbe     .c
        mov     eax, 256
.c:     mov     [fw_count], eax
        mov     ecx, eax
        shl     ecx, 6
        mov     rdi, fw_dir
        call    plat_fw_read
        pop     rbx
        ret
.no:    mov     rdi, s_nofw
        call    I_Error

; plat_fw_find(rdi = name) -> rax = directory entry or 0 (exact, case-insensitive)
plat_fw_find:
        push    rbx
        push    r12
        mov     r12, rdi
        mov     rbx, fw_dir
        mov     ecx, [fw_count]
.l:     test    ecx, ecx
        jz      .no
        push    rcx
        lea     rdi, [rbx+8]
        mov     rsi, r12
        call    plat_strcasecmp
        pop     rcx
        test    eax, eax
        jz      .yes
        add     rbx, 64
        dec     ecx
        jmp     .l
.yes:   mov     rax, rbx
        pop     r12
        pop     rbx
        ret
.no:    xor     eax, eax
        pop     r12
        pop     rbx
        ret

; plat_strcasecmp(rdi, rsi) -> eax 0 if equal
plat_strcasecmp:
.l:     movzx   eax, byte [rdi]
        movzx   edx, byte [rsi]
        cmp     al, 'a'
        jb      .a
        cmp     al, 'z'
        ja      .a
        sub     al, 32
.a:     cmp     dl, 'a'
        jb      .b
        cmp     dl, 'z'
        ja      .b
        sub     dl, 32
.b:     cmp     eax, edx
        jne     .ne
        test    eax, eax
        jz      .eq
        inc     rdi
        inc     rsi
        jmp     .l
.eq:    xor     eax, eax
        ret
.ne:    mov     eax, 1
        ret

; plat_fw_load(rsi = entry, rdi = dest) -> eax = size ; DMA read of a whole file
plat_fw_load:
        push    rbx
        mov     ebx, [rsi]
        bswap   ebx                 ; size
        movzx   eax, word [rsi+4]
        xchg    al, ah              ; selector
        shl     eax, 16
        or      eax, 0x0a           ; select + read
        bswap   eax
        mov     [plat_dmactl], eax
        mov     eax, ebx
        bswap   eax
        mov     [plat_dmactl+4], eax
        mov     rax, rdi
        bswap   rax
        mov     [plat_dmactl+8], rax
        mov     rax, plat_dmactl
        mov     rdx, rax
        shr     rdx, 32
        mov     eax, edx
        bswap   eax
        mov     dx, FWCFG_DMA
        out     dx, eax
        mov     rax, plat_dmactl
        bswap   eax
        mov     dx, FWCFG_DMA+4
        out     dx, eax
.w:     mov     eax, [plat_dmactl]
        bswap   eax
        and     eax, ~1
        jnz     .w
        mov     eax, ebx
        pop     rbx
        ret

; command line from fw_cfg file "opt/cmdline"
plat_cmdline_init:
        push    rbx
        mov     dword [myargv], plat_argv0
        mov     dword [myargc], 1
        mov     rdi, s_optcmd
        call    plat_fw_find
        test    rax, rax
        jz      .done
        mov     ecx, [rax]
        bswap   ecx
        cmp     ecx, 4000
        jbe     .s
        mov     ecx, 4000
.s:     push    rcx
        movzx   edi, word [rax+4]
        xchg    di, di
        rol     di, 8
        call    plat_fw_select
        pop     rcx
        mov     rdi, plat_cmdline
        call    plat_fw_read
        mov     byte [rdi], 0
        mov     rdi, s_cmdline
        call    I_Print
        mov     rdi, plat_cmdline
        call    I_Print
        mov     rdi, s_nl
        call    I_Print
        ; split into words (double quotes group words)
        mov     rsi, plat_cmdline
        mov     rdi, plat_argvbuf
.word:  movzx   eax, byte [rsi]
        test    eax, eax
        jz      .done
        cmp     eax, ' '
        ja      .start
        inc     rsi
        jmp     .word
.start: mov     ecx, [myargc]
        cmp     ecx, 127
        jae     .done
        mov     [myargv + rcx*4], edi
        inc     dword [myargc]
        xor     edx, edx            ; in quotes
.ch:    movzx   eax, byte [rsi]
        test    eax, eax
        jz      .endw
        cmp     eax, '"'
        jne     .nq
        xor     edx, 1
        inc     rsi
        jmp     .ch
.nq:    test    edx, edx
        jnz     .take
        cmp     eax, ' '
        jbe     .endw
.take:  mov     [rdi], al
        inc     rdi
        inc     rsi
        jmp     .ch
.endw:  mov     byte [rdi], 0
        inc     rdi
        jmp     .word
.done:  pop     rbx
        ret

; plat_basename_entry(rdi = file name) -> rax = fw entry for "opt/<basename>" or 0
plat_find_opt:
        push    rbx
        sub     rsp, 80
        mov     rsi, rdi
        ; take basename
        mov     rbx, rdi
.b:     movzx   eax, byte [rsi]
        test    eax, eax
        jz      .be
        inc     rsi
        cmp     eax, '/'
        jne     .b
        mov     rbx, rsi
        jmp     .b
.be:    mov     dword [rsp], 'opt/'
        lea     rdi, [rsp+4]
        mov     ecx, 70
.c:     mov     al, [rbx]
        mov     [rdi], al
        inc     rbx
        inc     rdi
        test    al, al
        jz      .f
        dec     ecx
        jnz     .c
        mov     byte [rdi], 0
.f:     mov     rdi, rsp
        call    plat_fw_find
        add     rsp, 80
        pop     rbx
        ret

; load the game file and the -file files, then build the lump directory
plat_load_wads:
        push    rbx
        push    r12
        push    r13
        mov     r12, WAD_BASE           ; load pointer
        ; -iwad given?
        mov     rdi, s_iwad
        call    M_CheckParm
        test    eax, eax
        jz      .search
        lea     ecx, [eax+1]
        cmp     ecx, [myargc]
        jae     .search
        mov     edi, [myargv + rcx*4]
        call    plat_find_opt
        test    rax, rax
        jnz     .have
.search:
        mov     rbx, plat_wadnames
.sn:    cmp     byte [rbx], 0
        je      .anywad
        mov     rdi, rbx
        call    plat_find_opt
        test    rax, rax
        jnz     .have
.sk:    inc     rbx
        cmp     byte [rbx-1], 0
        jne     .sk
        jmp     .sn
.anywad:
        ; first opt/ entry ending in .wad
        mov     rbx, fw_dir
        mov     ecx, [fw_count]
.aw:    test    ecx, ecx
        jz      .nowad
        cmp     dword [rbx+8], 'opt/'
        jne     .awn
        lea     rdi, [rbx+8]
        call    plat_ends_wad
        test    eax, eax
        jz      .awn
        mov     rax, rbx
        jmp     .have
.awn:   add     rbx, 64
        dec     ecx
        jmp     .aw
.nowad: mov     rdi, s_nowad
        call    I_Error
.have:  mov     r13, rax
        ; iwadname = basename (after "opt/")
        lea     rsi, [r13+8+4]
        mov     rdi, iwadname
        mov     ecx, 52
        rep     movsb
        mov     rsi, r13
        call    plat_load_one
        ; -file
        mov     rdi, s_file
        call    M_CheckParm
        test    eax, eax
        jz      .nofiles
        mov     ebx, eax
.fl:    inc     ebx
        cmp     ebx, [myargc]
        jae     .nofiles
        mov     edi, [myargv + rbx*4]
        cmp     byte [rdi], '-'
        je      .nofiles
        call    plat_find_opt
        test    rax, rax
        jz      .fl
        mov     rsi, rax
        call    plat_load_one
        jmp     .fl
.nofiles:
        pop     r13
        pop     r12
        pop     rbx
        ret

; plat_ends_wad(rdi = name) -> eax 1 if it ends in ".wad" (any case)
plat_ends_wad:
        mov     rsi, rdi
.e:     cmp     byte [rsi], 0
        je      .f
        inc     rsi
        jmp     .e
.f:     sub     rsi, rdi
        cmp     rsi, 4
        jb      .no
        add     rsi, rdi
        mov     eax, [rsi-4]
        or      eax, 0x20202000
        cmp     eax, '.wad'
        jne     .no
        mov     eax, 1
        ret
.no:    xor     eax, eax
        ret

; plat_load_one(rsi = fw entry) ; uses r12 as load pointer
plat_load_one:
        push    rbx
        push    rsi
        mov     rdi, s_loading
        call    I_Print
        mov     rdi, [rsp]
        add     rdi, 8
        call    I_Print
        mov     rdi, s_nl
        call    I_Print
        pop     rsi
        mov     eax, [rsi]
        bswap   eax
        lea     rdx, [r12 + rax + 16]
        cmp     rdx, WAD_LIMIT
        jb      .fits
        mov     rdi, s_wadtoobig
        call    I_Error
.fits:  mov     rbx, rsi
        mov     rdi, r12
        call    plat_fw_load
        mov     edx, eax                ; size
        push    rdx
        push    rdx
        mov     rdi, r12                ; data
        lea     rsi, [rbx+8+4]          ; name without "opt/"
        call    W_AddFile
        pop     rdx
        pop     rdx
        add     r12, rdx
        add     r12, 15
        and     r12, ~15
        pop     rbx
        ret

; =====================================================================
; Saved games: kept in memory (8 slots of up to 1 MB)
; =====================================================================
; I_WriteSave(edi = slot, rsi = buffer, edx = length) -> eax 1
I_WriteSave:
        push    rbx
        push    r12
        push    r13
        and     edi, 7
        mov     ebx, edi
        mov     r12, rsi
        mov     r13d, edx
        cmp     r13d, 0x100000
        jbe     .ok
        mov     r13d, 0x100000
.ok:    mov     eax, [save_ptr + rbx*4]
        test    eax, eax
        jnz     .have
        mov     edi, 0x100000
        call    Z_Malloc
        mov     [save_ptr + rbx*4], eax
.have:  mov     edi, eax
        mov     rsi, r12
        mov     ecx, r13d
        rep     movsb
        mov     [save_len + rbx*4], r13d
        mov     edi, ebx
        call    plat_ata_putslot
        mov     eax, 1
        pop     r13
        pop     r12
        pop     rbx
        ret

; I_ReadSave(edi = slot, rsi = dest, edx = max) -> eax length or -1
I_ReadSave:
        and     edi, 7
        mov     eax, [save_ptr + rdi*4]
        test    eax, eax
        jz      .none
        mov     ecx, [save_len + rdi*4]
        cmp     ecx, edx
        jbe     .c
        mov     ecx, edx
.c:     push    rcx
        mov     rdi, rsi
        mov     esi, eax
        rep     movsb
        pop     rax
        ret
.none:  mov     eax, -1
        ret

; =====================================================================
; Optional persistence of saved games on the first IDE disk
; (-drive file=saves.img,format=raw,if=ide). Slot n: LBA n*2048 holds
; 'DSAV' and the length, the data follows from LBA n*2048+1.
; =====================================================================
section .bss
ata_present:    resd 1
alignb 16
ata_sector:     resb 512
section .data
s_ata:          db 'Saved games are kept on the IDE disk',13,10,0
section .text
plat_ata_wait:          ; wait while busy; eax = status
        mov     dx, 0x1f7
        mov     ecx, 1000000
.w:     in      al, dx
        test    al, 0x80
        jz      .d
        dec     ecx
        jnz     .w
.d:     movzx   eax, al
        ret

plat_ata_init:
        push    rbx
        mov     dx, 0x1f6
        mov     al, 0xa0
        out     dx, al
        mov     dx, 0x1f7
        in      al, dx
        cmp     al, 0xff
        je      .no
        test    al, al
        jz      .no
        mov     dx, 0x1f2
        xor     al, al
        out     dx, al
        inc     dx
        out     dx, al
        inc     dx
        out     dx, al
        inc     dx
        out     dx, al
        mov     dx, 0x1f7
        mov     al, 0xec
        out     dx, al
        in      al, dx
        test    al, al
        jz      .no
        call    plat_ata_wait
        mov     dx, 0x1f4
        in      al, dx
        mov     bl, al
        inc     dx
        in      al, dx
        or      al, bl
        jnz     .no                 ; not an ATA disk
        call    plat_ata_wait
        test    al, 1
        jnz     .no
        test    al, 8
        jz      .no
        mov     dx, 0x1f0
        mov     rdi, ata_sector
        mov     ecx, 256
        rep     insw
        mov     dword [ata_present], 1
        mov     rdi, s_ata
        call    I_Print
        ; load the slots
        xor     ebx, ebx
.sl:    mov     eax, ebx
        shl     eax, 11
        mov     rdi, ata_sector
        call    plat_ata_read
        cmp     dword [ata_sector], 'DSAV'
        jne     .ns
        mov     eax, [ata_sector+4]
        cmp     eax, 0x100000
        ja      .ns
        mov     [save_len + rbx*4], eax
        mov     edi, 0x100000
        call    Z_Malloc
        mov     [save_ptr + rbx*4], eax
        push    r12
        push    r13
        mov     r12d, eax               ; destination
        mov     r13d, ebx
        shl     r13d, 11
        inc     r13d                    ; LBA
        mov     ecx, [save_len + rbx*4]
        add     ecx, 511
        shr     ecx, 9
.rl:    test    ecx, ecx
        jz      .rd
        push    rcx
        mov     eax, r13d
        mov     edi, r12d
        call    plat_ata_read
        pop     rcx
        add     r12d, 512
        inc     r13d
        dec     ecx
        jmp     .rl
.rd:    pop     r13
        pop     r12
.ns:    inc     ebx
        cmp     ebx, 8
        jb      .sl
.no:    pop     rbx
        ret

; plat_ata_cmd(eax = lba, bl = command)
plat_ata_cmd:
        push    rax
        call    plat_ata_wait
        pop     rax
        mov     ecx, eax
        mov     dx, 0x1f6
        shr     eax, 24
        and     al, 0x0f
        or      al, 0xe0
        out     dx, al
        mov     dx, 0x1f2
        mov     al, 1
        out     dx, al
        mov     eax, ecx
        inc     dx
        out     dx, al
        shr     eax, 8
        inc     dx
        out     dx, al
        shr     eax, 8
        inc     dx
        out     dx, al
        ret

; plat_ata_read(eax = lba, rdi = 512-byte buffer)
plat_ata_read:
        push    rbx
        push    rdi
        mov     bl, 0x20
        call    plat_ata_cmd
        mov     dx, 0x1f7
        mov     al, 0x20
        out     dx, al
        call    plat_ata_wait
        pop     rdi
        mov     dx, 0x1f0
        mov     ecx, 256
        rep     insw
        pop     rbx
        ret

; plat_ata_write(eax = lba, rsi = 512-byte buffer)
plat_ata_write:
        push    rsi
        call    plat_ata_cmd
        mov     dx, 0x1f7
        mov     al, 0x30
        out     dx, al
        call    plat_ata_wait
        pop     rsi
        mov     dx, 0x1f0
        mov     ecx, 256
        rep     outsw
        call    plat_ata_wait
        ret

; plat_ata_putslot(edi = slot): write RAM slot to disk
plat_ata_putslot:
        cmp     dword [ata_present], 0
        je      .r
        push    rbx
        push    r12
        push    r13
        mov     ebx, edi
        mov     rdi, ata_sector
        xor     eax, eax
        mov     ecx, 128
        rep     stosd
        mov     dword [ata_sector], 'DSAV'
        mov     eax, [save_len + rbx*4]
        mov     [ata_sector+4], eax
        mov     eax, ebx
        shl     eax, 11
        mov     rsi, ata_sector
        call    plat_ata_write
        mov     r12d, [save_ptr + rbx*4]
        mov     r13d, ebx
        shl     r13d, 11
        inc     r13d
        mov     ecx, [save_len + rbx*4]
        add     ecx, 511
        shr     ecx, 9
.wl:    test    ecx, ecx
        jz      .wd
        push    rcx
        mov     eax, r13d
        mov     esi, r12d
        call    plat_ata_write
        pop     rcx
        add     r12d, 512
        inc     r13d
        dec     ecx
        jmp     .wl
.wd:    mov     dx, 0x1f7               ; flush cache
        mov     al, 0xe7
        out     dx, al
        call    plat_ata_wait
        pop     r13
        pop     r12
        pop     rbx
.r:     ret
