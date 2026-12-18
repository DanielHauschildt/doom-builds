; =====================================================================
; play_setup.asm -- p_setup.c (module p1_)
; map loading (03 §2, §3), sector line lists, centers, block ranges,
; REJECT padding, the made-up back sector of segs.
; =====================================================================


section .bss
alignb 4
numvertexes:    resd 1
vertexes:       resd 1
numsegs:        resd 1
segs:           resd 1
numsectors:     resd 1
sectors:        resd 1
numsubsectors:  resd 1
subsectors:     resd 1
numnodes:       resd 1
nodes:          resd 1
numlines:       resd 1
lines:          resd 1
numsides:       resd 1
sides:          resd 1
bmapwidth:      resd 1
bmapheight:     resd 1
bmaporgx:       resd 1
bmaporgy:       resd 1
blockmaplump:   resd 1
blockmap:       resd 1
blocklinks:     resd 1
rejectmatrix:   resd 1
deathmatch_p:   resd 1
p1_totallines:  resd 1
deathmatchstarts: resb 10*mapthing_size
playerstarts:   resb MAXPLAYERS*mapthing_size

section .data
alignb 4
; the made-up back sector of a two-sided seg without a back side (03 §2.5)
p1_dummysector:
        dd 1675863, 7341812
        times (sector_size/4 - 2) dd 0
p1_str_nofront: db "P_LoadLineDefs: line without a front side", 0
p1_str_segside: db "P_LoadSegs: wall piece of a missing side", 0

section .text

; p1_Alloc: edi = bytes -> rax (zeroed level memory, 16 bytes slack)
p1_Alloc:
        add     edi, 16
        jmp     Z_MallocLevel

; p1_LumpInfo: edi = lump, esi = record size -> rax = data, ecx = count
p1_LumpInfo:
        push    rbx
        push    r12
        push    r13
        mov     ebx, edi
        mov     r12d, esi
        call    W_LumpLength
        xor     edx, edx
        div     r12d
        mov     r13d, eax
        mov     edi, ebx
        call    W_CacheLumpNum
        mov     ecx, r13d
        pop     r13
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
P_LoadVertexes:
        push    rbx
        push    r12
        push    r13
        mov     esi, 4
        call    p1_LumpInfo
        mov     rbx, rax
        mov     [numvertexes], ecx
        mov     r13d, ecx
        lea     edi, [rcx*8]
        call    p1_Alloc
        mov     [vertexes], eax
        mov     rdx, rax
.l:     test    r13d, r13d
        jz      .done
        movsx   eax, word [rbx]
        shl     eax, FRACBITS
        mov     [rdx+vertex.x], eax
        movsx   eax, word [rbx+2]
        shl     eax, FRACBITS
        mov     [rdx+vertex.y], eax
        add     rbx, 4
        add     rdx, vertex_size
        dec     r13d
        jmp     .l
.done:  pop     r13
        pop     r12
        pop     rbx
        ret

P_LoadSectors:
        push    rbx
        push    r12
        push    r13
        push    r14
        push    r15
        mov     esi, 26
        call    p1_LumpInfo
        mov     rbx, rax
        mov     [numsectors], ecx
        mov     r13d, ecx
        imul    edi, ecx, sector_size
        call    p1_Alloc
        mov     [sectors], eax
        mov     r12, rax
        xor     r14d, r14d
.l:     cmp     r14d, r13d
        jge     .done
        movsx   eax, word [rbx]
        shl     eax, FRACBITS
        mov     [r12+sector.floorheight], eax
        movsx   eax, word [rbx+2]
        shl     eax, FRACBITS
        mov     [r12+sector.ceilingheight], eax
        lea     rdi, [rbx+4]
        call    R_FlatNumForName
        mov     [r12+sector.floorpic], eax
        lea     rdi, [rbx+12]
        call    R_FlatNumForName
        mov     [r12+sector.ceilingpic], eax
        movsx   eax, word [rbx+20]
        mov     [r12+sector.lightlevel], eax
        movsx   eax, word [rbx+22]
        mov     [r12+sector.special], eax
        movsx   eax, word [rbx+24]
        mov     [r12+sector.tag], eax
        mov     [r12+sector.index], r14d
        add     rbx, 26
        add     r12, sector_size
        inc     r14d
        jmp     .l
.done:  pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

P_LoadSideDefs:
        push    rbx
        push    r12
        push    r13
        mov     esi, 30
        call    p1_LumpInfo
        mov     rbx, rax
        mov     [numsides], ecx
        mov     r13d, ecx
        imul    edi, ecx, side_size
        call    p1_Alloc
        mov     [sides], eax
        mov     r12, rax
.l:     test    r13d, r13d
        jz      .done
        movsx   eax, word [rbx]
        shl     eax, FRACBITS
        mov     [r12+side.textureoffset], eax
        movsx   eax, word [rbx+2]
        shl     eax, FRACBITS
        mov     [r12+side.rowoffset], eax
        lea     rdi, [rbx+4]
        call    R_TextureNumForName
        mov     [r12+side.toptexture], eax
        lea     rdi, [rbx+12]
        call    R_TextureNumForName
        mov     [r12+side.bottomtexture], eax
        lea     rdi, [rbx+20]
        call    R_TextureNumForName
        mov     [r12+side.midtexture], eax
        movzx   eax, word [rbx+28]
        imul    eax, eax, sector_size
        add     eax, [sectors]
        mov     [r12+side.sector], eax
        add     rbx, 30
        add     r12, side_size
        dec     r13d
        jmp     .l
.done:  pop     r13
        pop     r12
        pop     rbx
        ret

; p1_SideSector: eax = side number (signed) -> eax = sector ptr
p1_SideSector:
        cdqe
        imul    rax, rax, side_size
        mov     ecx, [sides]
        mov     eax, [rcx+rax+side.sector]
        ret

P_LoadLineDefs:
        push    rbx
        push    r12
        push    r13
        push    r14
        push    r15
        mov     esi, 14
        call    p1_LumpInfo
        mov     rbx, rax
        mov     [numlines], ecx
        mov     r13d, ecx
        imul    edi, ecx, line_size
        call    p1_Alloc
        mov     [lines], eax
        mov     r12, rax
        xor     r14d, r14d
.l:     cmp     r14d, r13d
        jge     .done
        movzx   eax, word [rbx+4]
        mov     [r12+line.flags], eax
        movsx   eax, word [rbx+6]
        mov     [r12+line.special], eax
        movsx   eax, word [rbx+8]
        mov     [r12+line.tag], eax
        mov     [r12+line.index], r14d
        movzx   eax, word [rbx]
        shl     eax, 3
        add     eax, [vertexes]
        mov     [r12+line.v1], eax
        movzx   ecx, word [rbx+2]
        shl     ecx, 3
        add     ecx, [vertexes]
        mov     [r12+line.v2], ecx
        mov     r8d, [rax+vertex.x]
        mov     r9d, [rax+vertex.y]
        mov     r10d, [rcx+vertex.x]
        mov     r11d, [rcx+vertex.y]
        mov     edi, r10d
        sub     edi, r8d
        mov     [r12+line.dx], edi
        mov     esi, r11d
        sub     esi, r9d
        mov     [r12+line.dy], esi
        ; bounding box
        cmp     r8d, r10d
        jge     .bx2
        mov     [r12+line.bbox+BOXLEFT*4], r8d
        mov     [r12+line.bbox+BOXRIGHT*4], r10d
        jmp     .by
.bx2:   mov     [r12+line.bbox+BOXLEFT*4], r10d
        mov     [r12+line.bbox+BOXRIGHT*4], r8d
.by:    cmp     r9d, r11d
        jge     .by2
        mov     [r12+line.bbox+BOXBOTTOM*4], r9d
        mov     [r12+line.bbox+BOXTOP*4], r11d
        jmp     .slope
.by2:   mov     [r12+line.bbox+BOXBOTTOM*4], r11d
        mov     [r12+line.bbox+BOXTOP*4], r9d
.slope: test    edi, edi
        jnz     .s1
        mov     dword [r12+line.slopetype], ST_VERTICAL
        jmp     .sides
.s1:    test    esi, esi
        jnz     .s2
        mov     dword [r12+line.slopetype], ST_HORIZONTAL
        jmp     .sides
.s2:    xchg    edi, esi                ; FixedDiv(dy, dx)
        call    FixedDiv
        test    eax, eax
        jle     .sneg
        mov     dword [r12+line.slopetype], ST_POSITIVE
        jmp     .sides
.sneg:  mov     dword [r12+line.slopetype], ST_NEGATIVE
.sides: movsx   eax, word [rbx+10]
        mov     [r12+line.sidenum], eax
        movsx   r15d, word [rbx+12]
        mov     [r12+line.sidenum+4], r15d
        cmp     eax, -1
        je      .nofront
        call    p1_SideSector
        mov     [r12+line.frontsector], eax
        xor     eax, eax
        cmp     r15d, -1
        je      .nb
        mov     eax, r15d
        call    p1_SideSector
.nb:    mov     [r12+line.backsector], eax
        add     rbx, 14
        add     r12, line_size
        inc     r14d
        jmp     .l
.done:  pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret
.nofront:
        lea     rdi, [p1_str_nofront]
        call    I_Error

P_LoadSubsectors:
        push    rbx
        push    r12
        push    r13
        mov     esi, 4
        call    p1_LumpInfo
        mov     rbx, rax
        mov     [numsubsectors], ecx
        mov     r13d, ecx
        imul    edi, ecx, subsector_size
        call    p1_Alloc
        mov     [subsectors], eax
        mov     r12, rax
.l:     test    r13d, r13d
        jz      .done
        movzx   eax, word [rbx]
        mov     [r12+subsector.numlines], eax
        movzx   eax, word [rbx+2]
        mov     [r12+subsector.firstline], eax
        add     rbx, 4
        add     r12, subsector_size
        dec     r13d
        jmp     .l
.done:  pop     r13
        pop     r12
        pop     rbx
        ret

P_LoadNodes:
        push    rbx
        push    r12
        push    r13
        mov     esi, 28
        call    p1_LumpInfo
        mov     rbx, rax
        mov     [numnodes], ecx
        mov     r13d, ecx
        imul    edi, ecx, node_size
        call    p1_Alloc
        mov     [nodes], eax
        mov     r12, rax
.l:     test    r13d, r13d
        jz      .done
        xor     ecx, ecx
.f:     movsx   eax, word [rbx+rcx*2]   ; x, y, dx, dy, bbox[2][4]
        shl     eax, FRACBITS
        mov     [r12+rcx*4], eax
        inc     ecx
        cmp     ecx, 12
        jl      .f
        movzx   eax, word [rbx+24]
        mov     [r12+node.children], eax
        movzx   eax, word [rbx+26]
        mov     [r12+node.children+4], eax
        add     rbx, 28
        add     r12, node_size
        dec     r13d
        jmp     .l
.done:  pop     r13
        pop     r12
        pop     rbx
        ret

P_LoadSegs:
        push    rbx
        push    r12
        push    r13
        push    r14
        mov     esi, 12
        call    p1_LumpInfo
        mov     rbx, rax
        mov     [numsegs], ecx
        mov     r13d, ecx
        imul    edi, ecx, seg_t_size
        call    p1_Alloc
        mov     [segs], eax
        mov     r12, rax
.l:     test    r13d, r13d
        jz      .done
        movzx   eax, word [rbx]
        shl     eax, 3
        add     eax, [vertexes]
        mov     [r12+seg_t.v1], eax
        movzx   eax, word [rbx+2]
        shl     eax, 3
        add     eax, [vertexes]
        mov     [r12+seg_t.v2], eax
        movzx   eax, word [rbx+4]
        shl     eax, 16
        mov     [r12+seg_t.angle], eax
        movsx   eax, word [rbx+10]
        shl     eax, FRACBITS
        mov     [r12+seg_t.offset], eax
        movzx   eax, word [rbx+6]
        imul    eax, eax, line_size
        add     eax, [lines]
        mov     r14, rax
        mov     [r12+seg_t.linedef], eax
        movzx   ecx, word [rbx+8]
        and     ecx, 1
        mov     eax, [r14+line.sidenum+rcx*4]
        cmp     eax, -1
        je      .err
        push    rcx
        cdqe
        imul    rax, rax, side_size
        add     eax, [sides]
        mov     [r12+seg_t.sidedef], eax
        mov     eax, [rax+side.sector]
        mov     [r12+seg_t.frontsector], eax
        pop     rcx
        xor     eax, eax
        test    dword [r14+line.flags], ML_TWOSIDED
        jz      .nb
        xor     ecx, 1
        mov     eax, [r14+line.sidenum+rcx*4]
        cmp     eax, -1
        jne     .real
        mov     eax, p1_dummysector
        jmp     .nb
.real:  call    p1_SideSector
.nb:    mov     [r12+seg_t.backsector], eax
        add     rbx, 12
        add     r12, seg_t_size
        dec     r13d
        jmp     .l
.done:  pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret
.err:   lea     rdi, [p1_str_segside]
        call    I_Error

; P_LoadBlockMap(lump)
P_LoadBlockMap:
        push    rbx
        push    r12
        sub     rsp, 8
        mov     ebx, edi
        call    W_LumpLength
        shr     eax, 1
        mov     [p1_bmapcount], eax
        mov     edi, ebx
        call    W_CacheLumpNum
        mov     [blockmaplump], eax
        lea     ecx, [rax+8]
        mov     [blockmap], ecx
        movsx   ecx, word [rax]
        shl     ecx, FRACBITS
        mov     [bmaporgx], ecx
        movsx   ecx, word [rax+2]
        shl     ecx, FRACBITS
        mov     [bmaporgy], ecx
        movsx   ecx, word [rax+4]
        mov     [bmapwidth], ecx
        movsx   edx, word [rax+6]
        mov     [bmapheight], edx
        imul    ecx, edx
        test    ecx, ecx
        jns     .ok
        xor     ecx, ecx
.ok:    mov     [p1_blocklinkscount], ecx
        lea     edi, [rcx*4]
        call    p1_Alloc
        mov     [blocklinks], eax
        add     rsp, 8
        pop     r12
        pop     rbx
        ret

; P_GroupLines()
; stack: bbox [rsp] top, [rsp+4] bottom, [rsp+8] left, [rsp+12] right
P_GroupLines:
        push    rbx
        push    rbp
        push    r12
        push    r13
        push    r14
        push    r15
        sub     rsp, 24
        ; sector of each subsector
        mov     ecx, [numsubsectors]
        mov     edx, [subsectors]
.ss:    test    ecx, ecx
        jz      .count
        mov     eax, [rdx+subsector.firstline]
        imul    eax, eax, seg_t_size
        add     eax, [segs]
        mov     eax, [rax+seg_t.sidedef]
        mov     eax, [rax+side.sector]
        mov     [rdx+subsector.sector], eax
        add     rdx, subsector_size
        dec     ecx
        jmp     .ss
.count: xor     r8d, r8d                ; total
        mov     ecx, [numlines]
        mov     edx, [lines]
.cl:    test    ecx, ecx
        jz      .alloc
        mov     eax, [rdx+line.frontsector]
        inc     dword [rax+sector.linecount]
        inc     r8d
        mov     esi, [rdx+line.backsector]
        test    esi, esi
        jz      .cn
        cmp     esi, eax
        je      .cn
        inc     dword [rsi+sector.linecount]
        inc     r8d
.cn:    add     rdx, line_size
        dec     ecx
        jmp     .cl
.alloc: mov     [p1_totallines], r8d
        lea     edi, [r8*4]
        call    p1_Alloc
        mov     r15, rax                ; linebuffer
        mov     r12d, [sectors]
        mov     r13d, [numsectors]
.sec:   test    r13d, r13d
        jz      .done
        mov     dword [rsp+BOXTOP*4], MININT
        mov     dword [rsp+BOXRIGHT*4], MININT
        mov     dword [rsp+BOXBOTTOM*4], MAXINT
        mov     dword [rsp+BOXLEFT*4], MAXINT
        mov     [r12+sector.lines], r15d
        mov     ebx, [lines]
        mov     ebp, [numlines]
.ln:    test    ebp, ebp
        jz      .lend
        cmp     [rbx+line.frontsector], r12d
        je      .take
        cmp     [rbx+line.backsector], r12d
        jne     .lnx
.take:  mov     [r15], ebx
        add     r15, 4
        mov     eax, [rbx+line.v1]
        call    p1_AddToBox
        mov     eax, [rbx+line.v2]
        call    p1_AddToBox
.lnx:   add     rbx, line_size
        dec     ebp
        jmp     .ln
.lend:  ; sound origin: (right+left)/2, (top+bottom)/2, toward zero
        mov     eax, [rsp+BOXRIGHT*4]
        add     eax, [rsp+BOXLEFT*4]
        cdq
        sub     eax, edx
        sar     eax, 1
        mov     [r12+sector.soundorg+degenmobj.x], eax
        mov     eax, [rsp+BOXTOP*4]
        add     eax, [rsp+BOXBOTTOM*4]
        cdq
        sub     eax, edx
        sar     eax, 1
        mov     [r12+sector.soundorg+degenmobj.y], eax
        ; block range
        mov     eax, [rsp+BOXTOP*4]
        sub     eax, [bmaporgy]
        add     eax, MAXRADIUS
        sar     eax, MAPBLOCKSHIFT
        cmp     eax, [bmapheight]
        jl      .b1
        mov     eax, [bmapheight]
        dec     eax
.b1:    mov     [r12+sector.blockbox+BOXTOP*4], eax
        mov     eax, [rsp+BOXBOTTOM*4]
        sub     eax, [bmaporgy]
        sub     eax, MAXRADIUS
        sar     eax, MAPBLOCKSHIFT
        test    eax, eax
        jns     .b2
        xor     eax, eax
.b2:    mov     [r12+sector.blockbox+BOXBOTTOM*4], eax
        mov     eax, [rsp+BOXRIGHT*4]
        sub     eax, [bmaporgx]
        add     eax, MAXRADIUS
        sar     eax, MAPBLOCKSHIFT
        cmp     eax, [bmapwidth]
        jl      .b3
        mov     eax, [bmapwidth]
        dec     eax
.b3:    mov     [r12+sector.blockbox+BOXRIGHT*4], eax
        mov     eax, [rsp+BOXLEFT*4]
        sub     eax, [bmaporgx]
        sub     eax, MAXRADIUS
        sar     eax, MAPBLOCKSHIFT
        test    eax, eax
        jns     .b4
        xor     eax, eax
.b4:    mov     [r12+sector.blockbox+BOXLEFT*4], eax
        add     r12d, sector_size
        dec     r13d
        jmp     .sec
.done:  add     rsp, 24
        pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbp
        pop     rbx
        ret

; p1_AddToBox: eax = vertex ptr; box at [rsp+8] of the caller frame
; (M_AddToBox with its "else if" kept).
p1_AddToBox:
        mov     ecx, [rax+vertex.x]
        mov     edx, [rax+vertex.y]
        cmp     ecx, [rsp+8+BOXLEFT*4]
        jge     .x2
        mov     [rsp+8+BOXLEFT*4], ecx
        jmp     .y
.x2:    cmp     ecx, [rsp+8+BOXRIGHT*4]
        jle     .y
        mov     [rsp+8+BOXRIGHT*4], ecx
.y:     cmp     edx, [rsp+8+BOXBOTTOM*4]
        jge     .y2
        mov     [rsp+8+BOXBOTTOM*4], edx
        ret
.y2:    cmp     edx, [rsp+8+BOXTOP*4]
        jle     .r
        mov     [rsp+8+BOXTOP*4], edx
.r:     ret

; p1_LoadReject(lump): copy into a full-size table, padded (13.2 #22)
p1_LoadReject:
        push    rbx
        push    r12
        push    r13
        push    r14
        sub     rsp, 8
        mov     ebx, edi
        mov     eax, [numsectors]
        imul    eax, eax
        add     eax, 7
        shr     eax, 3
        mov     r12d, eax               ; full size
        lea     edi, [rax+32]
        call    p1_Alloc
        mov     r13, rax
        mov     [rejectmatrix], eax
        mov     edi, ebx
        call    W_LumpLength
        mov     r14d, eax               ; lump length
        mov     edi, ebx
        call    W_CacheLumpNum
        mov     rsi, rax
        mov     rdi, r13
        mov     ecx, r14d
        cmp     ecx, r12d
        jbe     .c
        mov     ecx, r12d
.c:     rep movsb
        cmp     r14d, r12d
        jae     .ret
        mov     eax, [p1_totallines]
        shl     eax, 2
        add     eax, 24
        mov     [r13+r14], eax
        mov     dword [r13+r14+4], 0
        mov     dword [r13+r14+8], 50
        mov     dword [r13+r14+12], 0x1D4A11
.ret:   add     rsp, 8
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; P_LoadThings(lump)
P_LoadThings:
        push    rbx
        push    r12
        push    r13
        sub     rsp, 32
        mov     esi, 10
        call    p1_LumpInfo
        mov     rbx, rax
        mov     r13d, ecx
.l:     test    r13d, r13d
        jz      .done
        movsx   eax, word [rbx]
        mov     [rsp+mapthing.x], eax
        movsx   eax, word [rbx+2]
        mov     [rsp+mapthing.y], eax
        movsx   eax, word [rbx+4]
        mov     [rsp+mapthing.angle], eax
        movsx   eax, word [rbx+6]
        mov     [rsp+mapthing.type], eax
        movsx   ecx, word [rbx+8]
        mov     [rsp+mapthing.options], ecx
        cmp     dword [gamemode], commercial
        je      .spawn
        cmp     eax, 64
        je      .done
        cmp     eax, 65
        je      .done
        cmp     eax, 66
        je      .done
        cmp     eax, 67
        je      .done
        cmp     eax, 68
        je      .done
        cmp     eax, 69
        je      .done
        cmp     eax, 71
        je      .done
        cmp     eax, 84
        je      .done
        cmp     eax, 88
        je      .done
        cmp     eax, 89
        je      .done
.spawn: mov     rdi, rsp
        call    P_SpawnMapThing
        add     rbx, 10
        dec     r13d
        jmp     .l
.done:  add     rsp, 32
        pop     r13
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; P_SetupLevel(episode, map, playermask, skill)
P_SetupLevel:
        push    rbx
        push    r12
        push    r13
        sub     rsp, 16
        mov     r12d, edi
        mov     r13d, esi
        xor     eax, eax
        mov     [totalkills], eax
        mov     [totalitems], eax
        mov     [totalsecret], eax
        mov     [wminfo+wbstart.maxfrags], eax
        mov     dword [wminfo+wbstart.partime], 180
        xor     ecx, ecx
.pl:    imul    edx, ecx, player_size
        mov     [players+rdx+player.killcount], eax
        mov     [players+rdx+player.secretcount], eax
        mov     [players+rdx+player.itemcount], eax
        inc     ecx
        cmp     ecx, MAXPLAYERS
        jl      .pl
        mov     eax, [consoleplayer]
        imul    eax, eax, player_size
        mov     dword [players+rax+player.viewz], 1
        call    S_Start
        call    Z_FreeLevel
        call    P_InitThinkers
        ; map name
        mov     qword [rsp], 0
        cmp     dword [gamemode], commercial
        jne     .e
        mov     dword [rsp], 'MAP'
        mov     eax, r13d
        xor     edx, edx
        mov     ecx, 10
        div     ecx
        add     al, '0'
        add     dl, '0'
        mov     [rsp+3], al
        mov     [rsp+4], dl
        jmp     .find
.e:     mov     byte [rsp], 'E'
        mov     eax, r12d
        add     al, '0'
        mov     [rsp+1], al
        mov     byte [rsp+2], 'M'
        mov     eax, r13d
        add     al, '0'
        mov     [rsp+3], al
.find:  mov     rdi, rsp
        call    W_GetNumForName
        mov     ebx, eax
        mov     dword [leveltime], 0
        lea     edi, [rbx+P1_ML_BLOCKMAP]
        call    P_LoadBlockMap
        lea     edi, [rbx+P1_ML_VERTEXES]
        call    P_LoadVertexes
        lea     edi, [rbx+P1_ML_SECTORS]
        call    P_LoadSectors
        lea     edi, [rbx+P1_ML_SIDEDEFS]
        call    P_LoadSideDefs
        lea     edi, [rbx+P1_ML_LINEDEFS]
        call    P_LoadLineDefs
        lea     edi, [rbx+P1_ML_SSECTORS]
        call    P_LoadSubsectors
        lea     edi, [rbx+P1_ML_NODES]
        call    P_LoadNodes
        lea     edi, [rbx+P1_ML_SEGS]
        call    P_LoadSegs
        call    P_GroupLines
        lea     edi, [rbx+P1_ML_REJECT]
        call    p1_LoadReject
        mov     dword [bodyqueslot], 0
        mov     dword [deathmatch_p], deathmatchstarts
        lea     edi, [rbx+P1_ML_THINGS]
        call    P_LoadThings
        cmp     dword [deathmatch], 0
        je      .nodm
        xor     ebx, ebx
.dm:    cmp     dword [playeringame+rbx*4], 0
        je      .dmn
        imul    eax, ebx, player_size
        mov     dword [players+rax+player.mo], 0
        mov     edi, ebx
        call    G_DeathMatchSpawnPlayer
.dmn:   inc     ebx
        cmp     ebx, MAXPLAYERS
        jl      .dm
.nodm:  mov     dword [iquehead], 0
        mov     dword [iquetail], 0
        call    P_SpawnSpecials
        cmp     dword [precache], 0
        je      .ret
        call    R_PrecacheLevel
.ret:   add     rsp, 16
        pop     r13
        pop     r12
        pop     rbx
        ret

; P_Init()
P_Init:
        call    P_InitSwitchList
        call    P_InitPicAnims
        lea     rdi, [sprnames]
        jmp     R_InitSprites
