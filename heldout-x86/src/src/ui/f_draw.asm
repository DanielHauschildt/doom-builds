; ===========================================================================
; f_draw.asm - finale drawing (10 §6.1 - §6.3). Included by f_finale.asm
; ===========================================================================

section .text

; F_TextWrite() - flat tiles, then the text so far (10 §6.1)
FUNC F_TextWrite
    PROLOGUE
    ccall W_CacheLumpName, dword [ff_finaleflat], PU_CACHE
    mov esi, eax
    mov edi, [screens]
    xor ebx, ebx                        ; y
.row:
    mov edx, ebx
    and edx, 63
    shl edx, 6
    add edx, esi
    mov ecx, 5
.tile:
    push esi
    push ecx
    mov esi, edx
    mov ecx, 16
    rep movsd
    pop ecx
    pop esi
    dec ecx
    jnz .tile
    inc ebx
    cmp ebx, SCREENHEIGHT
    jb .row
    ; text
    mov ecx, [finalecount]
    sub ecx, 10
    jge .c1
    xor ecx, ecx
.c1:
    mov eax, ecx
    cdq
    mov ecx, TEXTSPEED
    idiv ecx
    mov edi, eax                        ; count
    mov esi, [ff_finaletext]
    mov ebx, 10                         ; cx
    push dword 10                       ; cy at [esp]
.ch:
    test edi, edi
    jz .done
    dec edi
    movzx eax, byte [esi]
    test eax, eax
    jz .done
    inc esi
    cmp eax, 10
    jne .nl
    mov ebx, 10
    add dword [esp], 11
    jmp .ch
.nl:
    ccall toupper, eax
    sub eax, '!'
    jb .sp
    cmp eax, 63
    jae .sp
    mov eax, [hu_font + eax*4]
    movzx edx, word [eax+patch_t.width]
    add edx, ebx
    cmp edx, SCREENWIDTH
    jg .done
    push edx
    mov ecx, [esp+4]
    ccall V_DrawPatch, ebx, ecx, 0, eax
    pop ebx
    jmp .ch
.sp:
    add ebx, 4
    jmp .ch
.done:
    add esp, 4
    EPILOGUE

; F_CastPrint(text) - centered at y 180
FUNC F_CastPrint
    PROLOGUE
    mov esi, [ebp+8]
    ccall M_StringWidth, esi
    shr eax, 1
    mov ebx, 160
    sub ebx, eax
.ch:
    movzx eax, byte [esi]
    test eax, eax
    jz .done
    inc esi
    ccall toupper, eax
    sub eax, '!'
    jb .sp
    cmp eax, 63
    jae .sp
    mov eax, [hu_font + eax*4]
    movzx edx, word [eax+patch_t.width]
    push edx
    ccall V_DrawPatch, ebx, 180, 0, eax
    pop edx
    add ebx, edx
    jmp .ch
.sp:
    add ebx, 4
    jmp .ch
.done:
    EPILOGUE

; ff_findsprite(sprite, frame) -> eax = lump number, edx = 1 if mirrored
; (view for angle 0 or all directions; last matching lump counts)
ff_findsprite:
    PROLOGUE 8
    mov dword [ebp-4], -1
    mov dword [ebp-8], 0
    ccall W_CheckNumForName, ff_s_sstart
    mov ebx, eax
    ccall W_CheckNumForName, ff_s_send
    mov edi, eax
    mov eax, [ebp+8]
    mov eax, [sprnames + eax*4]
    mov eax, [eax]                      ; 4 chars of the sprite name
    mov ecx, [ebp+12]
    and ecx, FF_FRAMEMASK
    add ecx, 'A'
.l: inc ebx
    cmp ebx, edi
    jge .d
    mov esi, ebx
    shl esi, 4
    add esi, [lumpinfo]
    cmp [esi], eax
    jne .l
    cmp [esi+4], cl
    jne .m
    cmp byte [esi+5], '0'
    je .nf
    cmp byte [esi+5], '1'
    jne .m
.nf:
    mov [ebp-4], ebx
    mov dword [ebp-8], 0
    jmp .l
.m: cmp [esi+6], cl
    jne .l
    cmp byte [esi+7], '0'
    je .f
    cmp byte [esi+7], '1'
    jne .l
.f: mov [ebp-4], ebx
    mov dword [ebp-8], 1
    jmp .l
.d: mov eax, [ebp-4]
    mov edx, [ebp-8]
    EPILOGUE

; F_CastDrawer() - 10 §6.3 drawing
FUNC F_CastDrawer
    PROLOGUE
    ccall W_CacheLumpName, name_BGCASTCALL, PU_CACHE
    ccall V_DrawPatch, 0, 0, 0, eax
    mov eax, [ff_castnum]
    ccall F_CastPrint, dword [ff_castorder + eax*8]
    mov esi, [ff_caststate]
    ccall ff_findsprite, dword [esi+state_t.sprite], dword [esi+state_t.frame]
    cmp eax, -1
    je .d
    mov ebx, edx
    ccall W_CacheLumpNum, eax, PU_CACHE
    test ebx, ebx
    jnz .flip
    ccall V_DrawPatch, 160, 170, 0, eax
    jmp .d
.flip:
    ccall V_DrawPatchFlipped, 160, 170, 0, eax
.d: EPILOGUE

; F_DrawPatchCol(x, patch, col) - one column from row 0, offsets ignored
FUNC F_DrawPatchCol
    PROLOGUE
    mov esi, [ebp+12]
    mov eax, [ebp+16]
    mov eax, [esi + patch_t.columnofs + eax*4]
    add esi, eax
    mov ebx, [screens]
    add ebx, [ebp+8]
.post:
    movzx eax, byte [esi]
    cmp eax, 0xff
    je .d
    imul edi, eax, SCREENWIDTH
    add edi, ebx
    movzx ecx, byte [esi+1]
    lea edx, [esi+3]
.px: test ecx, ecx
    jz .np
    mov al, [edx]
    mov [edi], al
    inc edx
    add edi, SCREENWIDTH
    dec ecx
    jmp .px
.np:
    movzx eax, byte [esi+1]
    lea esi, [esi + eax + 4]
    jmp .post
.d: EPILOGUE

; F_BunnyScroll() - episode 3 end (10 §6.2)
FUNC F_BunnyScroll
    PROLOGUE 8
    ccall W_CacheLumpName, ff_s_pfub2, PU_CACHE
    mov [ebp-4], eax
    ccall W_CacheLumpName, ff_s_pfub1, PU_CACHE
    mov [ebp-8], eax
    mov eax, [finalecount]
    sub eax, 230
    cdq
    mov ecx, 2
    idiv ecx
    mov esi, 320
    sub esi, eax                        ; scrolled
    cmp esi, 320
    jle .s1
    mov esi, 320
.s1: test esi, esi
    jge .s2
    xor esi, esi
.s2:
    xor ebx, ebx
.col:
    lea eax, [ebx+esi]
    cmp eax, 320
    jge .p2
    ccall F_DrawPatchCol, ebx, dword [ebp-4], eax
    jmp .nx
.p2:
    sub eax, 320
    ccall F_DrawPatchCol, ebx, dword [ebp-8], eax
.nx:
    inc ebx
    cmp ebx, SCREENWIDTH
    jb .col
    mov eax, [finalecount]
    cmp eax, 1130
    jl .d
    cmp eax, 1180
    jge .stage
    ccall W_CacheLumpName, ff_s_end0, PU_CACHE
    ccall V_DrawPatch, 108, 68, 0, eax
    mov dword [ff_laststage], 0
    jmp .d
.stage:
    sub eax, 1180
    cdq
    mov ecx, 5
    idiv ecx
    cmp eax, 6
    jle .s3
    mov eax, 6
.s3:
    mov ebx, eax
    cmp eax, [ff_laststage]
    jle .s4
    ccall S_StartSound, 0, sfx_pistol
    mov [ff_laststage], ebx
.s4:
    ccall M_Sprintf, ff_namebuf, ff_s_endfmt, ebx
    ccall W_CacheLumpName, ff_namebuf, PU_CACHE
    ccall V_DrawPatch, 108, 68, 0, eax
.d: EPILOGUE

; F_Drawer() - 10 §6
FUNC F_Drawer
    cmp dword [finalestage], 2
    jne .n2
    jmp F_CastDrawer
.n2:
    cmp dword [finalestage], 0
    jne .pic
    jmp F_TextWrite
.pic:
    mov eax, [gameepisode]
    cmp eax, 3
    jne .n3
    jmp F_BunnyScroll
.n3:
    mov edx, ff_s_victory2
    cmp eax, 2
    je .draw
    mov edx, ff_s_endpic
    cmp eax, 4
    je .draw
    cmp eax, 1
    jne .d
    mov edx, ff_s_credit
    cmp dword [gameversion], exe_ultimate
    jge .draw
    mov edx, ff_s_help2
.draw:
    ccall W_CacheLumpName, edx, PU_CACHE
    ccall V_DrawPatch, 0, 0, 0, eax
.d: ret

section .text
