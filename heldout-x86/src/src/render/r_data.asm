; ===========================================================================
; r_data.asm - textures, flats, sprite lumps, colormaps (spec 03 §4, 09 §7)
; ===========================================================================
section .text

; R_InitTextures - PNAMES, TEXTURE1, TEXTURE2 (03 §4.2)
; locals: -4 maptex, -8 maxoff, -12 maptex2, -16 maxoff2, -20 numtex1,
;         -24 directory, -28 patchlookup, -32 nummappatches, -36 patchcount
FUNC R_InitTextures
    PROLOGUE 40
    ccall W_CacheLumpName, rd_s_pnames, PU_STATIC
    mov esi, eax
    mov ecx, [esi]
    mov [ebp-32], ecx
    lea eax, [ecx*4+4]
    ccall Z_Malloc, eax, PU_STATIC, 0
    mov [ebp-28], eax
    xor ebx, ebx
.pn:
    cmp ebx, [ebp-32]
    jge .pnd
    lea eax, [esi+4+ebx*8]
    ccall W_CheckNumForName, eax
    mov edx, [ebp-28]
    mov [edx+ebx*4], eax
    inc ebx
    jmp .pn
.pnd:
    ; TEXTURE1
    ccall W_CacheLumpName, rd_s_tex1, PU_STATIC
    mov [ebp-4], eax
    mov ecx, [eax]
    mov [ebp-20], ecx
    ccall W_GetNumForName, rd_s_tex1
    ccall W_LumpLength, eax
    mov [ebp-8], eax
    mov dword [ebp-12], 0
    mov dword [ebp-16], 0
    xor edi, edi                    ; numtextures2
    ccall W_CheckNumForName, rd_s_tex2
    cmp eax, -1
    je .no2
    mov ebx, eax
    ccall W_CacheLumpNum, ebx, PU_STATIC
    mov [ebp-12], eax
    mov edi, [eax]
    ccall W_LumpLength, ebx
    mov [ebp-16], eax
.no2:
    add edi, [ebp-20]
    mov [numtextures], edi
    ; per-texture arrays
    lea ebx, [edi*4+4]
    ccall Z_Malloc, ebx, PU_STATIC, 0
    mov [textures], eax
    ccall Z_Malloc, ebx, PU_STATIC, 0
    mov [rd_collump], eax
    ccall Z_Malloc, ebx, PU_STATIC, 0
    mov [rd_colofs], eax
    ccall Z_Malloc, ebx, PU_STATIC, 0
    mov [rd_composite], eax
    ccall Z_Malloc, ebx, PU_STATIC, 0
    mov [rd_compsize], eax
    ccall Z_Malloc, ebx, PU_STATIC, 0
    mov [texturewidthmask], eax
    ccall Z_Malloc, ebx, PU_STATIC, 0
    mov [textureheight], eax
    ccall Z_Malloc, ebx, PU_STATIC, 0
    mov [texturetranslation], eax
    mov eax, [ebp-4]
    add eax, 4
    mov [ebp-24], eax
    xor ebx, ebx                    ; i
.tl:
    cmp ebx, [numtextures]
    jge .tld
    cmp ebx, [ebp-20]
    jne .t1
    mov eax, [ebp-12]
    mov [ebp-4], eax
    mov eax, [ebp-16]
    mov [ebp-8], eax
    mov eax, [ebp-4]
    add eax, 4
    mov [ebp-24], eax
.t1:
    mov eax, [ebp-24]
    mov edx, [eax]
    add dword [ebp-24], 4
    cmp edx, [ebp-8]
    jle .offok
    ccall I_Error, rd_e_baddir
.offok:
    mov esi, [ebp-4]
    add esi, edx                    ; maptexture
    movsx ecx, word [esi+20]
    mov [ebp-36], ecx
    test ecx, ecx
    jns .pc
    xor ecx, ecx
.pc:
    lea eax, [ecx+ecx*2]
    lea eax, [eax*4+r_texture_t_size]
    ccall Z_Malloc, eax, PU_STATIC, 0
    mov edi, eax
    mov edx, [textures]
    mov [edx+ebx*4], edi
    mov eax, [esi]
    mov [edi], eax
    mov eax, [esi+4]
    mov [edi+4], eax
    movsx eax, word [esi+12]
    mov [edi+r_texture_t.width], eax
    movsx eax, word [esi+14]
    mov [edi+r_texture_t.height], eax
    mov eax, [ebp-36]
    mov [edi+r_texture_t.patchcount], eax
    ; patches
    push ebx
    lea esi, [esi+22]
    lea edx, [edi+r_texture_t.patches]
    mov ecx, [ebp-36]
.pl:
    test ecx, ecx
    jle .pld
    movsx eax, word [esi]
    mov [edx], eax
    movsx eax, word [esi+2]
    mov [edx+4], eax
    movsx eax, word [esi+4]
    cmp eax, [ebp-32]
    jae .miss
    mov ebx, [ebp-28]
    mov eax, [ebx+eax*4]
    cmp eax, -1
    jne .pok
.miss:
    ccall I_Error, rd_e_misspatch, edi
.pok:
    mov [edx+8], eax
    add esi, 10
    add edx, R_TEXPATCH_SIZE
    dec ecx
    jmp .pl
.pld:
    pop ebx
    ; column lump / offset arrays
    mov esi, [edi+r_texture_t.width]
    test esi, esi
    jns .w0
    xor esi, esi
.w0:
    lea eax, [esi*2+4]
    ccall Z_Malloc, eax, PU_STATIC, 0
    mov edx, [rd_collump]
    mov [edx+ebx*4], eax
    lea eax, [esi*2+4]
    ccall Z_Malloc, eax, PU_STATIC, 0
    mov edx, [rd_colofs]
    mov [edx+ebx*4], eax
    ; width mask: largest power of two <= width
    mov eax, 1
.wm:
    lea ecx, [eax*2]
    cmp ecx, [edi+r_texture_t.width]
    jg .wmd
    mov eax, ecx
    jmp .wm
.wmd:
    dec eax
    mov edx, [texturewidthmask]
    mov [edx+ebx*4], eax
    mov eax, [edi+r_texture_t.height]
    shl eax, FRACBITS
    mov edx, [textureheight]
    mov [edx+ebx*4], eax
    inc ebx
    jmp .tl
.tld:
    xor ebx, ebx
.gl:
    cmp ebx, [numtextures]
    jge .gld
    ccall R_GenerateLookup, ebx
    mov edx, [texturetranslation]
    mov [edx+ebx*4], ebx
    inc ebx
    jmp .gl
.gld:
    EPILOGUE

; R_GenerateLookup(texnum) - which columns are single patches, which composite
FUNC R_GenerateLookup
    PROLOGUE 16
    mov ebx, [ebp+8]
    mov edx, [textures]
    mov edi, [edx+ebx*4]            ; texture
    mov edx, [rd_composite]
    mov dword [edx+ebx*4], 0
    mov edx, [rd_compsize]
    mov dword [edx+ebx*4], 0
    mov ecx, [edi+r_texture_t.width]
    test ecx, ecx
    jle .ret
    push edi
    mov edi, rd_patchcount
    xor eax, eax
    rep stosb
    pop edi
    mov edx, [rd_collump]
    mov eax, [edx+ebx*4]
    mov [ebp-4], eax                ; collump
    mov edx, [rd_colofs]
    mov eax, [edx+ebx*4]
    mov [ebp-8], eax                ; colofs
    lea esi, [edi+r_texture_t.patches]
    mov eax, [edi+r_texture_t.patchcount]
    mov [ebp-12], eax
.pl:
    cmp dword [ebp-12], 0
    jle .pld
    ccall W_CacheLumpNum, dword [esi+8], PU_CACHE
    mov edx, eax                    ; realpatch
    mov ecx, [esi]                  ; x1
    movsx eax, word [edx+patch_t.width]
    add eax, ecx                    ; x2
    cmp eax, [edi+r_texture_t.width]
    jle .x2ok
    mov eax, [edi+r_texture_t.width]
.x2ok:
    mov [ebp-16], eax
    mov eax, ecx
    test eax, eax
    jns .xl
    xor eax, eax
.xl:
    cmp eax, [ebp-16]
    jge .xld
    inc byte [rd_patchcount+eax]
    push ebx
    mov ebx, [ebp-4]
    push edx
    mov edx, [esi+8]
    mov [ebx+eax*2], dx
    pop edx
    mov ebx, eax
    sub ebx, ecx
    mov ebx, [edx+patch_t.columnofs+ebx*4]
    add ebx, 3
    push ecx
    mov ecx, [ebp-8]
    mov [ecx+eax*2], bx
    pop ecx
    pop ebx
    inc eax
    jmp .xl
.xld:
    add esi, R_TEXPATCH_SIZE
    dec dword [ebp-12]
    jmp .pl
.pld:
    xor ecx, ecx                    ; x
.cl:
    cmp ecx, [edi+r_texture_t.width]
    jge .ret
    movzx eax, byte [rd_patchcount+ecx]
    test eax, eax
    jnz .hp
    ccall I_Printf, rd_s_nopatch, edi
    jmp .ret
.hp:
    cmp eax, 1
    jbe .nx
    mov edx, [ebp-4]
    mov word [edx+ecx*2], -1
    mov edx, [rd_compsize]
    mov eax, [edx+ebx*4]
    mov edx, [ebp-8]
    mov [edx+ecx*2], ax
    mov edx, 0x10000
    sub edx, [edi+r_texture_t.height]
    cmp eax, edx
    jle .szok
    ccall I_Error, rd_e_64k, ebx
.szok:
    add eax, [edi+r_texture_t.height]
    mov edx, [rd_compsize]
    mov [edx+ebx*4], eax
.nx:
    inc ecx
    jmp .cl
.ret:
    EPILOGUE

; R_GenerateComposite(texnum) - build the put-together columns (03 §4.2, 09 §7)
FUNC R_GenerateComposite
    PROLOGUE 24
    mov ebx, [ebp+8]
    mov edx, [textures]
    mov edi, [edx+ebx*4]
    ; block: 8 bytes before (byte at -3 = 0xff ends masked strips),
    ; composite data, then the emulated zone header after (09 §7)
    mov edx, [rd_compsize]
    mov eax, [edx+ebx*4]
    add eax, 7
    and eax, ~7
    mov [ebp-20], eax               ; n rounded up
    add eax, 8+512
    ccall Z_Malloc, eax, PU_STATIC, 0
    mov byte [eax+5], 0xff
    add eax, 8
    mov [ebp-4], eax                ; block
    mov edx, [ebp-20]
    lea ecx, [edx+40]
    mov [eax+edx], ecx
    mov dword [eax+edx+16], 1
    mov dword [eax+edx+20], 0x1D4A11
    mov edx, [rd_composite]
    mov [edx+ebx*4], eax
    mov edx, [rd_collump]
    mov eax, [edx+ebx*4]
    mov [ebp-8], eax
    mov edx, [rd_colofs]
    mov eax, [edx+ebx*4]
    mov [ebp-12], eax
    lea esi, [edi+r_texture_t.patches]
    mov eax, [edi+r_texture_t.patchcount]
    mov [ebp-16], eax
.pl:
    cmp dword [ebp-16], 0
    jle .ret
    ccall W_CacheLumpNum, dword [esi+8], PU_CACHE
    mov [ebp-24], eax               ; realpatch
    movsx ecx, word [eax+patch_t.width]
    add ecx, [esi]                  ; x2
    cmp ecx, [edi+r_texture_t.width]
    jle .x2ok
    mov ecx, [edi+r_texture_t.width]
.x2ok:
    mov [ebp-20], ecx
    mov ebx, [esi]
    test ebx, ebx
    jns .xl
    xor ebx, ebx
.xl:
    cmp ebx, [ebp-20]
    jge .xld
    mov edx, [ebp-8]
    cmp word [edx+ebx*2], 0
    jge .nx
    mov eax, ebx
    sub eax, [esi]
    mov edx, [ebp-24]
    mov eax, [edx+patch_t.columnofs+eax*4]
    add eax, edx                    ; patch column
    mov edx, [ebp-12]
    movzx edx, word [edx+ebx*2]
    add edx, [ebp-4]                ; cache
    ccall rd_DrawColumnInCache, eax, edx, dword [esi+4], dword [edi+r_texture_t.height]
.nx:
    inc ebx
    jmp .xl
.xld:
    add esi, R_TEXPATCH_SIZE
    dec dword [ebp-16]
    jmp .pl
.ret:
    EPILOGUE

; rd_DrawColumnInCache(column, cache, originy, cacheheight)
; the pixels kept when cut at the top are the first of the strip (03 §4.2)
rd_DrawColumnInCache:
    PROLOGUE 0
    mov ebx, [ebp+8]                ; patch column
.st:
    movzx eax, byte [ebx]
    cmp eax, 0xff
    je .ret
    movzx ecx, byte [ebx+1]         ; count
    lea esi, [ebx+3]                ; source
    add eax, [ebp+16]               ; position
    jns .p1
    add ecx, eax
    xor eax, eax
.p1:
    lea edx, [eax+ecx]
    cmp edx, [ebp+20]
    jle .p2
    mov ecx, [ebp+20]
    sub ecx, eax
.p2:
    test ecx, ecx
    jle .nx
    mov edi, [ebp+12]
    add edi, eax
    rep movsb
.nx:
    movzx eax, byte [ebx+1]
    lea ebx, [ebx+eax+4]
    jmp .st
.ret:
    EPILOGUE

%define RD_COLBUF_DATA (3+256)
; R_GetColumn(tex, col) -> pointer to the column's first pixel (09 §7)
; also sets rd_colend (end of the put-together columns, or -1)
FUNC R_GetColumn
    push ebx
    mov ecx, [esp+8]                ; tex
    mov eax, [esp+12]               ; col
    mov edx, [texturewidthmask]
    and eax, [edx+ecx*4]
    mov ebx, eax
    mov edx, [rd_colofs]
    mov edx, [edx+ecx*4]
    movzx edx, word [edx+ebx*2]
    mov eax, [rd_collump]
    mov eax, [eax+ecx*4]
    movsx eax, word [eax+ebx*2]
    test eax, eax
    jle .comp
    shl eax, 4
    add eax, [lumpinfo]
    mov ecx, [eax+lumpinfo_t.position]
    mov ebx, [eax+lumpinfo_t.size]
    add ebx, ecx                    ; end of the patch's lump
    lea eax, [ecx+edx]              ; first pixel
    mov dword [rd_colend], -1
    lea edx, [eax+128]
    cmp edx, ebx
    jbe .inlump
    ; walls read 128 rows: what lies after the end of the file is 0
    ; (09 §7). Copy from the strip head (-3) to the end into a buffer.
    lea edx, [eax-3]
    cmp edx, ecx
    jb .inlump
    push esi
    push edi
    mov esi, edx
    mov ecx, ebx
    sub ecx, edx                    ; bytes left in the lump (may be <= 0)
    jg .cpos
    xor ecx, ecx
.cpos:
    cmp ecx, RD_COLBUF_DATA
    jbe .cmax
    mov ecx, RD_COLBUF_DATA
.cmax:
    mov edi, rd_colbuf
    mov ebx, RD_COLBUF_DATA
    sub ebx, ecx
    rep movsb
    mov ecx, ebx
    xor eax, eax
    rep stosb
    pop edi
    pop esi
    mov eax, rd_colbuf+3
.inlump:
    pop ebx
    ret
.comp:
    mov ebx, edx
    mov edx, [rd_composite]
    mov eax, [edx+ecx*4]
    test eax, eax
    jnz .have
    push ecx
    push ecx
    call R_GenerateComposite
    add esp, 4
    pop ecx
    mov edx, [rd_composite]
    mov eax, [edx+ecx*4]
.have:
    mov edx, [rd_compsize]
    mov edx, [edx+ecx*4]
    add edx, eax
    mov [rd_colend], edx
    add eax, ebx
    pop ebx
    ret

; R_InitFlats (03 §4.4)
FUNC R_InitFlats
    push ebx
    ccall W_GetNumForName, rd_s_fstart
    inc eax
    mov [firstflat], eax
    ccall W_GetNumForName, rd_s_fend
    dec eax
    mov [lastflat], eax
    sub eax, [firstflat]
    inc eax
    mov [numflats], eax
    lea eax, [eax*4+4]
    ccall Z_Malloc, eax, PU_STATIC, 0
    mov [flattranslation], eax
    xor ecx, ecx
.l:
    cmp ecx, [numflats]
    jge .d
    mov [eax+ecx*4], ecx
    inc ecx
    jmp .l
.d:
    pop ebx
    ret

; R_InitSpriteLumps - widths and offsets of the sprite range
FUNC R_InitSpriteLumps
    PROLOGUE 0
    ccall W_GetNumForName, rd_s_sstart
    inc eax
    mov [firstspritelump], eax
    ccall W_GetNumForName, rd_s_send
    dec eax
    mov [lastspritelump], eax
    sub eax, [firstspritelump]
    inc eax
    mov [numspritelumps], eax
    lea ebx, [eax*4+4]
    ccall Z_Malloc, ebx, PU_STATIC, 0
    mov [spritewidth], eax
    ccall Z_Malloc, ebx, PU_STATIC, 0
    mov [spriteoffset], eax
    ccall Z_Malloc, ebx, PU_STATIC, 0
    mov [spritetopoffset], eax
    xor ebx, ebx
.l:
    cmp ebx, [numspritelumps]
    jge .d
    mov eax, [firstspritelump]
    add eax, ebx
    ccall W_CacheLumpNum, eax, PU_CACHE
    movsx ecx, word [eax+patch_t.width]
    shl ecx, FRACBITS
    mov edx, [spritewidth]
    mov [edx+ebx*4], ecx
    movsx ecx, word [eax+patch_t.leftoffset]
    shl ecx, FRACBITS
    mov edx, [spriteoffset]
    mov [edx+ebx*4], ecx
    movsx ecx, word [eax+patch_t.topoffset]
    shl ecx, FRACBITS
    mov edx, [spritetopoffset]
    mov [edx+ebx*4], ecx
    inc ebx
    jmp .l
.d:
    EPILOGUE

; R_InitColormaps - copy COLORMAP to a 256-aligned buffer
FUNC R_InitColormaps
    PROLOGUE 0
    ccall W_GetNumForName, rd_s_colormap
    mov ebx, eax
    ccall W_LumpLength, ebx
    mov ecx, eax
    cmp ecx, 34*256
    jbe .ok
    mov ecx, 34*256
.ok:
    push ecx
    ccall W_CacheLumpNum, ebx, PU_STATIC
    pop ecx
    mov esi, eax
    mov edi, rd_colormapbuf
    rep movsb
    mov dword [colormaps], rd_colormapbuf
    EPILOGUE

; R_InitData
FUNC R_InitData
    call R_InitTextures
    ccall I_Print, rd_s_inittex
    call R_InitFlats
    ccall I_Print, rd_s_initflats
    call R_InitSpriteLumps
    ccall I_Print, rd_s_initspr
    call R_InitColormaps
    ccall I_Print, rd_s_initcm
    ret

; R_FlatNumForName(name) - last lump with the name, minus firstflat
FUNC R_FlatNumForName
    push dword [esp+4]
    call W_CheckNumForName
    add esp, 4
    cmp eax, -1
    jne .ok
    mov eax, [esp+4]
    mov edx, [eax]
    mov [rd_namebuf], edx
    mov edx, [eax+4]
    mov [rd_namebuf+4], edx
    mov byte [rd_namebuf+8], 0
    ccall I_Error, rd_e_flat, rd_namebuf
.ok:
    sub eax, [firstflat]
    ret

; R_CheckTextureNumForName(name) - first texture with the name, -1 if none
FUNC R_CheckTextureNumForName
    PROLOGUE 0
    mov esi, [ebp+8]
    xor eax, eax
    cmp byte [esi], '-'
    je .ret
    xor ebx, ebx
.l:
    cmp ebx, [numtextures]
    jge .nf
    mov edx, [textures]
    ccall strncasecmp, dword [edx+ebx*4], esi, 8
    test eax, eax
    jz .found
    inc ebx
    jmp .l
.found:
    mov eax, ebx
    jmp .ret
.nf:
    mov eax, -1
.ret:
    EPILOGUE

; R_TextureNumForName(name) - fatal error if missing
FUNC R_TextureNumForName
    push dword [esp+4]
    call R_CheckTextureNumForName
    add esp, 4
    cmp eax, -1
    jne .ok
    mov eax, [esp+4]
    mov edx, [eax]
    mov [rd_namebuf], edx
    mov edx, [eax+4]
    mov [rd_namebuf+4], edx
    mov byte [rd_namebuf+8], 0
    ccall I_Error, rd_e_tex, rd_namebuf
.ok:
    ret

; R_PrecacheLevel - everything is in memory already
FUNC R_PrecacheLevel
    ret

section .data
rd_s_pnames:   db "PNAMES", 0
rd_s_tex1:     db "TEXTURE1", 0
rd_s_tex2:     db "TEXTURE2", 0
rd_s_fstart:   db "F_START", 0
rd_s_fend:     db "F_END", 0
rd_s_sstart:   db "S_START", 0
rd_s_send:     db "S_END", 0
rd_s_colormap: db "COLORMAP", 0
rd_s_inittex:  db 10, "InitTextures", 0
rd_s_initflats: db 10, "InitFlats", 0
rd_s_initspr:  db 10, "InitSprites", 0
rd_s_initcm:   db 10, "InitColormaps", 0
rd_s_nopatch:  db "R_GenerateLookup: column without a patch (%s)", 10, 0
rd_e_baddir:   db "R_InitTextures: bad texture directory", 0
rd_e_misspatch: db "R_InitTextures: Missing patch in texture %s", 0
rd_e_64k:      db "R_GenerateLookup: texture %i is >64k", 0
rd_e_flat:     db "R_FlatNumForName: %s not found", 0
rd_e_tex:      db "R_TextureNumForName: %s not found", 0
align 4
rd_colend: dd -1
; column copy for patch columns that end before 128 rows (09 §7): data and
; zeros, then 0xff bytes so that strip parsing always stops
rd_colbuf: times RD_COLBUF_DATA db 0
           times 260 db 0xff

section .bss
alignb 4
GLOBAL_DATA textures
    resd 1
GLOBAL_DATA numtextures
    resd 1
GLOBAL_DATA texturewidthmask
    resd 1
GLOBAL_DATA textureheight
    resd 1
GLOBAL_DATA texturetranslation
    resd 1
GLOBAL_DATA flattranslation
    resd 1
GLOBAL_DATA firstflat
    resd 1
GLOBAL_DATA lastflat
    resd 1
GLOBAL_DATA numflats
    resd 1
GLOBAL_DATA firstspritelump
    resd 1
GLOBAL_DATA lastspritelump
    resd 1
GLOBAL_DATA numspritelumps
    resd 1
GLOBAL_DATA spritewidth
    resd 1
GLOBAL_DATA spriteoffset
    resd 1
GLOBAL_DATA spritetopoffset
    resd 1
GLOBAL_DATA colormaps
    resd 1
rd_collump:    resd 1
rd_colofs:     resd 1
rd_composite:  resd 1
rd_compsize:   resd 1
rd_namebuf:    resb 12
rd_patchcount: resb 32768
alignb 256
rd_colormapbuf: resb 34*256
section .text
