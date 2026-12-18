; ===========================================================================
; r_segs.asm - wall stretches (spec 09 §5.2-§5.5, §9.1, §10)
; ===========================================================================
section .text

; R_RenderMaskedSegRange(ds, x1, x2) - walls with holes (09 §10)
FUNC R_RenderMaskedSegRange
    PROLOGUE 8
    mov edi, [ebp+8]                ; ds
    mov esi, [edi+drawseg_t.curline]
    mov [curline], esi
    mov ebx, [esi+seg_t.frontsector]
    mov [frontsector], ebx
    mov eax, [esi+seg_t.backsector]
    mov [backsector], eax
    mov edx, [esi+seg_t.sidedef]
    mov eax, [edx+side_t.midtexture]
    mov edx, [texturetranslation]
    mov eax, [edx+eax*4]
    mov [ebp-4], eax                ; texnum
    ; light
    mov eax, [ebx+sector_t.lightlevel]
    sar eax, LIGHTSEGSHIFT
    add eax, [extralight]
    mov ecx, [esi+seg_t.v1]
    mov edx, [esi+seg_t.v2]
    push ebx
    mov ebx, [ecx+4]
    cmp ebx, [edx+4]
    jne .l1
    dec eax
    jmp .l2
.l1:
    mov ebx, [ecx]
    cmp ebx, [edx]
    jne .l2
    inc eax
.l2:
    pop ebx
    test eax, eax
    jns .l3
    xor eax, eax
.l3:
    cmp eax, LIGHTLEVELS-1
    jle .l4
    mov eax, LIGHTLEVELS-1
.l4:
    imul eax, MAXLIGHTSCALE*4
    add eax, scalelight
    mov [walllights], eax
    mov eax, [edi+drawseg_t.maskedtexturecol]
    mov [maskedtexturecol], eax
    mov eax, [edi+drawseg_t.scalestep]
    mov [rw_scalestep], eax
    mov ecx, [ebp+12]
    sub ecx, [edi+drawseg_t.x1]
    imul eax, ecx
    add eax, [edi+drawseg_t.scale1]
    mov [spryscale], eax
    mov eax, [edi+drawseg_t.sprbottomclip]
    mov [mfloorclip], eax
    mov eax, [edi+drawseg_t.sprtopclip]
    mov [mceilingclip], eax
    ; texture top edge
    mov edx, [backsector]
    mov ecx, [esi+seg_t.linedef]
    test dword [ecx+line_t.flags], ML_DONTPEGBOTTOM
    jz .top
    mov eax, [ebx+sector_t.floorheight]
    cmp eax, [edx+sector_t.floorheight]
    jg .f1
    mov eax, [edx+sector_t.floorheight]
.f1:
    mov ecx, [ebp-4]
    mov edx, [textureheight]
    add eax, [edx+ecx*4]
    sub eax, [viewz]
    jmp .tm
.top:
    mov eax, [ebx+sector_t.ceilingheight]
    cmp eax, [edx+sector_t.ceilingheight]
    jl .c1
    mov eax, [edx+sector_t.ceilingheight]
.c1:
    sub eax, [viewz]
.tm:
    mov edx, [esi+seg_t.sidedef]
    add eax, [edx+side_t.rowoffset]
    mov [dc_texturemid], eax
    mov eax, [fixedcolormap]
    test eax, eax
    jz .nf
    mov [dc_colormap], eax
.nf:
    mov ebx, [ebp+12]               ; dc_x
.col:
    cmp ebx, [ebp+16]
    jg .done
    mov [dc_x], ebx
    mov esi, [maskedtexturecol]
    movsx eax, word [esi+ebx*2]
    cmp eax, MAXSHORT
    je .next
    mov [ebp-8], eax
    cmp dword [fixedcolormap], 0
    jne .nl
    mov eax, [spryscale]
    shr eax, LIGHTSCALESHIFT
    cmp eax, MAXLIGHTSCALE-1
    jbe .li
    mov eax, MAXLIGHTSCALE-1
.li:
    mov edx, [walllights]
    mov eax, [edx+eax*4]
    mov [dc_colormap], eax
.nl:
    mov eax, [dc_texturemid]
    imul dword [spryscale]
    shrd eax, edx, 16
    mov ecx, [centeryfrac]
    sub ecx, eax
    mov [sprtopscreen], ecx
    mov ecx, [spryscale]
    mov eax, 0xffffffff
    test ecx, ecx
    jz .is
    xor edx, edx
    div ecx
.is:
    mov [dc_iscale], eax
    ccall R_GetColumn, dword [ebp-4], dword [ebp-8]
    sub eax, 3
    ccall R_DrawMaskedColumn, eax
    mov esi, [maskedtexturecol]
    mov word [esi+ebx*2], MAXSHORT
.next:
    mov eax, [rw_scalestep]
    add [spryscale], eax
    inc ebx
    jmp .col
.done:
    EPILOGUE

; R_RenderSegLoop - draw the columns of a stretch (09 §5.4)
rs_RenderSegLoop:
    push ebx
    push esi
    push edi
    push ebp
    mov ebx, [rw_x]
.col:
    cmp ebx, [rw_stopx]
    jge .done
    ; first row a
    mov eax, [topfrac]
    add eax, HEIGHTUNIT-1
    sar eax, HEIGHTBITS
    movsx ecx, word [ceilingclip+ebx*2]
    inc ecx
    cmp eax, ecx
    jge .y1
    mov eax, ecx
.y1:
    mov esi, eax                    ; yl
    cmp dword [markceiling], 0
    je .nomc
    lea edx, [esi-1]
    movsx eax, word [floorclip+ebx*2]
    cmp edx, eax
    jl .mc1
    lea edx, [eax-1]
.mc1:
    cmp ecx, edx
    jg .nomc
    mov eax, [ceilingplane]
    mov [eax+visplane_t.top+ebx], cl
    mov [eax+visplane_t.bottom+ebx], dl
.nomc:
    ; last row z
    mov edi, [bottomfrac]
    sar edi, HEIGHTBITS
    movsx eax, word [floorclip+ebx*2]
    cmp edi, eax
    jl .y2
    lea edi, [eax-1]
.y2:
    cmp dword [markfloor], 0
    je .nomf
    lea ecx, [edi+1]
    lea edx, [eax-1]
    movsx eax, word [ceilingclip+ebx*2]
    cmp ecx, eax
    jg .mf1
    lea ecx, [eax+1]
.mf1:
    cmp ecx, edx
    jg .nomf
    mov eax, [floorplane]
    mov [eax+visplane_t.top+ebx], cl
    mov [eax+visplane_t.bottom+ebx], dl
.nomf:
    cmp dword [segtextured], 0
    je .notex
    mov eax, [xtoviewangle+ebx*4]
    add eax, [rw_centerangle]
    shr eax, ANGLETOFINESHIFT
    mov eax, [finetangent+eax*4]    ; may read into finesine (09 §5.5)
    imul dword [rw_distance]
    shrd eax, edx, 16
    mov ecx, [rw_offset]
    sub ecx, eax
    sar ecx, FRACBITS
    mov [rs_texcol], ecx
    mov eax, [rw_scale]
    shr eax, LIGHTSCALESHIFT
    cmp eax, MAXLIGHTSCALE-1
    jbe .li
    mov eax, MAXLIGHTSCALE-1
.li:
    mov edx, [walllights]
    mov eax, [edx+eax*4]
    mov [dc_colormap], eax
    mov [dc_x], ebx
    mov ecx, [rw_scale]
    mov eax, 0xffffffff
    test ecx, ecx
    jz .is
    xor edx, edx
    div ecx
.is:
    mov [dc_iscale], eax
.notex:
    cmp dword [midtexture], 0
    je .nomid
    mov [dc_yl], esi
    mov [dc_yh], edi
    mov eax, [rw_midtexturemid]
    mov [dc_texturemid], eax
    ccall R_GetColumn, dword [midtexture], dword [rs_texcol]
    mov [dc_source], eax
    call [colfunc]
    mov ax, [viewheight]
    mov [ceilingclip+ebx*2], ax
    mov word [floorclip+ebx*2], -1
    jmp .next
.nomid:
    cmp dword [toptexture], 0
    je .notop
    mov eax, [pixhigh]
    mov ecx, eax
    add ecx, [pixhighstep]
    mov [pixhigh], ecx
    sar eax, HEIGHTBITS             ; mid
    movsx ecx, word [floorclip+ebx*2]
    cmp eax, ecx
    jl .t1
    lea eax, [ecx-1]
.t1:
    cmp eax, esi
    jl .t2
    mov [dc_yl], esi
    mov [dc_yh], eax
    mov [ceilingclip+ebx*2], ax
    mov eax, [rw_toptexturemid]
    mov [dc_texturemid], eax
    ccall R_GetColumn, dword [toptexture], dword [rs_texcol]
    mov [dc_source], eax
    call [colfunc]
    jmp .bot
.t2:
    lea eax, [esi-1]
    mov [ceilingclip+ebx*2], ax
    jmp .bot
.notop:
    cmp dword [markceiling], 0
    je .bot
    lea eax, [esi-1]
    mov [ceilingclip+ebx*2], ax
.bot:
    cmp dword [bottomtexture], 0
    je .nobot
    mov eax, [pixlow]
    mov ecx, eax
    add ecx, [pixlowstep]
    mov [pixlow], ecx
    add eax, HEIGHTUNIT-1
    sar eax, HEIGHTBITS
    movsx ecx, word [ceilingclip+ebx*2]
    cmp eax, ecx
    jg .b1
    lea eax, [ecx+1]
.b1:
    cmp eax, edi
    jg .b2
    mov [dc_yl], eax
    mov [dc_yh], edi
    mov [floorclip+ebx*2], ax
    mov eax, [rw_bottomtexturemid]
    mov [dc_texturemid], eax
    ccall R_GetColumn, dword [bottomtexture], dword [rs_texcol]
    mov [dc_source], eax
    call [colfunc]
    jmp .msk
.b2:
    lea eax, [edi+1]
    mov [floorclip+ebx*2], ax
    jmp .msk
.nobot:
    cmp dword [markfloor], 0
    je .msk
    lea eax, [edi+1]
    mov [floorclip+ebx*2], ax
.msk:
    cmp dword [maskedtexture], 0
    je .next
    mov eax, [rs_texcol]
    mov edx, [maskedtexturecol]
    mov [edx+ebx*2], ax
.next:
    mov eax, [rw_scalestep]
    add [rw_scale], eax
    mov eax, [topstep]
    add [topfrac], eax
    mov eax, [bottomstep]
    add [bottomfrac], eax
    inc ebx
    jmp .col
.done:
    mov [rw_x], ebx
    pop ebp
    pop edi
    pop esi
    pop ebx
    ret

; rs_light: eax = light step before clamping -> walllights
rs_setwalllights:
    test eax, eax
    jns .a
    xor eax, eax
.a:
    cmp eax, LIGHTLEVELS-1
    jle .b
    mov eax, LIGHTLEVELS-1
.b:
    imul eax, MAXLIGHTSCALE*4
    add eax, scalelight
    mov [walllights], eax
    ret

; R_StoreWallRange(start, stop) - one stretch (09 §5)
; locals: -4 hyp, -8 sineval
FUNC R_StoreWallRange
    PROLOGUE 8
    mov edi, [ds_p]
    cmp edi, drawsegs + MAXDRAWSEGS*drawseg_t_size
    je .ret
    mov eax, [ebp+8]
    cmp eax, [viewwidth]
    jge .bad
    cmp eax, [ebp+12]
    jle .good
.bad:
    ccall I_Error, rs_e_bad, dword [ebp+8], dword [ebp+12]
.good:
    mov esi, [curline]
    mov eax, [esi+seg_t.sidedef]
    mov [sidedef], eax
    mov eax, [esi+seg_t.linedef]
    mov [linedef], eax
    or dword [eax+line_t.flags], ML_MAPPED
    mov eax, [esi+seg_t.angle]
    add eax, ANG90
    mov [rw_normalangle], eax
    sub eax, [rw_angle1]
    cdq
    xor eax, edx
    sub eax, edx
    cmp eax, ANG90
    jbe .oa
    mov eax, ANG90
.oa:
    mov ecx, ANG90
    sub ecx, eax
    shr ecx, ANGLETOFINESHIFT
    mov ecx, [finesine+ecx*4]
    mov [ebp-8], ecx
    mov ecx, [esi+seg_t.v1]
    ccall R_PointToDist, dword [ecx], dword [ecx+4]
    mov [ebp-4], eax
    imul dword [ebp-8]
    shrd eax, edx, 16
    mov [rw_distance], eax
    mov eax, [ebp+8]
    mov [edi+drawseg_t.x1], eax
    mov [rw_x], eax
    mov ecx, [ebp+12]
    mov [edi+drawseg_t.x2], ecx
    inc ecx
    mov [rw_stopx], ecx
    mov [edi+drawseg_t.curline], esi
    mov eax, [xtoviewangle+eax*4]
    add eax, [viewangle]
    ccall R_ScaleFromGlobalAngle, eax
    mov [edi+drawseg_t.scale1], eax
    mov [rw_scale], eax
    mov ecx, [ebp+12]
    cmp ecx, [ebp+8]
    jle .one
    mov eax, [xtoviewangle+ecx*4]
    add eax, [viewangle]
    ccall R_ScaleFromGlobalAngle, eax
    mov [edi+drawseg_t.scale2], eax
    sub eax, [rw_scale]
    mov ecx, [ebp+12]
    sub ecx, [ebp+8]
    cdq
    idiv ecx
    mov [edi+drawseg_t.scalestep], eax
    mov [rw_scalestep], eax
    jmp .sc
.one:
    mov eax, [rw_scale]
    mov [edi+drawseg_t.scale2], eax
.sc:
    mov ebx, [frontsector]
    mov eax, [ebx+sector_t.ceilingheight]
    sub eax, [viewz]
    mov [worldtop], eax
    mov eax, [ebx+sector_t.floorheight]
    sub eax, [viewz]
    mov [worldbottom], eax
    xor eax, eax
    mov [midtexture], eax
    mov [toptexture], eax
    mov [bottomtexture], eax
    mov [maskedtexture], eax
    mov [edi+drawseg_t.maskedtexturecol], eax
    mov edx, [backsector]
    test edx, edx
    jnz .two
    ; ---- single sided
    mov ecx, [sidedef]
    mov eax, [ecx+side_t.midtexture]
    mov edx, [texturetranslation]
    mov edx, [edx+eax*4]
    mov [midtexture], edx
    mov dword [markfloor], 1
    mov dword [markceiling], 1
    mov edx, [linedef]
    test dword [edx+line_t.flags], ML_DONTPEGBOTTOM
    jz .np1
    mov edx, [textureheight]
    mov edx, [edx+eax*4]
    add edx, [ebx+sector_t.floorheight]
    sub edx, [viewz]
    jmp .np2
.np1:
    mov edx, [worldtop]
.np2:
    add edx, [ecx+side_t.rowoffset]
    mov [rw_midtexturemid], edx
    mov dword [edi+drawseg_t.silhouette], SIL_BOTH
    mov dword [edi+drawseg_t.sprtopclip], screenheightarray
    mov dword [edi+drawseg_t.sprbottomclip], negonearray
    mov dword [edi+drawseg_t.bsilheight], MAXINT
    mov dword [edi+drawseg_t.tsilheight], MININT
    jmp .tex
.two:
    ; ---- two sided
    xor eax, eax
    mov [edi+drawseg_t.sprtopclip], eax
    mov [edi+drawseg_t.sprbottomclip], eax
    mov [edi+drawseg_t.silhouette], eax
    mov eax, [ebx+sector_t.floorheight]
    cmp eax, [edx+sector_t.floorheight]
    jle .b1
    mov dword [edi+drawseg_t.silhouette], SIL_BOTTOM
    mov [edi+drawseg_t.bsilheight], eax
    jmp .b2
.b1:
    mov eax, [edx+sector_t.floorheight]
    cmp eax, [viewz]
    jle .b2
    mov dword [edi+drawseg_t.silhouette], SIL_BOTTOM
    mov dword [edi+drawseg_t.bsilheight], MAXINT
.b2:
    mov eax, [ebx+sector_t.ceilingheight]
    cmp eax, [edx+sector_t.ceilingheight]
    jge .t1
    or dword [edi+drawseg_t.silhouette], SIL_TOP
    mov [edi+drawseg_t.tsilheight], eax
    jmp .t2
.t1:
    mov eax, [edx+sector_t.ceilingheight]
    cmp eax, [viewz]
    jge .t2
    or dword [edi+drawseg_t.silhouette], SIL_TOP
    mov dword [edi+drawseg_t.tsilheight], MININT
.t2:
    mov eax, [edx+sector_t.ceilingheight]
    cmp eax, [ebx+sector_t.floorheight]
    jg .c1
    mov dword [edi+drawseg_t.sprbottomclip], negonearray
    mov dword [edi+drawseg_t.bsilheight], MAXINT
    or dword [edi+drawseg_t.silhouette], SIL_BOTTOM
.c1:
    mov eax, [edx+sector_t.floorheight]
    cmp eax, [ebx+sector_t.ceilingheight]
    jl .c2
    mov dword [edi+drawseg_t.sprtopclip], screenheightarray
    mov dword [edi+drawseg_t.tsilheight], MININT
    or dword [edi+drawseg_t.silhouette], SIL_TOP
.c2:
    mov eax, [edx+sector_t.ceilingheight]
    sub eax, [viewz]
    mov [worldhigh], eax
    mov eax, [edx+sector_t.floorheight]
    sub eax, [viewz]
    mov [worldlow], eax
    ; between two skies
    mov eax, [skyflatnum]
    cmp [ebx+sector_t.ceilingpic], eax
    jne .ns
    cmp [edx+sector_t.ceilingpic], eax
    jne .ns
    mov eax, [worldhigh]
    mov [worldtop], eax
.ns:
    xor ecx, ecx
    mov eax, [worldlow]
    cmp eax, [worldbottom]
    jne .mf1
    mov eax, [edx+sector_t.floorpic]
    cmp eax, [ebx+sector_t.floorpic]
    jne .mf1
    mov eax, [edx+sector_t.lightlevel]
    cmp eax, [ebx+sector_t.lightlevel]
    je .mf2
.mf1:
    mov ecx, 1
.mf2:
    mov [markfloor], ecx
    xor ecx, ecx
    mov eax, [worldhigh]
    cmp eax, [worldtop]
    jne .mc1
    mov eax, [edx+sector_t.ceilingpic]
    cmp eax, [ebx+sector_t.ceilingpic]
    jne .mc1
    mov eax, [edx+sector_t.lightlevel]
    cmp eax, [ebx+sector_t.lightlevel]
    je .mc2
.mc1:
    mov ecx, 1
.mc2:
    mov [markceiling], ecx
    mov eax, [edx+sector_t.ceilingheight]
    cmp eax, [ebx+sector_t.floorheight]
    jle .shut
    mov eax, [edx+sector_t.floorheight]
    cmp eax, [ebx+sector_t.ceilingheight]
    jl .noshut
.shut:
    mov dword [markceiling], 1
    mov dword [markfloor], 1
.noshut:
    mov ecx, [sidedef]
    mov eax, [worldhigh]
    cmp eax, [worldtop]
    jge .notop
    mov eax, [ecx+side_t.toptexture]
    mov edx, [texturetranslation]
    mov edx, [edx+eax*4]
    mov [toptexture], edx
    mov edx, [linedef]
    test dword [edx+line_t.flags], ML_DONTPEGTOP
    jz .tp1
    mov edx, [worldtop]
    jmp .tp2
.tp1:
    mov edx, [textureheight]
    mov edx, [edx+eax*4]
    mov eax, [backsector]
    add edx, [eax+sector_t.ceilingheight]
    sub edx, [viewz]
.tp2:
    mov [rw_toptexturemid], edx
.notop:
    mov eax, [worldlow]
    cmp eax, [worldbottom]
    jle .nobot
    mov eax, [ecx+side_t.bottomtexture]
    mov edx, [texturetranslation]
    mov edx, [edx+eax*4]
    mov [bottomtexture], edx
    mov edx, [linedef]
    test dword [edx+line_t.flags], ML_DONTPEGBOTTOM
    jz .bp1
    mov edx, [worldtop]
    jmp .bp2
.bp1:
    mov edx, [worldlow]
.bp2:
    mov [rw_bottomtexturemid], edx
.nobot:
    mov eax, [ecx+side_t.rowoffset]
    add [rw_toptexturemid], eax
    add [rw_bottomtexturemid], eax
    cmp dword [ecx+side_t.midtexture], 0
    je .tex
    mov dword [maskedtexture], 1
    mov eax, [lastopening]
    mov edx, [rw_x]
    add edx, edx
    sub eax, edx
    mov [edi+drawseg_t.maskedtexturecol], eax
    mov [maskedtexturecol], eax
    mov eax, [rw_stopx]
    sub eax, [rw_x]
    add eax, eax
    add [lastopening], eax
.tex:
    mov eax, [midtexture]
    or eax, [toptexture]
    or eax, [bottomtexture]
    or eax, [maskedtexture]
    mov [segtextured], eax
    test eax, eax
    jz .notex
    mov eax, [rw_normalangle]
    sub eax, [rw_angle1]
    mov ecx, eax
    cmp eax, ANG180
    jbe .o1
    neg eax
.o1:
    cmp eax, ANG90
    jbe .o2
    mov eax, ANG90
.o2:
    shr eax, ANGLETOFINESHIFT
    mov eax, [finesine+eax*4]
    imul dword [ebp-4]
    shrd eax, edx, 16
    cmp ecx, ANG180
    jae .o3
    neg eax
.o3:
    mov edx, [sidedef]
    add eax, [edx+side_t.textureoffset]
    add eax, [esi+seg_t.offset]
    mov [rw_offset], eax
    mov eax, ANG90
    add eax, [viewangle]
    sub eax, [rw_normalangle]
    mov [rw_centerangle], eax
    cmp dword [fixedcolormap], 0
    jne .notex
    mov eax, [ebx+sector_t.lightlevel]
    sar eax, LIGHTSEGSHIFT
    add eax, [extralight]
    mov ecx, [esi+seg_t.v1]
    mov edx, [esi+seg_t.v2]
    push ebx
    mov ebx, [ecx+4]
    cmp ebx, [edx+4]
    jne .l1
    dec eax
    jmp .l2
.l1:
    mov ebx, [ecx]
    cmp ebx, [edx]
    jne .l2
    inc eax
.l2:
    pop ebx
    call rs_setwalllights
.notex:
    ; planes never end at walls above/below the eye
    mov eax, [ebx+sector_t.floorheight]
    cmp eax, [viewz]
    jl .k1
    mov dword [markfloor], 0
.k1:
    mov eax, [ebx+sector_t.ceilingheight]
    cmp eax, [viewz]
    jg .k2
    mov eax, [ebx+sector_t.ceilingpic]
    cmp eax, [skyflatnum]
    je .k2
    mov dword [markceiling], 0
.k2:
    sar dword [worldtop], 4
    sar dword [worldbottom], 4
    mov ecx, [centeryfrac]
    sar ecx, 4
    mov eax, [rw_scalestep]
    imul dword [worldtop]
    shrd eax, edx, 16
    neg eax
    mov [topstep], eax
    mov eax, [worldtop]
    imul dword [rw_scale]
    shrd eax, edx, 16
    mov edx, ecx
    sub edx, eax
    mov [topfrac], edx
    mov eax, [rw_scalestep]
    imul dword [worldbottom]
    shrd eax, edx, 16
    neg eax
    mov [bottomstep], eax
    mov eax, [worldbottom]
    imul dword [rw_scale]
    shrd eax, edx, 16
    mov edx, ecx
    sub edx, eax
    mov [bottomfrac], edx
    cmp dword [backsector], 0
    je .nb
    sar dword [worldhigh], 4
    sar dword [worldlow], 4
    mov eax, [worldhigh]
    cmp eax, [worldtop]
    jge .nh
    imul dword [rw_scale]
    shrd eax, edx, 16
    mov edx, ecx
    sub edx, eax
    mov [pixhigh], edx
    mov eax, [rw_scalestep]
    imul dword [worldhigh]
    shrd eax, edx, 16
    neg eax
    mov [pixhighstep], eax
.nh:
    mov eax, [worldlow]
    cmp eax, [worldbottom]
    jle .nb
    imul dword [rw_scale]
    shrd eax, edx, 16
    mov edx, ecx
    sub edx, eax
    mov [pixlow], edx
    mov eax, [rw_scalestep]
    imul dword [worldlow]
    shrd eax, edx, 16
    neg eax
    mov [pixlowstep], eax
.nb:
    mov ecx, [rw_stopx]
    dec ecx
    cmp dword [markceiling], 0
    je .nmc
    push ecx
    ccall R_CheckPlane, dword [ceilingplane], dword [rw_x], ecx
    mov [ceilingplane], eax
    pop ecx
.nmc:
    cmp dword [markfloor], 0
    je .nmf
    ccall R_CheckPlane, dword [floorplane], dword [rw_x], ecx
    mov [floorplane], eax
.nmf:
    call rs_RenderSegLoop
    ; remember the clip rows for sprites (09 §9.1)
    mov edi, [ds_p]
    test dword [edi+drawseg_t.silhouette], SIL_TOP
    jnz .s1
    cmp dword [maskedtexture], 0
    je .s2
.s1:
    cmp dword [edi+drawseg_t.sprtopclip], 0
    jne .s2
    mov eax, [ebp+8]
    lea esi, [ceilingclip+eax*2]
    call rs_saveclip
    mov [edi+drawseg_t.sprtopclip], eax
.s2:
    test dword [edi+drawseg_t.silhouette], SIL_BOTTOM
    jnz .s3
    cmp dword [maskedtexture], 0
    je .s4
.s3:
    cmp dword [edi+drawseg_t.sprbottomclip], 0
    jne .s4
    mov eax, [ebp+8]
    lea esi, [floorclip+eax*2]
    call rs_saveclip
    mov [edi+drawseg_t.sprbottomclip], eax
.s4:
    cmp dword [maskedtexture], 0
    je .s6
    test dword [edi+drawseg_t.silhouette], SIL_TOP
    jnz .s5
    or dword [edi+drawseg_t.silhouette], SIL_TOP
    mov dword [edi+drawseg_t.tsilheight], MININT
.s5:
    test dword [edi+drawseg_t.silhouette], SIL_BOTTOM
    jnz .s6
    or dword [edi+drawseg_t.silhouette], SIL_BOTTOM
    mov dword [edi+drawseg_t.bsilheight], MAXINT
.s6:
    add dword [ds_p], drawseg_t_size
.ret:
    EPILOGUE

; rs_saveclip: esi = source clip (at start), [ebp+8] = start; copies
; rw_stopx-start shorts to lastopening. Returns eax = lastopening - start.
rs_saveclip:
    push edi
    mov ecx, [rw_stopx]
    sub ecx, [ebp+8]
    mov edi, [lastopening]
    mov eax, edi
    mov edx, [ebp+8]
    add edx, edx
    sub eax, edx
    rep movsw
    mov [lastopening], edi
    pop edi
    ret

section .data
rs_e_bad: db "Bad R_RenderWallRange: %i to %i", 0

section .bss
alignb 4
GLOBAL_DATA sidedef
    resd 1
GLOBAL_DATA linedef
    resd 1
GLOBAL_DATA rw_x
    resd 1
GLOBAL_DATA rw_stopx
    resd 1
GLOBAL_DATA rw_scale
    resd 1
GLOBAL_DATA rw_scalestep
    resd 1
GLOBAL_DATA rw_distance
    resd 1
GLOBAL_DATA rw_normalangle
    resd 1
GLOBAL_DATA rw_offset
    resd 1
GLOBAL_DATA rw_centerangle
    resd 1
GLOBAL_DATA rw_midtexturemid
    resd 1
GLOBAL_DATA rw_toptexturemid
    resd 1
GLOBAL_DATA rw_bottomtexturemid
    resd 1
GLOBAL_DATA worldtop
    resd 1
GLOBAL_DATA worldbottom
    resd 1
GLOBAL_DATA worldhigh
    resd 1
GLOBAL_DATA worldlow
    resd 1
GLOBAL_DATA midtexture
    resd 1
GLOBAL_DATA toptexture
    resd 1
GLOBAL_DATA bottomtexture
    resd 1
GLOBAL_DATA maskedtexture
    resd 1
GLOBAL_DATA segtextured
    resd 1
GLOBAL_DATA markfloor
    resd 1
GLOBAL_DATA markceiling
    resd 1
GLOBAL_DATA maskedtexturecol
    resd 1
GLOBAL_DATA topfrac
    resd 1
GLOBAL_DATA topstep
    resd 1
GLOBAL_DATA bottomfrac
    resd 1
GLOBAL_DATA bottomstep
    resd 1
GLOBAL_DATA pixhigh
    resd 1
GLOBAL_DATA pixlow
    resd 1
GLOBAL_DATA pixhighstep
    resd 1
GLOBAL_DATA pixlowstep
    resd 1
rs_texcol: resd 1
section .text
