; =====================================================================
; core.asm -- fixed point, random numbers, boxes, command line, memory
; =====================================================================
section .bss
prndindex:      resd 1
rndindex:       resd 1
z_static_ptr:   resq 1
z_level_ptr:    resq 1

section .data
s_divzero:      db 'FixedDiv: division of the lowest number by 0',0
s_nomem:        db 'Z_Malloc: out of memory',0
s_nolevelmem:   db 'Z_MallocLevel: out of level memory',0

section .text

; FixedMul(edi, esi) -> eax
FixedMul:
        mov     eax, edi
        imul    esi
        shrd    eax, edx, 16
        ret

; FixedDiv(edi = a, esi = b) -> eax   (chapter 02 §3)
FixedDiv:
        mov     eax, edi
        cdq
        xor     eax, edx
        sub     eax, edx            ; |a| (MININT stays MININT)
        sar     eax, 14
        mov     ecx, esi
        mov     edx, esi
        sar     edx, 31
        xor     ecx, edx
        sub     ecx, edx            ; |b|
        cmp     eax, ecx
        jl      .ok
        mov     eax, edi
        xor     eax, esi
        sar     eax, 31             ; -1 if signs differ
        xor     eax, 0x7fffffff     ; MAXINT or MININT
        ret
.ok:    test    esi, esi
        jz      .div0
        movsxd  rax, edi
        shl     rax, 16
        movsxd  rcx, esi
        cqo
        idiv    rcx
        ret
.div0:  mov     rdi, s_divzero
        call    I_Error

; SlopeDiv(edi = num, esi = den) -> eax (unsigned, tables.c)
SlopeDiv:
        cmp     esi, 512
        jb      .max
        mov     eax, edi
        shl     eax, 3
        mov     ecx, esi
        shr     ecx, 8
        xor     edx, edx
        div     ecx
        cmp     eax, SLOPERANGE
        jbe     .r
.max:   mov     eax, SLOPERANGE
.r:     ret

; P_Random() -> eax (game sequence)
P_Random:
        cmp     dword [dbg_tracing], 0
        jle     .nt
        call    dbg_prandom
.nt:    mov     eax, [prndindex]
        inc     eax
        and     eax, 0xff
        mov     [prndindex], eax
        movzx   eax, byte [rndtable + rax]
        ret

; M_Random() -> eax (display sequence)
M_Random:
        mov     eax, [rndindex]
        inc     eax
        and     eax, 0xff
        mov     [rndindex], eax
        movzx   eax, byte [rndtable + rax]
        ret

M_ClearRandom:
        mov     dword [prndindex], 0
        mov     dword [rndindex], 0
        ret

; M_ClearBox(rdi = box)
M_ClearBox:
        mov     dword [rdi + BOXTOP*4], MININT
        mov     dword [rdi + BOXRIGHT*4], MININT
        mov     dword [rdi + BOXBOTTOM*4], MAXINT
        mov     dword [rdi + BOXLEFT*4], MAXINT
        ret

; M_AddToBox(rdi = box, esi = x, edx = y)
M_AddToBox:
        cmp     esi, [rdi + BOXLEFT*4]
        jge     .x1
        mov     [rdi + BOXLEFT*4], esi
        jmp     .y
.x1:    cmp     esi, [rdi + BOXRIGHT*4]
        jle     .y
        mov     [rdi + BOXRIGHT*4], esi
.y:     cmp     edx, [rdi + BOXBOTTOM*4]
        jge     .y1
        mov     [rdi + BOXBOTTOM*4], edx
        ret
.y1:    cmp     edx, [rdi + BOXTOP*4]
        jle     .r
        mov     [rdi + BOXTOP*4], edx
.r:     ret

; M_CheckParm(rdi = option) -> eax index (1..) or 0
M_CheckParm:
        push    rbx
        push    r12
        mov     r12, rdi
        mov     ebx, 1
.l:     cmp     ebx, [myargc]
        jae     .no
        mov     edi, [myargv + rbx*4]
        mov     rsi, r12
        call    plat_strcasecmp
        test    eax, eax
        jz      .yes
        inc     ebx
        jmp     .l
.yes:   mov     eax, ebx
        pop     r12
        pop     rbx
        ret
.no:    xor     eax, eax
        pop     r12
        pop     rbx
        ret

; M_StrCaseCmp(rdi, rsi) -> eax 0 if equal (whole strings)
M_StrCaseCmp:
        jmp     plat_strcasecmp

; M_StrCaseCmp8(rdi, rsi) -> eax 0 if the first 8 characters match (case-insensitive, zero ends)
M_StrCaseCmp8:
        push    rbx
        call    w_upname
        mov     rbx, rax
        mov     rdi, rsi
        call    w_upname
        xor     rax, rbx
        setnz   al
        movzx   eax, al
        pop     rbx
        ret

; Z_Malloc(edi = size) -> rax (permanent, zeroed, 16-aligned)
Z_Malloc:
        mov     rax, [z_static_ptr]
        test    rax, rax
        jnz     .h
        mov     rax, STATIC_HEAP
.h:     mov     ecx, edi
        add     rcx, 15
        and     rcx, ~15
        lea     rdx, [rax + rcx]
        cmp     rdx, STATIC_LIMIT
        ja      .oom
        mov     [z_static_ptr], rdx
        push    rax
        mov     rdi, rax
        shr     rcx, 3
        xor     eax, eax
        rep     stosq
        pop     rax
        ret
.oom:   mov     rdi, s_nomem
        call    I_Error

; Z_MallocLevel(edi = size) -> rax (zeroed, 16-aligned, freed by Z_FreeLevel)
Z_MallocLevel:
        mov     rax, [z_level_ptr]
        test    rax, rax
        jnz     .h
        mov     rax, LEVEL_HEAP
.h:     mov     ecx, edi
        add     rcx, 15
        and     rcx, ~15
        lea     rdx, [rax + rcx]
        cmp     rdx, LEVEL_LIMIT
        ja      .oom
        mov     [z_level_ptr], rdx
        push    rax
        mov     rdi, rax
        shr     rcx, 3
        xor     eax, eax
        rep     stosq
        pop     rax
        ret
.oom:   mov     rdi, s_nolevelmem
        call    I_Error

; Z_FreeLevel()
Z_FreeLevel:
        mov     qword [z_level_ptr], LEVEL_HEAP
        ret
