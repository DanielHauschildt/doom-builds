; ===========================================================================
; zone.asm - memory allocation (simplified zone)
;   Static blocks (tag < PU_LEVEL or >= PU_PURGELEVEL) grow up from HEAP_BASE.
;   Level blocks (PU_LEVEL .. PU_PURGELEVEL-1) grow down from HEAP_END and are
;   all released by Z_FreeTags(PU_LEVEL, PU_PURGELEVEL-1).
;   Freed blocks up to 1024 bytes are reused through per-size free lists.
;   Memory is always returned zeroed.
; Block header (16 bytes before the returned pointer):
;   +0 size class (bytes incl. header), +4 tag, +8 user ptr, +12 magic
; ===========================================================================
ZMAGIC equ 0x1d4a11
ZCLASSES equ 65                 ; 16-byte classes up to 1024 bytes

section .text
bits 32

FUNC Z_Init
    mov dword [z_static_ptr], HEAP_BASE
    mov dword [z_level_ptr], HEAP_END
    ret

; Z_Malloc(size, tag, user)
FUNC Z_Malloc
    PROLOGUE
    mov eax, [ebp+8]
    add eax, 16+15
    and eax, ~15                ; total size
    mov ebx, eax
    mov ecx, [ebp+12]
    call z_is_level             ; edx = 1 if level
    mov esi, edx
    ; free list?
    cmp ebx, ZCLASSES*16
    ja .bump
    mov ecx, ebx
    shr ecx, 4
    lea edi, [z_free_static + ecx*4]
    test esi, esi
    jz .fl
    lea edi, [z_free_level + ecx*4]
.fl:
    mov eax, [edi]
    test eax, eax
    jz .bump
    mov ecx, [eax+8]            ; next free stored in user field
    mov [edi], ecx
    jmp .got
.bump:
    test esi, esi
    jnz .lvl
    mov eax, [z_static_ptr]
    lea ecx, [eax+ebx]
    cmp ecx, [z_level_ptr]
    ja .oom
    mov [z_static_ptr], ecx
    jmp .got
.lvl:
    mov eax, [z_level_ptr]
    sub eax, ebx
    cmp eax, [z_static_ptr]
    jb .oom
    mov [z_level_ptr], eax
.got:
    ; header + clear
    mov edi, eax
    mov [edi], ebx
    mov ecx, [ebp+12]
    mov [edi+4], ecx
    mov ecx, [ebp+16]
    mov [edi+8], ecx
    mov dword [edi+12], ZMAGIC
    lea edx, [edi+16]
    push edx
    mov edi, edx
    mov ecx, ebx
    sub ecx, 16
    shr ecx, 2
    xor eax, eax
    rep stosd
    pop eax
    mov ecx, [ebp+16]
    test ecx, ecx
    jz .done
    mov [ecx], eax
.done:
    EPILOGUE
.oom:
    push dword [ebp+8]
    push msg_zoom
    call I_Error

; edx = 1 if tag ecx is a level tag
z_is_level:
    xor edx, edx
    cmp ecx, PU_LEVEL
    jl .n
    cmp ecx, PU_PURGELEVEL
    jge .n
    inc edx
.n: ret

; Z_Free(ptr)
FUNC Z_Free
    mov eax, [esp+4]
    test eax, eax
    jz .r
    sub eax, 16
    cmp dword [eax+12], ZMAGIC
    jne .bad
    mov dword [eax+12], 0
    ; clear user's pointer like the original
    mov ecx, [eax+8]
    cmp ecx, 0x100
    jb .nu
    mov dword [ecx], 0
.nu:
    mov edx, [eax]
    cmp edx, ZCLASSES*16
    ja .r                       ; big blocks are not reused
    shr edx, 4
    mov ecx, [eax+4]
    push edx
    call z_is_level
    mov ecx, edx
    pop edx
    test ecx, ecx
    jnz .lv
    mov ecx, [z_free_static + edx*4]
    mov [eax+8], ecx
    mov [z_free_static + edx*4], eax
    ret
.lv:
    mov ecx, [z_free_level + edx*4]
    mov [eax+8], ecx
    mov [z_free_level + edx*4], eax
.r: ret
.bad:
    push msg_zfree
    call I_Error

; Z_FreeTags(lowtag, hightag) - only level tags are really released
FUNC Z_FreeTags
    mov eax, [esp+4]
    cmp eax, PU_LEVEL
    jg .r
    mov eax, [esp+8]
    cmp eax, PU_LEVSPEC
    jl .r
    mov dword [z_level_ptr], HEAP_END
    push edi
    mov edi, z_free_level
    mov ecx, ZCLASSES+1
    xor eax, eax
    rep stosd
    pop edi
.r: ret

; Z_ChangeTag(ptr, tag) - only records the tag
FUNC Z_ChangeTag
    mov eax, [esp+4]
    mov ecx, [esp+8]
    mov [eax-16+4], ecx
    ret

FUNC Z_CheckHeap
    ret

; Z_FreeMemory() - bytes still free
FUNC Z_FreeMemory
    mov eax, [z_level_ptr]
    sub eax, [z_static_ptr]
    ret

section .data
msg_zoom:  db "Z_Malloc: failed on allocation of %d bytes", 0
msg_zfree: db "Z_Free: freed a pointer without ZONEID", 0

section .bss
alignb 4
z_static_ptr:  resd 1
z_level_ptr:   resd 1
z_free_static: resd ZCLASSES+1
z_free_level:  resd ZCLASSES+1
