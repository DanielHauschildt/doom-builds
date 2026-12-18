; ===========================================================================
; v_video.asm - patch / block drawing into the screen buffers (spec 10 §0.2)
; ===========================================================================

section .data
vv_badpatch:   db "Bad V_DrawPatch", 0
vv_badflip:    db "Bad V_DrawPatchFlipped", 0
vv_badblock:   db "Bad V_DrawBlock", 0
vv_badget:     db "Bad V_GetBlock", 0
vv_badcopy:    db "Bad V_CopyRect", 0

section .text

; V_Init() - screens are static buffers of core; nothing to allocate
FUNC V_Init
    ret

; V_MarkRect(x, y, w, h) - dirty box is not needed (whole screen is copied)
FUNC V_MarkRect
    ret

; vv_drawcolumns: internal. esi = patch, edi = dest top (column 0),
; ebx = column step (+1 normal, -1 flipped: start index adjusted by caller)
; ecx = first column index, edx = number of columns
vv_drawcols:
    push ebp
.col:
    test edx, edx
    jz .done
    push edx
    push edi
    mov eax, [esi + 8 + ecx*4]          ; columnofs[col]
    add eax, esi                        ; column_t*
.post:
    movzx edx, byte [eax]               ; topdelta
    cmp edx, 0xff
    je .endcol
    imul edx, edx, SCREENWIDTH
    lea ebp, [edi + edx]                ; dest
    movzx edx, byte [eax+1]             ; length
    push eax
    add eax, 3
.pix:
    test edx, edx
    jz .endpost
    push ecx
    mov cl, [eax]
    mov [ebp], cl
    pop ecx
    inc eax
    add ebp, SCREENWIDTH
    dec edx
    jmp .pix
.endpost:
    pop eax
    movzx edx, byte [eax+1]
    lea eax, [eax + edx + 4]
    jmp .post
.endcol:
    pop edi
    pop edx
    inc edi
    add ecx, ebx
    dec edx
    jmp .col
.done:
    pop ebp
    ret

; vv_check: internal: eax = x, edx = y (already offset), esi = patch,
; ecx = scrn. Returns CF set if out of range.
vv_check:
    test eax, eax
    js .bad
    test edx, edx
    js .bad
    push eax
    movzx eax, word [esi + patch_t.width]
    add eax, [esp]
    cmp eax, SCREENWIDTH
    pop eax
    jg .bad
    push edx
    movzx edx, word [esi + patch_t.height]
    add edx, [esp]
    cmp edx, SCREENHEIGHT
    pop edx
    jg .bad
    cmp ecx, 4
    ja .bad
    clc
    ret
.bad:
    stc
    ret

; V_DrawPatch(x, y, scrn, patch_t*) - 10 §0.2: drawn at x-leftoffset,
; y-topoffset; any part outside the screen is a fatal error
FUNC V_DrawPatch
FUNC V_DrawPatchDirect
    PROLOGUE
    mov esi, [ebp+20]
    mov eax, [ebp+8]
    movsx ecx, word [esi + patch_t.leftoffset]
    sub eax, ecx
    mov edx, [ebp+12]
    movsx ecx, word [esi + patch_t.topoffset]
    sub edx, ecx
    mov ecx, [ebp+16]
    call vv_check
    jnc .ok
    ccall I_Error, vv_badpatch
.ok:
    imul edx, edx, SCREENWIDTH
    add edx, eax
    mov edi, [screens + ecx*4]
    add edi, edx
    mov ebx, 1
    xor ecx, ecx
    movzx edx, word [esi + patch_t.width]
    call vv_drawcols
    EPILOGUE

; V_DrawPatchFlipped(x, y, scrn, patch) - mirrored horizontally
FUNC V_DrawPatchFlipped
    PROLOGUE
    mov esi, [ebp+20]
    mov eax, [ebp+8]
    movsx ecx, word [esi + patch_t.leftoffset]
    sub eax, ecx
    mov edx, [ebp+12]
    movsx ecx, word [esi + patch_t.topoffset]
    sub edx, ecx
    mov ecx, [ebp+16]
    call vv_check
    jnc .ok
    ccall I_Error, vv_badflip
.ok:
    imul edx, edx, SCREENWIDTH
    add edx, eax
    mov edi, [screens + ecx*4]
    add edi, edx
    mov ebx, -1
    movzx edx, word [esi + patch_t.width]
    lea ecx, [edx-1]
    call vv_drawcols
    EPILOGUE

; vv_rectcheck: eax=x edx=y ecx=w ebx=h, CF on error
vv_rectcheck:
    test eax, eax
    js .bad
    test edx, edx
    js .bad
    push eax
    add eax, ecx
    cmp eax, SCREENWIDTH
    pop eax
    jg .bad
    push edx
    add edx, ebx
    cmp edx, SCREENHEIGHT
    pop edx
    jg .bad
    clc
    ret
.bad:
    stc
    ret

; V_DrawBlock(x, y, scrn, width, height, src) - copy a linear block in
FUNC V_DrawBlock
    PROLOGUE
    mov eax, [ebp+8]
    mov edx, [ebp+12]
    mov ecx, [ebp+20]
    mov ebx, [ebp+24]
    call vv_rectcheck
    jc .bad
    cmp dword [ebp+16], 4
    jbe .ok
.bad:
    ccall I_Error, vv_badblock
.ok:
    mov edi, [ebp+16]
    mov edi, [screens + edi*4]
    imul edx, edx, SCREENWIDTH
    add edi, edx
    add edi, [ebp+8]
    mov esi, [ebp+28]
.row:
    test ebx, ebx
    jz .done
    push edi
    mov ecx, [ebp+20]
    rep movsb
    pop edi
    add edi, SCREENWIDTH
    dec ebx
    jmp .row
.done:
    EPILOGUE

; V_GetBlock(x, y, scrn, width, height, dest) - copy a block out
FUNC V_GetBlock
    PROLOGUE
    mov eax, [ebp+8]
    mov edx, [ebp+12]
    mov ecx, [ebp+20]
    mov ebx, [ebp+24]
    call vv_rectcheck
    jc .bad
    cmp dword [ebp+16], 4
    jbe .ok
.bad:
    ccall I_Error, vv_badget
.ok:
    mov esi, [ebp+16]
    mov esi, [screens + esi*4]
    imul edx, edx, SCREENWIDTH
    add esi, edx
    add esi, [ebp+8]
    mov edi, [ebp+28]
.row:
    test ebx, ebx
    jz .done
    push esi
    mov ecx, [ebp+20]
    rep movsb
    pop esi
    add esi, SCREENWIDTH
    dec ebx
    jmp .row
.done:
    EPILOGUE

; V_CopyRect(srcx, srcy, srcscrn, width, height, destx, desty, destscrn)
FUNC V_CopyRect
    PROLOGUE
    mov eax, [ebp+8]
    mov edx, [ebp+12]
    mov ecx, [ebp+20]
    mov ebx, [ebp+24]
    call vv_rectcheck
    jc .bad
    mov eax, [ebp+28]
    mov edx, [ebp+32]
    call vv_rectcheck
    jc .bad
    cmp dword [ebp+16], 4
    ja .bad
    cmp dword [ebp+36], 4
    jbe .ok
.bad:
    ccall I_Error, vv_badcopy
.ok:
    mov esi, [ebp+16]
    mov esi, [screens + esi*4]
    mov eax, [ebp+12]
    imul eax, eax, SCREENWIDTH
    add esi, eax
    add esi, [ebp+8]
    mov edi, [ebp+36]
    mov edi, [screens + edi*4]
    mov eax, [ebp+32]
    imul eax, eax, SCREENWIDTH
    add edi, eax
    add edi, [ebp+28]
.row:
    test ebx, ebx
    jz .done
    push esi
    push edi
    mov ecx, [ebp+20]
    rep movsb
    pop edi
    pop esi
    add esi, SCREENWIDTH
    add edi, SCREENWIDTH
    dec ebx
    jmp .row
.done:
    EPILOGUE

section .text
