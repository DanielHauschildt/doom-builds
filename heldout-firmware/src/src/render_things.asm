; =====================================================================
; render_things.asm -- r_things.c   (chapter 03 §4.5, 09 §8, §9, §11, §12)
; =====================================================================
section .data
r_str_badframe: db 'R_ProjectSprite: invalid sprite frame',0
r_str_badpframe: db 'R_DrawPSprite: invalid sprite frame',0
r_str_badcol:   db 'R_DrawSpriteRange: bad texturecolumn',0
r_str_badchar:  db 'R_InstallSpriteLump: Bad frame characters in lump ',0
r_str_multirot: db 'R_InitSprites: Sprite has multiple rot=0 lumps: ',0
r_str_rotand0:  db 'R_InitSprites: Sprite has rotations and a rot=0 lump: ',0
r_str_twolumps: db 'R_InitSprites: Sprite has two lumps mapped to one view: ',0
r_str_nopatch:  db 'R_InitSprites: No patches found for a frame of ',0
r_str_missrot:  db 'R_InitSprites: Sprite is missing rotations: ',0

section .text

R_ClearSprites:
        mov     dword [vissprite_p], vissprites
        ret

; R_AddSprites(rdi = sector)
R_AddSprites:
        mov     eax, [validcount]
        cmp     [rdi+sector.validcount], eax
        je      .ret
        mov     [rdi+sector.validcount], eax
        push    rbx
        mov     rbx, rdi
        mov     rsi, rdi
        xor     edi, edi
        call    r_WallLights
        mov     [spritelights], eax
        mov     ebx, [rbx+sector.thinglist]
.l:     test    ebx, ebx
        jz      .d
        mov     rdi, rbx
        call    R_ProjectSprite
        mov     ebx, [rbx+mobj.snext]
        jmp     .l
.d:     pop     rbx
.ret:   ret

; R_ProjectSprite(rdi = thing)
R_ProjectSprite:
        push    rbx
        push    rbp
        push    r12
        push    r13
        push    r14
        push    r15
        mov     rbx, rdi
        mov     r8d, [rbx+mobj.x]
        sub     r8d, [viewx]                 ; tr_x
        mov     r9d, [rbx+mobj.y]
        sub     r9d, [viewy]                 ; tr_y
        mov     eax, r8d
        imul    dword [viewcos]
        shrd    eax, edx, 16
        mov     r13d, eax                    ; gxt
        mov     eax, r9d
        imul    dword [viewsin]
        shrd    eax, edx, 16
        add     r13d, eax                    ; tz = gxt - (-..)
        cmp     r13d, R_MINZ
        jl      .ret
        mov     eax, r9d
        imul    dword [viewcos]
        shrd    eax, edx, 16
        mov     r14d, eax                    ; gyt
        mov     eax, r8d
        imul    dword [viewsin]
        shrd    eax, edx, 16
        sub     r14d, eax                    ; gyt + gxt  (gxt = -tr_x*sin)
        neg     r14d                         ; tx
        mov     edi, [projection]
        mov     esi, r13d
        call    FixedDiv
        mov     r12d, eax                    ; xscale
        mov     eax, r14d
        neg     eax
        cmovs   eax, r14d                    ; abs(tx)
        mov     ecx, r13d
        shl     ecx, 2
        cmp     eax, ecx
        jg      .ret
        ; sprite frame
        mov     eax, [rbx+mobj.sprite]
        mov     ecx, [sprites]
        lea     rcx, [rcx+rax*8]
        mov     eax, [rbx+mobj.frame]
        and     eax, FF_FRAMEMASK
        cmp     eax, [rcx]
        jl      .fok
        mov     rdi, r_str_badframe
        xor     esi, esi
        call    r_ErrorName
.fok:   imul    eax, eax, R_SF_SIZE
        add     eax, [rcx+4]
        mov     r15, rax                     ; sprframe
        xor     ebp, ebp                     ; rot index
        cmp     dword [r15+R_SF_ROTATE], 0
        je      .norot
        mov     edi, [rbx+mobj.x]
        mov     esi, [rbx+mobj.y]
        call    R_PointToAngle
        sub     eax, [rbx+mobj.angle]
        add     eax, 0x90000000
        shr     eax, 29
        mov     ebp, eax
.norot: mov     eax, [r15+R_SF_FLIP+rbp*4]
        push    rax                          ; flip
        movsxd  r15, dword [r15+R_SF_LUMP+rbp*4]  ; lump
        mov     ecx, [spriteoffset]
        sub     r14d, [rcx+r15*4]
        mov     eax, r14d
        imul    r12d
        shrd    eax, edx, 16
        add     eax, [centerxfrac]
        sar     eax, 16
        mov     ebp, eax                     ; x1
        cmp     ebp, [viewwidth]
        jg      .retp
        mov     ecx, [spritewidth]
        add     r14d, [rcx+r15*4]
        mov     eax, r14d
        imul    r12d
        shrd    eax, edx, 16
        add     eax, [centerxfrac]
        sar     eax, 16
        dec     eax
        mov     r14d, eax                    ; x2
        test    eax, eax
        js      .retp
        mov     edi, [vissprite_p]
        cmp     edi, vissprites+R_MAXVISSPRITES*R_VS_SIZE
        jae     .retp
        lea     eax, [rdi+R_VS_SIZE]
        mov     [vissprite_p], eax
        mov     eax, [rbx+mobj.flags]
        mov     [rdi+R_VS_FLAGS], eax
        mov     eax, r12d
        mov     ecx, [detailshift]
        shl     eax, cl
        mov     [rdi+R_VS_SCALE], eax
        mov     eax, [rbx+mobj.x]
        mov     [rdi+R_VS_GX], eax
        mov     eax, [rbx+mobj.y]
        mov     [rdi+R_VS_GY], eax
        mov     eax, [rbx+mobj.z]
        mov     [rdi+R_VS_GZ], eax
        mov     ecx, [spritetopoffset]
        add     eax, [rcx+r15*4]
        mov     [rdi+R_VS_GZT], eax
        sub     eax, [viewz]
        mov     [rdi+R_VS_TEXMID], eax
        xor     eax, eax
        test    ebp, ebp
        cmovns  eax, ebp
        mov     [rdi+R_VS_X1], eax
        mov     eax, [viewwidth]
        dec     eax
        cmp     r14d, eax
        cmovl   eax, r14d
        mov     [rdi+R_VS_X2], eax
        push    rdi
        mov     edi, FRACUNIT
        mov     esi, r12d
        call    FixedDiv                     ; iscale
        pop     rdi
        pop     rcx                          ; flip
        test    ecx, ecx
        jz      .nf
        mov     ecx, [spritewidth]
        mov     ecx, [rcx+r15*4]
        dec     ecx
        mov     [rdi+R_VS_STARTFRAC], ecx
        neg     eax
        mov     [rdi+R_VS_XISCALE], eax
        jmp     .sf
.nf:    mov     dword [rdi+R_VS_STARTFRAC], 0
        mov     [rdi+R_VS_XISCALE], eax
.sf:    mov     ecx, [rdi+R_VS_X1]
        cmp     ecx, ebp
        jle     .nx
        sub     ecx, ebp
        imul    ecx, eax
        add     [rdi+R_VS_STARTFRAC], ecx
.nx:    mov     [rdi+R_VS_PATCH], r15d
        mov     eax, [rbx+mobj.flags]
        test    eax, MF_SHADOW
        jz      .ns
        xor     eax, eax
        jmp     .cm
.ns:    mov     eax, [fixedcolormap]
        test    eax, eax
        jnz     .cm
        mov     eax, [colormaps]
        test    dword [rbx+mobj.frame], FF_FULLBRIGHT
        jnz     .cm
        mov     eax, r12d
        mov     ecx, 12
        sub     ecx, [detailshift]
        sar     eax, cl
        cmp     eax, R_MAXLIGHTSCALE
        jb      .li
        mov     eax, R_MAXLIGHTSCALE-1
.li:    mov     ecx, [spritelights]
        mov     eax, [rcx+rax*4]
.cm:    mov     [rdi+R_VS_COLORMAP], eax
        jmp     .ret
.retp:  pop     rax
.ret:   pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbp
        pop     rbx
        ret

; R_DrawMaskedColumn(rdi = column (strip list))
R_DrawMaskedColumn:
        push    rbx
        push    r12
        push    r13
        mov     rbx, rdi
        mov     r12d, [dc_texturemid]        ; basetexturemid
.l:     movzx   r13d, byte [rbx]             ; topdelta
        cmp     r13d, 0xff
        je      .d
        cmp     ebx, [r_maskedlimit]
        jae     .d
        mov     eax, [spryscale]
        imul    eax, r13d
        add     eax, [sprtopscreen]          ; topscreen
        movzx   ecx, byte [rbx+1]
        imul    ecx, [spryscale]
        add     ecx, eax                     ; bottomscreen
        add     eax, FRACUNIT-1
        sar     eax, 16                      ; yl
        dec     ecx
        sar     ecx, 16                      ; yh
        mov     edx, [dc_x]
        mov     esi, [mfloorclip]
        movsx   esi, word [rsi+rdx*2]
        cmp     ecx, esi
        jl      .a
        lea     ecx, [rsi-1]
.a:     mov     esi, [mceilingclip]
        movsx   esi, word [rsi+rdx*2]
        cmp     eax, esi
        jg      .b
        lea     eax, [rsi+1]
.b:     cmp     eax, ecx
        jg      .n
        mov     [dc_yl], eax
        mov     [dc_yh], ecx
        lea     eax, [rbx+3]
        mov     [dc_source], eax
        mov     eax, r13d
        shl     eax, 16
        mov     ecx, r12d
        sub     ecx, eax
        mov     [dc_texturemid], ecx
        mov     eax, [colfunc]
        call    rax
.n:     movzx   eax, byte [rbx+1]
        lea     rbx, [rbx+rax+4]
        jmp     .l
.d:     mov     [dc_texturemid], r12d
        pop     r13
        pop     r12
        pop     rbx
        ret

; R_DrawVisSprite(rdi = vis, esi = x1, edx = x2)
R_DrawVisSprite:
        push    rbx
        push    rbp
        push    r12
        push    r13
        push    r14
        mov     rbx, rdi
        mov     dword [r_maskedlimit], 0xffffffff
        mov     edi, [rbx+R_VS_PATCH]
        add     edi, [firstspritelump]
        call    W_CacheLumpNum
        mov     r14, rax                     ; patch
        mov     eax, [rbx+R_VS_COLORMAP]
        mov     [dc_colormap], eax
        test    eax, eax
        jnz     .nf
        mov     eax, [fuzzcolfunc]
        mov     [colfunc], eax
        jmp     .cf
.nf:    mov     eax, [rbx+R_VS_FLAGS]
        and     eax, MF_TRANSLATION
        jz      .cf
        shr     eax, MF_TRANSSHIFT-8
        add     eax, [translationtables]
        sub     eax, 256
        mov     [dc_translation], eax
        mov     eax, [transcolfunc]
        mov     [colfunc], eax
.cf:    mov     eax, [rbx+R_VS_XISCALE]
        mov     ecx, eax
        neg     ecx
        cmovs   ecx, eax
        mov     eax, ecx
        mov     ecx, [detailshift]
        sar     eax, cl
        mov     [dc_iscale], eax
        mov     eax, [rbx+R_VS_TEXMID]
        mov     [dc_texturemid], eax
        mov     r12d, [rbx+R_VS_STARTFRAC]   ; frac
        mov     ecx, [rbx+R_VS_SCALE]
        mov     [spryscale], ecx
        imul    ecx
        shrd    eax, edx, 16
        mov     ecx, [centeryfrac]
        sub     ecx, eax
        mov     [sprtopscreen], ecx
        mov     ebp, [rbx+R_VS_X1]
.l:     cmp     ebp, [rbx+R_VS_X2]
        jg      .d
        mov     [dc_x], ebp
        mov     eax, r12d
        sar     eax, 16
        js      .bad
        movsx   ecx, word [r14]
        cmp     eax, ecx
        jge     .bad
        mov     edi, [r14+8+rax*4]
        add     rdi, r14
        call    R_DrawMaskedColumn
        add     r12d, [rbx+R_VS_XISCALE]
        inc     ebp
        jmp     .l
.bad:   mov     rdi, r_str_badcol
        xor     esi, esi
        call    r_ErrorName
.d:     mov     eax, [basecolfunc]
        mov     [colfunc], eax
        pop     r14
        pop     r13
        pop     r12
        pop     rbp
        pop     rbx
        ret

; R_DrawSprite(rdi = vissprite)
R_DrawSprite:
        push    rbx
        push    rbp
        push    r12
        push    r13
        push    r14
        push    r15
        mov     rbx, rdi
        mov     ecx, [rbx+R_VS_X1]
.c0:    cmp     ecx, [rbx+R_VS_X2]
        jg      .c1
        mov     word [r_clipbot+rcx*2], -2
        mov     word [r_cliptop+rcx*2], -2
        inc     ecx
        jmp     .c0
.c1:    mov     ebp, [ds_p]
.ds:    sub     ebp, R_DS_SIZE
        cmp     ebp, drawsegs
        jb      .dsd
        mov     eax, [rbp+R_DS_X1]
        cmp     eax, [rbx+R_VS_X2]
        jg      .ds
        mov     eax, [rbp+R_DS_X2]
        cmp     eax, [rbx+R_VS_X1]
        jl      .ds
        cmp     dword [rbp+R_DS_SIL], 0
        jne     .use
        cmp     dword [rbp+R_DS_MASKED], 0
        je      .ds
.use:   mov     r12d, [rbp+R_DS_X1]          ; r1
        mov     eax, [rbx+R_VS_X1]
        cmp     r12d, eax
        cmovl   r12d, eax
        mov     r13d, [rbp+R_DS_X2]          ; r2
        mov     eax, [rbx+R_VS_X2]
        cmp     r13d, eax
        cmovg   r13d, eax
        mov     r14d, [rbp+R_DS_SCALE1]      ; lowscale
        mov     r15d, [rbp+R_DS_SCALE2]      ; scale
        cmp     r14d, r15d
        jle     .sc
        xchg    r14d, r15d
.sc:    mov     eax, [rbx+R_VS_SCALE]
        cmp     r15d, eax
        jl      .behind
        cmp     r14d, eax
        jge     .clip
        mov     edi, [rbx+R_VS_GX]
        mov     esi, [rbx+R_VS_GY]
        mov     edx, [rbp+R_DS_CURLINE]
        call    R_PointOnSegSide
        test    eax, eax
        jnz     .clip
.behind:
        cmp     dword [rbp+R_DS_MASKED], 0
        je      .ds
        mov     rdi, rbp
        mov     esi, r12d
        mov     edx, r13d
        call    R_RenderMaskedSegRange
        jmp     .ds
.clip:  mov     eax, [rbp+R_DS_SIL]
        mov     ecx, [rbx+R_VS_GZ]
        cmp     ecx, [rbp+R_DS_BSIL]
        jl      .s1
        and     eax, ~R_SIL_BOTTOM
.s1:    mov     ecx, [rbx+R_VS_GZT]
        cmp     ecx, [rbp+R_DS_TSIL]
        jg      .s2
        and     eax, ~R_SIL_TOP
.s2:    test    eax, eax
        jz      .ds
        mov     r8d, [rbp+R_DS_BOTCLIP]
        mov     r9d, [rbp+R_DS_TOPCLIP]
        mov     ecx, r12d
.cl:    cmp     ecx, r13d
        jg      .ds
        test    eax, R_SIL_BOTTOM
        jz      .cl2
        cmp     word [r_clipbot+rcx*2], -2
        jne     .cl2
        mov     dx, [r8+rcx*2]
        mov     [r_clipbot+rcx*2], dx
.cl2:   test    eax, R_SIL_TOP
        jz      .cl3
        cmp     word [r_cliptop+rcx*2], -2
        jne     .cl3
        mov     dx, [r9+rcx*2]
        mov     [r_cliptop+rcx*2], dx
.cl3:   inc     ecx
        jmp     .cl
.dsd:   mov     ecx, [rbx+R_VS_X1]
        mov     eax, [viewheight]
.c2:    cmp     ecx, [rbx+R_VS_X2]
        jg      .c3
        cmp     word [r_clipbot+rcx*2], -2
        jne     .c2a
        mov     [r_clipbot+rcx*2], ax
.c2a:   cmp     word [r_cliptop+rcx*2], -2
        jne     .c2b
        mov     word [r_cliptop+rcx*2], -1
.c2b:   inc     ecx
        jmp     .c2
.c3:    mov     dword [mfloorclip], r_clipbot
        mov     dword [mceilingclip], r_cliptop
        mov     rdi, rbx
        mov     esi, [rbx+R_VS_X1]
        mov     edx, [rbx+R_VS_X2]
        call    R_DrawVisSprite
        pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbp
        pop     rbx
        ret

; R_SortVisSprites: r_vsorder = vissprites by scale, stable (first looked at first)
R_SortVisSprites:
        mov     eax, vissprites
        xor     ecx, ecx                     ; count
.f:     cmp     eax, [vissprite_p]
        jae     .s
        ; insertion: j = ecx; while j>0 && order[j-1].scale > this.scale: shift
        mov     edx, ecx
        mov     r8d, [rax+R_VS_SCALE]
.i:     test    edx, edx
        jz      .put
        mov     r9d, [r_vsorder+rdx*4-4]
        cmp     [r9+R_VS_SCALE], r8d
        jle     .put
        mov     [r_vsorder+rdx*4], r9d
        dec     edx
        jmp     .i
.put:   mov     [r_vsorder+rdx*4], eax
        inc     ecx
        add     eax, R_VS_SIZE
        jmp     .f
.s:     mov     eax, ecx
        ret

; R_DrawMasked
R_DrawMasked:
        push    rbx
        push    r12
        call    R_SortVisSprites
        mov     r12d, eax
        xor     ebx, ebx
.sp:    cmp     ebx, r12d
        jge     .segs
        mov     edi, [r_vsorder+rbx*4]
        call    R_DrawSprite
        inc     ebx
        jmp     .sp
.segs:  mov     ebx, [ds_p]
.ds:    sub     ebx, R_DS_SIZE
        cmp     ebx, drawsegs
        jb      .psp
        cmp     dword [rbx+R_DS_MASKED], 0
        je      .ds
        mov     rdi, rbx
        mov     esi, [rbx+R_DS_X1]
        mov     edx, [rbx+R_DS_X2]
        call    R_RenderMaskedSegRange
        jmp     .ds
.psp:   cmp     dword [viewangleoffset], 0
        jne     .r
        call    R_DrawPlayerSprites
.r:     pop     r12
        pop     rbx
        ret

; R_DrawPlayerSprites
R_DrawPlayerSprites:
        push    rbx
        push    r12
        mov     ebx, [viewplayer]
        mov     eax, [rbx+player.mo]
        mov     eax, [rax+mobj.subsector]
        mov     esi, [rax+subsector.sector]
        xor     edi, edi
        call    r_WallLights
        mov     [spritelights], eax
        mov     dword [mfloorclip], screenheightarray
        mov     dword [mceilingclip], negonearray
        xor     r12d, r12d
.l:     lea     rdi, [rbx+player.psprites]
        imul    eax, r12d, pspdef_size
        add     rdi, rax
        cmp     dword [rdi+pspdef.state], 0
        je      .n
        call    R_DrawPSprite
.n:     inc     r12d
        cmp     r12d, NUMPSPRITES
        jl      .l
        pop     r12
        pop     rbx
        ret

; R_DrawPSprite(rdi = psp)
R_DrawPSprite:
        push    rbx
        push    rbp
        push    r12
        push    r13
        push    r14
        mov     rbx, rdi
        mov     edx, [rbx+pspdef.state]
        mov     eax, [rdx+state_t.sprite]
        mov     ecx, [sprites]
        lea     rcx, [rcx+rax*8]
        mov     eax, [rdx+state_t.frame]
        and     eax, FF_FRAMEMASK
        cmp     eax, [rcx]
        jl      .fok
        mov     rdi, r_str_badpframe
        xor     esi, esi
        call    r_ErrorName
.fok:   imul    eax, eax, R_SF_SIZE
        add     eax, [rcx+4]
        movsxd  r13, dword [rax+R_SF_LUMP]  ; lump
        mov     r14d, [rax+R_SF_FLIP]        ; flip
        mov     ebp, [rbx+pspdef.sx]
        sub     ebp, 160*FRACUNIT
        mov     ecx, [spriteoffset]
        sub     ebp, [rcx+r13*4]             ; tx
        mov     eax, ebp
        imul    dword [pspritescale]
        shrd    eax, edx, 16
        add     eax, [centerxfrac]
        sar     eax, 16
        mov     r12d, eax                    ; x1
        cmp     eax, [viewwidth]
        jg      .ret
        mov     ecx, [spritewidth]
        add     ebp, [rcx+r13*4]
        mov     eax, ebp
        imul    dword [pspritescale]
        shrd    eax, edx, 16
        add     eax, [centerxfrac]
        sar     eax, 16
        dec     eax                          ; x2
        js      .ret
        mov     edi, r_avis
        mov     dword [rdi+R_VS_FLAGS], 0
        mov     ecx, [spritetopoffset]
        mov     ecx, [rcx+r13*4]
        sub     ecx, [rbx+pspdef.sy]
        add     ecx, 100*FRACUNIT+FRACUNIT/2
        mov     [rdi+R_VS_TEXMID], ecx
        xor     ecx, ecx
        test    r12d, r12d
        cmovns  ecx, r12d
        mov     [rdi+R_VS_X1], ecx
        mov     ecx, [viewwidth]
        dec     ecx
        cmp     eax, ecx
        cmovl   ecx, eax
        mov     [rdi+R_VS_X2], ecx
        mov     eax, [pspritescale]
        mov     ecx, [detailshift]
        shl     eax, cl
        mov     [rdi+R_VS_SCALE], eax
        mov     eax, [pspriteiscale]
        test    r14d, r14d
        jz      .nf
        neg     eax
        mov     ecx, [spritewidth]
        mov     ecx, [rcx+r13*4]
        dec     ecx
        mov     [rdi+R_VS_STARTFRAC], ecx
        jmp     .sf
.nf:    mov     dword [rdi+R_VS_STARTFRAC], 0
.sf:    mov     [rdi+R_VS_XISCALE], eax
        mov     ecx, [rdi+R_VS_X1]
        cmp     ecx, r12d
        jle     .nx
        sub     ecx, r12d
        imul    ecx, eax
        add     [rdi+R_VS_STARTFRAC], ecx
.nx:    mov     [rdi+R_VS_PATCH], r13d
        mov     ecx, [viewplayer]
        mov     eax, [rcx+player.powers+pw_invisibility*4]
        cmp     eax, 4*32
        jg      .shadow
        test    eax, 8
        jnz     .shadow
        mov     eax, [fixedcolormap]
        test    eax, eax
        jnz     .cm
        mov     eax, [colormaps]
        mov     edx, [rbx+pspdef.state]
        test    dword [rdx+state_t.frame], FF_FULLBRIGHT
        jnz     .cm
        mov     eax, [spritelights]
        mov     eax, [rax+(R_MAXLIGHTSCALE-1)*4]
        jmp     .cm
.shadow:
        xor     eax, eax
.cm:    mov     [rdi+R_VS_COLORMAP], eax
        mov     esi, [rdi+R_VS_X1]
        mov     edx, [rdi+R_VS_X2]
        call    R_DrawVisSprite
.ret:   pop     r14
        pop     r13
        pop     r12
        pop     rbp
        pop     rbx
        ret

; ---------------------------------------------------------------------
; R_InitSprites(rdi = names: NUMSPRITES entries of 4 bytes)
; ---------------------------------------------------------------------
R_InitSprites:
        cmp     dword [r_spritesdone], 0
        jne     .ret0
        mov     dword [r_spritesdone], 1
        push    rbx
        push    rbp
        push    r12
        push    r13
        push    r14
        push    r15
        mov     r12, rdi                     ; names
        mov     dword [numsprites], NUMSPRITES
        mov     edi, NUMSPRITES*8
        call    Z_Malloc
        mov     [sprites], eax
        xor     r13d, r13d                   ; i
.spr:   cmp     r13d, NUMSPRITES
        jge     .done
        lea     rax, [r12+r13*4]
        mov     [r_sprname], eax
        ; sprtemp: all -1
        mov     edi, r_sprtemp
        mov     ecx, R_SF_SIZE*29/4
        mov     eax, -1
        rep stosd
        mov     dword [r_sprmaxframe], -1
        mov     r14d, [firstspritelump]      ; l
.lump:  cmp     r14d, [lastspritelump]
        jg      .lumpsd
        mov     ebx, r14d
        shl     ebx, 4
        add     rbx, lumpinfo                ; lump entry
        ; compare first 4 chars, case-insensitive
        xor     ecx, ecx
.cmp:   mov     al, [rbx+rcx]
        cmp     al, 'a'
        jb      .up
        cmp     al, 'z'
        ja      .up
        sub     al, 32
.up:    mov     edx, [r_sprname]
        cmp     al, [rdx+rcx]
        jne     .nextl
        inc     ecx
        cmp     ecx, 4
        jb      .cmp
        ; match
        mov     edi, r14d
        cmp     dword [modifiedgame], 0
        je      .np
        mov     rdi, rbx
        call    W_GetNumForName
        mov     edi, eax
.np:    movzx   esi, byte [rbx+4]
        sub     esi, 'A'
        movzx   edx, byte [rbx+5]
        sub     edx, '0'
        xor     ecx, ecx
        mov     r8d, r14d
        call    r_InstallSpriteLump
        movzx   esi, byte [rbx+6]
        test    esi, esi
        jz      .nextl
        sub     esi, 'A'
        movzx   edx, byte [rbx+7]
        sub     edx, '0'
        mov     edi, r14d
        mov     ecx, 1
        mov     r8d, r14d
        call    r_InstallSpriteLump
.nextl: inc     r14d
        jmp     .lump
.lumpsd:
        mov     ebx, [sprites]
        lea     rbx, [rbx+r13*8]
        mov     eax, [r_sprmaxframe]
        cmp     eax, -1
        jne     .have
        mov     dword [rbx], 0
        mov     dword [rbx+4], 0
        jmp     .nexts
.have:  inc     eax
        mov     r15d, eax                    ; maxframe
        xor     ecx, ecx
.chk:   cmp     ecx, r15d
        jge     .chkd
        imul    edx, ecx, R_SF_SIZE
        mov     eax, [r_sprtemp+rdx+R_SF_ROTATE]
        cmp     eax, -1
        jne     .c1
        mov     rdi, r_str_nopatch
        mov     esi, [r_sprname]
        call    r_ErrorName4
.c1:    cmp     eax, 1
        jne     .c3
        xor     r8d, r8d
.c2:    cmp     dword [r_sprtemp+rdx+R_SF_LUMP+r8*4], -1
        jne     .c2n
        mov     rdi, r_str_missrot
        mov     esi, [r_sprname]
        call    r_ErrorName4
.c2n:   inc     r8d
        cmp     r8d, 8
        jl      .c2
.c3:    inc     ecx
        jmp     .chk
.chkd:  mov     [rbx], r15d
        imul    edi, r15d, R_SF_SIZE
        mov     r14d, edi
        call    Z_Malloc
        mov     [rbx+4], eax
        mov     rdi, rax
        mov     esi, r_sprtemp
        mov     ecx, r14d
        rep movsb
.nexts: inc     r13d
        jmp     .spr
.done:  pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbp
        pop     rbx
.ret0:  ret

; r_ErrorName4(rdi = prefix, esi = 4-char name ptr)
r_ErrorName4:
        sub     rsp, 16
        mov     eax, [rsi]
        mov     [rsp], eax
        mov     dword [rsp+4], 0
        mov     rsi, rsp
        call    r_ErrorName

; r_InstallSpriteLump(edi = lump, esi = frame, edx = rotation, ecx = flipped, r8d = lump for messages)
r_InstallSpriteLump:
        cmp     esi, 29
        jae     .bad
        cmp     edx, 8
        ja      .bad
        cmp     esi, [r_sprmaxframe]
        jle     .mf
        mov     [r_sprmaxframe], esi
.mf:    sub     edi, [firstspritelump]
        imul    esi, esi, R_SF_SIZE
        add     esi, r_sprtemp
        test    edx, edx
        jnz     .rot
        mov     eax, [rsi+R_SF_ROTATE]
        cmp     eax, 0
        je      .multi
        cmp     eax, 1
        je      .rotand0
        mov     dword [rsi+R_SF_ROTATE], 0
        xor     eax, eax
.r0:    mov     [rsi+R_SF_LUMP+rax*4], edi
        mov     [rsi+R_SF_FLIP+rax*4], ecx
        inc     eax
        cmp     eax, 8
        jl      .r0
        ret
.rot:   cmp     dword [rsi+R_SF_ROTATE], 0
        je      .rotand0
        mov     dword [rsi+R_SF_ROTATE], 1
        dec     edx
        cmp     dword [rsi+R_SF_LUMP+rdx*4], -1
        jne     .two
        mov     [rsi+R_SF_LUMP+rdx*4], edi
        mov     [rsi+R_SF_FLIP+rdx*4], ecx
        ret
.bad:   mov     rdi, r_str_badchar
        jmp     .err
.multi: mov     rdi, r_str_multirot
        jmp     .err
.rotand0:
        mov     rdi, r_str_rotand0
        jmp     .err
.two:   mov     rdi, r_str_twolumps
.err:   shl     r8d, 4
        lea     rsi, [lumpinfo+r8]
        call    r_ErrorName
