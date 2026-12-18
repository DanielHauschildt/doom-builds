; =====================================================================
; render_bsp.asm -- r_bsp.c and r_segs.c   (chapter 09 §5, §9.1, §10)
; =====================================================================
section .text

R_ClearClipSegs:
        mov     dword [solidsegs], -0x7fffffff
        mov     dword [solidsegs+4], -1
        mov     eax, [viewwidth]
        mov     [solidsegs+8], eax
        mov     dword [solidsegs+12], 0x7fffffff
        mov     dword [newend], solidsegs+16
        ret

R_ClearDrawSegs:
        mov     dword [ds_p], drawsegs
        ret

; R_ClipSolidWallSegment(edi=first, esi=last)
R_ClipSolidWallSegment:
        push    rbx
        push    r12
        push    r13
        push    r14
        mov     r12d, edi
        mov     r13d, esi
        mov     ebx, solidsegs
        lea     eax, [r12-1]
.w:     cmp     [rbx+4], eax
        jge     .wd
        add     rbx, 8
        jmp     .w
.wd:    cmp     r12d, [rbx]
        jge     .nofront
        mov     eax, [rbx]
        dec     eax
        cmp     r13d, eax
        jge     .partial
        ; entirely visible: insert a new clippost
        mov     edi, r12d
        mov     esi, r13d
        call    R_StoreWallRange
        mov     r14d, [newend]
        lea     eax, [r14+8]
        mov     [newend], eax
.ins:   cmp     r14, rbx
        je      .insd
        mov     rax, [r14-8]
        mov     [r14], rax
        sub     r14, 8
        jmp     .ins
.insd:  mov     [rbx], r12d
        mov     [rbx+4], r13d
        jmp     .ret
.partial:
        mov     edi, r12d
        mov     esi, [rbx]
        dec     esi
        call    R_StoreWallRange
        mov     [rbx], r12d
.nofront:
        cmp     r13d, [rbx+4]
        jle     .ret
        mov     r14, rbx                     ; next
.lp:    mov     eax, [r14+8]
        dec     eax
        cmp     r13d, eax
        jl      .after
        mov     edi, [r14+4]
        inc     edi
        mov     esi, [r14+8]
        dec     esi
        call    R_StoreWallRange
        add     r14, 8
        cmp     r13d, [r14+4]
        jg      .lp
        mov     eax, [r14+4]
        mov     [rbx+4], eax
        jmp     .crunch
.after: mov     edi, [r14+4]
        inc     edi
        mov     esi, r13d
        call    R_StoreWallRange
        mov     [rbx+4], r13d
.crunch:
        cmp     r14, rbx
        je      .ret
        ; while (next++ != newend) *++start = *next;   (keeps one entry too many)
.cr:    mov     rax, r14
        add     r14, 8
        cmp     eax, [newend]
        je      .crd
        add     rbx, 8
        mov     rax, [r14]
        mov     [rbx], rax
        jmp     .cr
.crd:   lea     eax, [rbx+8]
        mov     [newend], eax
.ret:   pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; R_ClipPassWallSegment(edi=first, esi=last)
R_ClipPassWallSegment:
        push    rbx
        push    r12
        push    r13
        mov     r12d, edi
        mov     r13d, esi
        mov     ebx, solidsegs
        lea     eax, [r12-1]
.w:     cmp     [rbx+4], eax
        jge     .wd
        add     rbx, 8
        jmp     .w
.wd:    cmp     r12d, [rbx]
        jge     .nofront
        mov     eax, [rbx]
        dec     eax
        cmp     r13d, eax
        jge     .partial
        mov     edi, r12d
        mov     esi, r13d
        call    R_StoreWallRange
        jmp     .ret
.partial:
        mov     edi, r12d
        mov     esi, [rbx]
        dec     esi
        call    R_StoreWallRange
.nofront:
        cmp     r13d, [rbx+4]
        jle     .ret
.lp:    mov     eax, [rbx+8]
        dec     eax
        cmp     r13d, eax
        jl      .after
        mov     edi, [rbx+4]
        inc     edi
        mov     esi, [rbx+8]
        dec     esi
        call    R_StoreWallRange
        add     rbx, 8
        cmp     r13d, [rbx+4]
        jle     .ret
        jmp     .lp
.after: mov     edi, [rbx+4]
        inc     edi
        mov     esi, r13d
        call    R_StoreWallRange
.ret:   pop     r13
        pop     r12
        pop     rbx
        ret

; R_AddLine(rdi = seg)
R_AddLine:
        push    rbx
        push    r12
        push    r13
        push    r14
        mov     rbx, rdi
        mov     [curline], edi
        mov     eax, [rbx+seg_t.v1]
        mov     edi, [rax+vertex.x]
        mov     esi, [rax+vertex.y]
        call    R_PointToAngle
        mov     r12d, eax                    ; angle1
        mov     eax, [rbx+seg_t.v2]
        mov     edi, [rax+vertex.x]
        mov     esi, [rax+vertex.y]
        call    R_PointToAngle
        mov     r13d, eax                    ; angle2
        mov     r14d, r12d
        sub     r14d, r13d                   ; span
        cmp     r14d, ANG180
        jae     .ret
        mov     [rw_angle1], r12d
        sub     r12d, [viewangle]
        sub     r13d, [viewangle]
        mov     ecx, [clipangle]
        lea     edx, [rcx+rcx]               ; 2*clipangle
        lea     eax, [r12+rcx]               ; tspan
        cmp     eax, edx
        jbe     .c1
        sub     eax, edx
        cmp     eax, r14d
        jae     .ret
        mov     r12d, ecx
.c1:    mov     eax, ecx
        sub     eax, r13d
        cmp     eax, edx
        jbe     .c2
        sub     eax, edx
        cmp     eax, r14d
        jae     .ret
        mov     r13d, ecx
        neg     r13d
.c2:    add     r12d, ANG90
        shr     r12d, ANGLETOFINESHIFT
        add     r13d, ANG90
        shr     r13d, ANGLETOFINESHIFT
        mov     r12d, [viewangletox+r12*4]   ; x1
        mov     r13d, [viewangletox+r13*4]   ; x2
        cmp     r12d, r13d
        je      .ret
        dec     r13d
        mov     eax, [rbx+seg_t.backsector]
        mov     [backsector], eax
        test    eax, eax
        jz      .solid
        mov     ecx, [frontsector]
        mov     edx, [rax+sector.ceilingheight]
        cmp     edx, [rcx+sector.floorheight]
        jle     .solid
        mov     edx, [rax+sector.floorheight]
        cmp     edx, [rcx+sector.ceilingheight]
        jge     .solid
        mov     edx, [rax+sector.ceilingheight]
        cmp     edx, [rcx+sector.ceilingheight]
        jne     .pass
        mov     edx, [rax+sector.floorheight]
        cmp     edx, [rcx+sector.floorheight]
        jne     .pass
        mov     edx, [rax+sector.ceilingpic]
        cmp     edx, [rcx+sector.ceilingpic]
        jne     .pass
        mov     edx, [rax+sector.floorpic]
        cmp     edx, [rcx+sector.floorpic]
        jne     .pass
        mov     edx, [rax+sector.lightlevel]
        cmp     edx, [rcx+sector.lightlevel]
        jne     .pass
        mov     eax, [rbx+seg_t.sidedef]
        cmp     dword [rax+side.midtexture], 0
        je      .ret
.pass:  mov     edi, r12d
        mov     esi, r13d
        call    R_ClipPassWallSegment
        jmp     .ret
.solid: mov     edi, r12d
        mov     esi, r13d
        call    R_ClipSolidWallSegment
.ret:   pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; R_CheckBBox(rdi = bspcoord[4]) -> eax
R_CheckBBox:
        push    rbx
        push    r12
        push    r13
        push    r14
        mov     rbx, rdi
        mov     eax, [viewx]
        xor     ecx, ecx
        cmp     eax, [rbx+BOXLEFT*4]
        jle     .bx
        inc     ecx
        cmp     eax, [rbx+BOXRIGHT*4]
        jl      .bx
        inc     ecx
.bx:    mov     eax, [viewy]
        xor     edx, edx
        cmp     eax, [rbx+BOXTOP*4]
        jge     .by
        inc     edx
        cmp     eax, [rbx+BOXBOTTOM*4]
        jg      .by
        inc     edx
.by:    shl     edx, 2
        add     edx, ecx                     ; boxpos
        cmp     edx, 5
        je      .true
        shl     edx, 4
        lea     r14, [r_checkcoord+rdx]
        mov     eax, [r14]
        mov     edi, [rbx+rax*4]
        mov     eax, [r14+4]
        mov     esi, [rbx+rax*4]
        call    R_PointToAngle
        sub     eax, [viewangle]
        mov     r12d, eax                    ; angle1
        mov     eax, [r14+8]
        mov     edi, [rbx+rax*4]
        mov     eax, [r14+12]
        mov     esi, [rbx+rax*4]
        call    R_PointToAngle
        sub     eax, [viewangle]
        mov     r13d, eax                    ; angle2
        mov     r14d, r12d
        sub     r14d, r13d                   ; span
        cmp     r14d, ANG180
        jae     .true
        mov     ecx, [clipangle]
        lea     edx, [rcx+rcx]
        lea     eax, [r12+rcx]
        cmp     eax, edx
        jbe     .c1
        sub     eax, edx
        cmp     eax, r14d
        jae     .false
        mov     r12d, ecx
.c1:    mov     eax, ecx
        sub     eax, r13d
        cmp     eax, edx
        jbe     .c2
        sub     eax, edx
        cmp     eax, r14d
        jae     .false
        mov     r13d, ecx
        neg     r13d
.c2:    add     r12d, ANG90
        shr     r12d, ANGLETOFINESHIFT
        add     r13d, ANG90
        shr     r13d, ANGLETOFINESHIFT
        mov     r12d, [viewangletox+r12*4]   ; sx1
        mov     r13d, [viewangletox+r13*4]   ; sx2
        cmp     r12d, r13d
        je      .false
        dec     r13d
        mov     eax, solidsegs
.w:     cmp     [rax+4], r13d
        jge     .wd
        add     rax, 8
        jmp     .w
.wd:    cmp     r12d, [rax]
        jl      .true
        cmp     r13d, [rax+4]
        jg      .true
.false: xor     eax, eax
        jmp     .ret
.true:  mov     eax, 1
.ret:   pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; R_Subsector(edi = num)
R_Subsector:
        push    rbx
        push    r12
        push    r13
        inc     dword [sscount]
        imul    eax, edi, subsector_size
        add     eax, [subsectors]
        mov     rbx, rax
        mov     r13d, [rbx+subsector.sector]
        mov     [frontsector], r13d
        mov     r12d, [rbx+subsector.numlines]
        imul    eax, [rbx+subsector.firstline], seg_t_size
        add     eax, [segs]
        mov     ebx, eax                     ; line
        ; floor
        xor     eax, eax
        mov     edi, [r13+sector.floorheight]
        cmp     edi, [viewz]
        jge     .nofl
        mov     esi, [r13+sector.floorpic]
        mov     edx, [r13+sector.lightlevel]
        call    R_FindPlane
.nofl:  mov     [floorplane], eax
        xor     eax, eax
        mov     edi, [r13+sector.ceilingheight]
        mov     esi, [r13+sector.ceilingpic]
        cmp     edi, [viewz]
        jg      .ce
        cmp     esi, [skyflatnum]
        jne     .noce
.ce:    mov     edx, [r13+sector.lightlevel]
        call    R_FindPlane
.noce:  mov     [ceilingplane], eax
        mov     rdi, r13
        call    R_AddSprites
.lines: test    r12d, r12d
        jz      .done
        dec     r12d
        mov     rdi, rbx
        call    R_AddLine
        add     rbx, seg_t_size
        jmp     .lines
.done:  mov     eax, [newend]
        sub     eax, solidsegs
        cmp     eax, 32*8
        jbe     .ok
        mov     rdi, r_str_ssover
        xor     esi, esi
        call    r_ErrorName
.ok:    pop     r13
        pop     r12
        pop     rbx
        ret

; R_RenderBSPNode(edi = bspnum)
R_RenderBSPNode:
        test    edi, NF_SUBSECTOR
        jz      .node
        cmp     edi, -1
        jne     .ss
        xor     edi, edi
        jmp     R_Subsector
.ss:    and     edi, NF_SUBSECTOR-1
        jmp     R_Subsector
.node:  push    rbx
        push    r12
        imul    eax, edi, node_size
        add     eax, [nodes]
        mov     rbx, rax
        mov     edi, [viewx]
        mov     esi, [viewy]
        mov     rdx, rbx
        call    R_PointOnSide
        mov     r12d, eax                    ; side
        mov     edi, [rbx+node.children+rax*4]
        call    R_RenderBSPNode
        mov     eax, r12d
        xor     eax, 1
        shl     eax, 4
        lea     rdi, [rbx+node.bbox+rax]
        call    R_CheckBBox
        test    eax, eax
        jz      .out
        mov     eax, r12d
        xor     eax, 1
        mov     edi, [rbx+node.children+rax*4]
        call    R_RenderBSPNode
.out:   pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; r_segs.c
; ---------------------------------------------------------------------

; r_LightNum(rsi = sector, rdi = seg or 0) -> rax = scalelight row pointer
r_WallLights:
        mov     eax, [rsi+sector.lightlevel]
        sar     eax, 4
        add     eax, [extralight]
        test    rdi, rdi
        jz      .clamp
        mov     ecx, [rdi+seg_t.v1]
        mov     edx, [rdi+seg_t.v2]
        mov     r8d, [rcx+vertex.y]
        cmp     r8d, [rdx+vertex.y]
        jne     .nx
        dec     eax
        jmp     .clamp
.nx:    mov     r8d, [rcx+vertex.x]
        cmp     r8d, [rdx+vertex.x]
        jne     .clamp
        inc     eax
.clamp: test    eax, eax
        jns     .p
        xor     eax, eax
.p:     cmp     eax, R_LIGHTLEVELS-1
        jle     .q
        mov     eax, R_LIGHTLEVELS-1
.q:     imul    eax, eax, R_MAXLIGHTSCALE*4
        add     eax, scalelight
        ret

; R_StoreWallRange(edi = start, esi = stop)
R_StoreWallRange:
        push    rbx
        push    rbp
        push    r12
        push    r13
        push    r14
        push    r15
        mov     ebx, [ds_p]
        cmp     ebx, drawsegs+R_MAXDRAWSEGS*R_DS_SIZE
        je      .ret
        mov     r12d, edi
        mov     r13d, esi
        mov     r14d, [curline]
        mov     r15d, [frontsector]
        mov     ebp, [backsector]
        mov     eax, [r14+seg_t.sidedef]
        mov     [r_sidedef], eax
        mov     eax, [r14+seg_t.linedef]
        mov     [r_linedef], eax
        or      dword [rax+line.flags], ML_MAPPED
        mov     eax, [r14+seg_t.angle]
        add     eax, ANG90
        mov     [rw_normalangle], eax
        sub     eax, [rw_angle1]
        mov     ecx, eax
        neg     ecx
        cmovs   ecx, eax                     ; abs (MININT stays)
        cmp     ecx, ANG90
        jbe     .oa
        mov     ecx, ANG90
.oa:    mov     eax, ANG90
        sub     eax, ecx                     ; distangle
        push    rax
        mov     eax, [r14+seg_t.v1]
        mov     edi, [rax+vertex.x]
        mov     esi, [rax+vertex.y]
        call    R_PointToDist
        mov     [r_hyp], eax
        pop     rcx
        shr     ecx, ANGLETOFINESHIFT
        imul    dword [finesine+rcx*4]
        shrd    eax, edx, 16
        mov     [rw_distance], eax
        mov     [rbx+R_DS_X1], r12d
        mov     [rw_x], r12d
        mov     [rbx+R_DS_X2], r13d
        mov     [rbx+R_DS_CURLINE], r14d
        lea     eax, [r13+1]
        mov     [rw_stopx], eax
        mov     edi, [xtoviewangle+r12*4]
        add     edi, [viewangle]
        call    R_ScaleFromGlobalAngle
        mov     [rbx+R_DS_SCALE1], eax
        mov     [rw_scale], eax
        cmp     r13d, r12d
        jle     .one
        mov     edi, [xtoviewangle+r13*4]
        add     edi, [viewangle]
        call    R_ScaleFromGlobalAngle
        mov     [rbx+R_DS_SCALE2], eax
        sub     eax, [rw_scale]
        mov     ecx, r13d
        sub     ecx, r12d
        cdq
        idiv    ecx
        mov     [rbx+R_DS_SCALESTEP], eax
        mov     [rw_scalestep], eax
        jmp     .sc
.one:   mov     eax, [rbx+R_DS_SCALE1]
        mov     [rbx+R_DS_SCALE2], eax
.sc:
        mov     eax, [r15+sector.ceilingheight]
        sub     eax, [viewz]
        mov     [worldtop], eax
        mov     eax, [r15+sector.floorheight]
        sub     eax, [viewz]
        mov     [worldbottom], eax
        xor     eax, eax
        mov     [midtexture], eax
        mov     [toptexture], eax
        mov     [bottomtexture], eax
        mov     [maskedtexture], eax
        mov     [rbx+R_DS_MASKED], eax
        mov     r8d, [r_sidedef]
        mov     r9d, [r_linedef]
        mov     r10d, [texturetranslation]
        mov     r11d, [textureheight]
        test    ebp, ebp
        jnz     .twosided
        ; ---- single sided
        mov     eax, [r8+side.midtexture]
        mov     eax, [r10+rax*4]
        mov     [midtexture], eax
        mov     dword [markfloor], 1
        mov     dword [markceiling], 1
        test    dword [r9+line.flags], ML_DONTPEGBOTTOM
        jz      .s1
        mov     eax, [r8+side.midtexture]
        mov     eax, [r11+rax*4]
        add     eax, [r15+sector.floorheight]
        sub     eax, [viewz]
        jmp     .s2
.s1:    mov     eax, [worldtop]
.s2:    add     eax, [r8+side.rowoffset]
        mov     [rw_midtexturemid], eax
        mov     dword [rbx+R_DS_SIL], R_SIL_BOTH
        mov     dword [rbx+R_DS_TOPCLIP], screenheightarray
        mov     dword [rbx+R_DS_BOTCLIP], negonearray
        mov     dword [rbx+R_DS_BSIL], MAXINT
        mov     dword [rbx+R_DS_TSIL], MININT
        jmp     .textured
.twosided:
        xor     eax, eax
        mov     [rbx+R_DS_TOPCLIP], eax
        mov     [rbx+R_DS_BOTCLIP], eax
        mov     [rbx+R_DS_SIL], eax
        mov     eax, [r15+sector.floorheight]
        cmp     eax, [rbp+sector.floorheight]
        jle     .t1
        mov     dword [rbx+R_DS_SIL], R_SIL_BOTTOM
        mov     [rbx+R_DS_BSIL], eax
        jmp     .t2
.t1:    mov     eax, [rbp+sector.floorheight]
        cmp     eax, [viewz]
        jle     .t2
        mov     dword [rbx+R_DS_SIL], R_SIL_BOTTOM
        mov     dword [rbx+R_DS_BSIL], MAXINT
.t2:    mov     eax, [r15+sector.ceilingheight]
        cmp     eax, [rbp+sector.ceilingheight]
        jge     .t3
        or      dword [rbx+R_DS_SIL], R_SIL_TOP
        mov     [rbx+R_DS_TSIL], eax
        jmp     .t4
.t3:    mov     eax, [rbp+sector.ceilingheight]
        cmp     eax, [viewz]
        jge     .t4
        or      dword [rbx+R_DS_SIL], R_SIL_TOP
        mov     dword [rbx+R_DS_TSIL], MININT
.t4:    mov     eax, [rbp+sector.ceilingheight]
        cmp     eax, [r15+sector.floorheight]
        jg      .t5
        mov     dword [rbx+R_DS_BOTCLIP], negonearray
        mov     dword [rbx+R_DS_BSIL], MAXINT
        or      dword [rbx+R_DS_SIL], R_SIL_BOTTOM
.t5:    mov     eax, [rbp+sector.floorheight]
        cmp     eax, [r15+sector.ceilingheight]
        jl      .t6
        mov     dword [rbx+R_DS_TOPCLIP], screenheightarray
        mov     dword [rbx+R_DS_TSIL], MININT
        or      dword [rbx+R_DS_SIL], R_SIL_TOP
.t6:    mov     eax, [rbp+sector.ceilingheight]
        sub     eax, [viewz]
        mov     [worldhigh], eax
        mov     eax, [rbp+sector.floorheight]
        sub     eax, [viewz]
        mov     [worldlow], eax
        mov     eax, [skyflatnum]
        cmp     [r15+sector.ceilingpic], eax
        jne     .t7
        cmp     [rbp+sector.ceilingpic], eax
        jne     .t7
        mov     eax, [worldhigh]
        mov     [worldtop], eax
.t7:    ; markfloor
        xor     ecx, ecx
        mov     eax, [worldlow]
        cmp     eax, [worldbottom]
        jne     .mf1
        mov     eax, [rbp+sector.floorpic]
        cmp     eax, [r15+sector.floorpic]
        jne     .mf1
        mov     eax, [rbp+sector.lightlevel]
        cmp     eax, [r15+sector.lightlevel]
        je      .mf0
.mf1:   mov     ecx, 1
.mf0:   mov     [markfloor], ecx
        xor     ecx, ecx
        mov     eax, [worldhigh]
        cmp     eax, [worldtop]
        jne     .mc1
        mov     eax, [rbp+sector.ceilingpic]
        cmp     eax, [r15+sector.ceilingpic]
        jne     .mc1
        mov     eax, [rbp+sector.lightlevel]
        cmp     eax, [r15+sector.lightlevel]
        je      .mc0
.mc1:   mov     ecx, 1
.mc0:   mov     [markceiling], ecx
        mov     eax, [rbp+sector.ceilingheight]
        cmp     eax, [r15+sector.floorheight]
        jle     .shut
        mov     eax, [rbp+sector.floorheight]
        cmp     eax, [r15+sector.ceilingheight]
        jl      .notshut
.shut:  mov     dword [markceiling], 1
        mov     dword [markfloor], 1
.notshut:
        mov     eax, [worldhigh]
        cmp     eax, [worldtop]
        jge     .nt
        mov     eax, [r8+side.toptexture]
        mov     eax, [r10+rax*4]
        mov     [toptexture], eax
        test    dword [r9+line.flags], ML_DONTPEGTOP
        jz      .tp1
        mov     eax, [worldtop]
        jmp     .tp2
.tp1:   mov     eax, [r8+side.toptexture]
        mov     eax, [r11+rax*4]
        add     eax, [rbp+sector.ceilingheight]
        sub     eax, [viewz]
.tp2:   mov     [rw_toptexturemid], eax
.nt:    mov     eax, [worldlow]
        cmp     eax, [worldbottom]
        jle     .nb
        mov     eax, [r8+side.bottomtexture]
        mov     eax, [r10+rax*4]
        mov     [bottomtexture], eax
        test    dword [r9+line.flags], ML_DONTPEGBOTTOM
        jz      .bt1
        mov     eax, [worldtop]
        jmp     .bt2
.bt1:   mov     eax, [worldlow]
.bt2:   mov     [rw_bottomtexturemid], eax
.nb:    mov     eax, [r8+side.rowoffset]
        add     [rw_toptexturemid], eax
        add     [rw_bottomtexturemid], eax
        cmp     dword [r8+side.midtexture], 0
        je      .textured
        mov     dword [maskedtexture], 1
        mov     eax, [lastopening]
        mov     ecx, r12d
        add     ecx, ecx
        sub     eax, ecx
        mov     [maskedtexturecol], eax
        mov     [rbx+R_DS_MASKED], eax
        mov     eax, [rw_stopx]
        sub     eax, r12d
        add     eax, eax
        add     [lastopening], eax
.textured:
        mov     eax, [midtexture]
        or      eax, [toptexture]
        or      eax, [bottomtexture]
        or      eax, [maskedtexture]
        mov     [segtextured], eax
        test    eax, eax
        jz      .notex
        mov     eax, [rw_normalangle]
        sub     eax, [rw_angle1]
        mov     ecx, eax
        cmp     ecx, ANG180
        jbe     .o1
        neg     ecx
.o1:    cmp     ecx, ANG90
        jbe     .o2
        mov     ecx, ANG90
.o2:    shr     ecx, ANGLETOFINESHIFT
        mov     r8d, eax                     ; normal - angle1
        mov     eax, [r_hyp]
        imul    dword [finesine+rcx*4]
        shrd    eax, edx, 16
        cmp     r8d, ANG180
        jae     .o3
        neg     eax
.o3:    mov     ecx, [r_sidedef]
        add     eax, [rcx+side.textureoffset]
        add     eax, [r14+seg_t.offset]
        mov     [rw_offset], eax
        mov     eax, ANG90
        add     eax, [viewangle]
        sub     eax, [rw_normalangle]
        mov     [rw_centerangle], eax
        cmp     dword [fixedcolormap], 0
        jne     .notex
        mov     rsi, r15
        mov     rdi, r14
        call    r_WallLights
        mov     [walllights], eax
.notex:
        mov     eax, [r15+sector.floorheight]
        cmp     eax, [viewz]
        jl      .k1
        mov     dword [markfloor], 0
.k1:    mov     eax, [r15+sector.ceilingheight]
        cmp     eax, [viewz]
        jg      .k2
        mov     eax, [r15+sector.ceilingpic]
        cmp     eax, [skyflatnum]
        je      .k2
        mov     dword [markceiling], 0
.k2:    sar     dword [worldtop], 4
        sar     dword [worldbottom], 4
        mov     r8d, [centeryfrac]
        sar     r8d, 4
        mov     eax, [rw_scalestep]
        imul    dword [worldtop]
        shrd    eax, edx, 16
        neg     eax
        mov     [topstep], eax
        mov     eax, [worldtop]
        imul    dword [rw_scale]
        shrd    eax, edx, 16
        mov     ecx, r8d
        sub     ecx, eax
        mov     [topfrac], ecx
        mov     eax, [rw_scalestep]
        imul    dword [worldbottom]
        shrd    eax, edx, 16
        neg     eax
        mov     [bottomstep], eax
        mov     eax, [worldbottom]
        imul    dword [rw_scale]
        shrd    eax, edx, 16
        mov     ecx, r8d
        sub     ecx, eax
        mov     [bottomfrac], ecx
        test    ebp, ebp
        jz      .nob
        sar     dword [worldhigh], 4
        sar     dword [worldlow], 4
        mov     eax, [worldhigh]
        cmp     eax, [worldtop]
        jge     .ph
        imul    dword [rw_scale]
        shrd    eax, edx, 16
        mov     ecx, r8d
        sub     ecx, eax
        mov     [pixhigh], ecx
        mov     eax, [rw_scalestep]
        imul    dword [worldhigh]
        shrd    eax, edx, 16
        neg     eax
        mov     [pixhighstep], eax
.ph:    mov     eax, [worldlow]
        cmp     eax, [worldbottom]
        jle     .nob
        imul    dword [rw_scale]
        shrd    eax, edx, 16
        mov     ecx, r8d
        sub     ecx, eax
        mov     [pixlow], ecx
        mov     eax, [rw_scalestep]
        imul    dword [worldlow]
        shrd    eax, edx, 16
        neg     eax
        mov     [pixlowstep], eax
.nob:   cmp     dword [markceiling], 0
        je      .m1
        mov     edi, [ceilingplane]
        mov     esi, [rw_x]
        mov     edx, [rw_stopx]
        dec     edx
        call    R_CheckPlane
        mov     [ceilingplane], eax
.m1:    cmp     dword [markfloor], 0
        je      .m2
        mov     edi, [floorplane]
        mov     esi, [rw_x]
        mov     edx, [rw_stopx]
        dec     edx
        call    R_CheckPlane
        mov     [floorplane], eax
.m2:    call    R_RenderSegLoop
        ; save sprite clipping info
        mov     ecx, [rw_stopx]
        sub     ecx, r12d                    ; count
        test    dword [rbx+R_DS_SIL], R_SIL_TOP
        jnz     .st1
        cmp     dword [maskedtexture], 0
        je      .st2
.st1:   cmp     dword [rbx+R_DS_TOPCLIP], 0
        jne     .st2
        mov     edi, [lastopening]
        lea     rsi, [ceilingclip+r12*2]
        push    rcx
        push    rdi
        rep movsw
        pop     rdi
        pop     rcx
        mov     eax, edi
        sub     eax, r12d
        sub     eax, r12d
        mov     [rbx+R_DS_TOPCLIP], eax
        lea     eax, [rdi+rcx*2]
        mov     [lastopening], eax
.st2:   test    dword [rbx+R_DS_SIL], R_SIL_BOTTOM
        jnz     .sb1
        cmp     dword [maskedtexture], 0
        je      .sb2
.sb1:   cmp     dword [rbx+R_DS_BOTCLIP], 0
        jne     .sb2
        mov     edi, [lastopening]
        lea     rsi, [floorclip+r12*2]
        push    rcx
        push    rdi
        rep movsw
        pop     rdi
        pop     rcx
        mov     eax, edi
        sub     eax, r12d
        sub     eax, r12d
        mov     [rbx+R_DS_BOTCLIP], eax
        lea     eax, [rdi+rcx*2]
        mov     [lastopening], eax
.sb2:   cmp     dword [maskedtexture], 0
        je      .fin
        test    dword [rbx+R_DS_SIL], R_SIL_TOP
        jnz     .mk1
        or      dword [rbx+R_DS_SIL], R_SIL_TOP
        mov     dword [rbx+R_DS_TSIL], MININT
.mk1:   test    dword [rbx+R_DS_SIL], R_SIL_BOTTOM
        jnz     .fin
        or      dword [rbx+R_DS_SIL], R_SIL_BOTTOM
        mov     dword [rbx+R_DS_BSIL], MAXINT
.fin:   add     dword [ds_p], R_DS_SIZE
.ret:   pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbp
        pop     rbx
        ret

; R_RenderSegLoop: draws the columns rw_x .. rw_stopx-1
R_RenderSegLoop:
        push    rbx
        push    rbp
        push    r12
        push    r13
        push    r14
        push    r15
        mov     r12d, [rw_x]
.col:   cmp     r12d, [rw_stopx]
        jge     .done
        movsx   r14d, word [ceilingclip+r12*2]   ; ceilingclip
        movsx   r15d, word [floorclip+r12*2]     ; floorclip
        ; yl
        mov     ebx, [topfrac]
        add     ebx, R_HEIGHTUNIT-1
        sar     ebx, 12
        lea     eax, [r14+1]
        cmp     ebx, eax
        jge     .y1
        mov     ebx, eax                     ; yl in ebx
.y1:    cmp     dword [markceiling], 0
        je      .y2
        lea     eax, [r14+1]                 ; top
        lea     ecx, [rbx-1]                 ; bottom
        cmp     ecx, r15d
        jl      .y1a
        lea     ecx, [r15-1]
.y1a:   cmp     eax, ecx
        jg      .y2
        mov     edx, [ceilingplane]
        mov     [rdx+R_VP_TOP+r12], al
        mov     [rdx+R_VP_BOTTOM+r12], cl
.y2:    mov     ebp, [bottomfrac]
        sar     ebp, 12                      ; yh
        cmp     ebp, r15d
        jl      .y3
        lea     ebp, [r15-1]
.y3:    cmp     dword [markfloor], 0
        je      .y4
        lea     eax, [rbp+1]                 ; top
        lea     ecx, [r15-1]                 ; bottom
        cmp     eax, r14d
        jg      .y3a
        lea     eax, [r14+1]
.y3a:   cmp     eax, ecx
        jg      .y4
        mov     edx, [floorplane]
        mov     [rdx+R_VP_TOP+r12], al
        mov     [rdx+R_VP_BOTTOM+r12], cl
.y4:    cmp     dword [segtextured], 0
        je      .notx
        mov     eax, [xtoviewangle+r12*4]
        add     eax, [rw_centerangle]
        shr     eax, ANGLETOFINESHIFT
        mov     eax, [finetangent+rax*4]
        imul    dword [rw_distance]
        shrd    eax, edx, 16
        mov     r13d, [rw_offset]
        sub     r13d, eax
        sar     r13d, 16                     ; texturecolumn
        mov     eax, [rw_scale]
        shr     eax, 12
        cmp     eax, R_MAXLIGHTSCALE
        jb      .l1
        mov     eax, R_MAXLIGHTSCALE-1
.l1:    mov     ecx, [walllights]
        mov     eax, [rcx+rax*4]
        mov     [dc_colormap], eax
        mov     [dc_x], r12d
        mov     eax, 0xffffffff
        xor     edx, edx
        div     dword [rw_scale]
        mov     [dc_iscale], eax
.notx:  mov     eax, [midtexture]
        test    eax, eax
        jz      .nomid
        mov     [dc_yl], ebx
        mov     [dc_yh], ebp
        mov     ecx, [rw_midtexturemid]
        mov     [dc_texturemid], ecx
        mov     edi, eax
        mov     esi, r13d
        call    R_GetColumn
        mov     [dc_source], eax
        mov     eax, [colfunc]
        call    rax
        mov     eax, [viewheight]
        mov     [ceilingclip+r12*2], ax
        mov     word [floorclip+r12*2], -1
        jmp     .next
.nomid: mov     eax, [toptexture]
        test    eax, eax
        jz      .notop
        mov     ecx, [pixhigh]
        sar     ecx, 12                      ; mid
        mov     edx, [pixhighstep]
        add     [pixhigh], edx
        cmp     ecx, r15d
        jl      .tp1
        lea     ecx, [r15-1]
.tp1:   cmp     ecx, ebx
        jl      .tp2
        mov     [dc_yl], ebx
        mov     [dc_yh], ecx
        mov     [ceilingclip+r12*2], cx
        mov     edx, [rw_toptexturemid]
        mov     [dc_texturemid], edx
        mov     edi, eax
        mov     esi, r13d
        call    R_GetColumn
        mov     [dc_source], eax
        mov     eax, [colfunc]
        call    rax
        jmp     .bot
.tp2:   lea     eax, [rbx-1]
        mov     [ceilingclip+r12*2], ax
        jmp     .bot
.notop: cmp     dword [markceiling], 0
        je      .bot
        lea     eax, [rbx-1]
        mov     [ceilingclip+r12*2], ax
.bot:   mov     eax, [bottomtexture]
        test    eax, eax
        jz      .nobot
        mov     ecx, [pixlow]
        add     ecx, R_HEIGHTUNIT-1
        sar     ecx, 12                      ; mid
        mov     edx, [pixlowstep]
        add     [pixlow], edx
        movsx   edx, word [ceilingclip+r12*2]
        cmp     ecx, edx
        jg      .bt1
        lea     ecx, [rdx+1]
.bt1:   cmp     ecx, ebp
        jg      .bt2
        mov     [dc_yl], ecx
        mov     [dc_yh], ebp
        mov     [floorclip+r12*2], cx
        mov     edx, [rw_bottomtexturemid]
        mov     [dc_texturemid], edx
        mov     edi, eax
        mov     esi, r13d
        call    R_GetColumn
        mov     [dc_source], eax
        mov     eax, [colfunc]
        call    rax
        jmp     .msk
.bt2:   lea     eax, [rbp+1]
        mov     [floorclip+r12*2], ax
        jmp     .msk
.nobot: cmp     dword [markfloor], 0
        je      .msk
        lea     eax, [rbp+1]
        mov     [floorclip+r12*2], ax
.msk:   cmp     dword [maskedtexture], 0
        je      .next
        mov     eax, [maskedtexturecol]
        mov     [rax+r12*2], r13w
.next:  mov     eax, [rw_scalestep]
        add     [rw_scale], eax
        mov     eax, [topstep]
        add     [topfrac], eax
        mov     eax, [bottomstep]
        add     [bottomfrac], eax
        inc     r12d
        jmp     .col
.done:  mov     [rw_x], r12d
        pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbp
        pop     rbx
        ret

; R_RenderMaskedSegRange(rdi = drawseg, esi = x1, edx = x2)
R_RenderMaskedSegRange:
        push    rbx
        push    rbp
        push    r12
        push    r13
        push    r14
        push    r15
        mov     rbx, rdi
        mov     r12d, esi
        mov     r13d, edx
        mov     r14d, [rbx+R_DS_CURLINE]
        mov     [curline], r14d
        mov     ebp, [r14+seg_t.frontsector]
        mov     [frontsector], ebp
        mov     r15d, [r14+seg_t.backsector]
        mov     [backsector], r15d
        mov     eax, [r14+seg_t.sidedef]
        mov     eax, [rax+side.midtexture]
        mov     ecx, [texturetranslation]
        mov     eax, [rcx+rax*4]
        push    rax                          ; texnum at [rsp]
        mov     rsi, rbp
        mov     rdi, r14
        call    r_WallLights
        mov     [walllights], eax
        mov     eax, [rbx+R_DS_MASKED]
        mov     [maskedtexturecol], eax
        mov     ecx, [rbx+R_DS_SCALESTEP]
        mov     [rw_scalestep], ecx
        mov     eax, r12d
        sub     eax, [rbx+R_DS_X1]
        imul    eax, ecx
        add     eax, [rbx+R_DS_SCALE1]
        mov     [spryscale], eax
        mov     eax, [rbx+R_DS_BOTCLIP]
        mov     [mfloorclip], eax
        mov     eax, [rbx+R_DS_TOPCLIP]
        mov     [mceilingclip], eax
        mov     eax, [r14+seg_t.linedef]
        test    dword [rax+line.flags], ML_DONTPEGBOTTOM
        jz      .top
        mov     eax, [rbp+sector.floorheight]
        mov     ecx, [r15+sector.floorheight]
        cmp     eax, ecx
        cmovl   eax, ecx
        mov     ecx, [rsp]
        mov     edx, [textureheight]
        add     eax, [rdx+rcx*4]
        sub     eax, [viewz]
        jmp     .tm
.top:   mov     eax, [rbp+sector.ceilingheight]
        mov     ecx, [r15+sector.ceilingheight]
        cmp     eax, ecx
        cmovg   eax, ecx
        sub     eax, [viewz]
.tm:    mov     ecx, [r14+seg_t.sidedef]
        add     eax, [rcx+side.rowoffset]
        mov     [dc_texturemid], eax
        mov     eax, [fixedcolormap]
        test    eax, eax
        jz      .nf
        mov     [dc_colormap], eax
.nf:    mov     r15d, [rsp]                  ; texnum
        mov     ebx, [maskedtexturecol]
.lp:    cmp     r12d, r13d
        jg      .done
        mov     [dc_x], r12d
        movsx   esi, word [rbx+r12*2]
        cmp     esi, 0x7fff
        je      .skip
        cmp     dword [fixedcolormap], 0
        jne     .lt
        mov     eax, [spryscale]
        shr     eax, 12
        cmp     eax, R_MAXLIGHTSCALE
        jb      .l1
        mov     eax, R_MAXLIGHTSCALE-1
.l1:    mov     ecx, [walllights]
        mov     eax, [rcx+rax*4]
        mov     [dc_colormap], eax
.lt:    mov     eax, [dc_texturemid]
        imul    dword [spryscale]
        shrd    eax, edx, 16
        mov     ecx, [centeryfrac]
        sub     ecx, eax
        mov     [sprtopscreen], ecx
        mov     eax, 0xffffffff
        xor     edx, edx
        div     dword [spryscale]
        mov     [dc_iscale], eax
        ; find the column with its strips (3 bytes before the first pixel)
        mov     edi, r15d
        call    r_MaskedColumn               ; rax = column ptr or 0, limit set
        test    eax, eax
        jz      .mark
        mov     rdi, rax
        call    R_DrawMaskedColumn
.mark:  mov     word [rbx+r12*2], 0x7fff
.skip:  mov     eax, [rw_scalestep]
        add     [spryscale], eax
        inc     r12d
        jmp     .lp
.done:  pop     rax
        mov     dword [r_maskedlimit], 0xffffffff
        pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbp
        pop     rbx
        ret
