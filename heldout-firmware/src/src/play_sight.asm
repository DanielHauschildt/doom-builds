; =====================================================================
; play_sight.asm -- p_sight.c (module p1_), version 1.9 sight check.
; Sight never changes the last opening (05 §13.2): locals are used.
; =====================================================================

section .bss
alignb 4
sightzstart:    resd 1
strace:         resd 4
t2x:            resd 1
t2y:            resd 1

section .text

; P_DivlineSide(x, y, node) -> eax 0 front, 1 back, 2 on the line
P_DivlineSide:
        mov     ecx, [rdx+8]
        mov     r8d, [rdx+12]
        test    ecx, ecx
        jnz     .nv
        mov     eax, 2
        cmp     edi, [rdx]
        je      .r
        xor     eax, eax
        cmp     edi, [rdx]
        jg      .vr
        test    r8d, r8d
        setg    al
        ret
.vr:    test    r8d, r8d
        setl    al
        ret
.nv:    test    r8d, r8d
        jnz     .diag
        mov     eax, 2
        cmp     edi, [rdx+4]            ; x compared with the line's y (kept)
        je      .r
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
        sar     r8d, FRACBITS
        sar     edi, FRACBITS
        imul    r8d, edi                ; left
        sar     esi, FRACBITS
        sar     ecx, FRACBITS
        imul    esi, ecx                ; right
        cmp     esi, r8d
        mov     eax, 0
        jl      .r
        mov     eax, 2
        je      .r
        mov     eax, 1
.r:     ret

; P_CrossSubsector(num) -> eax
; stack: [rsp] divline (16), [rsp+16] opentop, [rsp+20] openbottom
P_CrossSubsector:
        push    rbx
        push    rbp
        push    r12
        push    r13
        push    r14
        push    r15
        sub     rsp, 24
        mov     eax, edi
        shl     eax, 4
        add     eax, [subsectors]
        mov     r12d, [rax+subsector.numlines]
        mov     ebx, [rax+subsector.firstline]
        imul    ebx, ebx, seg_t_size
        add     ebx, [segs]
.loop:  test    r12d, r12d
        jz      .true
        mov     ebp, [rbx+seg_t.linedef]
        mov     eax, [validcount]
        cmp     [rbp+line.validcount], eax
        je      .next
        mov     [rbp+line.validcount], eax
        mov     r13d, [rbp+line.v1]
        mov     r14d, [rbp+line.v2]
        mov     edi, [r13+vertex.x]
        mov     esi, [r13+vertex.y]
        lea     rdx, [strace]
        call    P_DivlineSide
        mov     r15d, eax
        mov     edi, [r14+vertex.x]
        mov     esi, [r14+vertex.y]
        lea     rdx, [strace]
        call    P_DivlineSide
        cmp     eax, r15d
        je      .next
        mov     eax, [r13+vertex.x]
        mov     [rsp], eax
        mov     ecx, [r13+vertex.y]
        mov     [rsp+4], ecx
        mov     edx, [r14+vertex.x]
        sub     edx, eax
        mov     [rsp+8], edx
        mov     edx, [r14+vertex.y]
        sub     edx, ecx
        mov     [rsp+12], edx
        mov     edi, [strace]
        mov     esi, [strace+4]
        mov     rdx, rsp
        call    P_DivlineSide
        mov     r15d, eax
        mov     edi, [t2x]
        mov     esi, [t2y]
        mov     rdx, rsp
        call    P_DivlineSide
        cmp     eax, r15d
        je      .next
        cmp     dword [rbp+line.backsector], 0
        je      .false
        test    dword [rbp+line.flags], ML_TWOSIDED
        jz      .false
        mov     r13d, [rbx+seg_t.frontsector]
        mov     r14d, [rbx+seg_t.backsector]
        test    r14d, r14d
        jz      .false
        mov     eax, [r13+sector.floorheight]
        cmp     eax, [r14+sector.floorheight]
        jne     .diff
        mov     eax, [r13+sector.ceilingheight]
        cmp     eax, [r14+sector.ceilingheight]
        je      .next
.diff:  mov     eax, [r13+sector.ceilingheight]
        mov     ecx, [r14+sector.ceilingheight]
        cmp     eax, ecx
        jl      .o1
        mov     eax, ecx
.o1:    mov     [rsp+16], eax           ; opentop
        mov     ecx, [r13+sector.floorheight]
        mov     edx, [r14+sector.floorheight]
        cmp     ecx, edx
        jg      .o2
        mov     ecx, edx
.o2:    mov     [rsp+20], ecx           ; openbottom
        cmp     ecx, eax
        jge     .false
        lea     rdi, [strace]
        mov     rsi, rsp
        call    P_InterceptVector
        mov     r15d, eax               ; frac
        mov     eax, [r13+sector.floorheight]
        cmp     eax, [r14+sector.floorheight]
        je      .c
        mov     edi, [rsp+20]
        sub     edi, [sightzstart]
        mov     esi, r15d
        call    FixedDiv
        cmp     eax, [bottomslope]
        jle     .c
        mov     [bottomslope], eax
.c:     mov     eax, [r13+sector.ceilingheight]
        cmp     eax, [r14+sector.ceilingheight]
        je      .s
        mov     edi, [rsp+16]
        sub     edi, [sightzstart]
        mov     esi, r15d
        call    FixedDiv
        cmp     eax, [topslope]
        jge     .s
        mov     [topslope], eax
.s:     mov     eax, [topslope]
        cmp     eax, [bottomslope]
        jle     .false
.next:  add     ebx, seg_t_size
        dec     r12d
        jmp     .loop
.true:  mov     eax, 1
        jmp     .ret
.false: xor     eax, eax
.ret:   add     rsp, 24
        pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbp
        pop     rbx
        ret

; P_CrossBSPNode(bspnum) -> eax
P_CrossBSPNode:
        test    edi, NF_SUBSECTOR
        jz      .node
        cmp     edi, -1
        jne     .ss
        xor     edi, edi
        jmp     P_CrossSubsector
.ss:    and     edi, ~NF_SUBSECTOR
        jmp     P_CrossSubsector
.node:  push    rbx
        push    r12
        sub     rsp, 8
        imul    ebx, edi, node_size
        add     ebx, [nodes]
        mov     edi, [strace]
        mov     esi, [strace+4]
        mov     rdx, rbx
        call    P_DivlineSide
        cmp     eax, 2
        jne     .s
        xor     eax, eax
.s:     mov     r12d, eax
        mov     edi, [rbx+node.children+rax*4]
        call    P_CrossBSPNode
        test    eax, eax
        jz      .ret
        mov     edi, [t2x]
        mov     esi, [t2y]
        mov     rdx, rbx
        call    P_DivlineSide
        cmp     eax, r12d
        je      .true
        xor     r12d, 1
        mov     edi, [rbx+node.children+r12*4]
        call    P_CrossBSPNode
        jmp     .ret
.true:  mov     eax, 1
.ret:   add     rsp, 8
        pop     r12
        pop     rbx
        ret

; P_CheckSight(t1, t2) -> eax
P_CheckSight:
        mov     eax, [rdi+mobj.subsector]
        mov     eax, [rax+subsector.sector]
        mov     eax, [rax+sector.index]
        mov     ecx, [rsi+mobj.subsector]
        mov     ecx, [rcx+subsector.sector]
        mov     ecx, [rcx+sector.index]
        imul    eax, [numsectors]
        add     eax, ecx
        mov     ecx, eax
        and     ecx, 7
        shr     eax, 3
        mov     edx, [rejectmatrix]
        movzx   edx, byte [rdx+rax]
        bt      edx, ecx
        jc      .false
        inc     dword [validcount]
        mov     eax, [rdi+mobj.height]
        mov     ecx, eax
        sar     ecx, 2
        sub     eax, ecx
        add     eax, [rdi+mobj.z]
        mov     [sightzstart], eax
        mov     ecx, [rsi+mobj.z]
        add     ecx, [rsi+mobj.height]
        sub     ecx, eax
        mov     [topslope], ecx
        mov     ecx, [rsi+mobj.z]
        sub     ecx, eax
        mov     [bottomslope], ecx
        mov     eax, [rdi+mobj.x]
        mov     [strace], eax
        mov     ecx, [rdi+mobj.y]
        mov     [strace+4], ecx
        mov     edx, [rsi+mobj.x]
        mov     [t2x], edx
        sub     edx, eax
        mov     [strace+8], edx
        mov     edx, [rsi+mobj.y]
        mov     [t2y], edx
        sub     edx, ecx
        mov     [strace+12], edx
        mov     edi, [numnodes]
        dec     edi
        jmp     P_CrossBSPNode
.false: xor     eax, eax
        ret
