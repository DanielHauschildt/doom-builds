; ===========================================================================
; r_things.asm - sprites, weapon sprites, masked drawing
; (spec 03 §4.5, 09 §8, §9, §11, §12)
; ===========================================================================
section .text

; R_InstallSpriteLump(lump, frame, rotation, flipped)
rt_InstallSpriteLump:
    PROLOGUE 0
    mov eax, [ebp+12]               ; frame
    cmp eax, 29
    jae .bad
    cmp dword [ebp+16], 8
    jbe .ok
.bad:
    ccall I_Error, rt_e_badframe, dword [ebp+8]
.ok:
    cmp eax, [rt_maxframe]
    jle .mf
    mov [rt_maxframe], eax
.mf:
    imul ebx, eax, spriteframe_t_size
    add ebx, rt_sprtemp
    mov esi, [ebp+8]
    sub esi, [firstspritelump]
    mov edx, [ebp+20]               ; flipped
    mov ecx, [ebp+16]               ; rotation
    test ecx, ecx
    jnz .rot
    ; rotation 0: all views
    add eax, 'A'                    ; frame letter for messages
    cmp dword [ebx+spriteframe_t.rotate], 0
    jne .r0a
    ccall I_Error, rt_e_multirot0, dword [rt_spritename], eax
.r0a:
    cmp dword [ebx+spriteframe_t.rotate], 1
    jne .r0b
    ccall I_Error, rt_e_rotand0, dword [rt_spritename], eax
.r0b:
    mov dword [ebx+spriteframe_t.rotate], 0
    xor ecx, ecx
.r0l:
    mov [ebx+spriteframe_t.lump+ecx*4], esi
    mov [ebx+spriteframe_t.flip+ecx], dl
    inc ecx
    cmp ecx, 8
    jl .r0l
    jmp .ret
.rot:
    add eax, 'A'
    cmp dword [ebx+spriteframe_t.rotate], 0
    jne .r1
    ccall I_Error, rt_e_rotand0, dword [rt_spritename], eax
.r1:
    mov dword [ebx+spriteframe_t.rotate], 1
    dec ecx
    cmp dword [ebx+spriteframe_t.lump+ecx*4], -1
    je .r2
    lea edx, [ecx+'1']
    ccall I_Error, rt_e_twolumps, dword [rt_spritename], eax, edx
.r2:
    mov edx, [ebp+20]
    mov [ebx+spriteframe_t.lump+ecx*4], esi
    mov [ebx+spriteframe_t.flip+ecx], dl
.ret:
    EPILOGUE

; R_InitSprites(namelist) - called by P_Init (03 §4.5)
FUNC R_InitSprites
    PROLOGUE 16
    xor ecx, ecx
.n1:
    mov word [negonearray+ecx*2], -1
    inc ecx
    cmp ecx, SCREENWIDTH
    jl .n1
    ; count names
    mov esi, [ebp+8]
    xor eax, eax
.cn:
    cmp eax, NUMSPRITES
    jge .cnd
    cmp dword [esi+eax*4], 0
    je .cnd
    inc eax
    jmp .cn
.cnd:
    mov [numsprites], eax
    test eax, eax
    jz .ret
    shl eax, 3
    ccall Z_Malloc, eax, PU_STATIC, 0
    mov [sprites], eax
    xor edi, edi                    ; sprite i
.sl:
    cmp edi, [numsprites]
    jge .ret
    mov esi, [ebp+8]
    mov esi, [esi+edi*4]
    mov [rt_spritename], esi
    ; sprtemp = all -1
    push edi
    mov edi, rt_sprtemp
    mov ecx, 29*spriteframe_t_size/4
    mov eax, -1
    rep stosd
    pop edi
    mov dword [rt_maxframe], -1
    mov eax, [esi]
    call rt_upper4
    mov [ebp-4], eax                ; intname
    mov ebx, [firstspritelump]
.ll:
    cmp ebx, [lastspritelump]
    jg .lld
    mov edx, ebx
    shl edx, 4
    add edx, [lumpinfo]
    mov eax, [edx]
    call rt_upper4                  ; places 1-4: capitals or not (03 §4.5)
    cmp eax, [ebp-4]
    jne .lnx
    mov [ebp-8], edx
    movzx eax, byte [edx+4]
    sub eax, 'A'
    movzx ecx, byte [edx+5]
    sub ecx, '0'
    ccall rt_InstallSpriteLump, ebx, eax, ecx, 0
    mov edx, [ebp-8]
    cmp byte [edx+6], 0
    je .lnx
    movzx eax, byte [edx+6]
    sub eax, 'A'
    movzx ecx, byte [edx+7]
    sub ecx, '0'
    ccall rt_InstallSpriteLump, ebx, eax, ecx, 1
.lnx:
    inc ebx
    jmp .ll
.lld:
    mov ebx, [sprites]
    lea ebx, [ebx+edi*8]
    mov eax, [rt_maxframe]
    cmp eax, -1
    jne .some
    mov dword [ebx+spritedef_t.numframes], 0
    jmp .snx
.some:
    inc eax
    mov [rt_maxframe], eax
    ; check frames
    xor ecx, ecx
.fc:
    cmp ecx, [rt_maxframe]
    jge .fcd
    imul edx, ecx, spriteframe_t_size
    add edx, rt_sprtemp
    mov eax, [edx+spriteframe_t.rotate]
    cmp eax, -1
    jne .f1
    lea eax, [ecx+'A']
    ccall I_Error, rt_e_nopatch, dword [rt_spritename], eax
.f1:
    cmp eax, 1
    jne .fnx
    xor eax, eax
.fr:
    cmp dword [edx+spriteframe_t.lump+eax*4], -1
    jne .frn
    lea eax, [ecx+'A']
    ccall I_Error, rt_e_missrot, dword [rt_spritename], eax
.frn:
    inc eax
    cmp eax, 8
    jl .fr
.fnx:
    inc ecx
    jmp .fc
.fcd:
    mov eax, [rt_maxframe]
    mov [ebx+spritedef_t.numframes], eax
    imul eax, spriteframe_t_size
    push eax
    ccall Z_Malloc, eax, PU_STATIC, 0
    pop ecx
    mov [ebx+spritedef_t.spriteframes], eax
    push esi
    push edi
    mov edi, eax
    mov esi, rt_sprtemp
    rep movsb
    pop edi
    pop esi
.snx:
    inc edi
    jmp .sl
.ret:
    EPILOGUE

; rt_upper4: eax = 4 name bytes -> letters made capitals
rt_upper4:
    push ecx
    mov ecx, 4
.l:
    cmp al, 'a'
    jb .n
    cmp al, 'z'
    ja .n
    sub al, 32
.n:
    ror eax, 8
    dec ecx
    jnz .l
    pop ecx
    ret

FUNC R_ClearSprites
    mov dword [vissprite_p], vissprites
    ret

; R_NewVisSprite -> eax
FUNC R_NewVisSprite
    mov eax, [vissprite_p]
    cmp eax, vissprites + MAXVISSPRITES*vissprite_t_size
    jne .ok
    mov eax, rt_overflowsprite
    ret
.ok:
    add dword [vissprite_p], vissprite_t_size
    ret

; R_DrawMaskedColumn(column) - strips of a column (09 §8.3)
FUNC R_DrawMaskedColumn
    push ebx
    push esi
    push edi
    push ebp
    mov esi, [esp+20]
    mov ebp, [dc_texturemid]
    mov ebx, [dc_x]
.strip:
    cmp esi, [rd_colend]
    jae .done
    movzx eax, byte [esi]
    cmp eax, 0xff
    je .done
    imul eax, [spryscale]
    add eax, [sprtopscreen]         ; topscreen
    movzx ecx, byte [esi+1]
    imul ecx, [spryscale]
    add ecx, eax                    ; bottomscreen
    add eax, FRACUNIT-1
    sar eax, FRACBITS               ; yl
    dec ecx
    sar ecx, FRACBITS               ; yh
    mov edx, [mfloorclip]
    movsx edx, word [edx+ebx*2]
    cmp ecx, edx
    jl .a
    lea ecx, [edx-1]
.a:
    mov edx, [mceilingclip]
    movsx edx, word [edx+ebx*2]
    cmp eax, edx
    jg .b
    lea eax, [edx+1]
.b:
    cmp eax, ecx
    jg .skip
    mov [dc_yl], eax
    mov [dc_yh], ecx
    lea eax, [esi+3]
    mov [dc_source], eax
    movzx eax, byte [esi]
    shl eax, FRACBITS
    mov edx, ebp
    sub edx, eax
    mov [dc_texturemid], edx
    call [colfunc]
.skip:
    movzx eax, byte [esi+1]
    lea esi, [esi+eax+4]
    jmp .strip
.done:
    mov [dc_texturemid], ebp
    pop ebp
    pop edi
    pop esi
    pop ebx
    ret

; R_DrawVisSprite(vis, x1, x2)
FUNC R_DrawVisSprite
    PROLOGUE 8
    mov esi, [ebp+8]
    mov dword [rd_colend], -1
    mov eax, [esi+vissprite_t.patch]
    add eax, [firstspritelump]
    ccall W_CacheLumpNum, eax, PU_CACHE
    mov edi, eax                    ; patch
    mov eax, [esi+vissprite_t.colormap]
    mov [dc_colormap], eax
    test eax, eax
    jnz .nf
    mov eax, [fuzzcolfunc]
    mov [colfunc], eax
    jmp .cf
.nf:
    mov eax, [esi+vissprite_t.mobjflags]
    and eax, MF_TRANSLATION
    jz .cf
    shr eax, MF_TRANSSHIFT-8
    add eax, [translationtables]
    sub eax, 256
    mov [dc_translation], eax
    mov eax, [transcolfunc]
    mov [colfunc], eax
.cf:
    mov eax, [esi+vissprite_t.xiscale]
    cdq
    xor eax, edx
    sub eax, edx
    mov ecx, [detailshift]
    sar eax, cl
    mov [dc_iscale], eax
    mov eax, [esi+vissprite_t.texturemid]
    mov [dc_texturemid], eax
    mov ecx, [esi+vissprite_t.scale]
    mov [spryscale], ecx
    imul ecx
    shrd eax, edx, 16
    mov ecx, [centeryfrac]
    sub ecx, eax
    mov [sprtopscreen], ecx
    mov eax, [esi+vissprite_t.startfrac]
    mov [ebp-4], eax                ; frac
    mov ebx, [esi+vissprite_t.x1]
.l:
    cmp ebx, [esi+vissprite_t.x2]
    jg .d
    mov [dc_x], ebx
    mov eax, [ebp-4]
    sar eax, FRACBITS
    js .badcol
    movsx edx, word [edi+patch_t.width]
    cmp eax, edx
    jl .colok
.badcol:
    ccall I_Error, rt_e_badcol
.colok:
    mov eax, [edi+patch_t.columnofs+eax*4]
    add eax, edi
    ccall R_DrawMaskedColumn, eax
    mov eax, [esi+vissprite_t.xiscale]
    add [ebp-4], eax
    inc ebx
    jmp .l
.d:
    mov eax, [basecolfunc]
    mov [colfunc], eax
    EPILOGUE

; R_ProjectSprite(thing) - 09 §8.1, §8.2
; locals: -4 tr_x, -8 tr_y, -12 tz, -16 xscale, -20 tx, -24 x1, -28 x2, -32 lump, -36 flip
FUNC R_ProjectSprite
    PROLOGUE 40
    mov esi, [ebp+8]
    mov eax, [esi+mobj_t.x]
    sub eax, [viewx]
    mov [ebp-4], eax
    mov eax, [esi+mobj_t.y]
    sub eax, [viewy]
    mov [ebp-8], eax
    ; tz = FixedMul(tr_x, viewcos) - (-FixedMul(tr_y, viewsin))
    mov eax, [ebp-4]
    imul dword [viewcos]
    shrd eax, edx, 16
    mov ecx, eax
    mov eax, [ebp-8]
    imul dword [viewsin]
    shrd eax, edx, 16
    neg eax
    sub ecx, eax
    mov [ebp-12], ecx
    cmp ecx, MINZ
    jl .ret
    ccall FixedDiv, dword [projection], ecx
    mov [ebp-16], eax
    ; tx = -(FixedMul(tr_y, viewcos) + -FixedMul(tr_x, viewsin))
    mov eax, [ebp-4]
    imul dword [viewsin]
    shrd eax, edx, 16
    neg eax
    mov ecx, eax                    ; gxt
    mov eax, [ebp-8]
    imul dword [viewcos]
    shrd eax, edx, 16               ; gyt
    add eax, ecx
    neg eax
    mov [ebp-20], eax
    cdq
    xor eax, edx
    sub eax, edx                    ; abs(tx)
    mov ecx, [ebp-12]
    shl ecx, 2
    cmp eax, ecx
    jg .ret
    ; sprite / frame
    mov eax, [esi+mobj_t.sprite]
    cmp eax, [numsprites]
    jb .sok
    ccall I_Error, rt_e_badsprite, eax
.sok:
    mov ebx, [sprites]
    lea ebx, [ebx+eax*8]
    mov ecx, [esi+mobj_t.frame]
    and ecx, FF_FRAMEMASK
    cmp ecx, [ebx+spritedef_t.numframes]
    jl .fok
    ccall I_Error, rt_e_badframe2, eax, dword [esi+mobj_t.frame]
.fok:
    imul ecx, spriteframe_t_size
    add ecx, [ebx+spritedef_t.spriteframes]
    mov ebx, ecx                    ; sprframe
    xor edi, edi                    ; rot
    cmp dword [ebx+spriteframe_t.rotate], 0
    je .norot
    mov eax, [esi+mobj_t.x]
    sub eax, [viewx]
    mov edx, [esi+mobj_t.y]
    sub edx, [viewy]
    call PointToAngle_xy
    sub eax, [esi+mobj_t.angle]
    add eax, (ANG45/2)*9
    shr eax, 29
    mov edi, eax
.norot:
    mov eax, [ebx+spriteframe_t.lump+edi*4]
    mov [ebp-32], eax
    movzx eax, byte [ebx+spriteframe_t.flip+edi]
    mov [ebp-36], eax
    mov ecx, [ebp-32]
    mov edx, [spriteoffset]
    mov eax, [ebp-20]
    sub eax, [edx+ecx*4]
    mov [ebp-20], eax
    imul dword [ebp-16]
    shrd eax, edx, 16
    add eax, [centerxfrac]
    sar eax, FRACBITS
    mov [ebp-24], eax               ; x1
    cmp eax, [viewwidth]
    jg .ret
    mov edx, [spritewidth]
    mov eax, [ebp-20]
    add eax, [edx+ecx*4]
    imul dword [ebp-16]
    shrd eax, edx, 16
    add eax, [centerxfrac]
    sar eax, FRACBITS
    dec eax
    mov [ebp-28], eax               ; x2
    test eax, eax
    js .ret
    call R_NewVisSprite
    mov edi, eax                    ; vis
    mov eax, [esi+mobj_t.flags]
    mov [edi+vissprite_t.mobjflags], eax
    mov eax, [ebp-16]
    mov ecx, [detailshift]
    shl eax, cl
    mov [edi+vissprite_t.scale], eax
    mov eax, [esi+mobj_t.x]
    mov [edi+vissprite_t.gx], eax
    mov eax, [esi+mobj_t.y]
    mov [edi+vissprite_t.gy], eax
    mov eax, [esi+mobj_t.z]
    mov [edi+vissprite_t.gz], eax
    mov ecx, [ebp-32]
    mov edx, [spritetopoffset]
    add eax, [edx+ecx*4]
    mov [edi+vissprite_t.gzt], eax
    sub eax, [viewz]
    mov [edi+vissprite_t.texturemid], eax
    mov eax, [ebp-24]
    test eax, eax
    jns .x1ok
    xor eax, eax
.x1ok:
    mov [edi+vissprite_t.x1], eax
    mov eax, [ebp-28]
    cmp eax, [viewwidth]
    jl .x2ok
    mov eax, [viewwidth]
    dec eax
.x2ok:
    mov [edi+vissprite_t.x2], eax
    ccall FixedDiv, FRACUNIT, dword [ebp-16]
    cmp dword [ebp-36], 0
    je .noflip
    neg eax
    mov [edi+vissprite_t.xiscale], eax
    mov ecx, [ebp-32]
    mov edx, [spritewidth]
    mov eax, [edx+ecx*4]
    dec eax
    mov [edi+vissprite_t.startfrac], eax
    jmp .fl
.noflip:
    mov [edi+vissprite_t.xiscale], eax
    mov dword [edi+vissprite_t.startfrac], 0
.fl:
    mov eax, [edi+vissprite_t.x1]
    sub eax, [ebp-24]
    jle .sf
    imul eax, [edi+vissprite_t.xiscale]
    add [edi+vissprite_t.startfrac], eax
.sf:
    mov eax, [ebp-32]
    mov [edi+vissprite_t.patch], eax
    ; colormap
    test dword [esi+mobj_t.flags], MF_SHADOW
    jz .ns
    mov dword [edi+vissprite_t.colormap], 0
    jmp .ret
.ns:
    mov eax, [fixedcolormap]
    test eax, eax
    jnz .setcm
    test dword [esi+mobj_t.frame], FF_FULLBRIGHT
    jz .lit
    mov eax, [colormaps]
    jmp .setcm
.lit:
    mov eax, [ebp-16]
    mov ecx, LIGHTSCALESHIFT
    sub ecx, [detailshift]
    sar eax, cl
    cmp eax, MAXLIGHTSCALE-1
    jle .li
    mov eax, MAXLIGHTSCALE-1
.li:
    mov edx, [spritelights]
    mov eax, [edx+eax*4]
.setcm:
    mov [edi+vissprite_t.colormap], eax
.ret:
    EPILOGUE

; R_AddSprites(sector) - objects of a sector, once per picture (09 §8.1)
FUNC R_AddSprites
    push ebx
    push esi
    mov esi, [esp+12]
    mov eax, [validcount]
    cmp [esi+sector_t.validcount], eax
    je .ret
    mov [esi+sector_t.validcount], eax
    mov eax, [esi+sector_t.lightlevel]
    sar eax, LIGHTSEGSHIFT
    add eax, [extralight]
    jns .a
    xor eax, eax
.a:
    cmp eax, LIGHTLEVELS-1
    jle .b
    mov eax, LIGHTLEVELS-1
.b:
    imul eax, MAXLIGHTSCALE*4
    add eax, scalelight
    mov [spritelights], eax
    mov ebx, [esi+sector_t.thinglist]
.l:
    test ebx, ebx
    jz .ret
    ccall R_ProjectSprite, ebx
    mov ebx, [ebx+mobj_t.snext]
    jmp .l
.ret:
    pop esi
    pop ebx
    ret

; R_DrawPSprite(psp) - weapon picture (09 §11)
; locals: -4 tx, -8 x1, -12 x2, -16 lump, -20 flip, -24 state
FUNC R_DrawPSprite
    PROLOGUE 24
    mov esi, [ebp+8]
    mov edi, [esi+pspdef_t.state]
    mov [ebp-24], edi
    mov eax, [edi+state_t.sprite]
    cmp eax, [numsprites]
    jb .sok
    ccall I_Error, rt_e_badsprite, eax
.sok:
    mov ebx, [sprites]
    lea ebx, [ebx+eax*8]
    mov ecx, [edi+state_t.frame]
    and ecx, FF_FRAMEMASK
    cmp ecx, [ebx+spritedef_t.numframes]
    jl .fok
    ccall I_Error, rt_e_badframe2, eax, dword [edi+state_t.frame]
.fok:
    imul ecx, spriteframe_t_size
    add ecx, [ebx+spritedef_t.spriteframes]
    mov eax, [ecx+spriteframe_t.lump]
    mov [ebp-16], eax
    movzx eax, byte [ecx+spriteframe_t.flip]
    mov [ebp-20], eax
    mov ecx, [ebp-16]
    mov eax, [esi+pspdef_t.sx]
    sub eax, 160*FRACUNIT
    mov edx, [spriteoffset]
    sub eax, [edx+ecx*4]
    mov [ebp-4], eax
    imul dword [pspritescale]
    shrd eax, edx, 16
    add eax, [centerxfrac]
    sar eax, FRACBITS
    mov [ebp-8], eax
    cmp eax, [viewwidth]
    jg .ret
    mov edx, [spritewidth]
    mov eax, [ebp-4]
    add eax, [edx+ecx*4]
    imul dword [pspritescale]
    shrd eax, edx, 16
    add eax, [centerxfrac]
    sar eax, FRACBITS
    dec eax
    mov [ebp-12], eax
    test eax, eax
    js .ret
    mov edi, rt_avis
    mov dword [edi+vissprite_t.mobjflags], 0
    mov edx, [spritetopoffset]
    mov eax, [edx+ecx*4]
    sub eax, [esi+pspdef_t.sy]
    add eax, (BASEYCENTER<<FRACBITS)+FRACUNIT/2
    mov [edi+vissprite_t.texturemid], eax
    mov eax, [ebp-8]
    test eax, eax
    jns .x1ok
    xor eax, eax
.x1ok:
    mov [edi+vissprite_t.x1], eax
    mov eax, [ebp-12]
    cmp eax, [viewwidth]
    jl .x2ok
    mov eax, [viewwidth]
    dec eax
.x2ok:
    mov [edi+vissprite_t.x2], eax
    mov eax, [pspritescale]
    mov ecx, [detailshift]
    shl eax, cl
    mov [edi+vissprite_t.scale], eax
    mov eax, [pspriteiscale]
    cmp dword [ebp-20], 0
    je .noflip
    neg eax
    mov [edi+vissprite_t.xiscale], eax
    mov ecx, [ebp-16]
    mov edx, [spritewidth]
    mov eax, [edx+ecx*4]
    dec eax
    mov [edi+vissprite_t.startfrac], eax
    jmp .fl
.noflip:
    mov [edi+vissprite_t.xiscale], eax
    mov dword [edi+vissprite_t.startfrac], 0
.fl:
    mov eax, [edi+vissprite_t.x1]
    sub eax, [ebp-8]
    jle .sf
    imul eax, [edi+vissprite_t.xiscale]
    add [edi+vissprite_t.startfrac], eax
.sf:
    mov eax, [ebp-16]
    mov [edi+vissprite_t.patch], eax
    ; colormap
    mov edx, [viewplayer]
    mov eax, [edx+player_t.powers+pw_invisibility*4]
    cmp eax, 4*32
    jg .shadow
    test eax, 8
    jz .ns
.shadow:
    xor eax, eax
    jmp .setcm
.ns:
    mov eax, [fixedcolormap]
    test eax, eax
    jnz .setcm
    mov edx, [ebp-24]
    test dword [edx+state_t.frame], FF_FULLBRIGHT
    jz .lit
    mov eax, [colormaps]
    jmp .setcm
.lit:
    mov edx, [spritelights]
    mov eax, [edx+(MAXLIGHTSCALE-1)*4]
.setcm:
    mov [edi+vissprite_t.colormap], eax
    ccall R_DrawVisSprite, edi, dword [edi+vissprite_t.x1], dword [edi+vissprite_t.x2]
.ret:
    EPILOGUE

; R_DrawPlayerSprites
FUNC R_DrawPlayerSprites
    push ebx
    push esi
    mov esi, [viewplayer]
    mov eax, [esi+player_t.mo]
    mov eax, [eax+mobj_t.subsector]
    mov eax, [eax+subsector_t.sector]
    mov eax, [eax+sector_t.lightlevel]
    sar eax, LIGHTSEGSHIFT
    add eax, [extralight]
    jns .a
    xor eax, eax
.a:
    cmp eax, LIGHTLEVELS-1
    jle .b
    mov eax, LIGHTLEVELS-1
.b:
    imul eax, MAXLIGHTSCALE*4
    add eax, scalelight
    mov [spritelights], eax
    mov dword [mfloorclip], screenheightarray
    mov dword [mceilingclip], negonearray
    lea ebx, [esi+player_t.psprites]
    cmp dword [ebx+pspdef_t.state], 0
    je .p2
    ccall R_DrawPSprite, ebx
.p2:
    add ebx, pspdef_t_size
    cmp dword [ebx+pspdef_t.state], 0
    je .ret
    ccall R_DrawPSprite, ebx
.ret:
    pop esi
    pop ebx
    ret

; R_SortVisSprites - stable, by scale ascending (09 §9.2)
FUNC R_SortVisSprites
    push ebx
    push esi
    push edi
    mov eax, [vissprite_p]
    sub eax, vissprites
    xor edx, edx
    mov ecx, vissprite_t_size
    div ecx
    mov [rt_numsorted], eax
    ; insertion sort of pointers
    xor ecx, ecx                    ; i
.l:
    cmp ecx, [rt_numsorted]
    jge .d
    imul esi, ecx, vissprite_t_size
    add esi, vissprites             ; new element
    mov ebx, [esi+vissprite_t.scale]
    mov edi, ecx                    ; j
.in:
    test edi, edi
    jz .put
    mov edx, [rt_sorted+edi*4-4]
    cmp [edx+vissprite_t.scale], ebx
    jle .put
    mov [rt_sorted+edi*4], edx
    dec edi
    jmp .in
.put:
    mov [rt_sorted+edi*4], esi
    inc ecx
    jmp .l
.d:
    pop edi
    pop esi
    pop ebx
    ret

; R_DrawSprite(spr) - clip against the stretches, then draw (09 §9)
FUNC R_DrawSprite
    PROLOGUE 16
    mov esi, [ebp+8]
    mov ecx, [esi+vissprite_t.x1]
.c0:
    cmp ecx, [esi+vissprite_t.x2]
    jg .c0d
    mov word [rt_clipbot+ecx*2], -2
    mov word [rt_cliptop+ecx*2], -2
    inc ecx
    jmp .c0
.c0d:
    mov edi, [ds_p]
.dsl:
    sub edi, drawseg_t_size
    cmp edi, drawsegs
    jb .dsd
    mov eax, [edi+drawseg_t.x1]
    cmp eax, [esi+vissprite_t.x2]
    jg .dsl
    mov eax, [edi+drawseg_t.x2]
    cmp eax, [esi+vissprite_t.x1]
    jl .dsl
    cmp dword [edi+drawseg_t.silhouette], 0
    jne .use
    cmp dword [edi+drawseg_t.maskedtexturecol], 0
    je .dsl
.use:
    mov eax, [edi+drawseg_t.x1]
    cmp eax, [esi+vissprite_t.x1]
    jge .r1
    mov eax, [esi+vissprite_t.x1]
.r1:
    mov [ebp-4], eax                ; r1
    mov eax, [edi+drawseg_t.x2]
    cmp eax, [esi+vissprite_t.x2]
    jle .r2
    mov eax, [esi+vissprite_t.x2]
.r2:
    mov [ebp-8], eax                ; r2
    mov eax, [edi+drawseg_t.scale1]
    mov edx, [edi+drawseg_t.scale2]
    cmp eax, edx
    jle .s1
    xchg eax, edx
.s1:                                ; eax lowscale, edx scale
    mov ecx, [esi+vissprite_t.scale]
    cmp edx, ecx
    jl .behind
    cmp eax, ecx
    jge .front
    ccall R_PointOnSegSide, dword [esi+vissprite_t.gx], dword [esi+vissprite_t.gy], dword [edi+drawseg_t.curline]
    test eax, eax
    jnz .front
.behind:
    cmp dword [edi+drawseg_t.maskedtexturecol], 0
    je .dsl
    ccall R_RenderMaskedSegRange, edi, dword [ebp-4], dword [ebp-8]
    jmp .dsl
.front:
    mov ebx, [edi+drawseg_t.silhouette]
    mov eax, [esi+vissprite_t.gz]
    cmp eax, [edi+drawseg_t.bsilheight]
    jl .q1
    and ebx, ~SIL_BOTTOM
.q1:
    mov eax, [esi+vissprite_t.gzt]
    cmp eax, [edi+drawseg_t.tsilheight]
    jg .q2
    and ebx, ~SIL_TOP
.q2:
    mov ecx, [ebp-4]
    test ebx, SIL_BOTTOM
    jz .q4
    mov edx, [edi+drawseg_t.sprbottomclip]
.q3:
    cmp ecx, [ebp-8]
    jg .q4
    cmp word [rt_clipbot+ecx*2], -2
    jne .q3n
    mov ax, [edx+ecx*2]
    mov [rt_clipbot+ecx*2], ax
.q3n:
    inc ecx
    jmp .q3
.q4:
    mov ecx, [ebp-4]
    test ebx, SIL_TOP
    jz .dsl
    mov edx, [edi+drawseg_t.sprtopclip]
.q5:
    cmp ecx, [ebp-8]
    jg .dsl
    cmp word [rt_cliptop+ecx*2], -2
    jne .q5n
    mov ax, [edx+ecx*2]
    mov [rt_cliptop+ecx*2], ax
.q5n:
    inc ecx
    jmp .q5
.dsd:
    mov ecx, [esi+vissprite_t.x1]
    mov ax, [viewheight]
.c1:
    cmp ecx, [esi+vissprite_t.x2]
    jg .c1d
    cmp word [rt_clipbot+ecx*2], -2
    jne .c2
    mov [rt_clipbot+ecx*2], ax
.c2:
    cmp word [rt_cliptop+ecx*2], -2
    jne .c3
    mov word [rt_cliptop+ecx*2], -1
.c3:
    inc ecx
    jmp .c1
.c1d:
    mov dword [mfloorclip], rt_clipbot
    mov dword [mceilingclip], rt_cliptop
    ccall R_DrawVisSprite, esi, dword [esi+vissprite_t.x1], dword [esi+vissprite_t.x2]
    EPILOGUE

; R_DrawMasked - objects far to near, walls with holes, weapon (09 §13)
FUNC R_DrawMasked
    push ebx
    push esi
    call R_SortVisSprites
    xor ebx, ebx
.l:
    cmp ebx, [rt_numsorted]
    jge .ld
    ccall R_DrawSprite, dword [rt_sorted+ebx*4]
    inc ebx
    jmp .l
.ld:
    mov esi, [ds_p]
.m:
    sub esi, drawseg_t_size
    cmp esi, drawsegs
    jb .md
    cmp dword [esi+drawseg_t.maskedtexturecol], 0
    je .m
    ccall R_RenderMaskedSegRange, esi, dword [esi+drawseg_t.x1], dword [esi+drawseg_t.x2]
    jmp .m
.md:
    cmp dword [viewangleoffset], 0
    jne .ret
    call R_DrawPlayerSprites
.ret:
    pop esi
    pop ebx
    ret

section .data
rt_e_badframe:   db "R_InstallSpriteLump: Bad frame characters in lump %i", 0
rt_e_multirot0:  db "R_InitSprites: Sprite %s frame %c has multip rot=0 lump", 0
rt_e_rotand0:    db "R_InitSprites: Sprite %s frame %c has rotations and a rot=0 lump", 0
rt_e_twolumps:   db "R_InitSprites: Sprite %s : %c : %c has two lumps mapped to it", 0
rt_e_nopatch:    db "R_InitSprites: No patches found for %s frame %c", 0
rt_e_missrot:    db "R_InitSprites: Sprite %s frame %c is missing rotations", 0
rt_e_badsprite:  db "R_ProjectSprite: invalid sprite number %i ", 0
rt_e_badframe2:  db "R_ProjectSprite: invalid sprite frame %i : %i ", 0
rt_e_badcol:     db "R_DrawSpriteRange: bad texturecolumn", 0

section .bss
alignb 4
GLOBAL_DATA sprites
    resd 1
GLOBAL_DATA numsprites
    resd 1
GLOBAL_DATA spritelights
    resd 1
GLOBAL_DATA mfloorclip
    resd 1
GLOBAL_DATA mceilingclip
    resd 1
GLOBAL_DATA spryscale
    resd 1
GLOBAL_DATA sprtopscreen
    resd 1
GLOBAL_DATA vissprite_p
    resd 1
GLOBAL_DATA vissprites
    resb MAXVISSPRITES*vissprite_t_size
rt_overflowsprite: resb vissprite_t_size
rt_avis:           resb vissprite_t_size
rt_sorted:         resd MAXVISSPRITES
rt_numsorted:      resd 1
rt_spritename:     resd 1
rt_maxframe:       resd 1
rt_sprtemp:        resb 29*spriteframe_t_size
rt_clipbot:        resw SCREENWIDTH
rt_cliptop:        resw SCREENWIDTH
section .text
