; ===========================================================================
; p_setup.asm - level loading (p_setup.c). spec 03 §2, §3; 04 §5.1
; ===========================================================================
section .text

%define ML_THINGS   1
%define ML_LINEDEFS 2
%define ML_SIDEDEFS 3
%define ML_VERTEXES 4
%define ML_SEGS     5
%define ML_SSECTORS 6
%define ML_NODES    7
%define ML_SECTORS  8
%define ML_REJECT   9
%define ML_BLOCKMAP 10

; ps_alloc(count, size) -> zeroed PU_LEVEL block
ps_alloc:
    mov eax, [esp+4]
    imul eax, [esp+8]
    add eax, 4
    ccall Z_Malloc, eax, PU_LEVEL, 0
    ret

; ps_lump(index) -> eax = data pointer, edx = length
ps_lump:
    push ebx
    mov ebx, [ps_lumpnum]
    add ebx, [esp+8]
    ccall W_LumpLength, ebx
    push eax
    ccall W_CacheLumpNum, ebx, PU_STATIC
    pop edx
    pop ebx
    ret

; ps_name8(src) -> eax = pointer to a zero terminated copy of 8 chars
ps_name8:
    mov edx, [esp+4]
    mov eax, [edx]
    mov [ps_namebuf], eax
    mov eax, [edx+4]
    mov [ps_namebuf+4], eax
    mov byte [ps_namebuf+8], 0
    mov eax, ps_namebuf
    ret

; ---------------------------------------------------------------------------
P_LoadVertexes:
    PROLOGUE
    push ML_VERTEXES
    call ps_lump
    add esp, 4
    mov esi, eax
    shr edx, 2
    mov [numvertexes], edx
    ccall ps_alloc, edx, vertex_t_size
    mov [vertexes], eax
    mov edi, eax
    mov ecx, [numvertexes]
.l: test ecx, ecx
    jz .d
    movsx eax, word [esi]
    shl eax, FRACBITS
    mov [edi + vertex_t.x], eax
    movsx eax, word [esi+2]
    shl eax, FRACBITS
    mov [edi + vertex_t.y], eax
    add esi, 4
    add edi, vertex_t_size
    dec ecx
    jmp .l
.d: EPILOGUE

P_LoadSectors:
    PROLOGUE 4
    push ML_SECTORS
    call ps_lump
    add esp, 4
    mov esi, eax
    mov eax, edx
    xor edx, edx
    mov ecx, 26
    div ecx
    mov [numsectors], eax
    ccall ps_alloc, eax, sector_t_size
    mov [sectors], eax
    mov edi, eax
    mov eax, [numsectors]
    mov [ebp-4], eax
.l: cmp dword [ebp-4], 0
    je .d
    movsx eax, word [esi]
    shl eax, FRACBITS
    mov [edi + sector_t.floorheight], eax
    movsx eax, word [esi+2]
    shl eax, FRACBITS
    mov [edi + sector_t.ceilingheight], eax
    lea eax, [esi+4]
    ccall ps_name8, eax
    ccall R_FlatNumForName, eax
    mov [edi + sector_t.floorpic], eax
    lea eax, [esi+12]
    ccall ps_name8, eax
    ccall R_FlatNumForName, eax
    mov [edi + sector_t.ceilingpic], eax
    movsx eax, word [esi+20]
    mov [edi + sector_t.lightlevel], eax
    movsx eax, word [esi+22]
    mov [edi + sector_t.special], eax
    movsx eax, word [esi+24]
    mov [edi + sector_t.tag], eax
    add esi, 26
    add edi, sector_t_size
    dec dword [ebp-4]
    jmp .l
.d: EPILOGUE

P_LoadSideDefs:
    PROLOGUE 4
    push ML_SIDEDEFS
    call ps_lump
    add esp, 4
    mov esi, eax
    mov eax, edx
    xor edx, edx
    mov ecx, 30
    div ecx
    mov [numsides], eax
    mov [ebp-4], eax
    ccall ps_alloc, eax, side_t_size
    mov [sides], eax
    mov edi, eax
.l: cmp dword [ebp-4], 0
    je .d
    movsx eax, word [esi]
    shl eax, FRACBITS
    mov [edi + side_t.textureoffset], eax
    movsx eax, word [esi+2]
    shl eax, FRACBITS
    mov [edi + side_t.rowoffset], eax
    lea eax, [esi+4]
    ccall ps_name8, eax
    ccall R_TextureNumForName, eax
    mov [edi + side_t.toptexture], eax
    lea eax, [esi+12]
    ccall ps_name8, eax
    ccall R_TextureNumForName, eax
    mov [edi + side_t.bottomtexture], eax
    lea eax, [esi+20]
    ccall ps_name8, eax
    ccall R_TextureNumForName, eax
    mov [edi + side_t.midtexture], eax
    movzx eax, word [esi+28]
    imul eax, sector_t_size
    add eax, [sectors]
    mov [edi + side_t.sector], eax
    add esi, 30
    add edi, side_t_size
    dec dword [ebp-4]
    jmp .l
.d: EPILOGUE

P_LoadLineDefs:
    PROLOGUE 4
    push ML_LINEDEFS
    call ps_lump
    add esp, 4
    mov esi, eax
    mov eax, edx
    xor edx, edx
    mov ecx, 14
    div ecx
    mov [numlines], eax
    mov [ebp-4], eax
    ccall ps_alloc, eax, line_t_size
    mov [lines], eax
    mov edi, eax
.l: cmp dword [ebp-4], 0
    je .d
    movsx eax, word [esi+4]
    mov [edi + line_t.flags], eax
    movsx eax, word [esi+6]
    mov [edi + line_t.special], eax
    movsx eax, word [esi+8]
    mov [edi + line_t.tag], eax
    movzx eax, word [esi]
    shl eax, 3
    add eax, [vertexes]
    mov [edi + line_t.v1], eax
    movzx ebx, word [esi+2]
    shl ebx, 3
    add ebx, [vertexes]
    mov [edi + line_t.v2], ebx
    ; lengths
    mov ecx, [ebx + vertex_t.x]
    sub ecx, [eax + vertex_t.x]
    mov [edi + line_t.dx], ecx
    mov edx, [ebx + vertex_t.y]
    sub edx, [eax + vertex_t.y]
    mov [edi + line_t.dy], edx
    ; slope type
    test ecx, ecx
    jnz .s1
    mov dword [edi + line_t.slopetype], ST_VERTICAL
    jmp .s9
.s1:
    test edx, edx
    jnz .s2
    mov dword [edi + line_t.slopetype], ST_HORIZONTAL
    jmp .s9
.s2:
    push eax
    ccall FixedDiv, edx, ecx
    test eax, eax
    pop eax
    jle .s3
    mov dword [edi + line_t.slopetype], ST_POSITIVE
    jmp .s9
.s3:
    mov dword [edi + line_t.slopetype], ST_NEGATIVE
.s9:
    ; bbox
    mov ecx, [eax + vertex_t.x]
    mov edx, [ebx + vertex_t.x]
    cmp ecx, edx
    jl .bx
    xchg ecx, edx
.bx:
    mov [edi + line_t.bbox + BOXLEFT*4], ecx
    mov [edi + line_t.bbox + BOXRIGHT*4], edx
    mov ecx, [eax + vertex_t.y]
    mov edx, [ebx + vertex_t.y]
    cmp ecx, edx
    jl .by
    xchg ecx, edx
.by:
    mov [edi + line_t.bbox + BOXBOTTOM*4], ecx
    mov [edi + line_t.bbox + BOXTOP*4], edx
    ; sides and sectors
    movsx eax, word [esi+10]
    mov [edi + line_t.sidenum], eax
    cmp eax, -1
    jne .f1
    mov eax, [numlines]
    sub eax, [ebp-4]
    push eax
    push ps_s_nofront
    call I_Error
.f1:
    imul eax, side_t_size
    add eax, [sides]
    mov eax, [eax + side_t.sector]
    mov [edi + line_t.frontsector], eax
    movsx eax, word [esi+12]
    mov [edi + line_t.sidenum + 4], eax
    xor ecx, ecx
    cmp eax, -1
    je .b1
    imul eax, side_t_size
    add eax, [sides]
    mov ecx, [eax + side_t.sector]
.b1:
    mov [edi + line_t.backsector], ecx
    add esi, 14
    add edi, line_t_size
    dec dword [ebp-4]
    jmp .l
.d: EPILOGUE

P_LoadSubsectors:
    PROLOGUE
    push ML_SSECTORS
    call ps_lump
    add esp, 4
    mov esi, eax
    shr edx, 2
    mov [numsubsectors], edx
    mov ebx, edx
    ccall ps_alloc, edx, subsector_t_size
    mov [subsectors], eax
    mov edi, eax
.l: test ebx, ebx
    jz .d
    movzx eax, word [esi]
    mov [edi + subsector_t.numlines], eax
    movzx eax, word [esi+2]
    mov [edi + subsector_t.firstline], eax
    add esi, 4
    add edi, subsector_t_size
    dec ebx
    jmp .l
.d: EPILOGUE

P_LoadNodes:
    PROLOGUE
    push ML_NODES
    call ps_lump
    add esp, 4
    mov esi, eax
    mov eax, edx
    xor edx, edx
    mov ecx, 28
    div ecx
    mov [numnodes], eax
    mov ebx, eax
    ccall ps_alloc, eax, node_t_size
    mov [nodes], eax
    mov edi, eax
.l: test ebx, ebx
    jz .d
    xor ecx, ecx
.f: movsx eax, word [esi + ecx*2]       ; x, y, dx, dy, bbox[2][4]
    shl eax, FRACBITS
    mov [edi + ecx*4], eax
    inc ecx
    cmp ecx, 12
    jb .f
    movzx eax, word [esi+24]
    mov [edi + node_t.children], eax
    movzx eax, word [esi+26]
    mov [edi + node_t.children + 4], eax
    add esi, 28
    add edi, node_t_size
    dec ebx
    jmp .l
.d: EPILOGUE

P_LoadSegs:
    PROLOGUE 4
    push ML_SEGS
    call ps_lump
    add esp, 4
    mov esi, eax
    mov eax, edx
    xor edx, edx
    mov ecx, 12
    div ecx
    mov [numsegs], eax
    mov [ebp-4], eax
    ccall ps_alloc, eax, seg_t_size
    mov [segs], eax
    mov edi, eax
.l: cmp dword [ebp-4], 0
    je .d
    movzx eax, word [esi]
    shl eax, 3
    add eax, [vertexes]
    mov [edi + seg_t.v1], eax
    movzx eax, word [esi+2]
    shl eax, 3
    add eax, [vertexes]
    mov [edi + seg_t.v2], eax
    movzx eax, word [esi+4]
    shl eax, 16
    mov [edi + seg_t.angle], eax
    movsx eax, word [esi+10]
    shl eax, 16
    mov [edi + seg_t.offset], eax
    movzx ebx, word [esi+6]
    imul ebx, line_t_size
    add ebx, [lines]
    mov [edi + seg_t.linedef], ebx
    movsx ecx, word [esi+8]         ; side
    and ecx, 1
    mov eax, [ebx + line_t.sidenum + ecx*4]
    cmp eax, -1
    jne .sok
    mov eax, [numsegs]
    sub eax, [ebp-4]
    push eax
    push ps_s_noside
    call I_Error
.sok:
    imul eax, side_t_size
    add eax, [sides]
    mov [edi + seg_t.sidedef], eax
    mov eax, [eax + side_t.sector]
    mov [edi + seg_t.frontsector], eax
    xor edx, edx
    test dword [ebx + line_t.flags], ML_TWOSIDED
    jz .nb
    xor ecx, 1
    mov eax, [ebx + line_t.sidenum + ecx*4]
    mov edx, ps_fakesector          ; 03 §2.5 made-up sector
    cmp eax, -1
    je .nb
    imul eax, side_t_size
    add eax, [sides]
    mov edx, [eax + side_t.sector]
.nb:
    mov [edi + seg_t.backsector], edx
    add esi, 12
    add edi, seg_t_size
    dec dword [ebp-4]
    jmp .l
.d: EPILOGUE

P_LoadBlockMap:
    push ML_BLOCKMAP
    call ps_lump
    add esp, 4
    mov [blockmaplump], eax
    lea ecx, [eax+8]
    mov [blockmap], ecx
    movsx ecx, word [eax]
    shl ecx, FRACBITS
    mov [bmaporgx], ecx
    movsx ecx, word [eax+2]
    shl ecx, FRACBITS
    mov [bmaporgy], ecx
    movsx ecx, word [eax+4]
    mov [bmapwidth], ecx
    movsx edx, word [eax+6]
    mov [bmapheight], edx
    mov ecx, [bmapwidth]
    imul ecx, [bmapheight]
    shl ecx, 2
    ccall Z_Malloc, ecx, PU_LEVEL, 0
    mov [blocklinks], eax
    ret

; P_GroupLines (03 §2.8)
P_GroupLines:
    PROLOGUE 24
    ; subsector sectors
    mov esi, [subsectors]
    mov ecx, [numsubsectors]
.ss:
    test ecx, ecx
    jz .ssd
    imul eax, [esi + subsector_t.firstline], seg_t_size
    add eax, [segs]
    mov eax, [eax + seg_t.sidedef]
    mov eax, [eax + side_t.sector]
    mov [esi + subsector_t.sector], eax
    add esi, subsector_t_size
    dec ecx
    jmp .ss
.ssd:
    ; count
    xor ebx, ebx                    ; total
    mov esi, [lines]
    mov ecx, [numlines]
.cnt:
    test ecx, ecx
    jz .cntd
    mov eax, [esi + line_t.frontsector]
    inc dword [eax + sector_t.linecount]
    inc ebx
    mov edx, [esi + line_t.backsector]
    test edx, edx
    jz .cn
    cmp edx, eax
    je .cn
    inc dword [edx + sector_t.linecount]
    inc ebx
.cn:
    add esi, line_t_size
    dec ecx
    jmp .cnt
.cntd:
    mov [totallines], ebx
    ccall ps_alloc, ebx, 4
    mov edi, eax                    ; linebuffer
    mov ebx, [sectors]
    mov eax, [numsectors]
    mov [ebp-20], eax
.sec:
    cmp dword [ebp-20], 0
    je .secd
    lea eax, [ebp-16]
    ccall M_ClearBox, eax
    mov [ebx + sector_t.lines], edi
    mov esi, [lines]
    mov ecx, [numlines]
    mov [ebp-24], ecx
.ln:
    cmp dword [ebp-24], 0
    je .lnd
    cmp [esi + line_t.frontsector], ebx
    je .add
    cmp [esi + line_t.backsector], ebx
    jne .nl
.add:
    mov [edi], esi
    add edi, 4
    lea edx, [ebp-16]
    mov eax, [esi + line_t.v1]
    ccall M_AddToBox, edx, dword [eax + vertex_t.x], dword [eax + vertex_t.y]
    lea edx, [ebp-16]
    mov eax, [esi + line_t.v2]
    ccall M_AddToBox, edx, dword [eax + vertex_t.x], dword [eax + vertex_t.y]
.nl:
    add esi, line_t_size
    dec dword [ebp-24]
    jmp .ln
.lnd:
    mov eax, edi
    sub eax, [ebx + sector_t.lines]
    shr eax, 2
    cmp eax, [ebx + sector_t.linecount]
    je .okc
    push ps_s_miscount
    call I_Error
.okc:
    ; box at [ebp-16]: TOP -16, BOTTOM -12, LEFT -8, RIGHT -4
    mov eax, [ebp-16 + BOXRIGHT*4]
    add eax, [ebp-16 + BOXLEFT*4]
    cdq
    sub eax, edx
    sar eax, 1
    mov [ebx + sector_t.soundorg + degenmobj_t.x], eax
    mov eax, [ebp-16 + BOXTOP*4]
    add eax, [ebp-16 + BOXBOTTOM*4]
    cdq
    sub eax, edx
    sar eax, 1
    mov [ebx + sector_t.soundorg + degenmobj_t.y], eax
    ; block box
    mov eax, [ebp-16 + BOXTOP*4]
    sub eax, [bmaporgy]
    add eax, MAXRADIUS
    sar eax, MAPBLOCKSHIFT
    cmp eax, [bmapheight]
    jl .k1
    mov eax, [bmapheight]
    dec eax
.k1:
    mov [ebx + sector_t.blockbox + BOXTOP*4], eax
    mov eax, [ebp-16 + BOXBOTTOM*4]
    sub eax, [bmaporgy]
    sub eax, MAXRADIUS
    sar eax, MAPBLOCKSHIFT
    jns .k2
    xor eax, eax
.k2:
    mov [ebx + sector_t.blockbox + BOXBOTTOM*4], eax
    mov eax, [ebp-16 + BOXRIGHT*4]
    sub eax, [bmaporgx]
    add eax, MAXRADIUS
    sar eax, MAPBLOCKSHIFT
    cmp eax, [bmapwidth]
    jl .k3
    mov eax, [bmapwidth]
    dec eax
.k3:
    mov [ebx + sector_t.blockbox + BOXRIGHT*4], eax
    mov eax, [ebp-16 + BOXLEFT*4]
    sub eax, [bmaporgx]
    sub eax, MAXRADIUS
    sar eax, MAPBLOCKSHIFT
    jns .k4
    xor eax, eax
.k4:
    mov [ebx + sector_t.blockbox + BOXLEFT*4], eax
    add ebx, sector_t_size
    dec dword [ebp-20]
    jmp .sec
.secd:
    EPILOGUE

; P_LoadReject - 03 §2.9, 13.2 #22 (padding of a short table)
P_LoadReject:
    PROLOGUE
    push ML_REJECT
    call ps_lump
    add esp, 4
    mov esi, eax
    mov ebx, edx                    ; length
    mov eax, [numsectors]
    imul eax, eax
    add eax, 7
    shr eax, 3                      ; needed bytes
    cmp ebx, eax
    jb .short
    mov [rejectmatrix], esi
    jmp .ret
.short:
    add eax, 16
    ccall Z_Malloc, eax, PU_LEVEL, 0
    mov edi, eax
    mov [rejectmatrix], eax
    ccall memcpy, edi, esi, ebx
    add edi, ebx
    mov eax, [totallines]
    shl eax, 2
    add eax, 24
    mov [edi], eax
    mov dword [edi+4], 0
    mov dword [edi+8], 50
    mov dword [edi+12], 0x1D4A11
.ret:
    EPILOGUE

; P_LoadThings (04 §5.1)
P_LoadThings:
    PROLOGUE
    push ML_THINGS
    call ps_lump
    add esp, 4
    mov esi, eax
    mov eax, edx
    xor edx, edx
    mov ecx, 10
    div ecx
    mov ebx, eax
.l: test ebx, ebx
    jz .d
    cmp dword [gamemode], commercial
    je .spawn
    movsx eax, word [esi + mapthing_t.type]
    mov edi, ps_d2things
.chk:
    movzx ecx, byte [edi]
    test ecx, ecx
    jz .spawn
    cmp eax, ecx
    je .d                           ; Doom II thing: stop placing
    inc edi
    jmp .chk
.spawn:
    movsx eax, word [esi + mapthing_t.type]
    cmp eax, 1
    jl .sp
    cmp eax, 4
    jg .sp
    lea ecx, [eax-1]
    bts dword [ps_startsseen], ecx
.sp:
    ccall P_SpawnMapThing, esi
    add esi, 10
    dec ebx
    jmp .l
.d: EPILOGUE

; P_SetupLevel(episode, map, playermask, skill) (03 §3)
FUNC P_SetupLevel
    PROLOGUE
    xor eax, eax
    mov [totalkills], eax
    mov [totalitems], eax
    mov [totalsecret], eax
    mov [wminfo + wbstartstruct_t.maxfrags], eax
    mov dword [wminfo + wbstartstruct_t.partime], 180
    mov ecx, players
    mov edx, MAXPLAYERS
.pl:
    mov [ecx + player_t.killcount], eax
    mov [ecx + player_t.secretcount], eax
    mov [ecx + player_t.itemcount], eax
    add ecx, player_t_size
    dec edx
    jnz .pl
    imul ecx, [consoleplayer], player_t_size
    mov dword [players + ecx + player_t.viewz], 1
    call S_Start
    call pt_cleardefer
    ccall Z_FreeTags, PU_LEVEL, PU_PURGELEVEL-1
    call P_InitThinkers
    ; map name
    cmp dword [gamemode], commercial
    jne .em
    ccall M_Sprintf, ps_mapname, ps_s_map, dword [ebp+12]
    jmp .nm
.em:
    ccall M_Sprintf, ps_mapname, ps_s_emap, dword [ebp+8], dword [ebp+12]
.nm:
    ccall W_GetNumForName, ps_mapname
    mov [ps_lumpnum], eax
    mov dword [leveltime], 0
    call P_LoadBlockMap
    call P_LoadVertexes
    call P_LoadSectors
    call P_LoadSideDefs
    call P_LoadLineDefs
    call P_LoadSubsectors
    call P_LoadNodes
    call P_LoadSegs
    call P_GroupLines
    call P_LoadReject
    mov dword [bodyqueslot], 0
    mov dword [deathmatch_p], deathmatchstarts
    mov dword [ps_startsseen], 0
    call P_LoadThings
    cmp dword [deathmatch], 0
    je .nodm
    xor ebx, ebx
.dm:
    cmp dword [playeringame + ebx*4], 0
    je .ndm
    imul eax, ebx, player_t_size
    mov dword [players + eax + player_t.mo], 0
    ccall G_DeathMatchSpawnPlayer, ebx
.ndm:
    inc ebx
    cmp ebx, MAXPLAYERS
    jb .dm
    jmp .starts
.nodm:
    ; 04 §5.1: a player in the game without a start is a fatal error
    xor ebx, ebx
.ck:
    cmp dword [playeringame + ebx*4], 0
    je .nck
    bt dword [ps_startsseen], ebx
    jc .nck
    lea eax, [ebx+1]
    push eax
    push ps_s_nostart
    call I_Error
.nck:
    inc ebx
    cmp ebx, MAXPLAYERS
    jb .ck
.starts:
    mov dword [iquehead], 0
    mov dword [iquetail], 0
    call P_SpawnSpecials
    EPILOGUE

; P_Init() - p_setup.c
FUNC P_Init
    call P_InitSwitchList
    call P_InitPicAnims
    ccall R_InitSprites, sprnames
    ret

section .data
ps_s_map:      db "MAP%02d", 0
ps_s_emap:     db "E%dM%d", 0
ps_s_nofront:  db "P_LoadLineDefs: line %d has no front side", 0
ps_s_noside:   db "P_LoadSegs: seg %d has no side", 0
ps_s_miscount: db "P_GroupLines: miscounted", 0
ps_s_nostart:  db "P_SetupLevel: missing player %d start", 0
; Doom II things that end the placing in other games (04 §5.1)
ps_d2things:   db 64, 65, 66, 67, 68, 69, 71, 84, 88, 89, 0
align 4
ps_fakesector:
    dd 1675863                      ; floorheight
    dd 7341812                      ; ceilingheight
    times (sector_t_size/4 - 2) dd 0

section .bss
alignb 4
GLOBAL_DATA numvertexes
    resd 1
GLOBAL_DATA vertexes
    resd 1
GLOBAL_DATA numsegs
    resd 1
GLOBAL_DATA segs
    resd 1
GLOBAL_DATA numsectors
    resd 1
GLOBAL_DATA sectors
    resd 1
GLOBAL_DATA numsubsectors
    resd 1
GLOBAL_DATA subsectors
    resd 1
GLOBAL_DATA numnodes
    resd 1
GLOBAL_DATA nodes
    resd 1
GLOBAL_DATA numlines
    resd 1
GLOBAL_DATA lines
    resd 1
GLOBAL_DATA numsides
    resd 1
GLOBAL_DATA sides
    resd 1
GLOBAL_DATA blockmaplump
    resd 1
GLOBAL_DATA blockmap
    resd 1
GLOBAL_DATA bmapwidth
    resd 1
GLOBAL_DATA bmapheight
    resd 1
GLOBAL_DATA bmaporgx
    resd 1
GLOBAL_DATA bmaporgy
    resd 1
GLOBAL_DATA blocklinks
    resd 1
GLOBAL_DATA rejectmatrix
    resd 1
GLOBAL_DATA totallines
    resd 1
GLOBAL_DATA deathmatchstarts
    resb 10*mapthing_t_size
alignb 4
GLOBAL_DATA deathmatch_p
    resd 1
GLOBAL_DATA playerstarts
    resb MAXPLAYERS*mapthing_t_size
alignb 4
ps_lumpnum: resd 1
ps_startsseen: resd 1
ps_namebuf: resb 12
ps_mapname: resb 16

section .text
