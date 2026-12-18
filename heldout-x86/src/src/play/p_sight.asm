; ===========================================================================
; p_sight.asm - line of sight (p_sight.c, version 1.9). spec 05 §13
; ===========================================================================
section .text

; ps_divlineside: eax = x, edx = y, ecx = divline* -> eax 0 front, 1 back, 2 on
; (05 §13.3, horizontal case compares x with the line's y: original mistake)
ps_divlineside:
    push ebx
    push esi
    mov ebx, ecx
    cmp dword [ebx + divline_t.dx], 0
    jne .nv
    cmp eax, [ebx + divline_t.x]
    je .on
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
.nv:
    cmp dword [ebx + divline_t.dy], 0
    jne .diag
    cmp eax, [ebx + divline_t.y]
    je .on
    cmp edx, [ebx + divline_t.y]
    jg .ha
    xor eax, eax
    cmp dword [ebx + divline_t.dx], 0
    setl al
    jmp .r
.ha:
    xor eax, eax
    cmp dword [ebx + divline_t.dx], 0
    setg al
    jmp .r
.diag:
    sub eax, [ebx + divline_t.x]
    sar eax, FRACBITS
    sub edx, [ebx + divline_t.y]
    sar edx, FRACBITS
    mov ecx, [ebx + divline_t.dy]
    sar ecx, FRACBITS
    imul eax, ecx                   ; left
    mov ecx, [ebx + divline_t.dx]
    sar ecx, FRACBITS
    imul edx, ecx                   ; right
    cmp edx, eax
    jl .front
    je .on
    mov eax, 1
    jmp .r
.front:
    xor eax, eax
    jmp .r
.on:
    mov eax, 2
.r:
    pop esi
    pop ebx
    ret

; ps_crosssubsector(num) -> bool
ps_crosssubsector:
    PROLOGUE 4
    imul eax, [ebp+8], subsector_t_size
    add eax, [subsectors]
    mov ecx, [eax + subsector_t.numlines]
    mov [ebp-4], ecx
    imul esi, [eax + subsector_t.firstline], seg_t_size
    add esi, [segs]
.loop:
    cmp dword [ebp-4], 0
    je .true
    mov ebx, [esi + seg_t.linedef]
    mov eax, [validcount]
    cmp [ebx + line_t.validcount], eax
    je .next
    mov [ebx + line_t.validcount], eax
    mov ecx, [ebx + line_t.v1]
    mov eax, [ecx + vertex_t.x]
    mov edx, [ecx + vertex_t.y]
    mov [ps_divl + divline_t.x], eax
    mov [ps_divl + divline_t.y], edx
    mov ecx, strace
    call ps_divlineside
    mov edi, eax
    mov ecx, [ebx + line_t.v2]
    mov eax, [ecx + vertex_t.x]
    mov edx, [ecx + vertex_t.y]
    push eax
    push edx
    mov ecx, strace
    call ps_divlineside
    pop edx
    pop ecx
    cmp eax, edi
    je .next
    sub ecx, [ps_divl + divline_t.x]
    mov [ps_divl + divline_t.dx], ecx
    sub edx, [ps_divl + divline_t.y]
    mov [ps_divl + divline_t.dy], edx
    mov eax, [strace + divline_t.x]
    mov edx, [strace + divline_t.y]
    mov ecx, ps_divl
    call ps_divlineside
    mov edi, eax
    mov eax, [ps_t2x]
    mov edx, [ps_t2y]
    mov ecx, ps_divl
    call ps_divlineside
    cmp eax, edi
    je .next
    test dword [ebx + line_t.flags], ML_TWOSIDED
    jz .false
    cmp dword [ebx + line_t.backsector], 0
    je .false
    mov ecx, [esi + seg_t.frontsector]
    mov edx, [esi + seg_t.backsector]
    mov eax, [ecx + sector_t.floorheight]
    cmp eax, [edx + sector_t.floorheight]
    jne .diff
    mov eax, [ecx + sector_t.ceilingheight]
    cmp eax, [edx + sector_t.ceilingheight]
    je .next
.diff:
    mov eax, [ecx + sector_t.ceilingheight]
    cmp eax, [edx + sector_t.ceilingheight]
    jl .t1
    mov eax, [edx + sector_t.ceilingheight]
.t1:
    mov [ps_opentop], eax
    mov eax, [ecx + sector_t.floorheight]
    cmp eax, [edx + sector_t.floorheight]
    jg .b1
    mov eax, [edx + sector_t.floorheight]
.b1:
    mov [ps_openbottom], eax
    cmp eax, [ps_opentop]
    jge .false
    ccall P_InterceptVector, strace, ps_divl
    mov edi, eax                    ; frac
    mov ecx, [esi + seg_t.frontsector]
    mov edx, [esi + seg_t.backsector]
    mov eax, [ecx + sector_t.floorheight]
    cmp eax, [edx + sector_t.floorheight]
    je .c
    mov eax, [ps_openbottom]
    sub eax, [sightzstart]
    ccall FixedDiv, eax, edi
    cmp eax, [ps_bottomslope]
    jle .c
    mov [ps_bottomslope], eax
.c:
    mov ecx, [esi + seg_t.frontsector]
    mov edx, [esi + seg_t.backsector]
    mov eax, [ecx + sector_t.ceilingheight]
    cmp eax, [edx + sector_t.ceilingheight]
    je .chk
    mov eax, [ps_opentop]
    sub eax, [sightzstart]
    ccall FixedDiv, eax, edi
    cmp eax, [ps_topslope]
    jge .chk
    mov [ps_topslope], eax
.chk:
    mov eax, [ps_topslope]
    cmp eax, [ps_bottomslope]
    jle .false
.next:
    add esi, seg_t_size
    dec dword [ebp-4]
    jmp .loop
.true:
    mov eax, 1
    jmp .ret
.false:
    xor eax, eax
.ret:
    EPILOGUE

; ps_crossbspnode(bspnum) -> bool
ps_crossbspnode:
    PROLOGUE
    mov eax, [ebp+8]
    test eax, NF_SUBSECTOR
    jz .node
    cmp eax, -1
    jne .ss
    xor eax, eax
    jmp .ss2
.ss:
    and eax, ~NF_SUBSECTOR
.ss2:
    ccall ps_crosssubsector, eax
    jmp .ret
.node:
    imul ebx, eax, node_t_size
    add ebx, [nodes]
    mov eax, [strace + divline_t.x]
    mov edx, [strace + divline_t.y]
    mov ecx, ebx
    call ps_divlineside
    cmp eax, 2
    jne .s
    xor eax, eax
.s:
    mov esi, eax
    ccall ps_crossbspnode, dword [ebx + node_t.children + esi*4]
    test eax, eax
    jz .ret
    mov eax, [ps_t2x]
    mov edx, [ps_t2y]
    mov ecx, ebx
    call ps_divlineside
    cmp eax, esi
    mov eax, 1
    je .ret
    xor esi, 1
    ccall ps_crossbspnode, dword [ebx + node_t.children + esi*4]
.ret:
    EPILOGUE

; P_CheckSight(t1, t2) -> bool (05 §13)
FUNC P_CheckSight
    PROLOGUE
    mov esi, [ebp+8]
    mov edi, [ebp+12]
    mov eax, [esi + mobj_t.subsector]
    mov eax, [eax + subsector_t.sector]
    sub eax, [sectors]
    xor edx, edx
    mov ecx, sector_t_size
    div ecx
    mov ebx, eax
    mov eax, [edi + mobj_t.subsector]
    mov eax, [eax + subsector_t.sector]
    sub eax, [sectors]
    xor edx, edx
    div ecx
    imul ebx, [numsectors]
    add ebx, eax                    ; pnum
    mov ecx, ebx
    and ecx, 7
    shr ebx, 3
    mov edx, [rejectmatrix]
    movzx eax, byte [edx + ebx]
    bt eax, ecx
    jc .false
    inc dword [validcount]
    mov eax, [esi + mobj_t.height]
    mov ecx, eax
    sar ecx, 2
    sub eax, ecx
    add eax, [esi + mobj_t.z]
    mov [sightzstart], eax
    mov ecx, [edi + mobj_t.z]
    add ecx, [edi + mobj_t.height]
    sub ecx, eax
    mov [ps_topslope], ecx
    mov ecx, [edi + mobj_t.z]
    sub ecx, eax
    mov [ps_bottomslope], ecx
    mov eax, [esi + mobj_t.x]
    mov [strace + divline_t.x], eax
    mov edx, [esi + mobj_t.y]
    mov [strace + divline_t.y], edx
    mov ecx, [edi + mobj_t.x]
    mov [ps_t2x], ecx
    sub ecx, eax
    mov [strace + divline_t.dx], ecx
    mov ecx, [edi + mobj_t.y]
    mov [ps_t2y], ecx
    sub ecx, edx
    mov [strace + divline_t.dy], ecx
    mov eax, [numnodes]
    dec eax
    ccall ps_crossbspnode, eax
    jmp .ret
.false:
    xor eax, eax
.ret:
    EPILOGUE

section .bss
alignb 4
GLOBAL_DATA sightzstart
    resd 1
GLOBAL_DATA strace
    resb divline_t_size
ps_divl: resb divline_t_size
ps_t2x: resd 1
ps_t2y: resd 1
ps_topslope: resd 1
ps_bottomslope: resd 1
ps_opentop: resd 1
ps_openbottom: resd 1

section .text
