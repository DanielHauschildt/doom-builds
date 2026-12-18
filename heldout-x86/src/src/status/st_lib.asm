; ===========================================================================
; st_lib.asm - status bar widgets (st_lib.c): numbers, percents, multi icons,
; binary icons. Spec 10 §1.2, §1.3. FG = screens[0], BG = screens[4]
; (holds the empty bar in its rows 0..31).
; ===========================================================================

%define ST_Y   168
%define ST_FG  0
%define ST_BG  4

struc st_number_t
  .x      resd 1
  .y      resd 1
  .width  resd 1        ; max digits
  .oldnum resd 1
  .num    resd 1        ; int*
  .on     resd 1        ; int*
  .p      resd 1        ; patch_t** (10 digits)
  .data   resd 1
endstruc

struc st_percent_t
  .n      resb st_number_t_size
  .p      resd 1        ; patch_t* (percent sign)
endstruc

struc st_multicon_t
  .x       resd 1
  .y       resd 1
  .oldinum resd 1
  .inum    resd 1       ; int*
  .on      resd 1       ; int*
  .p       resd 1       ; patch_t**
  .data    resd 1
endstruc

struc st_binicon_t
  .x      resd 1
  .y      resd 1
  .oldval resd 1
  .val    resd 1        ; int*
  .on     resd 1        ; int*
  .p      resd 1        ; patch_t*
  .data   resd 1
endstruc

section .text

; STlib_init: sttminus is optional (spec 10 §1.3)
FUNC STlib_init
    ccall W_CheckNumForName, stl_s_minus
    test eax, eax
    js .none
    ccall W_CacheLumpNum, eax, PU_STATIC
    mov [sttminus], eax
    ret
.none:
    mov dword [sttminus], 0
    ret

; STlib_initNum(st_number_t* n, x, y, patch_t** pl, int* num, int* on, width)
FUNC STlib_initNum
    mov ecx, [esp+4]
    mov eax, [esp+8]
    mov [ecx+st_number_t.x], eax
    mov eax, [esp+12]
    mov [ecx+st_number_t.y], eax
    mov eax, [esp+16]
    mov [ecx+st_number_t.p], eax
    mov eax, [esp+20]
    mov [ecx+st_number_t.num], eax
    mov eax, [esp+24]
    mov [ecx+st_number_t.on], eax
    mov eax, [esp+28]
    mov [ecx+st_number_t.width], eax
    mov dword [ecx+st_number_t.oldnum], 0
    ret

; STlib_drawNum(st_number_t* n, refresh) - spec 10 §1.3
FUNC STlib_drawNum
    PROLOGUE 16
    mov esi, [ebp+8]
    mov eax, [esi+st_number_t.p]
    mov eax, [eax]                  ; p[0]
    movzx ecx, word [eax+patch_t.width]
    mov [ebp-4], ecx                ; w
    movzx ecx, word [eax+patch_t.height]
    mov [ebp-8], ecx                ; h
    mov eax, [esi+st_number_t.num]
    mov ebx, [eax]                  ; num
    mov [esi+st_number_t.oldnum], ebx
    mov edi, [esi+st_number_t.width] ; numdigits
    xor eax, eax
    test ebx, ebx
    setl al
    mov [ebp-12], eax               ; neg
    test eax, eax
    jz .notneg
    cmp edi, 2
    jne .n3
    cmp ebx, -9
    jge .negd
    mov ebx, -9
    jmp .negd
.n3:
    cmp edi, 3
    jne .negd
    cmp ebx, -99
    jge .negd
    mov ebx, -99
.negd:
    neg ebx
.notneg:
    ; restore the field from the empty bar
    mov eax, edi
    imul eax, [ebp-4]               ; w*numdigits
    mov ecx, [esi+st_number_t.x]
    sub ecx, eax                    ; x
    mov edx, [esi+st_number_t.y]
    push ST_FG
    push edx
    push ecx
    push dword [ebp-8]
    push eax
    push ST_BG
    sub edx, ST_Y
    push edx
    push ecx
    call V_CopyRect
    add esp, 32
    cmp ebx, 1994
    je .done
    mov eax, [esi+st_number_t.x]
    mov [ebp-16], eax               ; x
    test ebx, ebx
    jnz .digits
    sub eax, [ebp-4]
    mov edx, [esi+st_number_t.p]
    ccall V_DrawPatch, eax, [esi+st_number_t.y], ST_FG, dword [edx]
    jmp .minus
.digits:
    test ebx, ebx
    jz .minus
    test edi, edi
    jz .minus
    dec edi
    mov eax, [ebp-4]
    sub [ebp-16], eax
    mov eax, ebx
    cdq
    mov ecx, 10
    idiv ecx
    mov ebx, eax
    mov eax, [esi+st_number_t.p]
    ccall V_DrawPatch, dword [ebp-16], [esi+st_number_t.y], ST_FG, dword [eax+edx*4]
    jmp .digits
.minus:
    cmp dword [ebp-12], 0
    je .done
    mov eax, [sttminus]
    test eax, eax
    jz .done
    mov ecx, [ebp-16]
    sub ecx, 8
    ccall V_DrawPatch, ecx, [esi+st_number_t.y], ST_FG, eax
.done:
    EPILOGUE

; STlib_updateNum(n, refresh)
FUNC STlib_updateNum
    mov ecx, [esp+4]
    mov eax, [ecx+st_number_t.on]
    cmp dword [eax], 0
    je .r
    push dword [esp+8]
    push ecx
    call STlib_drawNum
    add esp, 8
.r: ret

; STlib_initPercent(st_percent_t* p, x, y, patch_t** pl, int* num, int* on, patch_t* percent)
FUNC STlib_initPercent
    mov ecx, [esp+4]
    mov eax, [esp+28]
    mov [ecx+st_percent_t.p], eax
    push 3
    push dword [esp+28]
    push dword [esp+28]
    push dword [esp+28]
    push dword [esp+28]
    push dword [esp+28]
    push ecx
    call STlib_initNum
    add esp, 28
    ret

; STlib_updatePercent(per, refresh)
FUNC STlib_updatePercent
    push esi
    mov esi, [esp+8]
    cmp dword [esp+12], 0
    je .num
    mov eax, [esi+st_number_t.on]
    cmp dword [eax], 0
    je .num
    ccall V_DrawPatch, [esi+st_number_t.x], [esi+st_number_t.y], ST_FG, dword [esi+st_percent_t.p]
.num:
    ccall STlib_updateNum, esi, dword [esp+12]
    pop esi
    ret

; STlib_initMultIcon(st_multicon_t* i, x, y, patch_t** il, int* inum, int* on)
FUNC STlib_initMultIcon
    mov ecx, [esp+4]
    mov eax, [esp+8]
    mov [ecx+st_multicon_t.x], eax
    mov eax, [esp+12]
    mov [ecx+st_multicon_t.y], eax
    mov eax, [esp+16]
    mov [ecx+st_multicon_t.p], eax
    mov eax, [esp+20]
    mov [ecx+st_multicon_t.inum], eax
    mov eax, [esp+24]
    mov [ecx+st_multicon_t.on], eax
    mov dword [ecx+st_multicon_t.oldinum], -1
    ret

; restore the field of patch eax drawn at (x=ecx, y=edx) from the empty bar
stl_restore:
    push ST_FG
    movsx ebx, word [eax+patch_t.topoffset]
    sub edx, ebx
    push edx
    movsx ebx, word [eax+patch_t.leftoffset]
    sub ecx, ebx
    push ecx
    movzx ebx, word [eax+patch_t.height]
    push ebx
    movzx ebx, word [eax+patch_t.width]
    push ebx
    push ST_BG
    sub edx, ST_Y
    push edx
    push ecx
    call V_CopyRect
    add esp, 32
    ret

; STlib_updateMultIcon(mi, refresh)
FUNC STlib_updateMultIcon
    PROLOGUE 0
    mov esi, [ebp+8]
    mov eax, [esi+st_multicon_t.on]
    cmp dword [eax], 0
    je .r
    mov eax, [esi+st_multicon_t.inum]
    mov edi, [eax]                  ; *inum
    cmp edi, -1
    je .r
    cmp dword [ebp+12], 0
    jne .go
    cmp edi, [esi+st_multicon_t.oldinum]
    je .r
.go:
    mov eax, [esi+st_multicon_t.oldinum]
    cmp eax, -1
    je .draw
    mov edx, [esi+st_multicon_t.p]
    mov eax, [edx+eax*4]
    mov ecx, [esi+st_multicon_t.x]
    mov edx, [esi+st_multicon_t.y]
    call stl_restore
.draw:
    mov edx, [esi+st_multicon_t.p]
    ccall V_DrawPatch, [esi+st_multicon_t.x], [esi+st_multicon_t.y], ST_FG, dword [edx+edi*4]
    mov [esi+st_multicon_t.oldinum], edi
.r:
    EPILOGUE

; STlib_initBinIcon(st_binicon_t* b, x, y, patch_t* i, int* val, int* on)
FUNC STlib_initBinIcon
    mov ecx, [esp+4]
    mov eax, [esp+8]
    mov [ecx+st_binicon_t.x], eax
    mov eax, [esp+12]
    mov [ecx+st_binicon_t.y], eax
    mov eax, [esp+16]
    mov [ecx+st_binicon_t.p], eax
    mov eax, [esp+20]
    mov [ecx+st_binicon_t.val], eax
    mov eax, [esp+24]
    mov [ecx+st_binicon_t.on], eax
    mov dword [ecx+st_binicon_t.oldval], 0
    ret

; STlib_updateBinIcon(bi, refresh)
FUNC STlib_updateBinIcon
    PROLOGUE 0
    mov esi, [ebp+8]
    mov eax, [esi+st_binicon_t.on]
    cmp dword [eax], 0
    je .r
    mov eax, [esi+st_binicon_t.val]
    mov edi, [eax]
    cmp dword [ebp+12], 0
    jne .go
    cmp edi, [esi+st_binicon_t.oldval]
    je .r
.go:
    test edi, edi
    jz .erase
    ccall V_DrawPatch, [esi+st_binicon_t.x], [esi+st_binicon_t.y], ST_FG, dword [esi+st_binicon_t.p]
    jmp .set
.erase:
    mov eax, [esi+st_binicon_t.p]
    mov ecx, [esi+st_binicon_t.x]
    mov edx, [esi+st_binicon_t.y]
    call stl_restore
.set:
    mov [esi+st_binicon_t.oldval], edi
.r:
    EPILOGUE

section .data
stl_s_minus: db "STTMINUS", 0
section .bss
alignb 4
sttminus: resd 1
section .text
