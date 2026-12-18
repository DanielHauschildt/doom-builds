; =====================================================================
; soundhw.asm -- sound effect output (chapter 11 §6): Sound Blaster 16
; at 0x220, IRQ 5, 8-bit DMA channel 1. 8-bit unsigned stereo, 11025 Hz,
; auto-init DMA ring of 4096 bytes, mixed ahead from the 140 Hz timer hook.
; Without the card the channels still advance (so sounds end on time).
; =====================================================================

%define S_SB_RESET   0x226
%define S_SB_READ    0x22a
%define S_SB_WRITE   0x22c
%define S_SB_RSTAT   0x22e
%define S_SB_IRQ     5
%define S_RATE       11025
%define S_RINGFR     2048               ; frames in the ring (2 bytes each)
%define S_RINGBYTES  (S_RINGFR*2)
%define S_LEAD       768                ; frames mixed ahead of the play position
%define S_HEARD      16                 ; only the first 16 channels are heard

section .data
s_hw_msgsb:   db 'S_Init: Sound Blaster 16 found',13,10,0
s_hw_msgnosb: db 'S_Init: no Sound Blaster, sound effects silent',13,10,0

section .bss
alignb 16
s_hw_sb:      resd 1                    ; card present and running
s_hw_init:    resd 1
s_hw_buf:     resd 1                    ; DMA ring address (4 KB aligned)
s_hw_wpos:    resd 1                    ; next frame to write
s_hw_acc:     resd 1                    ; fraction accumulator without card
alignb 16
s_hw_mix:     resd S_RINGFR*2           ; 32-bit stereo accumulation
alignb 4096
s_hw_dmaraw:  resb 8192

section .text

; s_hw_dspwrite(al = byte)
s_hw_dspwrite:
        mov     ah, al
        mov     ecx, 100000
        mov     dx, S_SB_WRITE
.w:     in      al, dx
        test    al, 0x80
        jz      .ok
        dec     ecx
        jnz     .w
.ok:    mov     al, ah
        out     dx, al
        ret

; ---------------------------------------------------------------------
; I_InitSound: detect and start the SB16 (idempotent)
; ---------------------------------------------------------------------
I_InitSound:
        cmp     dword [s_hw_init], 0
        jne     .r
        mov     dword [s_hw_init], 1
        ; buffer: 4 KB aligned inside the 8 KB area -> never crosses 64 KB
        lea     rax, [s_hw_dmaraw+4095]
        and     rax, ~4095
        mov     [s_hw_buf], eax
        cmp     rax, 0x1000000 - S_RINGBYTES
        ja      .nosb
        mov     rdi, rax
        mov     ecx, S_RINGBYTES
        mov     al, 0x80
        rep stosb
        ; DSP reset
        mov     dx, S_SB_RESET
        mov     al, 1
        out     dx, al
        mov     ecx, 64
.d1:    in      al, 0x80
        dec     ecx
        jnz     .d1
        xor     eax, eax
        out     dx, al
        mov     ecx, 100000
.p:     mov     dx, S_SB_RSTAT
        in      al, dx
        test    al, 0x80
        jz      .pn
        mov     dx, S_SB_READ
        in      al, dx
        cmp     al, 0xaa
        je      .found
.pn:    dec     ecx
        jnz     .p
        jmp     .nosb
.found:
        ; output rate
        mov     al, 0x41
        call    s_hw_dspwrite
        mov     al, S_RATE >> 8
        call    s_hw_dspwrite
        mov     al, S_RATE & 0xff
        call    s_hw_dspwrite
        ; DMA channel 1: auto-init, memory -> device
        mov     al, 0x05
        out     0x0a, al
        xor     eax, eax
        out     0x0c, al
        mov     al, 0x59
        out     0x0b, al
        mov     eax, [s_hw_buf]
        out     0x02, al
        shr     eax, 8
        out     0x02, al
        shr     eax, 8
        out     0x83, al
        mov     eax, S_RINGBYTES-1
        out     0x03, al
        shr     eax, 8
        out     0x03, al
        mov     al, 0x01
        out     0x0a, al
        ; IRQ
        mov     edi, S_SB_IRQ
        lea     rsi, [s_hw_irq]
        call    I_SetIrqHandler
        mov     al, 0xd1                ; speaker on
        call    s_hw_dspwrite
        mov     al, 0xc6                ; 8-bit auto-init output, FIFO
        call    s_hw_dspwrite
        mov     al, 0x20                ; stereo, unsigned
        call    s_hw_dspwrite
        mov     al, (S_RINGBYTES/2-1) & 0xff
        call    s_hw_dspwrite
        mov     al, (S_RINGBYTES/2-1) >> 8
        call    s_hw_dspwrite
        mov     dword [s_hw_wpos], 0
        mov     dword [s_hw_sb], 1
        lea     rdi, [s_hw_msgsb]
        jmp     I_Print
.nosb:  mov     dword [s_hw_sb], 0
        lea     rdi, [s_hw_msgnosb]
        jmp     I_Print
.r:     ret

; IRQ 5: acknowledge the 8-bit DMA interrupt
s_hw_irq:
        push    rdx
        mov     dx, S_SB_RSTAT
        in      al, dx
        pop     rdx
        ret

; ---------------------------------------------------------------------
; s_hw_start(edi = cnum, esi = lump or negative, edx = vol, ecx = sep)
; ---------------------------------------------------------------------
s_hw_start:
        push    rbx
        push    r12
        push    r13
        push    r14
        push    r15
        mov     ebx, edi
        shl     ebx, 6
        add     ebx, [s_sx_channels]
        mov     dword [rbx+s_chan.active], 0
        mov     r12d, esi
        mov     r13d, edx
        mov     r14d, ecx
        test    r12d, r12d
        js      .out
        mov     edi, r12d
        call    W_LumpLength
        mov     r15d, eax
        mov     edi, r12d
        call    W_CacheLumpNum
        ; validate (chapter 11 §6.1)
        cmp     r15d, 8
        jl      .out
        cmp     word [rax], 3
        jne     .out
        mov     ecx, [rax+4]            ; c
        lea     edx, [r15-8]
        cmp     ecx, edx
        jg      .out
        cmp     ecx, 48
        jle     .out
        movzx   edx, word [rax+2]       ; rate
        test    edx, edx
        jnz     .rt
        mov     edx, S_RATE
.rt:    shl     edx, 16
        mov     r8d, eax
        mov     eax, edx
        xor     edx, edx
        mov     r9d, S_RATE
        div     r9d                     ; step 16.16
        lea     r8d, [r8+8+16]
        sub     ecx, 32
        pushfq
        cli
        mov     [rbx+s_chan.data], r8d
        mov     [rbx+s_chan.len], ecx
        mov     [rbx+s_chan.step], eax
        mov     qword [rbx+s_chan.pos], 0
        mov     edi, r13d
        mov     esi, r14d
        mov     rdx, rbx
        call    s_hw_setparams
        mov     dword [rbx+s_chan.active], 1
        popfq
.out:   pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; s_hw_setparams(edi = vol 0..127, esi = sep, rdx = channel)
s_hw_setparams:
        mov     eax, 254
        sub     eax, esi
        imul    eax, edi
        mov     ecx, edx
        cdq
        mov     r8d, 127
        idiv    r8d
        mov     r9d, eax                ; left
        mov     eax, esi
        imul    eax, edi
        cdq
        idiv    r8d                     ; right
        mov     [rcx+s_chan.lvol], r9d
        mov     [rcx+s_chan.rvol], eax
        ret

; ---------------------------------------------------------------------
; timer hook, 140 Hz, interrupts off
; ---------------------------------------------------------------------
s_timerhook:
        push    rbx
        push    rbp
        push    r12
        push    r13
        push    r14
        push    r15
        call    s_mus_tick
        call    s_hw_tick
        pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbp
        pop     rbx
        ret

s_hw_tick:
        cmp     dword [s_hw_sb], 0
        jne     .card
        mov     eax, [s_hw_acc]
        add     eax, S_RATE
        xor     edx, edx
        mov     ecx, 140
        div     ecx
        mov     [s_hw_acc], edx
        mov     edi, eax
        jmp     s_hw_mix_n
.card:  xor     eax, eax
        out     0x0c, al
        in      al, 0x02
        mov     cl, al
        in      al, 0x02
        mov     ah, al
        mov     al, cl
        sub     ax, [s_hw_buf]
        movzx   eax, ax
        cmp     eax, S_RINGBYTES
        jb      .in
        xor     eax, eax
.in:    shr     eax, 1                  ; play frame
        mov     ecx, [s_hw_wpos]
        sub     ecx, eax
        and     ecx, S_RINGFR-1         ; frames ahead
        cmp     ecx, S_RINGFR*3/4
        jb      .ok
        mov     [s_hw_wpos], eax
        xor     ecx, ecx
.ok:    mov     edi, S_LEAD
        sub     edi, ecx
        jle     .r
        jmp     s_hw_mix_n
.r:     ret

; s_hw_mix_n(edi = frames): advance all channels, mix the first 16 into the ring
s_hw_mix_n:
        test    edi, edi
        jle     .r
        cmp     edi, S_RINGFR
        jbe     .n
        mov     edi, S_RINGFR
.n:     mov     r12d, edi               ; frames
        cmp     dword [s_hw_sb], 0
        je      .chans
        lea     rdi, [s_hw_mix]
        mov     ecx, r12d
        add     ecx, ecx
        xor     eax, eax
        rep stosd
.chans: xor     r13d, r13d              ; cnum
.cl:    cmp     r13d, [s_sx_numch]
        jge     .out
        mov     ebx, r13d
        shl     ebx, 6
        add     ebx, [s_sx_channels]
        cmp     dword [rbx+s_chan.active], 0
        je      .cn
        mov     esi, [rbx+s_chan.data]
        mov     r8d, [rbx+s_chan.len]
        mov     r9, [rbx+s_chan.pos]
        mov     r10d, [rbx+s_chan.step]
        cmp     dword [s_hw_sb], 0
        je      .adv
        cmp     r13d, S_HEARD
        jae     .adv
        mov     r11d, [rbx+s_chan.lvol]
        mov     ebp, [rbx+s_chan.rvol]
        lea     rdi, [s_hw_mix]
        mov     ecx, r12d
.ml:    mov     rax, r9
        shr     rax, 16
        cmp     rax, r8
        jae     .end
        movzx   eax, byte [rsi+rax]
        sub     eax, 128
        mov     edx, eax
        imul    eax, r11d
        imul    edx, ebp
        add     [rdi], eax
        add     [rdi+4], edx
        add     rdi, 8
        add     r9, r10
        dec     ecx
        jnz     .ml
        mov     [rbx+s_chan.pos], r9
        jmp     .cn
.adv:   mov     eax, r12d
        imul    rax, r10
        add     r9, rax
        mov     [rbx+s_chan.pos], r9
        shr     r9, 16
        cmp     r9, r8
        jb      .cn
.end:   mov     dword [rbx+s_chan.active], 0
.cn:    inc     r13d
        jmp     .cl
.out:   cmp     dword [s_hw_sb], 0
        je      .r
        ; convert into the ring
        lea     rsi, [s_hw_mix]
        mov     edi, [s_hw_buf]
        mov     edx, [s_hw_wpos]
        mov     ecx, r12d
        add     ecx, ecx                ; samples
.cv:    lodsd
        sar     eax, 8
        cmp     eax, 127
        jle     .c1
        mov     eax, 127
.c1:    cmp     eax, -128
        jge     .c2
        mov     eax, -128
.c2:    add     eax, 128
        mov     r8d, edx
        add     r8d, r8d
        sub     ecx, 1
        test    ecx, 1
        jz      .right
        mov     [rdi+r8], al            ; left (even sample index)
        jmp     .cn2
.right: mov     [rdi+r8+1], al
        inc     edx
        and     edx, S_RINGFR-1
.cn2:   test    ecx, ecx
        jnz     .cv
        mov     [s_hw_wpos], edx
.r:     ret
