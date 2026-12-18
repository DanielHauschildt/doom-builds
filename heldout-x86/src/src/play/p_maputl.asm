; ===========================================================================
; p_maputl.asm - map utility functions (p_maputl.c) and R_PointInSubsector
;   spec 05 §1, §2, §7, §14.2
; ===========================================================================
section .text

struc divline_t
  .x  resd 1
  .y  resd 1
  .dx resd 1
  .dy resd 1
endstruc

struc intercept_t
  .frac    resd 1
  .isaline resd 1
  .d       resd 1
endstruc

%define PT_ADDLINES  1
%define PT_ADDTHINGS 2
%define PT_EARLYOUT  4
%define MAXINTERCEPTS_ALLOC 8192

; P_PointOnLineSide(x, y, line_t*) -> 0 front, 1 back (05 §1.1)
FUNC P_PointOnLineSide
    push ebx
    mov ebx, [esp+16]               ; line
    mov ecx, [ebx + line_t.v1]
    mov eax, [esp+8]                ; x
    mov edx, [esp+12]               ; y
    cmp dword [ebx + line_t.dx], 0
    jne .notv
    cmp eax, [ecx + vertex_t.x]
    jg .vabove
    xor eax, eax
    cmp dword [ebx + line_t.dy], 0
    setg al
    pop ebx
    ret
.vabove:
    xor eax, eax
    cmp dword [ebx + line_t.dy], 0
    setl al
    pop ebx
    ret
.notv:
    cmp dword [ebx + line_t.dy], 0
    jne .diag
    cmp edx, [ecx + vertex_t.y]
    jg .habove
    xor eax, eax
    cmp dword [ebx + line_t.dx], 0
    setl al
    pop ebx
    ret
.habove:
    xor eax, eax
    cmp dword [ebx + line_t.dx], 0
    setg al
    pop ebx
    ret
.diag:
    push esi
    sub eax, [ecx + vertex_t.x]     ; dx
    sub edx, [ecx + vertex_t.y]     ; dy
    mov esi, edx
    mov ecx, [ebx + line_t.dy]
    sar ecx, 16
    imul ecx                        ; left = (ldy>>16) * dx
    shrd eax, edx, 16
    mov ecx, eax                    ; left
    mov eax, [ebx + line_t.dx]
    sar eax, 16
    imul esi                        ; right = dy * (ldx>>16)
    shrd eax, edx, 16
    cmp eax, ecx
    setge al
    movzx eax, al
    pop esi
    pop ebx
    ret

; P_BoxOnLineSide(fixed_t *box, line_t*) -> 0, 1, or -1 (crosses)
FUNC P_BoxOnLineSide
    push ebx
    push esi
    push edi
    mov esi, [esp+16]               ; box
    mov ebx, [esp+20]               ; line
    mov ecx, [ebx + line_t.v1]
    mov eax, [ebx + line_t.slopetype]
    cmp eax, ST_HORIZONTAL
    jne .nh
    mov edx, [ecx + vertex_t.y]
    xor eax, eax
    cmp [esi + BOXTOP*4], edx
    setg al
    xor edi, edi
    cmp [esi + BOXBOTTOM*4], edx
    setg dl
    movzx edi, dl
    cmp dword [ebx + line_t.dx], 0
    jge .cmp
    xor eax, 1
    xor edi, 1
    jmp .cmp
.nh:
    cmp eax, ST_VERTICAL
    jne .nv
    mov edx, [ecx + vertex_t.x]
    xor eax, eax
    cmp [esi + BOXRIGHT*4], edx
    setl al
    cmp [esi + BOXLEFT*4], edx
    setl dl
    movzx edi, dl
    cmp dword [ebx + line_t.dy], 0
    jge .cmp
    xor eax, 1
    xor edi, 1
    jmp .cmp
.nv:
    cmp eax, ST_POSITIVE
    jne .neg
    ccall P_PointOnLineSide, dword [esi + BOXLEFT*4], dword [esi + BOXTOP*4], ebx
    mov edi, eax
    ccall P_PointOnLineSide, dword [esi + BOXRIGHT*4], dword [esi + BOXBOTTOM*4], ebx
    xchg eax, edi
    jmp .cmp
.neg:
    ccall P_PointOnLineSide, dword [esi + BOXRIGHT*4], dword [esi + BOXTOP*4], ebx
    mov edi, eax
    ccall P_PointOnLineSide, dword [esi + BOXLEFT*4], dword [esi + BOXBOTTOM*4], ebx
    xchg eax, edi
.cmp:
    cmp eax, edi
    je .r
    mov eax, -1
.r:
    pop edi
    pop esi
    pop ebx
    ret

; P_PointOnDivlineSide(x, y, divline_t*) (05 §1.2)
FUNC P_PointOnDivlineSide
    push ebx
    push esi
    push edi
    mov ebx, [esp+24]
    mov eax, [esp+16]
    mov edx, [esp+20]
    mov ecx, [ebx + divline_t.dx]
    test ecx, ecx
    jnz .notv
    cmp eax, [ebx + divline_t.x]
    jg .va
    xor eax, eax
    cmp dword [ebx + divline_t.dy], 0
    setg al
    jmp .r
.va:
    xor eax, eax
    cmp dword [ebx + divline_t.dy], 0
    setl al
    jmp .r
.notv:
    cmp dword [ebx + divline_t.dy], 0
    jne .diag
    cmp edx, [ebx + divline_t.y]
    jg .ha
    xor eax, eax
    test ecx, ecx
    setl al
    jmp .r
.ha:
    xor eax, eax
    test ecx, ecx
    setg al
    jmp .r
.diag:
    sub eax, [ebx + divline_t.x]    ; dx
    sub edx, [ebx + divline_t.y]    ; dy
    mov esi, [ebx + divline_t.dy]
    mov edi, esi
    xor edi, ecx
    xor edi, eax
    xor edi, edx
    jns .prod
    xor esi, eax                    ; line->dy ^ dx
    shr esi, 31
    mov eax, esi
    jmp .r
.prod:
    mov edi, edx                    ; dy
    sar eax, 8
    sar esi, 8
    imul esi                        ; left = (ldy>>8) * (dx>>8)
    shrd eax, edx, 16
    mov esi, eax
    mov eax, edi
    sar eax, 8
    mov ecx, [ebx + divline_t.dx]
    sar ecx, 8
    imul ecx                        ; right = (dy>>8) * (ldx>>8)
    shrd eax, edx, 16
    cmp eax, esi
    setge al
    movzx eax, al
.r:
    pop edi
    pop esi
    pop ebx
    ret

; P_MakeDivline(line_t*, divline_t*)
FUNC P_MakeDivline
    mov eax, [esp+4]
    mov edx, [esp+8]
    mov ecx, [eax + line_t.v1]
    push dword [ecx + vertex_t.x]
    pop dword [edx + divline_t.x]
    push dword [ecx + vertex_t.y]
    pop dword [edx + divline_t.y]
    mov ecx, [eax + line_t.dx]
    mov [edx + divline_t.dx], ecx
    mov ecx, [eax + line_t.dy]
    mov [edx + divline_t.dy], ecx
    ret

; P_InterceptVector(divline_t *v2, divline_t *v1) -> fraction along v2 (05 §1.4)
FUNC P_InterceptVector
    push ebx
    push esi
    push edi
    mov esi, [esp+16]               ; v2 (trace)
    mov edi, [esp+20]               ; v1 (line)
    mov eax, [edi + divline_t.dy]
    sar eax, 8
    imul dword [esi + divline_t.dx]
    shrd eax, edx, 16
    mov ebx, eax
    mov eax, [edi + divline_t.dx]
    sar eax, 8
    imul dword [esi + divline_t.dy]
    shrd eax, edx, 16
    sub ebx, eax                    ; den
    jz .zero
    mov eax, [edi + divline_t.x]
    sub eax, [esi + divline_t.x]
    sar eax, 8
    imul dword [edi + divline_t.dy]
    shrd eax, edx, 16
    mov ecx, eax
    mov eax, [esi + divline_t.y]
    sub eax, [edi + divline_t.y]
    sar eax, 8
    imul dword [edi + divline_t.dx]
    shrd eax, edx, 16
    add eax, ecx                    ; num
    ccall FixedDiv, eax, ebx
    jmp .r
.zero:
    xor eax, eax
.r:
    pop edi
    pop esi
    pop ebx
    ret

; P_LineOpening(line_t*) - sets opentop, openbottom, openrange, lowfloor (05 §1.5)
FUNC P_LineOpening
    mov eax, [esp+4]
    cmp dword [eax + line_t.sidenum + 4], -1
    jne .two
    mov dword [openrange], 0
    ret
.two:
    mov ecx, [eax + line_t.frontsector]
    mov edx, [eax + line_t.backsector]
    mov eax, [ecx + sector_t.ceilingheight]
    cmp eax, [edx + sector_t.ceilingheight]
    jl .t1
    mov eax, [edx + sector_t.ceilingheight]
.t1:
    mov [opentop], eax
    mov eax, [ecx + sector_t.floorheight]
    mov ecx, [edx + sector_t.floorheight]
    cmp eax, ecx
    jg .f1
    xchg eax, ecx
.f1:                                ; eax = higher (openbottom), ecx = lower
    mov [openbottom], eax
    mov [lowfloor], ecx
    mov ecx, [opentop]
    sub ecx, eax
    mov [openrange], ecx
    ret

; P_UnsetThingPosition(mobj_t*) (05 §2)
FUNC P_UnsetThingPosition
    push ebx
    mov ebx, [esp+8]
    test dword [ebx + mobj_t.flags], MF_NOSECTOR
    jnz .noblk0
    mov eax, [ebx + mobj_t.snext]
    mov edx, [ebx + mobj_t.sprev]
    test eax, eax
    jz .s1
    mov [eax + mobj_t.sprev], edx
.s1:
    test edx, edx
    jz .s2
    mov [edx + mobj_t.snext], eax
    jmp .noblk0
.s2:
    mov ecx, [ebx + mobj_t.subsector]
    mov ecx, [ecx + subsector_t.sector]
    mov [ecx + sector_t.thinglist], eax
.noblk0:
    test dword [ebx + mobj_t.flags], MF_NOBLOCKMAP
    jnz .r
    mov eax, [ebx + mobj_t.bnext]
    mov edx, [ebx + mobj_t.bprev]
    test eax, eax
    jz .b1
    mov [eax + mobj_t.bprev], edx
.b1:
    test edx, edx
    jz .b2
    mov [edx + mobj_t.bnext], eax
    jmp .r
.b2:
    mov ecx, [ebx + mobj_t.x]
    sub ecx, [bmaporgx]
    sar ecx, MAPBLOCKSHIFT
    mov edx, [ebx + mobj_t.y]
    sub edx, [bmaporgy]
    sar edx, MAPBLOCKSHIFT
    test ecx, ecx
    js .r
    test edx, edx
    js .r
    cmp ecx, [bmapwidth]
    jge .r
    cmp edx, [bmapheight]
    jge .r
    imul edx, [bmapwidth]
    add edx, ecx
    mov ecx, [blocklinks]
    mov [ecx + edx*4], eax
.r:
    pop ebx
    ret

; P_SetThingPosition(mobj_t*) - link at the front of sector and block lists
FUNC P_SetThingPosition
    push ebx
    mov ebx, [esp+8]
    ccall R_PointInSubsector, dword [ebx + mobj_t.x], dword [ebx + mobj_t.y]
    mov [ebx + mobj_t.subsector], eax
    test dword [ebx + mobj_t.flags], MF_NOSECTOR
    jnz .blk
    mov ecx, [eax + subsector_t.sector]
    mov dword [ebx + mobj_t.sprev], 0
    mov edx, [ecx + sector_t.thinglist]
    mov [ebx + mobj_t.snext], edx
    test edx, edx
    jz .s1
    mov [edx + mobj_t.sprev], ebx
.s1:
    mov [ecx + sector_t.thinglist], ebx
.blk:
    test dword [ebx + mobj_t.flags], MF_NOBLOCKMAP
    jnz .r
    mov ecx, [ebx + mobj_t.x]
    sub ecx, [bmaporgx]
    sar ecx, MAPBLOCKSHIFT
    mov edx, [ebx + mobj_t.y]
    sub edx, [bmaporgy]
    sar edx, MAPBLOCKSHIFT
    test ecx, ecx
    js .out
    test edx, edx
    js .out
    cmp ecx, [bmapwidth]
    jge .out
    cmp edx, [bmapheight]
    jge .out
    imul edx, [bmapwidth]
    add edx, ecx
    mov ecx, [blocklinks]
    lea ecx, [ecx + edx*4]
    mov dword [ebx + mobj_t.bprev], 0
    mov eax, [ecx]
    mov [ebx + mobj_t.bnext], eax
    test eax, eax
    jz .b1
    mov [eax + mobj_t.bprev], ebx
.b1:
    mov [ecx], ebx
    jmp .r
.out:
    mov dword [ebx + mobj_t.bnext], 0
    mov dword [ebx + mobj_t.bprev], 0
.r:
    pop ebx
    ret

; P_BlockLinesIterator(x, y, func) - func(line_t*) -> bool
FUNC P_BlockLinesIterator
    push ebx
    push esi
    push edi
    mov ecx, [esp+16]
    mov edx, [esp+20]
    mov eax, 1
    test ecx, ecx
    js .r
    test edx, edx
    js .r
    cmp ecx, [bmapwidth]
    jge .r
    cmp edx, [bmapheight]
    jge .r
    imul edx, [bmapwidth]
    add edx, ecx
    mov esi, [blockmaplump]
    movsx eax, word [esi + 8 + edx*2]     ; offset (blockmap = lump + 4 shorts)
    lea esi, [esi + eax*2]
    mov edi, [esp+24]
.loop:
    movsx eax, word [esi]
    cmp eax, -1
    je .true
    add esi, 2
    imul eax, line_t_size
    add eax, [lines]
    mov ecx, [validcount]
    cmp [eax + line_t.validcount], ecx
    je .loop
    mov [eax + line_t.validcount], ecx
    push eax
    call edi
    add esp, 4
    test eax, eax
    jnz .loop
    jmp .r
.true:
    mov eax, 1
.r:
    pop edi
    pop esi
    pop ebx
    ret

; P_BlockThingsIterator(x, y, func) - func(mobj_t*) -> bool
FUNC P_BlockThingsIterator
    push ebx
    push esi
    mov ecx, [esp+12]
    mov edx, [esp+16]
    mov eax, 1
    test ecx, ecx
    js .r
    test edx, edx
    js .r
    cmp ecx, [bmapwidth]
    jge .r
    cmp edx, [bmapheight]
    jge .r
    imul edx, [bmapwidth]
    add edx, ecx
    mov eax, [blocklinks]
    mov ebx, [eax + edx*4]
    mov esi, [esp+20]
.loop:
    mov eax, 1
    test ebx, ebx
    jz .r
    push ebx
    call esi
    add esp, 4
    test eax, eax
    jz .r
    mov ebx, [ebx + mobj_t.bnext]
    jmp .loop
.r:
    pop esi
    pop ebx
    ret

; pm_addintercept: eax = frac, edx = isaline, ecx = ptr. Handles 05 §14.2.
pm_addintercept:
    push ebx
    mov ebx, [intercept_p]
    cmp ebx, intercepts + MAXINTERCEPTS_ALLOC*intercept_t_size
    jae .full
    mov [ebx + intercept_t.frac], eax
    mov [ebx + intercept_t.isaline], edx
    mov [ebx + intercept_t.d], ecx
    add ebx, intercept_t_size
    mov [intercept_p], ebx
.full:
    sub ebx, intercepts
    ; ebx = 12 * n where n = number of this crossing (1-based)
    cmp ebx, 131*12
    jb .r
    je .c131
    cmp ebx, 143*12
    je .c143
    cmp ebx, 145*12
    je .c145
    cmp ebx, 146*12
    je .c146
    cmp ebx, 147*12
    je .c147
    cmp ebx, 148*12
    je .c148
    cmp ebx, 149*12
    je .c149
    cmp ebx, 150*12
    je .c150
    jmp .r
.c131:
    mov [openbottom], edx
    jmp .r
.c143:
    mov [bulletslope], edx
    jmp .r
.c145:
    mov [playerstarts + 0*10 + mapthing_t.angle], ax
    shr eax, 16
    mov [playerstarts + 0*10 + mapthing_t.type], ax
    mov [playerstarts + 0*10 + mapthing_t.options], dx
    mov word [playerstarts + 1*10 + mapthing_t.x], 0
    jmp .r
.c146:
    mov [playerstarts + 1*10 + mapthing_t.type], ax
    shr eax, 16
    mov [playerstarts + 1*10 + mapthing_t.options], ax
    mov [playerstarts + 2*10 + mapthing_t.x], dx
    mov word [playerstarts + 2*10 + mapthing_t.y], 0
    jmp .r
.c147:
    mov [playerstarts + 2*10 + mapthing_t.options], ax
    shr eax, 16
    mov [playerstarts + 3*10 + mapthing_t.x], ax
    mov [playerstarts + 3*10 + mapthing_t.y], dx
    mov word [playerstarts + 3*10 + mapthing_t.angle], 0
    jmp .r
.c148:
    mov [bmapwidth], edx
    jmp .r
.c149:
    mov [bmaporgx], eax
    mov [bmaporgy], edx
    jmp .r
.c150:
    mov [bmapheight], eax
.r:
    pop ebx
    ret

; PIT_AddLineIntercepts(line_t*) (05 §7.2)
PIT_AddLineIntercepts:
    push ebx
    push esi
    push edi
    mov ebx, [esp+16]
    mov eax, [trace + divline_t.dx]
    mov edx, [trace + divline_t.dy]
    cmp eax, FRACUNIT*16
    jg .long
    cmp edx, FRACUNIT*16
    jg .long
    cmp eax, -FRACUNIT*16
    jl .long
    cmp edx, -FRACUNIT*16
    jl .long
    ccall P_PointOnLineSide, dword [trace + divline_t.x], dword [trace + divline_t.y], ebx
    mov esi, eax
    mov eax, [trace + divline_t.x]
    add eax, [trace + divline_t.dx]
    mov edx, [trace + divline_t.y]
    add edx, [trace + divline_t.dy]
    ccall P_PointOnLineSide, eax, edx, ebx
    jmp .sides
.long:
    mov ecx, [ebx + line_t.v1]
    ccall P_PointOnDivlineSide, dword [ecx + vertex_t.x], dword [ecx + vertex_t.y], trace
    mov esi, eax
    mov ecx, [ebx + line_t.v2]
    ccall P_PointOnDivlineSide, dword [ecx + vertex_t.x], dword [ecx + vertex_t.y], trace
.sides:
    cmp eax, esi
    je .true
    ccall P_MakeDivline, ebx, pm_dl
    ccall P_InterceptVector, trace, pm_dl
    test eax, eax
    js .true
    cmp dword [pm_earlyout], 0
    je .add
    cmp eax, FRACUNIT
    jge .add
    cmp dword [ebx + line_t.backsector], 0
    jne .add
    xor eax, eax
    jmp .r
.add:
    mov edx, 1
    mov ecx, ebx
    call pm_addintercept
.true:
    mov eax, 1
.r:
    pop edi
    pop esi
    pop ebx
    ret

; PIT_AddThingIntercepts(mobj_t*) (05 §7.2)
PIT_AddThingIntercepts:
    push ebx
    push esi
    push edi
    push ebp
    mov ebx, [esp+20]
    mov eax, [trace + divline_t.dx]
    xor eax, [trace + divline_t.dy]
    mov ecx, [ebx + mobj_t.radius]
    mov esi, [ebx + mobj_t.x]
    mov edi, [ebx + mobj_t.y]
    test eax, eax
    jle .neg
    ; tracepositive: x1 = x-r, y1 = y+r, x2 = x+r, y2 = y-r
    lea eax, [esi + ecx]
    sub esi, ecx
    mov [pm_dl + divline_t.x], esi
    lea edx, [edi + ecx]
    mov [pm_dl + divline_t.y], edx
    sub edi, ecx
    mov esi, eax                    ; x2
    jmp .have
.neg:
    lea eax, [esi + ecx]
    sub esi, ecx
    mov [pm_dl + divline_t.x], esi
    lea edx, [edi]
    sub edx, ecx
    mov [pm_dl + divline_t.y], edx
    add edi, ecx
    mov esi, eax
.have:                              ; esi = x2, edi = y2
    ccall P_PointOnDivlineSide, dword [pm_dl + divline_t.x], dword [pm_dl + divline_t.y], trace
    mov ebp, eax
    ccall P_PointOnDivlineSide, esi, edi, trace
    cmp eax, ebp
    je .true
    sub esi, [pm_dl + divline_t.x]
    mov [pm_dl + divline_t.dx], esi
    sub edi, [pm_dl + divline_t.y]
    mov [pm_dl + divline_t.dy], edi
    ccall P_InterceptVector, trace, pm_dl
    test eax, eax
    js .true
    xor edx, edx
    mov ecx, ebx
    call pm_addintercept
.true:
    mov eax, 1
    pop ebp
    pop edi
    pop esi
    pop ebx
    ret

; P_TraverseIntercepts(func, maxfrac) (05 §7.3)
FUNC P_TraverseIntercepts
    push ebx
    push esi
    push edi
    mov edi, [intercept_p]
    mov esi, edi
    sub esi, intercepts
    xor edx, edx
    mov eax, esi
    mov ecx, intercept_t_size
    div ecx
    mov esi, eax                    ; count
    xor ebx, ebx                    ; in
.outer:
    test esi, esi
    jz .true
    dec esi
    mov edx, MAXINT
    mov ecx, intercepts
.scan:
    cmp ecx, edi
    jae .scanned
    cmp [ecx + intercept_t.frac], edx
    jge .ns
    mov edx, [ecx + intercept_t.frac]
    mov ebx, ecx
.ns:
    add ecx, intercept_t_size
    jmp .scan
.scanned:
    cmp edx, [esp+20]
    jg .true
    push ebx
    call [esp+20]                   ; func (esp moved by 4)
    add esp, 4
    test eax, eax
    jz .r
    mov dword [ebx + intercept_t.frac], MAXINT
    jmp .outer
.true:
    mov eax, 1
.r:
    pop edi
    pop esi
    pop ebx
    ret

; P_PathTraverse(x1, y1, x2, y2, flags, trav) (05 §7.1)
FUNC P_PathTraverse
    PROLOGUE 48
    ; locals: -4 xt1 -8 yt1 -12 xt2 -16 yt2 -20 mapxstep -24 mapystep
    ;         -28 xstep -32 ystep -36 xintercept -40 yintercept -44 count
    mov eax, [ebp+24]
    and eax, PT_EARLYOUT
    mov [pm_earlyout], eax
    inc dword [validcount]
    mov dword [intercept_p], intercepts
    mov eax, [ebp+8]
    sub eax, [bmaporgx]
    test eax, MAPBLOCKSIZE-1
    jnz .x1ok
    add dword [ebp+8], FRACUNIT
.x1ok:
    mov eax, [ebp+12]
    sub eax, [bmaporgy]
    test eax, MAPBLOCKSIZE-1
    jnz .y1ok
    add dword [ebp+12], FRACUNIT
.y1ok:
    mov eax, [ebp+8]
    mov [trace + divline_t.x], eax
    mov eax, [ebp+12]
    mov [trace + divline_t.y], eax
    mov eax, [ebp+16]
    sub eax, [ebp+8]
    mov [trace + divline_t.dx], eax
    mov eax, [ebp+20]
    sub eax, [ebp+12]
    mov [trace + divline_t.dy], eax
    mov eax, [bmaporgx]
    sub [ebp+8], eax
    sub [ebp+16], eax
    mov eax, [bmaporgy]
    sub [ebp+12], eax
    sub [ebp+20], eax
    mov eax, [ebp+8]
    sar eax, MAPBLOCKSHIFT
    mov [ebp-4], eax
    mov eax, [ebp+12]
    sar eax, MAPBLOCKSHIFT
    mov [ebp-8], eax
    mov eax, [ebp+16]
    sar eax, MAPBLOCKSHIFT
    mov [ebp-12], eax
    mov eax, [ebp+20]
    sar eax, MAPBLOCKSHIFT
    mov [ebp-16], eax
    ; ---- x direction
    mov ebx, [ebp+8]
    sar ebx, MAPBLOCKSHIFT-FRACBITS
    and ebx, FRACUNIT-1             ; fraction of x1 in blocks
    mov eax, [ebp-12]
    cmp eax, [ebp-4]
    jg .xgt
    jl .xlt
    mov dword [ebp-20], 0
    mov ebx, FRACUNIT
    mov dword [ebp-32], 256*FRACUNIT
    jmp .xdone
.xgt:
    mov dword [ebp-20], 1
    neg ebx
    add ebx, FRACUNIT
    jmp .xstep
.xlt:
    mov dword [ebp-20], -1
.xstep:
    mov ecx, [ebp+16]
    sub ecx, [ebp+8]
    mov eax, ecx
    sar eax, 31
    xor ecx, eax
    sub ecx, eax                    ; abs(x2-x1)
    mov eax, [ebp+20]
    sub eax, [ebp+12]
    ccall FixedDiv, eax, ecx
    mov [ebp-32], eax               ; ystep
.xdone:
    mov eax, ebx
    imul dword [ebp-32]
    shrd eax, edx, 16
    mov ecx, [ebp+12]
    sar ecx, MAPBLOCKSHIFT-FRACBITS
    add eax, ecx
    mov [ebp-40], eax               ; yintercept
    ; ---- y direction
    mov ebx, [ebp+12]
    sar ebx, MAPBLOCKSHIFT-FRACBITS
    and ebx, FRACUNIT-1
    mov eax, [ebp-16]
    cmp eax, [ebp-8]
    jg .ygt
    jl .ylt
    mov dword [ebp-24], 0
    mov ebx, FRACUNIT
    mov dword [ebp-28], 256*FRACUNIT
    jmp .ydone
.ygt:
    mov dword [ebp-24], 1
    neg ebx
    add ebx, FRACUNIT
    jmp .ystep
.ylt:
    mov dword [ebp-24], -1
.ystep:
    mov ecx, [ebp+20]
    sub ecx, [ebp+12]
    mov eax, ecx
    sar eax, 31
    xor ecx, eax
    sub ecx, eax
    mov eax, [ebp+16]
    sub eax, [ebp+8]
    ccall FixedDiv, eax, ecx
    mov [ebp-28], eax               ; xstep
.ydone:
    mov eax, ebx
    imul dword [ebp-28]
    shrd eax, edx, 16
    mov ecx, [ebp+8]
    sar ecx, MAPBLOCKSHIFT-FRACBITS
    add eax, ecx
    mov [ebp-36], eax               ; xintercept
    ; ---- walk
    mov esi, [ebp-4]                ; mapx
    mov edi, [ebp-8]                ; mapy
    mov dword [ebp-44], 64
.walk:
    test dword [ebp+24], PT_ADDLINES
    jz .nolines
    ccall P_BlockLinesIterator, esi, edi, PIT_AddLineIntercepts
    test eax, eax
    jz .ret
.nolines:
    test dword [ebp+24], PT_ADDTHINGS
    jz .nothings
    ccall P_BlockThingsIterator, esi, edi, PIT_AddThingIntercepts
    test eax, eax
    jz .ret
.nothings:
    cmp esi, [ebp-12]
    jne .step
    cmp edi, [ebp-16]
    je .trav
.step:
    mov eax, [ebp-40]
    sar eax, FRACBITS
    cmp eax, edi
    jne .try2
    mov eax, [ebp-32]
    add [ebp-40], eax
    add esi, [ebp-20]
    jmp .next
.try2:
    mov eax, [ebp-36]
    sar eax, FRACBITS
    cmp eax, esi
    jne .next
    mov eax, [ebp-28]
    add [ebp-36], eax
    add edi, [ebp-24]
.next:
    dec dword [ebp-44]
    jnz .walk
.trav:
    ccall P_TraverseIntercepts, dword [ebp+28], FRACUNIT
.ret:
    EPILOGUE

; R_PointInSubsector(x, y) -> subsector_t* (05 §1.3)
FUNC R_PointInSubsector
    push ebx
    push esi
    push edi
    mov eax, [numnodes]
    test eax, eax
    jnz .tree
    mov eax, [subsectors]
    jmp .r
.tree:
    dec eax
.loop:
    test eax, NF_SUBSECTOR
    jnz .found
    imul ebx, eax, node_t_size
    add ebx, [nodes]
    mov eax, [esp+16]               ; x
    mov edx, [esp+20]               ; y
    mov ecx, [ebx + node_t.dx]
    test ecx, ecx
    jnz .nv
    xor ecx, ecx
    cmp eax, [ebx + node_t.x]
    jg .va
    cmp dword [ebx + node_t.dy], 0
    setg cl
    jmp .side
.va:
    cmp dword [ebx + node_t.dy], 0
    setl cl
    jmp .side
.nv:
    cmp dword [ebx + node_t.dy], 0
    jne .diag
    xor ecx, ecx
    cmp edx, [ebx + node_t.y]
    jg .ha
    cmp dword [ebx + node_t.dx], 0
    setl cl
    jmp .side
.ha:
    cmp dword [ebx + node_t.dx], 0
    setg cl
    jmp .side
.diag:
    sub eax, [ebx + node_t.x]       ; dx
    sub edx, [ebx + node_t.y]       ; dy
    mov esi, [ebx + node_t.dy]
    mov edi, esi
    xor edi, ecx
    xor edi, eax
    xor edi, edx
    jns .prod
    xor esi, eax
    shr esi, 31
    mov ecx, esi
    jmp .side
.prod:
    mov edi, edx                    ; dy
    sar esi, 16
    imul esi                        ; left = (ndy>>16) * dx
    shrd eax, edx, 16
    mov esi, eax
    mov eax, [ebx + node_t.dx]
    sar eax, 16
    imul edi                        ; right = dy * (ndx>>16)
    shrd eax, edx, 16
    xor ecx, ecx
    cmp eax, esi
    setge cl
.side:
    mov eax, [ebx + node_t.children + ecx*4]
    jmp .loop
.found:
    and eax, ~NF_SUBSECTOR
    imul eax, subsector_t_size
    add eax, [subsectors]
.r:
    pop edi
    pop esi
    pop ebx
    ret

section .bss
alignb 4
GLOBAL_DATA opentop
    resd 1
GLOBAL_DATA openbottom
    resd 1
GLOBAL_DATA openrange
    resd 1
GLOBAL_DATA lowfloor
    resd 1
GLOBAL_DATA trace
    resb divline_t_size
GLOBAL_DATA intercept_p
    resd 1
GLOBAL_DATA intercepts
    resb MAXINTERCEPTS_ALLOC*intercept_t_size + 16
pm_dl: resb divline_t_size
pm_earlyout: resd 1

section .text
