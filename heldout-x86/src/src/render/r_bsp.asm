; ===========================================================================
; r_bsp.asm - BSP traversal, wall clipping (spec 09 §5.1, §15)
; ===========================================================================
section .text

FUNC R_ClearDrawSegs
    mov dword [ds_p], drawsegs
    ret

FUNC R_ClearClipSegs
    mov dword [solidsegs], -0x7fffffff
    mov dword [solidsegs+4], -1
    mov eax, [viewwidth]
    mov [solidsegs+8], eax
    mov dword [solidsegs+12], 0x7fffffff
    mov dword [newend], solidsegs+16
    ret

; R_ClipSolidWallSegment(first, last) - draws and closes the columns
FUNC R_ClipSolidWallSegment
    PROLOGUE 0
    mov ebx, [ebp+8]                ; first
    mov edi, [ebp+12]               ; last
    mov esi, solidsegs
    lea eax, [ebx-1]
.f1:
    cmp [esi+4], eax
    jge .f1d
    add esi, 8
    jmp .f1
.f1d:
    cmp ebx, [esi]
    jge .nofirst
    mov eax, [esi]
    dec eax
    cmp edi, eax
    jge .partial
    ; entirely visible: insert a new clip range
    ccall R_StoreWallRange, ebx, edi
    mov ecx, [newend]
    add dword [newend], 8
.mv:
    cmp ecx, esi
    je .mvd
    mov eax, [ecx-8]
    mov [ecx], eax
    mov eax, [ecx-4]
    mov [ecx+4], eax
    sub ecx, 8
    jmp .mv
.mvd:
    mov [ecx], ebx
    mov [ecx+4], edi
    jmp .ret
.partial:
    ccall R_StoreWallRange, ebx, eax
    mov [esi], ebx
.nofirst:
    cmp edi, [esi+4]
    jle .ret
    mov ebx, esi                    ; next
.lp:
    mov eax, [ebx+8]
    dec eax
    cmp edi, eax
    jl .lpd
    mov ecx, [ebx+4]
    inc ecx
    ccall R_StoreWallRange, ecx, eax
    add ebx, 8
    cmp edi, [ebx+4]
    jg .lp
    mov eax, [ebx+4]
    mov [esi+4], eax
    jmp .crunch
.lpd:
    mov ecx, [ebx+4]
    inc ecx
    ccall R_StoreWallRange, ecx, edi
    mov [esi+4], edi
.crunch:
    cmp ebx, esi
    je .ret
.cr:
    mov eax, ebx
    add ebx, 8
    cmp eax, [newend]
    je .crd
    add esi, 8
    mov eax, [ebx]
    mov [esi], eax
    mov eax, [ebx+4]
    mov [esi+4], eax
    jmp .cr
.crd:
    add esi, 8
    mov [newend], esi
.ret:
    EPILOGUE

; R_ClipPassWallSegment(first, last) - draws, doesn't close
FUNC R_ClipPassWallSegment
    PROLOGUE 0
    mov ebx, [ebp+8]
    mov edi, [ebp+12]
    mov esi, solidsegs
    lea eax, [ebx-1]
.f1:
    cmp [esi+4], eax
    jge .f1d
    add esi, 8
    jmp .f1
.f1d:
    cmp ebx, [esi]
    jge .nofirst
    mov eax, [esi]
    dec eax
    cmp edi, eax
    jge .partial
    ccall R_StoreWallRange, ebx, edi
    jmp .ret
.partial:
    ccall R_StoreWallRange, ebx, eax
.nofirst:
    cmp edi, [esi+4]
    jle .ret
.lp:
    mov eax, [esi+8]
    dec eax
    cmp edi, eax
    jl .lpd
    mov ecx, [esi+4]
    inc ecx
    ccall R_StoreWallRange, ecx, eax
    add esi, 8
    cmp edi, [esi+4]
    jle .ret
    jmp .lp
.lpd:
    mov ecx, [esi+4]
    inc ecx
    ccall R_StoreWallRange, ecx, edi
.ret:
    EPILOGUE

; R_AddLine(seg) - 09 §5.1 columns of a wall piece and its kind
FUNC R_AddLine
    PROLOGUE 8
    mov esi, [ebp+8]
    mov [curline], esi
    mov ecx, [esi+seg_t.v1]
    mov eax, [ecx]
    sub eax, [viewx]
    mov edx, [ecx+4]
    sub edx, [viewy]
    call PointToAngle_xy
    mov ebx, eax                    ; angle1
    mov ecx, [esi+seg_t.v2]
    mov eax, [ecx]
    sub eax, [viewx]
    mov edx, [ecx+4]
    sub edx, [viewy]
    call PointToAngle_xy
    mov edi, eax                    ; angle2
    mov eax, ebx
    sub eax, edi                    ; span
    cmp eax, ANG180
    jae .ret
    mov [ebp-4], eax
    mov [rw_angle1], ebx
    sub ebx, [viewangle]
    sub edi, [viewangle]
    mov ecx, [clipangle]
    lea edx, [ecx+ecx]
    lea eax, [ebx+ecx]              ; tspan
    cmp eax, edx
    jbe .l1
    sub eax, edx
    cmp eax, [ebp-4]
    jae .ret
    mov ebx, ecx
.l1:
    mov eax, ecx
    sub eax, edi
    cmp eax, edx
    jbe .l2
    sub eax, edx
    cmp eax, [ebp-4]
    jae .ret
    mov edi, ecx
    neg edi
.l2:
    add ebx, ANG90
    shr ebx, ANGLETOFINESHIFT
    add edi, ANG90
    shr edi, ANGLETOFINESHIFT
    mov ebx, [viewangletox+ebx*4]
    mov edi, [viewangletox+edi*4]
    cmp ebx, edi
    je .ret
    dec edi
    mov eax, [esi+seg_t.backsector]
    mov [backsector], eax
    test eax, eax
    jz .solid
    mov ecx, [frontsector]
    mov edx, [eax+sector_t.ceilingheight]
    cmp edx, [ecx+sector_t.floorheight]
    jle .solid
    mov edx, [eax+sector_t.floorheight]
    cmp edx, [ecx+sector_t.ceilingheight]
    jge .solid
    mov edx, [eax+sector_t.ceilingheight]
    cmp edx, [ecx+sector_t.ceilingheight]
    jne .pass
    mov edx, [eax+sector_t.floorheight]
    cmp edx, [ecx+sector_t.floorheight]
    jne .pass
    mov edx, [eax+sector_t.ceilingpic]
    cmp edx, [ecx+sector_t.ceilingpic]
    jne .pass
    mov edx, [eax+sector_t.floorpic]
    cmp edx, [ecx+sector_t.floorpic]
    jne .pass
    mov edx, [eax+sector_t.lightlevel]
    cmp edx, [ecx+sector_t.lightlevel]
    jne .pass
    mov edx, [esi+seg_t.sidedef]
    cmp dword [edx+side_t.midtexture], 0
    je .ret
.pass:
    ccall R_ClipPassWallSegment, ebx, edi
    jmp .ret
.solid:
    ccall R_ClipSolidWallSegment, ebx, edi
.ret:
    EPILOGUE

; R_CheckBBox(bspcoord) - may the box be visible (09 §5.1)
FUNC R_CheckBBox
    PROLOGUE 8
    mov esi, [ebp+8]
    mov eax, [viewx]
    xor ecx, ecx
    cmp eax, [esi+BOXLEFT*4]
    jle .bx
    inc ecx
    cmp eax, [esi+BOXRIGHT*4]
    jl .bx
    inc ecx
.bx:
    mov eax, [viewy]
    xor edx, edx
    cmp eax, [esi+BOXTOP*4]
    jge .by
    inc edx
    cmp eax, [esi+BOXBOTTOM*4]
    jg .by
    inc edx
.by:
    shl edx, 2
    add edx, ecx                    ; boxpos
    cmp edx, 5
    je .true
    lea edi, [rb_checkcoord+edx*4]  ; 4 byte indices
    movzx eax, byte [edi]
    movzx ecx, byte [edi+1]
    mov eax, [esi+eax*4]
    sub eax, [viewx]
    mov edx, [esi+ecx*4]
    sub edx, [viewy]
    call PointToAngle_xy
    sub eax, [viewangle]
    mov ebx, eax                    ; angle1
    movzx eax, byte [edi+2]
    movzx ecx, byte [edi+3]
    mov eax, [esi+eax*4]
    sub eax, [viewx]
    mov edx, [esi+ecx*4]
    sub edx, [viewy]
    call PointToAngle_xy
    sub eax, [viewangle]
    mov edi, eax                    ; angle2
    mov eax, ebx
    sub eax, edi
    cmp eax, ANG180
    jae .true
    mov [ebp-4], eax                ; span
    mov ecx, [clipangle]
    lea edx, [ecx+ecx]
    lea eax, [ebx+ecx]
    cmp eax, edx
    jbe .l1
    sub eax, edx
    cmp eax, [ebp-4]
    jae .false
    mov ebx, ecx
.l1:
    mov eax, ecx
    sub eax, edi
    cmp eax, edx
    jbe .l2
    sub eax, edx
    cmp eax, [ebp-4]
    jae .false
    mov edi, ecx
    neg edi
.l2:
    add ebx, ANG90
    shr ebx, ANGLETOFINESHIFT
    add edi, ANG90
    shr edi, ANGLETOFINESHIFT
    mov ebx, [viewangletox+ebx*4]   ; sx1
    mov edi, [viewangletox+edi*4]   ; sx2
    cmp ebx, edi
    je .false
    dec edi
    mov esi, solidsegs
.s:
    cmp [esi+4], edi
    jge .sd
    add esi, 8
    jmp .s
.sd:
    cmp ebx, [esi]
    jl .true
    cmp edi, [esi+4]
    jg .true
.false:
    xor eax, eax
    jmp .ret
.true:
    mov eax, 1
.ret:
    EPILOGUE

; R_Subsector(num) - 09 §5.1 "In a subsector"
FUNC R_Subsector
    PROLOGUE 0
    mov eax, [ebp+8]
    cmp eax, [numsubsectors]
    jb .ok
    ccall I_Error, rb_e_ss, eax, dword [numsubsectors]
.ok:
    imul eax, subsector_t_size
    add eax, [subsectors]
    mov ebx, [eax+subsector_t.sector]
    mov [frontsector], ebx
    mov edi, [eax+subsector_t.numlines]
    mov esi, [eax+subsector_t.firstline]
    imul esi, seg_t_size
    add esi, [segs]
    inc dword [sscount]
    ; floor
    xor eax, eax
    mov ecx, [ebx+sector_t.floorheight]
    cmp ecx, [viewz]
    jge .nf
    ccall R_FindPlane, ecx, dword [ebx+sector_t.floorpic], dword [ebx+sector_t.lightlevel]
.nf:
    mov [floorplane], eax
    ; ceiling
    mov ecx, [ebx+sector_t.ceilingheight]
    cmp ecx, [viewz]
    jg .c1
    mov eax, [ebx+sector_t.ceilingpic]
    cmp eax, [skyflatnum]
    je .c1
    xor eax, eax
    jmp .nc
.c1:
    ccall R_FindPlane, ecx, dword [ebx+sector_t.ceilingpic], dword [ebx+sector_t.lightlevel]
.nc:
    mov [ceilingplane], eax
    ccall R_AddSprites, ebx
.ll:
    test edi, edi
    jle .lld
    ccall R_AddLine, esi
    add esi, seg_t_size
    dec edi
    jmp .ll
.lld:
    ; closed areas limit (09 §15)
    mov eax, [newend]
    sub eax, solidsegs
    cmp eax, MAXSEGS*8
    jle .ret
    shr eax, 3
    ccall I_Error, rb_e_solid, eax
.ret:
    EPILOGUE

; R_RenderBSPNode(bspnum) - near to far
FUNC R_RenderBSPNode
    push ebx
    push esi
    mov eax, [esp+12]
    test eax, NF_SUBSECTOR
    jz .node
    cmp eax, -1
    jne .s
    xor eax, eax
    jmp .ss
.s:
    and eax, ~NF_SUBSECTOR
.ss:
    ccall R_Subsector, eax
    jmp .ret
.node:
    imul eax, node_t_size
    add eax, [nodes]
    mov esi, eax
    ccall R_PointOnSide, dword [viewx], dword [viewy], esi
    mov ebx, eax
    ccall R_RenderBSPNode, dword [esi+node_t.children+ebx*4]
    xor ebx, 1
    mov eax, ebx
    shl eax, 4
    lea eax, [esi+node_t.bbox+eax]
    ccall R_CheckBBox, eax
    test eax, eax
    jz .ret
    ccall R_RenderBSPNode, dword [esi+node_t.children+ebx*4]
.ret:
    pop esi
    pop ebx
    ret

section .data
rb_checkcoord:
    db 3,0,2,1, 3,0,2,0, 3,1,2,0, 0,0,0,0
    db 2,0,2,1, 0,0,0,0, 3,1,3,0, 0,0,0,0
    db 2,0,3,1, 2,1,3,1, 2,1,3,0, 0,0,0,0
rb_e_ss:    db "R_Subsector: ss %i with numss = %i", 0
rb_e_solid: db "R_Subsector: solidsegs overflow (%i)", 0

section .bss
alignb 4
GLOBAL_DATA curline
    resd 1
GLOBAL_DATA frontsector
    resd 1
GLOBAL_DATA backsector
    resd 1
GLOBAL_DATA rw_angle1
    resd 1
GLOBAL_DATA ds_p
    resd 1
GLOBAL_DATA newend
    resd 1
GLOBAL_DATA solidsegs
    resd 2*1024
GLOBAL_DATA drawsegs
    resb MAXDRAWSEGS*drawseg_t_size
section .text
