; =====================================================================
; video.asm -- v_video.c: the five 320x200 screens and picture drawing
; =====================================================================
section .bss
alignb 16
v_screenmem:    resb 5*64000
section .data
screens:        dd v_screenmem, v_screenmem+64000, v_screenmem+2*64000, v_screenmem+3*64000, v_screenmem+4*64000
usegamma:       dd 0
s_badpatch:     db 'Bad V_DrawPatch',0
section .text

V_Init:
V_MarkRect:
        ret

; v_patchcheck: eax=x(after offset), edx=y, r8=patch -> fatal error if outside
v_patchcheck:
        test    eax, eax
        js      .bad
        test    edx, edx
        js      .bad
        movsx   ecx, word [r8 + patch_t.width]
        add     ecx, eax
        cmp     ecx, SCREENWIDTH
        jg      .bad
        movsx   ecx, word [r8 + patch_t.height]
        add     ecx, edx
        cmp     ecx, SCREENHEIGHT
        jg      .bad
        ret
.bad:   mov     rdi, s_badpatch
        call    I_Error

; V_DrawPatch(edi = x, esi = y, edx = screen, rcx = patch)
V_DrawPatchDirect:
V_DrawPatch:
        push    rbx
        push    r12
        push    r13
        push    r14
        mov     r8, rcx
        movsx   eax, word [r8 + patch_t.leftoffset]
        neg     eax
        add     eax, edi
        movsx   r9d, word [r8 + patch_t.topoffset]
        neg     r9d
        add     r9d, esi
        mov     r10d, edx
        mov     edx, r9d
        call    v_patchcheck
        ; dest = screens[scrn] + y*320 + x
        mov     r11d, [screens + r10*4]
        imul    edx, edx, SCREENWIDTH
        add     r11, rdx
        add     r11, rax
        movsx   r12d, word [r8 + patch_t.width]
        xor     r13d, r13d          ; column
.col:   cmp     r13d, r12d
        jge     .done
        mov     eax, [r8 + 8 + r13*4]
        lea     rsi, [r8 + rax]     ; column data
.post:  movzx   eax, byte [rsi]
        cmp     eax, 0xff
        je      .nextc
        movzx   ecx, byte [rsi+1]
        imul    eax, eax, SCREENWIDTH
        add     eax, r13d
        lea     rdi, [r11 + rax]
        lea     rbx, [rsi+3]
.px:    test    ecx, ecx
        jz      .pd
        mov     al, [rbx]
        mov     [rdi], al
        inc     rbx
        add     rdi, SCREENWIDTH
        dec     ecx
        jmp     .px
.pd:    movzx   eax, byte [rsi+1]
        lea     rsi, [rsi + rax + 4]
        jmp     .post
.nextc: inc     r13d
        jmp     .col
.done:  pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; V_DrawPatchFlipped(edi = x, esi = y, edx = screen, rcx = patch)
V_DrawPatchFlipped:
        push    rbx
        push    r12
        push    r13
        push    r14
        mov     r8, rcx
        movsx   eax, word [r8 + patch_t.leftoffset]
        neg     eax
        add     eax, edi
        movsx   r9d, word [r8 + patch_t.topoffset]
        neg     r9d
        add     r9d, esi
        mov     r10d, edx
        mov     edx, r9d
        call    v_patchcheck
        mov     r11d, [screens + r10*4]
        imul    edx, edx, SCREENWIDTH
        add     r11, rdx
        add     r11, rax
        movsx   r12d, word [r8 + patch_t.width]
        xor     r13d, r13d
.col:   cmp     r13d, r12d
        jge     .done
        mov     eax, r12d
        sub     eax, r13d
        dec     eax                 ; source column = width-1-col
        mov     eax, [r8 + 8 + rax*4]
        lea     rsi, [r8 + rax]
.post:  movzx   eax, byte [rsi]
        cmp     eax, 0xff
        je      .nextc
        movzx   ecx, byte [rsi+1]
        imul    eax, eax, SCREENWIDTH
        add     eax, r13d
        lea     rdi, [r11 + rax]
        lea     rbx, [rsi+3]
.px:    test    ecx, ecx
        jz      .pd
        mov     al, [rbx]
        mov     [rdi], al
        inc     rbx
        add     rdi, SCREENWIDTH
        dec     ecx
        jmp     .px
.pd:    movzx   eax, byte [rsi+1]
        lea     rsi, [rsi + rax + 4]
        jmp     .post
.nextc: inc     r13d
        jmp     .col
.done:  pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; V_DrawBlock(edi = x, esi = y, edx = screen, ecx = width, r8d = height, r9 = src)
V_DrawBlock:
        mov     eax, [screens + rdx*4]
        imul    esi, esi, SCREENWIDTH
        add     rax, rsi
        add     rax, rdi
        mov     rdi, rax
        mov     rsi, r9
        mov     edx, ecx
.r:     test    r8d, r8d
        jz      .d
        push    rdi
        mov     ecx, edx
        rep     movsb
        pop     rdi
        add     rdi, SCREENWIDTH
        dec     r8d
        jmp     .r
.d:     ret

; V_GetBlock(edi = x, esi = y, edx = screen, ecx = width, r8d = height, r9 = dest)
V_GetBlock:
        mov     eax, [screens + rdx*4]
        imul    esi, esi, SCREENWIDTH
        add     rax, rsi
        add     rax, rdi
        mov     rsi, rax
        mov     rdi, r9
        mov     edx, ecx
.r:     test    r8d, r8d
        jz      .d
        push    rsi
        mov     ecx, edx
        rep     movsb
        pop     rsi
        add     rsi, SCREENWIDTH
        dec     r8d
        jmp     .r
.d:     ret

; V_CopyRect(edi = srcx, esi = srcy, edx = srcscrn, ecx = width, r8d = height,
;            r9d = destx, [rsp+8] = desty, [rsp+16] = destscrn)
V_CopyRect:
        push    rbx
        mov     eax, [screens + rdx*4]
        imul    esi, esi, SCREENWIDTH
        add     rax, rsi
        add     rax, rdi
        mov     rsi, rax                ; source
        mov     ebx, [rsp+24]           ; destscrn
        mov     eax, [screens + rbx*4]
        mov     ebx, [rsp+16]           ; desty
        imul    ebx, ebx, SCREENWIDTH
        add     rax, rbx
        mov     ebx, r9d
        add     rax, rbx
        mov     rdi, rax
        mov     edx, ecx
.r:     test    r8d, r8d
        jz      .d
        push    rsi
        push    rdi
        mov     ecx, edx
        rep     movsb
        pop     rdi
        pop     rsi
        add     rsi, SCREENWIDTH
        add     rdi, SCREENWIDTH
        dec     r8d
        jmp     .r
.d:     pop     rbx
        ret
