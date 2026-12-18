; =====================================================================
; render_data.asm -- r_data.c and f_wipe.c   (chapter 03 §4, 09 §7, §14.2)
; =====================================================================
section .data
r_str_pnames:   db 'PNAMES',0,0
r_str_tex1:     db 'TEXTURE1'
r_str_tex1z:    db 0
r_str_tex2:     db 'TEXTURE2'
r_str_tex2z:    db 0
r_str_fstart:   db 'F_START',0
r_str_fend:     db 'F_END',0,0,0
r_str_sstart:   db 'S_START',0
r_str_send:     db 'S_END',0,0,0
r_str_colormap: db 'COLORMAP'
r_str_colormapz: db 0
r_str_baddir:   db 'R_InitTextures: bad texture directory',0
r_str_misspatch: db 'R_InitTextures: Missing patch in texture ',0
r_str_nopatchcol: db 'R_GenerateLookup: column without a patch (',0
r_str_closenl:  db ')',13,10,0
r_str_64k:      db 'R_GenerateLookup: texture is >64k: ',0
r_str_texnf:    db 'R_TextureNumForName: texture not found: ',0
r_str_flatnf:   db 'R_FlatNumForName: flat not found: ',0
r_wipe_go:      dd 0

section .bss
alignb 16
r_patchcount:   resb 65536
r_patchlookup:  resd 1
r_wipe_y:       resd SCREENWIDTH

section .text

; ---------------------------------------------------------------------
; R_InitData
; ---------------------------------------------------------------------
R_InitData:
        call    R_InitTextures
        call    R_InitFlats
        call    R_InitSpriteLumps
        call    R_InitColormaps
        ret

; r_Alloc4(edi = count) -> rax: zeroed dword array
r_Alloc4:
        shl     edi, 2
        add     edi, 16
        jmp     Z_Malloc

R_InitTextures:
        push    rbx
        push    rbp
        push    r12
        push    r13
        push    r14
        push    r15
        sub     rsp, 32
        ; patch lookup
        mov     rdi, r_str_pnames
        call    W_CacheLumpName
        mov     rbx, rax
        mov     r12d, [rbx]                  ; nummappatches
        mov     edi, r12d
        call    r_Alloc4
        mov     [r_patchlookup], eax
        mov     r13, rax
        xor     r14d, r14d
.pl:    cmp     r14d, r12d
        jge     .pld
        lea     rdi, [rbx+4+r14*8]
        call    W_CheckNumForName
        mov     [r13+r14*4], eax
        inc     r14d
        jmp     .pl
.pld:   mov     edi, [numlumps]
        call    r_Alloc4
        mov     [r_patchcopy], eax
        ; TEXTURE1 / TEXTURE2
        mov     rdi, r_str_tex1
        call    W_GetNumForName
        mov     ebx, eax
        mov     edi, eax
        call    W_LumpLength
        mov     [rsp+4], eax                 ; maxoff1
        mov     edi, ebx
        call    W_CacheLumpNum
        mov     [rsp], eax                   ; maptex1
        mov     ecx, [rax]
        mov     [rsp+8], ecx                 ; numtextures1
        mov     dword [rsp+12], 0            ; maptex2
        mov     dword [rsp+16], 0            ; maxoff2
        mov     dword [rsp+20], 0            ; numtextures2
        mov     rdi, r_str_tex2
        call    W_CheckNumForName
        cmp     eax, -1
        je      .not2
        mov     ebx, eax
        mov     edi, eax
        call    W_LumpLength
        mov     [rsp+16], eax
        mov     edi, ebx
        call    W_CacheLumpNum
        mov     [rsp+12], eax
        mov     ecx, [rax]
        mov     [rsp+20], ecx
.not2:  mov     eax, [rsp+8]
        add     eax, [rsp+20]
        mov     [numtextures], eax
        mov     edi, eax
        call    r_Alloc4
        mov     [textures], eax
        mov     edi, [numtextures]
        call    r_Alloc4
        mov     [texturecolumnlump], eax
        mov     edi, [numtextures]
        call    r_Alloc4
        mov     [texturecolumnofs], eax
        mov     edi, [numtextures]
        call    r_Alloc4
        mov     [texturecomposite], eax
        mov     edi, [numtextures]
        call    r_Alloc4
        mov     [texturecompositesize], eax
        mov     edi, [numtextures]
        call    r_Alloc4
        mov     [texturewidthmask], eax
        mov     edi, [numtextures]
        call    r_Alloc4
        mov     [textureheight], eax
        ; textures
        mov     r15d, [rsp]                  ; maptex
        mov     ebp, [rsp+4]                 ; maxoff
        lea     r14, [r15+4]                 ; directory
        xor     r12d, r12d                   ; i
.tx:    cmp     r12d, [numtextures]
        jge     .txd
        cmp     r12d, [rsp+8]
        jne     .same
        mov     r15d, [rsp+12]
        mov     ebp, [rsp+16]
        lea     r14, [r15+4]
.same:  mov     eax, [r14]
        add     r14, 4
        cmp     eax, ebp
        jle     .offok
        mov     rdi, r_str_baddir
        xor     esi, esi
        call    r_ErrorName
.offok: movsxd  rax, eax
        lea     rbx, [r15+rax]               ; mtexture
        movsx   edi, word [rbx+20]           ; patchcount
        mov     [rsp+24], edi
        imul    edi, edi, 12
        add     edi, R_TX_PATCHES
        call    Z_Malloc
        mov     r13, rax                     ; texture
        mov     ecx, [textures]
        mov     [rcx+r12*4], eax
        mov     rax, [rbx]
        mov     [r13+R_TX_NAME], rax
        movsx   eax, word [rbx+12]
        mov     [r13+R_TX_WIDTH], eax
        movsx   eax, word [rbx+14]
        mov     [r13+R_TX_HEIGHT], eax
        mov     eax, [rsp+24]
        mov     [r13+R_TX_PATCHCOUNT], eax
        xor     ecx, ecx
.pt:    cmp     ecx, [rsp+24]
        jge     .ptd
        imul    edx, ecx, 10
        lea     rdx, [rbx+22+rdx]            ; mpatch
        imul    r8d, ecx, 12
        movsx   eax, word [rdx]
        mov     [r13+R_TX_PATCHES+r8], eax
        movsx   eax, word [rdx+2]
        mov     [r13+R_TX_PATCHES+r8+4], eax
        movsx   rax, word [rdx+4]
        mov     r9d, [r_patchlookup]
        mov     eax, [r9+rax*4]
        mov     [r13+R_TX_PATCHES+r8+8], eax
        cmp     eax, -1
        jne     .pok
        mov     rdi, r_str_misspatch
        mov     rsi, r13
        call    r_ErrorName
.pok:   inc     ecx
        jmp     .pt
.ptd:   mov     edi, [r13+R_TX_WIDTH]
        call    r_Alloc4
        mov     ecx, [texturecolumnlump]
        mov     [rcx+r12*4], eax
        mov     edi, [r13+R_TX_WIDTH]
        call    r_Alloc4
        mov     ecx, [texturecolumnofs]
        mov     [rcx+r12*4], eax
        mov     ecx, 1
.wm:    lea     eax, [rcx+rcx]
        cmp     eax, [r13+R_TX_WIDTH]
        jg      .wmd
        mov     ecx, eax
        jmp     .wm
.wmd:   dec     ecx
        mov     eax, [texturewidthmask]
        mov     [rax+r12*4], ecx
        mov     eax, [r13+R_TX_HEIGHT]
        shl     eax, 16
        mov     ecx, [textureheight]
        mov     [rcx+r12*4], eax
        inc     r12d
        jmp     .tx
.txd:   xor     r12d, r12d
.gl:    cmp     r12d, [numtextures]
        jge     .gld
        mov     edi, r12d
        call    R_GenerateLookup
        inc     r12d
        jmp     .gl
.gld:   mov     edi, [numtextures]
        inc     edi
        call    r_Alloc4
        mov     [texturetranslation], eax
        xor     ecx, ecx
.tt:    cmp     ecx, [numtextures]
        jg      .ttd
        mov     [rax+rcx*4], ecx
        inc     ecx
        jmp     .tt
.ttd:   add     rsp, 32
        pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbp
        pop     rbx
        ret

; r_PatchCopy(edi = lump) -> rax: copy of the lump followed by zeros
r_PatchCopy:
        mov     eax, [r_patchcopy]
        mov     ecx, [rax+rdi*4]
        test    ecx, ecx
        jnz     .have
        push    rbx
        push    r12
        mov     ebx, edi
        call    W_LumpLength
        mov     r12d, eax
        lea     edi, [rax+512]
        call    Z_Malloc
        push    rax
        mov     edi, ebx
        call    W_CacheLumpNum
        mov     rsi, rax
        mov     rdi, [rsp]
        mov     ecx, r12d
        rep movsb
        pop     rax
        mov     ecx, [r_patchcopy]
        mov     [rcx+rbx*4], eax
        pop     r12
        pop     rbx
        ret
.have:  mov     eax, ecx
        ret

; R_GenerateLookup(edi = texnum)
R_GenerateLookup:
        push    rbx
        push    rbp
        push    r12
        push    r13
        push    r14
        push    r15
        mov     r12d, edi
        mov     eax, [textures]
        mov     ebx, [rax+r12*4]             ; texture
        mov     eax, [texturecolumnlump]
        mov     r13d, [rax+r12*4]            ; collump
        mov     eax, [texturecolumnofs]
        mov     r14d, [rax+r12*4]            ; colofs
        mov     eax, [texturecompositesize]
        mov     dword [rax+r12*4], 0
        mov     edi, r_patchcount
        mov     ecx, 65536/4
        xor     eax, eax
        rep stosd
        xor     ebp, ebp                     ; patch index
.p:     cmp     ebp, [rbx+R_TX_PATCHCOUNT]
        jge     .pd
        imul    r15d, ebp, 12
        add     r15, rbx                     ; texpatch - R_TX_PATCHES
        mov     edi, [r15+R_TX_PATCHES+8]
        call    r_PatchCopy
        mov     r8, rax                      ; realpatch
        mov     r9d, [r15+R_TX_PATCHES]      ; x1
        movsx   r10d, word [r8]
        add     r10d, r9d                    ; x2
        cmp     r10d, [rbx+R_TX_WIDTH]
        jle     .x2
        mov     r10d, [rbx+R_TX_WIDTH]
.x2:    xor     ecx, ecx
        test    r9d, r9d
        cmovns  ecx, r9d                     ; x
        mov     r11d, [r15+R_TX_PATCHES+8]   ; lump
.x:     cmp     ecx, r10d
        jge     .xd
        inc     byte [r_patchcount+rcx]
        mov     [r13+rcx*4], r11d
        mov     eax, ecx
        sub     eax, r9d
        mov     eax, [r8+8+rax*4]
        add     eax, 3
        and     eax, 0xffff
        mov     [r14+rcx*4], eax
        inc     ecx
        jmp     .x
.xd:    inc     ebp
        jmp     .p
.pd:    xor     ecx, ecx
.c:     cmp     ecx, [rbx+R_TX_WIDTH]
        jge     .ret
        movzx   eax, byte [r_patchcount+rcx]
        test    eax, eax
        jz      .nopatch
        cmp     eax, 1
        je      .cn
        mov     dword [r13+rcx*4], -1
        mov     edx, [texturecompositesize]
        mov     eax, [rdx+r12*4]
        mov     r8d, eax
        and     r8d, 0xffff
        mov     [r14+rcx*4], r8d
        mov     r8d, 0x10000
        sub     r8d, [rbx+R_TX_HEIGHT]
        cmp     eax, r8d
        jle     .ok64
        mov     rdi, r_str_64k
        mov     rsi, rbx
        call    r_ErrorName
.ok64:  add     eax, [rbx+R_TX_HEIGHT]
        mov     [rdx+r12*4], eax
.cn:    inc     ecx
        jmp     .c
.nopatch:
        mov     rdi, r_str_nopatchcol
        call    I_Print
        sub     rsp, 16
        mov     rax, [rbx+R_TX_NAME]
        mov     [rsp], rax
        mov     byte [rsp+8], 0
        mov     rdi, rsp
        call    I_Print
        add     rsp, 16
        mov     rdi, r_str_closenl
        call    I_Print
.ret:   pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbp
        pop     rbx
        ret

; R_GenerateComposite(edi = texnum)
R_GenerateComposite:
        push    rbx
        push    rbp
        push    r12
        push    r13
        push    r14
        push    r15
        mov     r12d, edi
        mov     eax, [texturecompositesize]
        mov     ebx, [rax+r12*4]
        add     ebx, 7
        and     ebx, ~7                      ; n
        lea     edi, [rbx+24+512]
        call    Z_Malloc
        mov     ecx, [texturecomposite]
        mov     [rcx+r12*4], eax
        mov     r13, rax                     ; block
        lea     ecx, [rbx+40]
        mov     [r13+rbx], ecx
        mov     dword [r13+rbx+16], 1
        mov     dword [r13+rbx+20], 0x1d4a11
        mov     eax, [textures]
        mov     ebx, [rax+r12*4]             ; texture
        mov     eax, [texturecolumnlump]
        mov     r14d, [rax+r12*4]            ; collump
        mov     eax, [texturecolumnofs]
        mov     r15d, [rax+r12*4]            ; colofs
        xor     ebp, ebp
.p:     cmp     ebp, [rbx+R_TX_PATCHCOUNT]
        jge     .pd
        imul    eax, ebp, 12
        add     rax, rbx
        push    rax                          ; [rsp] = texpatch - R_TX_PATCHES
        mov     edi, [rax+R_TX_PATCHES+8]
        call    r_PatchCopy
        mov     rdx, [rsp]
        push    rax                          ; [rsp] = realpatch, [rsp+8] = texpatch
        mov     r9d, [rdx+R_TX_PATCHES]      ; x1
        movsx   r10d, word [rax]
        add     r10d, r9d                    ; x2
        cmp     r10d, [rbx+R_TX_WIDTH]
        jle     .x2
        mov     r10d, [rbx+R_TX_WIDTH]
.x2:    xor     ecx, ecx
        test    r9d, r9d
        cmovns  ecx, r9d
.x:     cmp     ecx, r10d
        jge     .xd
        cmp     dword [r14+rcx*4], 0
        jge     .xn
        ; R_DrawColumnInCache(patchcol, block+colofs[x], originy, height)
        mov     rax, [rsp]
        mov     edx, ecx
        sub     edx, r9d
        movsxd  rdx, dword [rax+8+rdx*4]
        add     rdx, rax                     ; patch column
        mov     edi, [r15+rcx*4]
        add     rdi, r13                     ; cache
        mov     rsi, [rsp+8]
        mov     esi, [rsi+R_TX_PATCHES+4]    ; originy
        mov     r8d, [rbx+R_TX_HEIGHT]
.post:  movzx   eax, byte [rdx]
        cmp     eax, 0xff
        je      .xn
        movzx   r11d, byte [rdx+1]           ; count
        add     eax, esi                     ; position
        jns     .pos
        add     r11d, eax
        xor     eax, eax
.pos:   lea     r12d, [rax+r11]
        cmp     r12d, r8d
        jle     .cnt
        mov     r11d, r8d
        sub     r11d, eax
.cnt:   test    r11d, r11d
        jle     .pn
        push    rcx
        push    rsi
        push    rdi
        lea     rsi, [rdx+3]
        add     rdi, rax
        mov     ecx, r11d
        rep movsb
        pop     rdi
        pop     rsi
        pop     rcx
.pn:    movzx   eax, byte [rdx+1]
        lea     rdx, [rdx+rax+4]
        jmp     .post
.xn:    inc     ecx
        jmp     .x
.xd:    add     rsp, 16
        inc     ebp
        jmp     .p
.pd:    pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbp
        pop     rbx
        ret

; R_GetColumn(edi = tex, esi = col) -> rax pointer to the column's first pixel
R_GetColumn:
        mov     eax, [texturewidthmask]
        and     esi, [rax+rdi*4]
        mov     eax, [texturecolumnofs]
        mov     eax, [rax+rdi*4]
        mov     r8d, [rax+rsi*4]             ; ofs
        mov     eax, [texturecolumnlump]
        mov     eax, [rax+rdi*4]
        mov     eax, [rax+rsi*4]             ; lump
        test    eax, eax
        jle     .comp
        mov     ecx, [r_patchcopy]
        mov     eax, [rcx+rax*4]
        add     eax, r8d
        ret
.comp:  mov     eax, [texturecomposite]
        mov     eax, [rax+rdi*4]
        test    eax, eax
        jnz     .have
        push    rdi
        push    r8
        call    R_GenerateComposite
        pop     r8
        pop     rdi
        mov     eax, [texturecomposite]
        mov     eax, [rax+rdi*4]
.have:  add     eax, r8d
        ret

; r_MaskedColumn(edi = tex, esi = col) -> rax = strip list (3 bytes before the
; first pixel) or 0 if nothing is drawn; sets r_maskedlimit
r_MaskedColumn:
        mov     dword [r_maskedlimit], 0xffffffff
        mov     eax, [texturewidthmask]
        and     esi, [rax+rdi*4]
        mov     eax, [texturecolumnlump]
        mov     eax, [rax+rdi*4]
        cmp     dword [rax+rsi*4], 0
        jg      .patch
        push    rdi
        push    rsi
        call    R_GetColumn                  ; makes the composite
        pop     rsi
        pop     rdi
        mov     ecx, [texturecolumnofs]
        mov     ecx, [rcx+rdi*4]
        cmp     dword [rcx+rsi*4], 0
        je      .none
        mov     ecx, [texturecomposite]
        mov     ecx, [rcx+rdi*4]
        mov     edx, [texturecompositesize]
        add     ecx, [rdx+rdi*4]
        mov     [r_maskedlimit], ecx
        sub     eax, 3
        ret
.patch: call    R_GetColumn
        sub     eax, 3
        ret
.none:  xor     eax, eax
        ret

R_InitFlats:
        mov     rdi, r_str_fstart
        call    W_GetNumForName
        inc     eax
        mov     [firstflat], eax
        mov     rdi, r_str_fend
        call    W_GetNumForName
        dec     eax
        mov     [lastflat], eax
        sub     eax, [firstflat]
        inc     eax
        mov     [numflats], eax
        mov     edi, eax
        inc     edi
        call    r_Alloc4
        mov     [flattranslation], eax
        xor     ecx, ecx
.l:     cmp     ecx, [numflats]
        jg      .d
        mov     [rax+rcx*4], ecx
        inc     ecx
        jmp     .l
.d:     ret

R_InitSpriteLumps:
        push    rbx
        push    r12
        mov     rdi, r_str_sstart
        call    W_GetNumForName
        inc     eax
        mov     [firstspritelump], eax
        mov     rdi, r_str_send
        call    W_GetNumForName
        dec     eax
        mov     [lastspritelump], eax
        sub     eax, [firstspritelump]
        inc     eax
        mov     [numspritelumps], eax
        mov     edi, eax
        call    r_Alloc4
        mov     [spritewidth], eax
        mov     edi, [numspritelumps]
        call    r_Alloc4
        mov     [spriteoffset], eax
        mov     edi, [numspritelumps]
        call    r_Alloc4
        mov     [spritetopoffset], eax
        xor     ebx, ebx
.l:     cmp     ebx, [numspritelumps]
        jge     .d
        mov     edi, ebx
        add     edi, [firstspritelump]
        call    W_CacheLumpNum
        movsx   ecx, word [rax]
        shl     ecx, 16
        mov     edx, [spritewidth]
        mov     [rdx+rbx*4], ecx
        movsx   ecx, word [rax+4]
        shl     ecx, 16
        mov     edx, [spriteoffset]
        mov     [rdx+rbx*4], ecx
        movsx   ecx, word [rax+6]
        shl     ecx, 16
        mov     edx, [spritetopoffset]
        mov     [rdx+rbx*4], ecx
        inc     ebx
        jmp     .l
.d:     pop     r12
        pop     rbx
        ret

R_InitColormaps:
        push    rbx
        push    r12
        mov     rdi, r_str_colormap
        call    W_GetNumForName
        mov     ebx, eax
        mov     edi, eax
        call    W_LumpLength
        mov     r12d, eax
        cmp     r12d, 34*256
        jle     .s
        mov     r12d, 34*256
.s:     mov     edi, 34*256+256
        call    Z_Malloc
        add     eax, 255
        and     eax, ~255
        mov     [colormaps], eax
        mov     edi, ebx
        call    W_CacheLumpNum
        mov     rsi, rax
        mov     edi, [colormaps]
        mov     ecx, r12d
        test    ecx, ecx
        jle     .d
        rep movsb
.d:     pop     r12
        pop     rbx
        ret

; R_FlatNumForName(rdi = name) -> eax
R_FlatNumForName:
        push    rdi
        call    W_CheckNumForName
        pop     rsi
        cmp     eax, -1
        je      .err
        sub     eax, [firstflat]
        ret
.err:   mov     rdi, r_str_flatnf
        call    r_ErrorName

; R_CheckTextureNumForName(rdi = name) -> eax number or -1
R_CheckTextureNumForName:
        xor     eax, eax
        cmp     byte [rdi], '-'
        je      .ret
        push    rbx
        xor     ebx, ebx
.l:     cmp     ebx, [numtextures]
        jge     .nf
        mov     eax, [textures]
        mov     esi, [rax+rbx*4]             ; texture name at offset 0
        xor     ecx, ecx
.c:     movzx   eax, byte [rsi+rcx]
        movzx   edx, byte [rdi+rcx]
        cmp     al, 'a'
        jb      .u1
        cmp     al, 'z'
        ja      .u1
        sub     al, 32
.u1:    cmp     dl, 'a'
        jb      .u2
        cmp     dl, 'z'
        ja      .u2
        sub     dl, 32
.u2:    cmp     al, dl
        jne     .next
        test    al, al
        jz      .found
        inc     ecx
        cmp     ecx, 8
        jb      .c
.found: mov     eax, ebx
        pop     rbx
        ret
.next:  inc     ebx
        jmp     .l
.nf:    mov     eax, -1
        pop     rbx
.ret:   ret

; R_TextureNumForName(rdi = name) -> eax
R_TextureNumForName:
        push    rdi
        call    R_CheckTextureNumForName
        pop     rsi
        cmp     eax, -1
        je      .err
        ret
.err:   mov     rdi, r_str_texnf
        call    r_ErrorName

; ---------------------------------------------------------------------
; f_wipe.c -- screen melt
; ---------------------------------------------------------------------

; wipe_StartScreen(x, y, width, height)
wipe_StartScreen:
        mov     edi, [screens+8]
        call    I_ReadScreen
        xor     eax, eax
        ret

; wipe_EndScreen(x, y, width, height)
wipe_EndScreen:
        push    rbx
        push    r12
        push    r13
        push    r14
        mov     ebx, edi
        mov     r12d, esi
        mov     r13d, edx
        mov     r14d, ecx
        mov     edi, [screens+12]
        call    I_ReadScreen
        mov     edi, ebx
        mov     esi, r12d
        xor     edx, edx
        mov     ecx, r13d
        mov     r8d, r14d
        mov     r9d, [screens+8]
        call    V_DrawBlock
        xor     eax, eax
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; wipe_ScreenWipe(wipeno, x, y, width, height, ticks) -> eax 1 when done
wipe_ScreenWipe:
        push    rbx
        push    r12
        push    r13
        mov     r12d, r9d                    ; ticks
        cmp     dword [r_wipe_go], 0
        jne     .run
        mov     dword [r_wipe_go], 1
        ; wipe_initMelt: the start screen goes to the shown screen
        mov     esi, [screens+8]
        mov     edi, [screens]
        mov     ecx, SCREENWIDTH*SCREENHEIGHT/8
        rep movsq
        call    M_Random
        xor     edx, edx
        mov     ecx, 16
        div     ecx
        neg     edx
        mov     [r_wipe_y], edx
        mov     ebx, 1
.ri:    call    M_Random
        xor     edx, edx
        mov     ecx, 3
        div     ecx
        dec     edx
        add     edx, [r_wipe_y+rbx*4-4]
        cmp     edx, 0
        jle     .r1
        xor     edx, edx
        jmp     .r2
.r1:    cmp     edx, -16
        jne     .r2
        mov     edx, -15
.r2:    mov     [r_wipe_y+rbx*4], edx
        inc     ebx
        cmp     ebx, SCREENWIDTH
        jl      .ri
.run:   ; wipe_doMelt
        mov     r13d, 1                      ; done
.tick:  test    r12d, r12d
        jz      .end
        dec     r12d
        xor     ebx, ebx                     ; band i
.band:  cmp     ebx, SCREENWIDTH/2
        jge     .tick
        mov     eax, [r_wipe_y+rbx*4]
        test    eax, eax
        jns     .pos
        inc     eax
        mov     [r_wipe_y+rbx*4], eax
        xor     r13d, r13d
        jmp     .nb
.pos:   cmp     eax, SCREENHEIGHT
        jge     .nb
        mov     ecx, 8
        cmp     eax, 16
        jge     .dy
        lea     ecx, [rax+1]
.dy:    lea     edx, [rax+rcx]
        cmp     edx, SCREENHEIGHT
        jl      .dyok
        mov     ecx, SCREENHEIGHT
        sub     ecx, eax
.dyok:  ; copy rows y .. y+dy-1 of the end screen
        imul    edx, eax, SCREENWIDTH
        lea     edx, [rdx+rbx*2]
        mov     esi, [screens+12]
        add     rsi, rdx
        mov     edi, [screens]
        add     rdi, rdx
        mov     r8d, ecx
.c1:    mov     r9w, [rsi]
        mov     [rdi], r9w
        add     rsi, SCREENWIDTH
        add     rdi, SCREENWIDTH
        dec     r8d
        jnz     .c1
        add     eax, ecx
        mov     [r_wipe_y+rbx*4], eax
        ; then the start screen, moved down by y
        mov     r8d, SCREENHEIGHT
        sub     r8d, eax
        jle     .c2d
        lea     esi, [rbx*2]
        add     esi, [screens+8]
        imul    edx, eax, SCREENWIDTH
        lea     edx, [rdx+rbx*2]
        mov     edi, [screens]
        add     rdi, rdx
.c2:    mov     r9w, [rsi]
        mov     [rdi], r9w
        add     rsi, SCREENWIDTH
        add     rdi, SCREENWIDTH
        dec     r8d
        jnz     .c2
.c2d:   xor     r13d, r13d
.nb:    inc     ebx
        jmp     .band
.end:   test    r13d, r13d
        jz      .notdone
        mov     dword [r_wipe_go], 0
.notdone:
        mov     eax, r13d
        pop     r13
        pop     r12
        pop     rbx
        ret
