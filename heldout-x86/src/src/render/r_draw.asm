; ===========================================================================
; r_draw.asm - column and span drawers, player colors, view border
; (spec 09 §5.5, §6.2, §8.3, §12, §14.1; 10 §0.5)
; All colormaps and translation tables are 256-byte aligned, so a lookup
; is "mov bl, color / mov al, [ebx]" with ebx = table base.
; ===========================================================================
section .text

; column range check (09 §15 "drawing outside the screen")
%macro COLCHECK 0
    mov edx, [dc_x]
    cmp edx, SCREENWIDTH
    jae %%err
    test eax, eax
    js %%err
    cmp dword [dc_yh], SCREENHEIGHT
    jl %%ok
%%err:
    ccall I_Error, rdr_e_col, dword [dc_yl], dword [dc_yh], dword [dc_x]
%%ok:
%endmacro

; R_DrawColumn - one wall/sprite/sky column, texture rows wrap at 128
FUNC R_DrawColumn
    mov ecx, [dc_yh]
    mov eax, [dc_yl]
    sub ecx, eax
    jl .ret0
    push ebx
    push esi
    push edi
    push ebp
    COLCHECK
    mov edi, [ylookup+eax*4]
    add edi, [columnofs+edx*4]
    sub eax, [centery]
    mov ebp, [dc_iscale]
    imul eax, ebp
    add eax, [dc_texturemid]
    mov esi, [dc_source]
    mov ebx, [dc_colormap]
    inc ecx
.l:
    mov edx, eax
    shr edx, 16
    add eax, ebp
    and edx, 127
    mov bl, [esi+edx]
    mov dl, [ebx]
    mov [edi], dl
    add edi, SCREENWIDTH
    dec ecx
    jnz .l
    pop ebp
    pop edi
    pop esi
    pop ebx
.ret0:
    ret

; R_DrawColumnLow - same, two screen pixels per view column
FUNC R_DrawColumnLow
    mov ecx, [dc_yh]
    mov eax, [dc_yl]
    sub ecx, eax
    jl .ret0
    push ebx
    push esi
    push edi
    push ebp
    COLCHECK
    mov edi, [ylookup+eax*4]
    add edi, [columnofs+edx*8]
    sub eax, [centery]
    mov ebp, [dc_iscale]
    imul eax, ebp
    add eax, [dc_texturemid]
    mov esi, [dc_source]
    mov ebx, [dc_colormap]
    inc ecx
.l:
    mov edx, eax
    shr edx, 16
    add eax, ebp
    and edx, 127
    mov bl, [esi+edx]
    mov dl, [ebx]
    mov dh, dl
    mov [edi], dx
    add edi, SCREENWIDTH
    dec ecx
    jnz .l
    pop ebp
    pop edi
    pop esi
    pop ebx
.ret0:
    ret

; fuzz setup shared by both shadow drawers: returns ecx = count (<0: none)
%macro FUZZSETUP 0
    mov eax, [dc_yl]
    test eax, eax
    jnz %%a
    mov eax, 1
    mov [dc_yl], eax
%%a:
    mov ecx, [dc_yh]
    mov edx, [viewheight]
    dec edx
    cmp ecx, edx
    jne %%b
    dec ecx
    mov [dc_yh], ecx
%%b:
    sub ecx, eax
%endmacro

; R_DrawFuzzColumn - shadows (09 §12.1); fuzzpos goes on forever
FUNC R_DrawFuzzColumn
    FUZZSETUP
    jl .ret0
    push ebx
    push esi
    push edi
    push ebp
    COLCHECK
    mov edi, [ylookup+eax*4]
    add edi, [columnofs+edx*4]
    mov esi, [fuzzpos]
    mov ebx, [colormaps]
    add ebx, 6*256
    inc ecx
.l:
    mov edx, [fuzzoffset+esi*4]
    mov bl, [edi+edx]
    mov dl, [ebx]
    mov [edi], dl
    inc esi
    cmp esi, FUZZTABLE
    jne .n
    xor esi, esi
.n:
    add edi, SCREENWIDTH
    dec ecx
    jnz .l
    mov [fuzzpos], esi
    pop ebp
    pop edi
    pop esi
    pop ebx
.ret0:
    ret

; R_DrawFuzzColumnLow - both pixels of the pair, each reads its own
; neighbor, one step per row (13 #17)
FUNC R_DrawFuzzColumnLow
    FUZZSETUP
    jl .ret0
    push ebx
    push esi
    push edi
    push ebp
    COLCHECK
    mov edi, [ylookup+eax*4]
    add edi, [columnofs+edx*8]
    mov esi, [fuzzpos]
    mov ebx, [colormaps]
    add ebx, 6*256
    inc ecx
.l:
    mov edx, [fuzzoffset+esi*4]
    mov bl, [edi+edx]
    mov al, [ebx]
    mov bl, [edi+edx+1]
    mov ah, [ebx]
    mov [edi], ax
    inc esi
    cmp esi, FUZZTABLE
    jne .n
    xor esi, esi
.n:
    add edi, SCREENWIDTH
    dec ecx
    jnz .l
    mov [fuzzpos], esi
    pop ebp
    pop edi
    pop esi
    pop ebx
.ret0:
    ret

; R_DrawTranslatedColumn - player colors (09 §12.2): no wrap at 128
FUNC R_DrawTranslatedColumn
    mov ecx, [dc_yh]
    mov eax, [dc_yl]
    sub ecx, eax
    jl .ret0
    push ebx
    push esi
    push edi
    push ebp
    COLCHECK
    mov edi, [ylookup+eax*4]
    add edi, [columnofs+edx*4]
    sub eax, [centery]
    imul eax, [dc_iscale]
    add eax, [dc_texturemid]
    mov esi, [dc_source]
    mov ebx, [dc_colormap]
    mov ebp, [dc_translation]
    inc ecx
.l:
    mov edx, eax
    sar edx, 16
    movzx edx, byte [esi+edx]
    mov bl, [ebp+edx]
    mov dl, [ebx]
    mov [edi], dl
    add eax, [dc_iscale]
    add edi, SCREENWIDTH
    dec ecx
    jnz .l
    pop ebp
    pop edi
    pop esi
    pop ebx
.ret0:
    ret

FUNC R_DrawTranslatedColumnLow
    mov ecx, [dc_yh]
    mov eax, [dc_yl]
    sub ecx, eax
    jl .ret0
    push ebx
    push esi
    push edi
    push ebp
    COLCHECK
    mov edi, [ylookup+eax*4]
    add edi, [columnofs+edx*8]
    sub eax, [centery]
    imul eax, [dc_iscale]
    add eax, [dc_texturemid]
    mov esi, [dc_source]
    mov ebx, [dc_colormap]
    mov ebp, [dc_translation]
    inc ecx
.l:
    mov edx, eax
    sar edx, 16
    movzx edx, byte [esi+edx]
    mov bl, [ebp+edx]
    mov dl, [ebx]
    mov dh, dl
    mov [edi], dx
    add eax, [dc_iscale]
    add edi, SCREENWIDTH
    dec ecx
    jnz .l
    pop ebp
    pop edi
    pop esi
    pop ebx
.ret0:
    ret

; span setup: edx = packed position, ebp = packed step (09 §6.2)
%macro SPANSETUP 0
    mov edx, [ds_xfrac]
    shl edx, 10
    and edx, 0xffff0000
    mov eax, [ds_yfrac]
    shr eax, 6
    and eax, 0xffff
    or edx, eax
    mov ebp, [ds_xstep]
    shl ebp, 10
    and ebp, 0xffff0000
    mov eax, [ds_ystep]
    shr eax, 6
    and eax, 0xffff
    or ebp, eax
    mov esi, [ds_source]
    mov ebx, [ds_colormap]
%endmacro

; R_DrawSpan - one run of a floor or ceiling
FUNC R_DrawSpan
    mov ecx, [ds_x2]
    sub ecx, [ds_x1]
    jl .ret0
    push ebx
    push esi
    push edi
    push ebp
    mov eax, [ds_y]
    mov edi, [ylookup+eax*4]
    mov eax, [ds_x1]
    add edi, [columnofs+eax*4]
    lea ecx, [edi+ecx+1]
    mov [rdr_spanend], ecx
    SPANSETUP
.l:
    mov eax, edx
    shr eax, 4
    mov ecx, edx
    and eax, 0xfc0
    shr ecx, 26
    or eax, ecx
    add edx, ebp
    mov bl, [esi+eax]
    mov al, [ebx]
    mov [edi], al
    inc edi
    cmp edi, [rdr_spanend]
    jb .l
    pop ebp
    pop edi
    pop esi
    pop ebx
.ret0:
    ret

FUNC R_DrawSpanLow
    mov ecx, [ds_x2]
    sub ecx, [ds_x1]
    jl .ret0
    push ebx
    push esi
    push edi
    push ebp
    mov eax, [ds_y]
    mov edi, [ylookup+eax*4]
    mov eax, [ds_x1]
    add edi, [columnofs+eax*8]
    lea ecx, [edi+ecx*2+2]
    mov [rdr_spanend], ecx
    SPANSETUP
.l:
    mov eax, edx
    shr eax, 4
    mov ecx, edx
    and eax, 0xfc0
    shr ecx, 26
    or eax, ecx
    add edx, ebp
    mov bl, [esi+eax]
    mov al, [ebx]
    mov ah, al
    mov [edi], ax
    add edi, 2
    cmp edi, [rdr_spanend]
    jb .l
    pop ebp
    pop edi
    pop esi
    pop ebx
.ret0:
    ret

; R_InitTranslationTables - greens 0x70..0x7f to gray, brown, red (03 §4.7)
FUNC R_InitTranslationTables
    mov dword [translationtables], rdr_transbuf
    xor ecx, ecx
.l:
    mov eax, ecx
    mov edx, ecx
    cmp ecx, 0x70
    jb .s
    cmp ecx, 0x7f
    ja .s
    and edx, 0x0f
    lea eax, [edx+0x60]
    mov [rdr_transbuf+ecx], al
    lea eax, [edx+0x40]
    mov [rdr_transbuf+256+ecx], al
    lea eax, [edx+0x20]
    mov [rdr_transbuf+512+ecx], al
    jmp .n
.s:
    mov [rdr_transbuf+ecx], al
    mov [rdr_transbuf+256+ecx], al
    mov [rdr_transbuf+512+ecx], al
.n:
    inc ecx
    cmp ecx, 256
    jb .l
    ret

; R_InitBuffer(width, height) - view window position (09 §2)
FUNC R_InitBuffer
    mov ecx, [esp+4]
    mov eax, SCREENWIDTH
    sub eax, ecx
    sar eax, 1
    mov [viewwindowx], eax
    xor edx, edx
.c:
    cmp edx, ecx
    jge .cd
    lea eax, [edx]
    add eax, [viewwindowx]
    mov [columnofs+edx*4], eax
    inc edx
    jmp .c
.cd:
    xor eax, eax
    cmp ecx, SCREENWIDTH
    je .wy
    mov eax, SCREENHEIGHT-SBARHEIGHT
    sub eax, [esp+8]
    sar eax, 1
.wy:
    mov [viewwindowy], eax
    xor edx, edx
.y:
    cmp edx, [esp+8]
    jge .yd
    lea eax, [edx]
    add eax, [viewwindowy]
    imul eax, SCREENWIDTH
    add eax, [screens]
    mov [ylookup+edx*4], eax
    inc edx
    jmp .y
.yd:
    ret

; R_FillBackScreen - border pattern into screens[1] (09 §14.1)
FUNC R_FillBackScreen
    PROLOGUE 8
    cmp dword [scaledviewwidth], SCREENWIDTH
    je .ret
    mov eax, rdr_s_floor7
    cmp dword [gamemode], commercial
    jne .f
    mov eax, rdr_s_grnrock
.f:
    ccall W_CacheLumpName, eax, PU_CACHE
    mov esi, eax
    mov edi, [screens+4]
    xor ebx, ebx
.y:
    cmp ebx, SCREENHEIGHT-SBARHEIGHT
    jge .yd
    mov edx, ebx
    and edx, 63
    shl edx, 6
    add edx, esi
    mov ecx, SCREENWIDTH/64
.x:
    push esi
    push ecx
    mov esi, edx
    mov ecx, 16
    rep movsd
    pop ecx
    pop esi
    dec ecx
    jnz .x
    inc ebx
    jmp .y
.yd:
    ; top and bottom
    ccall W_CacheLumpName, rdr_s_brdr_t, PU_CACHE
    mov esi, eax
    xor ebx, ebx
.t:
    cmp ebx, [scaledviewwidth]
    jge .td
    mov eax, [viewwindowy]
    sub eax, 8
    mov ecx, [viewwindowx]
    add ecx, ebx
    ccall V_DrawPatch, ecx, eax, 1, esi
    add ebx, 8
    jmp .t
.td:
    ccall W_CacheLumpName, rdr_s_brdr_b, PU_CACHE
    mov esi, eax
    xor ebx, ebx
.b:
    cmp ebx, [scaledviewwidth]
    jge .bd
    mov eax, [viewwindowy]
    add eax, [viewheight]
    mov ecx, [viewwindowx]
    add ecx, ebx
    ccall V_DrawPatch, ecx, eax, 1, esi
    add ebx, 8
    jmp .b
.bd:
    ccall W_CacheLumpName, rdr_s_brdr_l, PU_CACHE
    mov esi, eax
    xor ebx, ebx
.l:
    cmp ebx, [viewheight]
    jge .ld
    mov eax, [viewwindowy]
    add eax, ebx
    mov ecx, [viewwindowx]
    sub ecx, 8
    ccall V_DrawPatch, ecx, eax, 1, esi
    add ebx, 8
    jmp .l
.ld:
    ccall W_CacheLumpName, rdr_s_brdr_r, PU_CACHE
    mov esi, eax
    xor ebx, ebx
.r:
    cmp ebx, [viewheight]
    jge .rd
    mov eax, [viewwindowy]
    add eax, ebx
    mov ecx, [viewwindowx]
    add ecx, [scaledviewwidth]
    ccall V_DrawPatch, ecx, eax, 1, esi
    add ebx, 8
    jmp .r
.rd:
    ; corners
    ccall W_CacheLumpName, rdr_s_brdr_tl, PU_CACHE
    mov ecx, [viewwindowx]
    sub ecx, 8
    mov edx, [viewwindowy]
    sub edx, 8
    ccall V_DrawPatch, ecx, edx, 1, eax
    ccall W_CacheLumpName, rdr_s_brdr_tr, PU_CACHE
    mov ecx, [viewwindowx]
    add ecx, [scaledviewwidth]
    mov edx, [viewwindowy]
    sub edx, 8
    ccall V_DrawPatch, ecx, edx, 1, eax
    ccall W_CacheLumpName, rdr_s_brdr_bl, PU_CACHE
    mov ecx, [viewwindowx]
    sub ecx, 8
    mov edx, [viewwindowy]
    add edx, [viewheight]
    ccall V_DrawPatch, ecx, edx, 1, eax
    ccall W_CacheLumpName, rdr_s_brdr_br, PU_CACHE
    mov ecx, [viewwindowx]
    add ecx, [scaledviewwidth]
    mov edx, [viewwindowy]
    add edx, [viewheight]
    ccall V_DrawPatch, ecx, edx, 1, eax
.ret:
    EPILOGUE

; R_VideoErase(ofs, count) - copy the border pattern back to the screen
FUNC R_VideoErase
    push esi
    push edi
    mov eax, [esp+12]
    mov ecx, [esp+16]
    test ecx, ecx
    jle .r
    mov esi, [screens+4]
    add esi, eax
    mov edi, [screens]
    add edi, eax
    rep movsb
.r:
    pop edi
    pop esi
    ret

; R_DrawViewBorder - whole border from screens[1] (09 §14.1)
FUNC R_DrawViewBorder
    PROLOGUE 0
    cmp dword [scaledviewwidth], SCREENWIDTH
    je .ret
    mov ebx, SCREENHEIGHT-SBARHEIGHT
    sub ebx, [viewheight]
    sar ebx, 1                      ; top
    mov esi, SCREENWIDTH
    sub esi, [scaledviewwidth]
    sar esi, 1                      ; side
    imul eax, ebx, SCREENWIDTH
    add eax, esi
    ccall R_VideoErase, 0, eax
    mov eax, [viewheight]
    add eax, ebx
    imul eax, SCREENWIDTH
    sub eax, esi
    imul ecx, ebx, SCREENWIDTH
    add ecx, esi
    ccall R_VideoErase, eax, ecx
    imul edi, ebx, SCREENWIDTH
    add edi, SCREENWIDTH
    sub edi, esi                    ; ofs
    add esi, esi
    mov ebx, 1
.l:
    cmp ebx, [viewheight]
    jge .d
    ccall R_VideoErase, edi, esi
    add edi, SCREENWIDTH
    inc ebx
    jmp .l
.d:
    ccall V_MarkRect, 0, 0, SCREENWIDTH, SCREENHEIGHT-SBARHEIGHT
.ret:
    EPILOGUE

section .data
rdr_e_col:      db "R_DrawColumn: %i to %i at %i", 0
rdr_s_floor7:   db "FLOOR7_2", 0
rdr_s_grnrock:  db "GRNROCK", 0
rdr_s_brdr_t:   db "BRDR_T", 0
rdr_s_brdr_b:   db "BRDR_B", 0
rdr_s_brdr_l:   db "BRDR_L", 0
rdr_s_brdr_r:   db "BRDR_R", 0
rdr_s_brdr_tl:  db "BRDR_TL", 0
rdr_s_brdr_tr:  db "BRDR_TR", 0
rdr_s_brdr_bl:  db "BRDR_BL", 0
rdr_s_brdr_br:  db "BRDR_BR", 0
align 4
%define FZ SCREENWIDTH
fuzzoffset:
    dd FZ,-FZ,FZ,-FZ,FZ,FZ,-FZ,FZ,FZ,-FZ
    dd FZ,FZ,FZ,-FZ,FZ,FZ,FZ,-FZ,-FZ,-FZ
    dd -FZ,FZ,-FZ,-FZ,FZ,FZ,FZ,FZ,-FZ,FZ
    dd -FZ,FZ,FZ,-FZ,-FZ,FZ,FZ,-FZ,-FZ,-FZ
    dd -FZ,FZ,FZ,FZ,FZ,-FZ,FZ,FZ,-FZ,FZ
GLOBAL_DATA fuzzpos
    dd 0

section .bss
alignb 4
GLOBAL_DATA dc_x
    resd 1
GLOBAL_DATA dc_yl
    resd 1
GLOBAL_DATA dc_yh
    resd 1
GLOBAL_DATA dc_iscale
    resd 1
GLOBAL_DATA dc_texturemid
    resd 1
GLOBAL_DATA dc_source
    resd 1
GLOBAL_DATA dc_colormap
    resd 1
GLOBAL_DATA dc_translation
    resd 1
GLOBAL_DATA ds_y
    resd 1
GLOBAL_DATA ds_x1
    resd 1
GLOBAL_DATA ds_x2
    resd 1
GLOBAL_DATA ds_colormap
    resd 1
GLOBAL_DATA ds_xfrac
    resd 1
GLOBAL_DATA ds_yfrac
    resd 1
GLOBAL_DATA ds_xstep
    resd 1
GLOBAL_DATA ds_ystep
    resd 1
GLOBAL_DATA ds_source
    resd 1
GLOBAL_DATA translationtables
    resd 1
rdr_spanend: resd 1
GLOBAL_DATA ylookup
    resd SCREENHEIGHT
GLOBAL_DATA columnofs
    resd SCREENWIDTH
alignb 256
rdr_transbuf: resb 768
section .text
