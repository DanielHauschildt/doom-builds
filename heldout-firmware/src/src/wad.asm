; =====================================================================
; wad.asm -- game files in memory, lump directory (w_wad.c)
; lumpinfo entry: name[8] (upper case, zero filled), data dd, size dd
; =====================================================================
%define MAXLUMPS 16384

section .bss
alignb 16
lumpinfo:       resb MAXLUMPS*16
numlumps:       resd 1

section .data
s_badwad:       db 'game file is neither IWAD nor PWAD',0
s_toomany:      db 'too many lumps',0
s_pwadlumps:    db 'PWAD with more than 4046 lumps',0
s_nolump:       db 'W_GetNumForName: lump not found: ',0
s_lumpbeyond:   db 'lump data beyond the end of its file',0

section .text

; w_upname(rdi = name) -> rax = 8 upper-case bytes (stops at zero, max 8)
w_upname:
        xor     eax, eax
        xor     ecx, ecx
.l:     movzx   edx, byte [rdi+rcx]
        test    edx, edx
        jz      .d
        cmp     edx, 'a'
        jb      .s
        cmp     edx, 'z'
        ja      .s
        sub     edx, 32
.s:     push    rcx
        shl     ecx, 3
        shl     rdx, cl
        pop     rcx
        or      rax, rdx
        inc     ecx
        cmp     ecx, 8
        jb      .l
.d:     ret

; W_AddFile(rdi = data, rsi = file name, edx = size)
W_AddFile:
        push    rbx
        push    r12
        push    r13
        push    r14
        push    r15
        mov     r12, rdi
        mov     r13, rsi
        mov     r14d, edx
        mov     rdi, r13
        call    plat_ends_wad
        test    eax, eax
        jnz     .wad
        ; single lump: name = file name up to the first dot, upper case, 8 letters
        sub     rsp, 16
        mov     qword [rsp], 0
        mov     qword [rsp+8], 0
        xor     ecx, ecx
.n:     mov     al, [r13+rcx]
        test    al, al
        jz      .ne
        cmp     al, '.'
        je      .ne
        mov     [rsp+rcx], al
        inc     ecx
        cmp     ecx, 8
        jb      .n
.ne:    mov     rdi, rsp
        call    w_upname
        add     rsp, 16
        mov     ecx, [numlumps]
        cmp     ecx, MAXLUMPS
        jae     .toomany
        shl     ecx, 4
        mov     [lumpinfo + rcx], rax
        mov     [lumpinfo + rcx + 8], r12d
        mov     [lumpinfo + rcx + 12], r14d
        inc     dword [numlumps]
        jmp     .done
.wad:   mov     eax, [r12]
        cmp     eax, 'IWAD'
        je      .hdr
        cmp     eax, 'PWAD'
        jne     .bad
        cmp     dword [r12+4], 4046
        jg      .pwadmany
.hdr:   mov     ebx, [r12+4]            ; number of lumps
        mov     eax, [r12+8]            ; directory offset
        lea     r15, [r12 + rax]
.e:     test    ebx, ebx
        jle     .done
        mov     ecx, [numlumps]
        cmp     ecx, MAXLUMPS
        jae     .toomany
        lea     rdi, [r15+8]
        sub     rsp, 16
        mov     rax, [rdi]
        mov     [rsp], rax
        mov     byte [rsp+8], 0
        mov     rdi, rsp
        call    w_upname
        add     rsp, 16
        mov     ecx, [numlumps]
        shl     ecx, 4
        mov     [lumpinfo + rcx], rax
        mov     eax, [r15]
        add     rax, r12
        mov     [lumpinfo + rcx + 8], eax
        mov     eax, [r15+4]
        mov     [lumpinfo + rcx + 12], eax
        ; a lump that goes beyond the file: mark with size | 0x80000000 is not done;
        ; its data pointer stays (using it is undefined here)
        inc     dword [numlumps]
        add     r15, 16
        dec     ebx
        jmp     .e
.done:  pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret
.bad:   mov     rdi, s_badwad
        call    I_Error
.toomany:
        mov     rdi, s_toomany
        call    I_Error
.pwadmany:
        mov     rdi, s_pwadlumps
        call    I_Error

; W_CheckNumForName(rdi = name) -> eax lump or -1 (last one wins)
W_CheckNumForName:
        call    w_upname
        mov     ecx, [numlumps]
.l:     dec     ecx
        js      .no
        mov     rdx, rcx
        shl     rdx, 4
        cmp     [lumpinfo + rdx], rax
        jne     .l
        mov     eax, ecx
        ret
.no:    mov     eax, -1
        ret

; W_GetNumForName(rdi = name) -> eax lump; fatal error if missing
W_GetNumForName:
        push    rdi
        call    W_CheckNumForName
        pop     rdi
        cmp     eax, -1
        je      .miss
        ret
.miss:  push    rdi
        mov     rdi, s_errpfx
        call    I_Print
        mov     rdi, s_nolump
        call    I_Print
        pop     rsi
        sub     rsp, 16
        mov     rax, [rsi]
        mov     [rsp], rax
        mov     byte [rsp+8], 0
        mov     rdi, rsp
        call    I_Print
        mov     rdi, s_nl
        call    I_Print
        jmp     I_Quit

; W_LumpLength(edi = lump) -> eax
W_LumpLength:
        mov     eax, edi
        shl     eax, 4
        mov     eax, [lumpinfo + rax + 12]
        ret

; W_CacheLumpNum(edi = lump [, esi = tag ignored]) -> rax
W_CacheLumpNum:
        mov     eax, edi
        shl     eax, 4
        mov     eax, [lumpinfo + rax + 8]
        ret

; W_CacheLumpName(rdi = name) -> rax
W_CacheLumpName:
        call    W_GetNumForName
        mov     edi, eax
        jmp     W_CacheLumpNum

; W_ReadLump(edi = lump, rsi = dest)
W_ReadLump:
        mov     eax, edi
        shl     eax, 4
        mov     ecx, [lumpinfo + rax + 12]
        mov     eax, [lumpinfo + rax + 8]
        mov     rdi, rsi
        mov     rsi, rax
        rep     movsb
        ret
