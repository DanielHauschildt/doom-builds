; =====================================================================
; play_maputl.asm -- p_maputl.c (module p1_)
; distance, line sides, openings, thing linking, block iterators,
; path traversal with the intercepts overflow emulation (05 §14.2).
; =====================================================================


; intercept_t

; divline_t: x, y, dx, dy (16 bytes)

; abs of a 32-bit register (C abs: abs(MININT) = MININT)

section .bss
alignb 4
opentop:        resd 1
openbottom:     resd 1
openrange:      resd 1
lowfloor:       resd 1
trace:          resd 4
earlyout:       resd 1
ptflags:        resd 1
intercept_p:    resd 1
p1_interceptcount: resd 1
p1_blocklinkscount: resd 1   ; number of dwords allocated for blocklinks
p1_bmapcount:   resd 1       ; number of 16-bit entries in the blockmap lump
alignb 16
intercepts:     resb P1_MAXINTERCEPTS*p1_intercept_size

section .text

; ---------------------------------------------------------------------
; P_AproxDistance(dx, dy) -> eax
P_AproxDistance:
        mov     eax, edi
        P1_ABS  eax, ecx
        mov     edx, esi
        P1_ABS  edx, ecx
        cmp     eax, edx
        jge     .ge
        ; dx < dy : dx+dy-(dx>>1)
        lea     ecx, [rax+rdx]
        sar     eax, 1
        sub     ecx, eax
        mov     eax, ecx
        ret
.ge:    lea     ecx, [rax+rdx]
        sar     edx, 1
        sub     ecx, edx
        mov     eax, ecx
        ret

; ---------------------------------------------------------------------
; P_PointOnLineSide(x, y, line) -> eax 0 front / 1 back
P_PointOnLineSide:
        mov     r8d, [rdx+line.v1]
        mov     ecx, [rdx+line.dx]
        mov     r9d, [rdx+line.dy]
        test    ecx, ecx
        jnz     .notvert
        xor     eax, eax
        cmp     edi, [r8+vertex.x]
        jg      .vright
        test    r9d, r9d
        setg    al
        ret
.vright:
        test    r9d, r9d
        setl    al
        ret
.notvert:
        test    r9d, r9d
        jnz     .diag
        xor     eax, eax
        cmp     esi, [r8+vertex.y]
        jg      .hup
        test    ecx, ecx
        setl    al
        ret
.hup:   test    ecx, ecx
        setg    al
        ret
.diag:
        sub     edi, [r8+vertex.x]
        sub     esi, [r8+vertex.y]
        sar     r9d, 16
        mov     eax, r9d
        imul    edi
        shrd    eax, edx, 16
        mov     r10d, eax               ; left
        sar     ecx, 16
        mov     eax, esi
        imul    ecx
        shrd    eax, edx, 16            ; right
        cmp     eax, r10d
        setge   al
        movzx   eax, al
        ret

; ---------------------------------------------------------------------
; P_BoxOnLineSide(tmbox, ld) -> eax 0, 1 or -1
P_BoxOnLineSide:
        push    rbx
        push    r12
        push    r13
        mov     rbx, rdi
        mov     r12, rsi
        mov     eax, [rsi+line.slopetype]
        mov     ecx, [rsi+line.v1]
        cmp     eax, ST_HORIZONTAL
        jne     .nh
        mov     edx, [rcx+vertex.y]
        xor     eax, eax
        cmp     [rbx+BOXTOP*4], edx
        setg    al
        xor     r8d, r8d
        cmp     [rbx+BOXBOTTOM*4], edx
        setg    r8b
        cmp     dword [rsi+line.dx], 0
        jge     .cmp
        xor     eax, 1
        xor     r8d, 1
        jmp     .cmp
.nh:    cmp     eax, ST_VERTICAL
        jne     .nv
        mov     edx, [rcx+vertex.x]
        xor     eax, eax
        cmp     [rbx+BOXRIGHT*4], edx
        setl    al
        xor     r8d, r8d
        cmp     [rbx+BOXLEFT*4], edx
        setl    r8b
        cmp     dword [rsi+line.dy], 0
        jge     .cmp
        xor     eax, 1
        xor     r8d, 1
        jmp     .cmp
.nv:    cmp     eax, ST_POSITIVE
        jne     .neg
        mov     edi, [rbx+BOXLEFT*4]
        mov     esi, [rbx+BOXTOP*4]
        mov     rdx, r12
        call    P_PointOnLineSide
        mov     r13d, eax
        mov     edi, [rbx+BOXRIGHT*4]
        mov     esi, [rbx+BOXBOTTOM*4]
        mov     rdx, r12
        call    P_PointOnLineSide
        mov     r8d, eax
        mov     eax, r13d
        jmp     .cmp
.neg:   mov     edi, [rbx+BOXRIGHT*4]
        mov     esi, [rbx+BOXTOP*4]
        mov     rdx, r12
        call    P_PointOnLineSide
        mov     r13d, eax
        mov     edi, [rbx+BOXLEFT*4]
        mov     esi, [rbx+BOXBOTTOM*4]
        mov     rdx, r12
        call    P_PointOnLineSide
        mov     r8d, eax
        mov     eax, r13d
.cmp:   cmp     eax, r8d
        je      .ret
        mov     eax, -1
.ret:   pop     r13
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; P_PointOnDivlineSide(x, y, divline*) -> eax 0/1
P_PointOnDivlineSide:
        mov     ecx, [rdx+8]
        mov     r9d, [rdx+12]
        test    ecx, ecx
        jnz     .nv
        xor     eax, eax
        cmp     edi, [rdx]
        jg      .vr
        test    r9d, r9d
        setg    al
        ret
.vr:    test    r9d, r9d
        setl    al
        ret
.nv:    test    r9d, r9d
        jnz     .diag
        xor     eax, eax
        cmp     esi, [rdx+4]
        jg      .hu
        test    ecx, ecx
        setl    al
        ret
.hu:    test    ecx, ecx
        setg    al
        ret
.diag:  sub     edi, [rdx]
        sub     esi, [rdx+4]
        mov     eax, r9d
        xor     eax, ecx
        xor     eax, edi
        xor     eax, esi
        jns     .slow
        mov     eax, r9d
        xor     eax, edi
        shr     eax, 31
        ret
.slow:  sar     r9d, 8
        sar     edi, 8
        mov     eax, r9d
        imul    edi
        shrd    eax, edx, 16
        mov     r10d, eax               ; left
        sar     esi, 8
        sar     ecx, 8
        mov     eax, esi
        imul    ecx
        shrd    eax, edx, 16            ; right
        cmp     eax, r10d
        setge   al
        movzx   eax, al
        ret

; ---------------------------------------------------------------------
; P_MakeDivline(li, dl)
P_MakeDivline:
        mov     eax, [rdi+line.v1]
        mov     ecx, [rax+vertex.x]
        mov     [rsi], ecx
        mov     ecx, [rax+vertex.y]
        mov     [rsi+4], ecx
        mov     ecx, [rdi+line.dx]
        mov     [rsi+8], ecx
        mov     ecx, [rdi+line.dy]
        mov     [rsi+12], ecx
        ret

; ---------------------------------------------------------------------
; P_InterceptVector(v2, v1) -> eax fraction along v2
P_InterceptVector:
        mov     r8d, [rsi+12]
        sar     r8d, 8
        mov     eax, r8d
        imul    dword [rdi+8]
        shrd    eax, edx, 16
        mov     r9d, eax
        mov     eax, [rsi+8]
        sar     eax, 8
        imul    dword [rdi+12]
        shrd    eax, edx, 16
        sub     r9d, eax                ; den
        jz      .zero
        mov     eax, [rsi]
        sub     eax, [rdi]
        sar     eax, 8
        imul    dword [rsi+12]
        shrd    eax, edx, 16
        mov     r10d, eax
        mov     eax, [rdi+4]
        sub     eax, [rsi+4]
        sar     eax, 8
        imul    dword [rsi+8]
        shrd    eax, edx, 16
        add     eax, r10d               ; num
        mov     edi, eax
        mov     esi, r9d
        jmp     FixedDiv
.zero:  xor     eax, eax
        ret

; ---------------------------------------------------------------------
; P_LineOpening(linedef)
P_LineOpening:
        cmp     dword [rdi+line.sidenum+4], -1
        jne     .two
        mov     dword [openrange], 0
        ret
.two:   mov     esi, [rdi+line.frontsector]
        mov     edx, [rdi+line.backsector]
        mov     eax, [rsi+sector.ceilingheight]
        mov     ecx, [rdx+sector.ceilingheight]
        cmp     eax, ecx
        jl      .t1
        mov     eax, ecx
.t1:    mov     [opentop], eax
        mov     ecx, [rsi+sector.floorheight]
        mov     r8d, [rdx+sector.floorheight]
        cmp     ecx, r8d
        jle     .f2
        mov     [openbottom], ecx
        mov     [lowfloor], r8d
        jmp     .r
.f2:    mov     [openbottom], r8d
        mov     [lowfloor], ecx
.r:     sub     eax, [openbottom]
        mov     [openrange], eax
        ret

; ---------------------------------------------------------------------
; p1_BlockIndex: edi = x (fixed), esi = y (fixed) -> eax = index into
; blocklinks, or -1 if outside the grid / allocation.  Clobbers ecx, edx.
p1_BlockIndex:
        mov     eax, edi
        sub     eax, [bmaporgx]
        sar     eax, MAPBLOCKSHIFT
        mov     edx, esi
        sub     edx, [bmaporgy]
        sar     edx, MAPBLOCKSHIFT
        test    eax, eax
        js      .out
        cmp     eax, [bmapwidth]
        jge     .out
        test    edx, edx
        js      .out
        cmp     edx, [bmapheight]
        jge     .out
        imul    edx, [bmapwidth]
        add     eax, edx
        cmp     eax, [p1_blocklinkscount]
        jae     .out
        ret
.out:   mov     eax, -1
        ret

; ---------------------------------------------------------------------
; P_UnsetThingPosition(thing)
P_UnsetThingPosition:
        mov     r8, rdi
        mov     eax, [r8+mobj.flags]
        test    eax, MF_NOSECTOR
        jnz     .nosec
        mov     ecx, [r8+mobj.snext]
        mov     edx, [r8+mobj.sprev]
        test    ecx, ecx
        jz      .a
        mov     [rcx+mobj.sprev], edx
.a:     test    edx, edx
        jz      .b
        mov     [rdx+mobj.snext], ecx
        jmp     .nosec
.b:     mov     edx, [r8+mobj.subsector]
        mov     edx, [rdx+subsector.sector]
        mov     [rdx+sector.thinglist], ecx
.nosec: test    dword [r8+mobj.flags], MF_NOBLOCKMAP
        jnz     .ret
        mov     r9d, [r8+mobj.bnext]
        mov     edx, [r8+mobj.bprev]
        test    r9d, r9d
        jz      .c
        mov     [r9+mobj.bprev], edx
.c:     test    edx, edx
        jz      .d
        mov     [rdx+mobj.bnext], r9d
        ret
.d:     mov     edi, [r8+mobj.x]
        mov     esi, [r8+mobj.y]
        call    p1_BlockIndex
        cmp     eax, -1
        je      .ret
        mov     ecx, [blocklinks]
        mov     [rcx+rax*4], r9d
.ret:   ret

; ---------------------------------------------------------------------
; P_SetThingPosition(thing)
P_SetThingPosition:
        push    rbx
        mov     rbx, rdi
        mov     edi, [rbx+mobj.x]
        mov     esi, [rbx+mobj.y]
        call    R_PointInSubsector
        mov     [rbx+mobj.subsector], eax
        test    dword [rbx+mobj.flags], MF_NOSECTOR
        jnz     .nosec
        mov     edx, [rax+subsector.sector]
        mov     dword [rbx+mobj.sprev], 0
        mov     eax, [rdx+sector.thinglist]
        mov     [rbx+mobj.snext], eax
        test    eax, eax
        jz      .s1
        mov     [rax+mobj.sprev], ebx
.s1:    mov     [rdx+sector.thinglist], ebx
.nosec: test    dword [rbx+mobj.flags], MF_NOBLOCKMAP
        jnz     .ret
        mov     edi, [rbx+mobj.x]
        mov     esi, [rbx+mobj.y]
        call    p1_BlockIndex
        cmp     eax, -1
        je      .outside
        mov     r8d, [blocklinks]
        lea     r8, [r8+rax*4]
        mov     dword [rbx+mobj.bprev], 0
        mov     eax, [r8]
        mov     [rbx+mobj.bnext], eax
        test    eax, eax
        jz      .b1
        mov     [rax+mobj.bprev], ebx
.b1:    mov     [r8], ebx
        jmp     .ret
.outside:
        mov     dword [rbx+mobj.bnext], 0
        mov     dword [rbx+mobj.bprev], 0
.ret:   pop     rbx
        ret

; ---------------------------------------------------------------------
; P_BlockLinesIterator(x, y, func) -> eax
P_BlockLinesIterator:
        push    rbx
        push    r12
        push    r13
        mov     r12, rdx
        test    edi, edi
        js      .true
        cmp     edi, [bmapwidth]
        jge     .true
        test    esi, esi
        js      .true
        cmp     esi, [bmapheight]
        jge     .true
        imul    esi, [bmapwidth]
        add     esi, edi
        lea     eax, [rsi+4]
        cmp     eax, [p1_bmapcount]
        jae     .true
        mov     ecx, [blockmap]
        movzx   eax, word [rcx+rsi*2]          ; offset of the list
        mov     ebx, [blockmaplump]
        lea     rbx, [rbx+rax*2]
.loop:  movzx   eax, word [rbx]
        cmp     eax, 0xffff
        je      .true
        add     rbx, 2
        cmp     eax, [numlines]
        jae     .loop
        imul    eax, eax, line_size
        mov     edi, [lines]
        add     rdi, rax
        mov     eax, [validcount]
        cmp     [rdi+line.validcount], eax
        je      .loop
        mov     [rdi+line.validcount], eax
        call    r12
        test    eax, eax
        jnz     .loop
        jmp     .ret
.true:  mov     eax, 1
.ret:   pop     r13
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; P_BlockThingsIterator(x, y, func) -> eax
P_BlockThingsIterator:
        push    rbx
        push    r12
        mov     r12, rdx
        test    edi, edi
        js      .true
        cmp     edi, [bmapwidth]
        jge     .true
        test    esi, esi
        js      .true
        cmp     esi, [bmapheight]
        jge     .true
        imul    esi, [bmapwidth]
        add     esi, edi
        cmp     esi, [p1_blocklinkscount]
        jae     .true
        mov     eax, [blocklinks]
        mov     ebx, [rax+rsi*4]
.loop:  test    ebx, ebx
        jz      .true
        mov     edi, ebx
        call    r12
        test    eax, eax
        jz      .ret
        mov     ebx, [rbx+mobj.bnext]
        jmp     .loop
.true:  mov     eax, 1
.ret:   pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; p1_BoxIter(xl, xh, yl, yh, func, iterator) -> eax
; columns low to high, rows low to high within each; stops at first false.
p1_BoxIter:
        push    rbx
        push    rbp
        push    r12
        push    r13
        push    r14
        push    r15
        sub     rsp, 8
        mov     ebx, edi                ; bx
        mov     r12d, esi               ; xh
        mov     r13d, edx               ; yl
        mov     r14d, ecx               ; yh
        mov     r15, r8                 ; func
        mov     [rsp], r9d              ; iterator
.x:     cmp     ebx, r12d
        jg      .true
        mov     ebp, r13d
.y:     cmp     ebp, r14d
        jg      .xn
        mov     edi, ebx
        mov     esi, ebp
        mov     rdx, r15
        mov     eax, [rsp]
        call    rax
        test    eax, eax
        jz      .ret
        inc     ebp
        jmp     .y
.xn:    inc     ebx
        jmp     .x
.true:  mov     eax, 1
.ret:   add     rsp, 8
        pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbp
        pop     rbx
        ret

; ---------------------------------------------------------------------
; p1_AddIntercept(frac, isaline, d) ; emulates the overflow of 05 §14.2
p1_AddIntercept:
        mov     eax, [p1_interceptcount]
        inc     eax
        mov     [p1_interceptcount], eax
        mov     ecx, [intercept_p]
        cmp     ecx, intercepts + P1_MAXINTERCEPTS*p1_intercept_size
        jae     .full
        mov     [rcx+p1_intercept.frac], edi
        mov     [rcx+p1_intercept.isaline], esi
        mov     [rcx+p1_intercept.d], edx
        add     ecx, p1_intercept_size
        mov     [intercept_p], ecx
.full:  cmp     eax, 131
        jb      .ret
        ; eax = number of this crossing (1-based), edi = frac, esi = kind
        mov     ecx, edi
        sar     ecx, 16                 ; high (signed)
        movsx   edx, di                 ; low (signed)
        cmp     eax, 131
        jne     .n143
        mov     [openbottom], esi
        ret
.n143:  cmp     eax, 143
        jne     .n145
        mov     [bulletslope], esi
        ret
.n145:  cmp     eax, 145
        jne     .n146
        mov     [playerstarts+0*mapthing_size+mapthing.angle], edx
        mov     [playerstarts+0*mapthing_size+mapthing.type], ecx
        mov     [playerstarts+0*mapthing_size+mapthing.options], esi
        mov     dword [playerstarts+1*mapthing_size+mapthing.x], 0
        ret
.n146:  cmp     eax, 146
        jne     .n147
        mov     [playerstarts+1*mapthing_size+mapthing.type], edx
        mov     [playerstarts+1*mapthing_size+mapthing.options], ecx
        mov     [playerstarts+2*mapthing_size+mapthing.x], esi
        mov     dword [playerstarts+2*mapthing_size+mapthing.y], 0
        ret
.n147:  cmp     eax, 147
        jne     .n148
        mov     [playerstarts+2*mapthing_size+mapthing.options], edx
        mov     [playerstarts+3*mapthing_size+mapthing.x], ecx
        mov     [playerstarts+3*mapthing_size+mapthing.y], esi
        mov     dword [playerstarts+3*mapthing_size+mapthing.angle], 0
        ret
.n148:  cmp     eax, 148
        jne     .n149
        mov     [bmapwidth], esi
        ret
.n149:  cmp     eax, 149
        jne     .n150
        mov     [bmaporgx], edi
        mov     [bmaporgy], esi
        ret
.n150:  cmp     eax, 150
        jne     .ret
        mov     [bmapheight], edi
.ret:   ret

; ---------------------------------------------------------------------
; PIT_AddLineIntercepts(ld) -> eax
PIT_AddLineIntercepts:
        push    rbx
        push    r12
        sub     rsp, 24
        mov     rbx, rdi
        mov     eax, [trace+8]
        cmp     eax, 16*FRACUNIT
        jg      .long
        cmp     eax, -16*FRACUNIT
        jl      .long
        mov     eax, [trace+12]
        cmp     eax, 16*FRACUNIT
        jg      .long
        cmp     eax, -16*FRACUNIT
        jl      .long
        mov     edi, [trace]
        mov     esi, [trace+4]
        mov     rdx, rbx
        call    P_PointOnLineSide
        mov     r12d, eax
        mov     edi, [trace]
        add     edi, [trace+8]
        mov     esi, [trace+4]
        add     esi, [trace+12]
        mov     rdx, rbx
        call    P_PointOnLineSide
        jmp     .cmp
.long:  mov     ecx, [rbx+line.v1]
        mov     edi, [rcx+vertex.x]
        mov     esi, [rcx+vertex.y]
        lea     rdx, [trace]
        call    P_PointOnDivlineSide
        mov     r12d, eax
        mov     ecx, [rbx+line.v2]
        mov     edi, [rcx+vertex.x]
        mov     esi, [rcx+vertex.y]
        lea     rdx, [trace]
        call    P_PointOnDivlineSide
.cmp:   cmp     eax, r12d
        je      .true
        mov     rdi, rbx
        mov     rsi, rsp
        call    P_MakeDivline
        lea     rdi, [trace]
        mov     rsi, rsp
        call    P_InterceptVector
        test    eax, eax
        js      .true
        cmp     dword [earlyout], 0
        je      .add
        cmp     eax, FRACUNIT
        jge     .add
        cmp     dword [rbx+line.backsector], 0
        jne     .add
        xor     eax, eax
        jmp     .ret
.add:   mov     edi, eax
        mov     esi, 1
        mov     edx, ebx
        call    p1_AddIntercept
.true:  mov     eax, 1
.ret:   add     rsp, 24
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; PIT_AddThingIntercepts(thing) -> eax
PIT_AddThingIntercepts:
        push    rbx
        push    r12
        push    r13
        push    r14
        push    r15
        push    rbp
        sub     rsp, 24
        mov     rbx, rdi
        mov     ecx, [rbx+mobj.x]
        mov     edx, [rbx+mobj.y]
        mov     r8d, [rbx+mobj.radius]
        mov     r12d, ecx
        sub     r12d, r8d               ; x1
        lea     r14d, [rcx+r8]          ; x2
        mov     eax, [trace+8]
        xor     eax, [trace+12]
        test    eax, eax
        jle     .neg
        lea     r13d, [rdx+r8]          ; y1
        mov     r15d, edx
        sub     r15d, r8d               ; y2
        jmp     .go
.neg:   mov     r13d, edx
        sub     r13d, r8d
        lea     r15d, [rdx+r8]
.go:    mov     edi, r12d
        mov     esi, r13d
        lea     rdx, [trace]
        call    P_PointOnDivlineSide
        mov     ebp, eax
        mov     edi, r14d
        mov     esi, r15d
        lea     rdx, [trace]
        call    P_PointOnDivlineSide
        cmp     eax, ebp
        je      .true
        mov     [rsp], r12d
        mov     [rsp+4], r13d
        mov     eax, r14d
        sub     eax, r12d
        mov     [rsp+8], eax
        mov     eax, r15d
        sub     eax, r13d
        mov     [rsp+12], eax
        lea     rdi, [trace]
        mov     rsi, rsp
        call    P_InterceptVector
        test    eax, eax
        js      .true
        mov     edi, eax
        xor     esi, esi
        mov     edx, ebx
        call    p1_AddIntercept
.true:  mov     eax, 1
        add     rsp, 24
        pop     rbp
        pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; P_TraverseIntercepts(func, maxfrac) -> eax
P_TraverseIntercepts:
        push    rbx
        push    r12
        push    r13
        push    r14
        mov     r12, rdi
        mov     r13d, esi
        mov     eax, [intercept_p]
        sub     eax, intercepts
        xor     edx, edx
        mov     ecx, p1_intercept_size
        div     ecx
        mov     r14d, eax               ; count
        xor     ebx, ebx
.outer: test    r14d, r14d
        jz      .true
        dec     r14d
        mov     ecx, MAXINT
        lea     rsi, [intercepts]
        mov     edi, [intercept_p]
.scan:  cmp     rsi, rdi
        jae     .done
        mov     eax, [rsi]
        cmp     eax, ecx
        jge     .nx
        mov     ecx, eax
        mov     rbx, rsi
.nx:    add     rsi, p1_intercept_size
        jmp     .scan
.done:  cmp     ecx, r13d
        jg      .true
        mov     rdi, rbx
        call    r12
        test    eax, eax
        jz      .ret
        mov     dword [rbx], MAXINT
        jmp     .outer
.true:  mov     eax, 1
.ret:   pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; P_PathTraverse(x1, y1, x2, y2, flags, trav) -> eax
; locals: [rsp+0] x1 [4] y1 [8] x2 [12] y2 [16] xt2 [20] yt2
;         [24] mapxstep [28] mapystep [32] xstep [36] ystep
;         [40] xintercept [44] yintercept [48] partial
P_PathTraverse:
        push    rbx
        push    rbp
        push    r12
        push    r13
        push    r14
        push    r15
        sub     rsp, 72
        mov     r14d, r8d
        mov     r15, r9
        mov     eax, r8d
        and     eax, P1_PT_EARLYOUT
        mov     [earlyout], eax
        mov     [ptflags], r8d
        inc     dword [validcount]
        mov     dword [intercept_p], intercepts
        mov     dword [p1_interceptcount], 0
        mov     eax, edi
        sub     eax, [bmaporgx]
        test    eax, (MAPBLOCKUNITS*FRACUNIT-1)
        jnz     .a
        add     edi, FRACUNIT
.a:     mov     eax, esi
        sub     eax, [bmaporgy]
        test    eax, (MAPBLOCKUNITS*FRACUNIT-1)
        jnz     .b
        add     esi, FRACUNIT
.b:     mov     [trace], edi
        mov     [trace+4], esi
        mov     eax, edx
        sub     eax, edi
        mov     [trace+8], eax
        mov     eax, ecx
        sub     eax, esi
        mov     [trace+12], eax
        sub     edi, [bmaporgx]
        sub     esi, [bmaporgy]
        sub     edx, [bmaporgx]
        sub     ecx, [bmaporgy]
        mov     [rsp], edi
        mov     [rsp+4], esi
        mov     [rsp+8], edx
        mov     [rsp+12], ecx
        mov     ebx, edi
        sar     ebx, MAPBLOCKSHIFT      ; xt1 -> mapx
        mov     r12d, esi
        sar     r12d, MAPBLOCKSHIFT     ; yt1 -> mapy
        sar     edx, MAPBLOCKSHIFT
        mov     [rsp+16], edx           ; xt2
        sar     ecx, MAPBLOCKSHIFT
        mov     [rsp+20], ecx           ; yt2
        ; ---- x direction
        mov     eax, [rsp]
        sar     eax, MAPBLOCKSHIFT-FRACBITS
        and     eax, FRACUNIT-1         ; fraction of x1 in cells
        cmp     [rsp+16], ebx
        jg      .xgt
        jl      .xlt
        mov     dword [rsp+24], 0
        mov     dword [rsp+48], FRACUNIT
        mov     dword [rsp+36], 256*FRACUNIT
        jmp     .xd
.xgt:   mov     dword [rsp+24], 1
        mov     ecx, FRACUNIT
        sub     ecx, eax
        mov     [rsp+48], ecx
        jmp     .xs
.xlt:   mov     dword [rsp+24], -1
        mov     [rsp+48], eax
.xs:    mov     edi, [rsp+12]
        sub     edi, [rsp+4]
        mov     esi, [rsp+8]
        sub     esi, [rsp]
        P1_ABS  esi, eax
        call    FixedDiv
        mov     [rsp+36], eax           ; ystep
.xd:    mov     eax, [rsp+48]
        imul    dword [rsp+36]
        shrd    eax, edx, 16
        mov     ecx, [rsp+4]
        sar     ecx, MAPBLOCKSHIFT-FRACBITS
        add     eax, ecx
        mov     [rsp+44], eax           ; yintercept
        ; ---- y direction
        mov     eax, [rsp+4]
        sar     eax, MAPBLOCKSHIFT-FRACBITS
        and     eax, FRACUNIT-1
        cmp     [rsp+20], r12d
        jg      .ygt
        jl      .ylt
        mov     dword [rsp+28], 0
        mov     dword [rsp+48], FRACUNIT
        mov     dword [rsp+32], 256*FRACUNIT
        jmp     .yd
.ygt:   mov     dword [rsp+28], 1
        mov     ecx, FRACUNIT
        sub     ecx, eax
        mov     [rsp+48], ecx
        jmp     .ys
.ylt:   mov     dword [rsp+28], -1
        mov     [rsp+48], eax
.ys:    mov     edi, [rsp+8]
        sub     edi, [rsp]
        mov     esi, [rsp+12]
        sub     esi, [rsp+4]
        P1_ABS  esi, eax
        call    FixedDiv
        mov     [rsp+32], eax           ; xstep
.yd:    mov     eax, [rsp+48]
        imul    dword [rsp+32]
        shrd    eax, edx, 16
        mov     ecx, [rsp]
        sar     ecx, MAPBLOCKSHIFT-FRACBITS
        add     eax, ecx
        mov     [rsp+40], eax           ; xintercept
        ; ---- walk
        xor     r13d, r13d
.walk:  cmp     r13d, 64
        jge     .trav
        test    r14d, P1_PT_ADDLINES
        jz      .nl
        mov     edi, ebx
        mov     esi, r12d
        lea     rdx, [PIT_AddLineIntercepts]
        call    P_BlockLinesIterator
        test    eax, eax
        jz      .ret
.nl:    test    r14d, P1_PT_ADDTHINGS
        jz      .nt
        mov     edi, ebx
        mov     esi, r12d
        lea     rdx, [PIT_AddThingIntercepts]
        call    P_BlockThingsIterator
        test    eax, eax
        jz      .ret
.nt:    cmp     ebx, [rsp+16]
        jne     .step
        cmp     r12d, [rsp+20]
        je      .trav
.step:  mov     eax, [rsp+44]
        sar     eax, FRACBITS
        cmp     eax, r12d
        jne     .s2
        mov     eax, [rsp+36]
        add     [rsp+44], eax
        add     ebx, [rsp+24]
        jmp     .sn
.s2:    mov     eax, [rsp+40]
        sar     eax, FRACBITS
        cmp     eax, ebx
        jne     .sn
        mov     eax, [rsp+32]
        add     [rsp+40], eax
        add     r12d, [rsp+28]
.sn:    inc     r13d
        jmp     .walk
.trav:  mov     rdi, r15
        mov     esi, FRACUNIT
        call    P_TraverseIntercepts
.ret:   add     rsp, 72
        pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbp
        pop     rbx
        ret
