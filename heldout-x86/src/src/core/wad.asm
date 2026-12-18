; ===========================================================================
; wad.asm - the IWAD is in memory at WAD_BASE (loaded by the boot loader).
;   lumpinfo[] entries: name[8], position (absolute address), size.
; ===========================================================================
section .text
bits 32

; W_Init() - reads the directory of the in-memory IWAD
FUNC W_Init
    PROLOGUE
    mov esi, WAD_BASE
    mov eax, [esi]
    cmp eax, 'IWAD'
    je .ok
    cmp eax, 'PWAD'
    je .ok
    push msg_wadbad
    call I_Error
.ok:
    mov ecx, [esi+4]
    mov [numlumps], ecx
    shl ecx, 4
    ccall Z_Malloc, ecx, PU_STATIC, 0
    mov [lumpinfo], eax
    mov edi, eax
    mov esi, [WAD_BASE+8]
    add esi, WAD_BASE
    mov ecx, [numlumps]
.l: mov eax, [esi+8]
    mov [edi+lumpinfo_t.name], eax
    mov eax, [esi+12]
    mov [edi+lumpinfo_t.name+4], eax
    mov eax, [esi]
    add eax, WAD_BASE
    mov [edi+lumpinfo_t.position], eax
    mov eax, [esi+4]
    mov [edi+lumpinfo_t.size], eax
    add esi, 16
    add edi, 16
    dec ecx
    jnz .l
    ccall I_Printf, msg_wadok, dword [numlumps]
    EPILOGUE

; W_CheckNumForName(name) - last lump with the name (case-insensitive,
; at most 8 chars, zero ends), or -1
FUNC W_CheckNumForName
    PROLOGUE 8
    ; build uppercase 8-byte key
    mov esi, [ebp+8]
    xor ecx, ecx
    mov dword [ebp-8], 0
    mov dword [ebp-4], 0
.k: cmp ecx, 8
    je .kd
    mov al, [esi+ecx]
    test al, al
    jz .kd
    cmp al, 'a'
    jb .u
    cmp al, 'z'
    ja .u
    sub al, 32
.u: mov [ebp-8+ecx], al
    inc ecx
    jmp .k
.kd:
    mov ebx, [ebp-8]
    mov edx, [ebp-4]
    mov ecx, [numlumps]
    mov edi, [lumpinfo]
.s: dec ecx
    js .nf
    mov esi, ecx
    shl esi, 4
    ; compare with uppercased lump name
    mov eax, [edi+esi]
    call .upc
    cmp eax, ebx
    jne .s
    mov eax, [edi+esi+4]
    call .upc
    cmp eax, edx
    jne .s
    mov eax, ecx
    EPILOGUE
.nf:
    mov eax, -1
    EPILOGUE
; uppercase 4 bytes in eax
.upc:
    push ecx
    mov ecx, 4
.ul: cmp al, 'a'
    jb .un
    cmp al, 'z'
    ja .un
    sub al, 32
.un: ror eax, 8
    dec ecx
    jnz .ul
    pop ecx
    ret

; W_GetNumForName(name) - fatal error if missing
FUNC W_GetNumForName
    push dword [esp+4]
    call W_CheckNumForName
    add esp, 4
    cmp eax, -1
    je .err
    ret
.err:
    push dword [esp+4]
    push msg_wadnf
    call I_Error

; W_LumpLength(lump)
FUNC W_LumpLength
    mov eax, [esp+4]
    shl eax, 4
    add eax, [lumpinfo]
    mov eax, [eax+lumpinfo_t.size]
    ret

; W_CacheLumpNum(lump, tag) - pointer to the lump data (in memory)
FUNC W_CacheLumpNum
    mov eax, [esp+4]
    cmp eax, [numlumps]
    jae .err
    shl eax, 4
    add eax, [lumpinfo]
    mov eax, [eax+lumpinfo_t.position]
    ret
.err:
    push eax
    push msg_wadrange
    call I_Error

; W_CacheLumpName(name, tag)
FUNC W_CacheLumpName
    push dword [esp+4]
    call W_GetNumForName
    add esp, 4
    shl eax, 4
    add eax, [lumpinfo]
    mov eax, [eax+lumpinfo_t.position]
    ret

; W_ReadLump(lump, dest)
FUNC W_ReadLump
    mov eax, [esp+4]
    shl eax, 4
    add eax, [lumpinfo]
    push dword [eax+lumpinfo_t.size]
    push dword [eax+lumpinfo_t.position]
    push dword [esp+16]
    call memcpy
    add esp, 12
    ret

section .data
msg_wadbad:   db "W_Init: IWAD not found in memory", 0
msg_wadok:    db "W_Init: %d lumps", 10, 0
msg_wadnf:    db "W_GetNumForName: %s not found!", 0
msg_wadrange: db "W_CacheLumpNum: %d >= numlumps", 0
section .bss
alignb 4
GLOBAL_DATA numlumps
    resd 1
GLOBAL_DATA lumpinfo
    resd 1
