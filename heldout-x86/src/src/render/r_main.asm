; ===========================================================================
; r_main.asm - renderer setup, view size, geometry helpers, frame setup
; (spec 09 §2, §3, §4, §5.2, §5.6)
; ===========================================================================
section .text

; ---------------------------------------------------------------------------
; R_PointOnSide(x, y, node) - 0 front, 1 back (09 §5.6 / chapter 05)
FUNC R_PointOnSide
    push ebx
    push esi
    push edi
    mov ecx, [esp+24]           ; node
    mov eax, [esp+16]           ; x
    mov edx, [esp+20]           ; y
    mov ebx, [ecx+8]            ; node dx
    mov esi, [ecx+12]           ; node dy
    test ebx, ebx
    jnz .dxnz
    cmp eax, [ecx]
    jg .a1
    xor eax, eax
    test esi, esi
    setg al
    jmp .ret
.a1:
    xor eax, eax
    test esi, esi
    setl al
    jmp .ret
.dxnz:
    test esi, esi
    jnz .gen
    cmp edx, [ecx+4]
    jg .b1
    xor eax, eax
    test ebx, ebx
    setl al
    jmp .ret
.b1:
    xor eax, eax
    test ebx, ebx
    setg al
    jmp .ret
.gen:
    sub eax, [ecx]              ; dx
    sub edx, [ecx+4]            ; dy
    mov edi, esi
    xor edi, ebx
    xor edi, eax
    xor edi, edx
    jns .mul
    xor esi, eax                ; (node->dy ^ dx) sign
    shr esi, 31
    mov eax, esi
    jmp .ret
.mul:
    mov edi, edx                ; dy
    sar esi, 16
    imul esi                    ; dx * (ndy>>16)
    shrd eax, edx, 16
    mov ecx, eax                ; left
    mov eax, ebx
    sar eax, 16
    imul edi                    ; (ndx>>16) * dy
    shrd eax, edx, 16           ; right
    cmp eax, ecx
    mov eax, 0
    setge al                    ; right < left -> 0
.ret:
    pop edi
    pop esi
    pop ebx
    ret

; R_PointOnSegSide(x, y, seg)
FUNC R_PointOnSegSide
    mov ecx, [esp+12]
    mov edx, [ecx+seg_t.v1]
    mov ecx, [ecx+seg_t.v2]
    mov eax, [edx]
    mov [rm_tmpnode], eax
    mov eax, [edx+4]
    mov [rm_tmpnode+4], eax
    mov eax, [ecx]
    sub eax, [edx]
    mov [rm_tmpnode+8], eax
    mov eax, [ecx+4]
    sub eax, [edx+4]
    mov [rm_tmpnode+12], eax
    push rm_tmpnode
    push dword [esp+12]
    push dword [esp+12]
    call R_PointOnSide
    add esp, 12
    ret

; R_PointToAngle(x, y) - angle from the eye
FUNC R_PointToAngle
    mov eax, [esp+4]
    sub eax, [viewx]
    mov edx, [esp+8]
    sub edx, [viewy]
    jmp PointToAngle_xy

; R_PointToDist(x, y) - chapter 02 §7
FUNC R_PointToDist
    push ebx
    mov eax, [esp+8]
    sub eax, [viewx]
    cdq
    xor eax, edx
    sub eax, edx
    mov ecx, [esp+12]
    sub ecx, [viewy]
    mov edx, ecx
    sar edx, 31
    xor ecx, edx
    sub ecx, edx
    mov edx, eax
    or edx, ecx
    jz .zero
    cmp ecx, eax
    jle .ns
    xchg eax, ecx
.ns:
    mov ebx, eax                ; larger
    ccall FixedDiv, ecx, eax
    sar eax, DBITS
    cmp eax, 2048
    jbe .ok
    mov eax, 2048
.ok:
    mov eax, [tantoangle+eax*4]
    add eax, ANG90
    shr eax, ANGLETOFINESHIFT
    mov ecx, [finesine+eax*4]
    ccall FixedDiv, ebx, ecx
.zero:
    pop ebx
    ret

; R_ScaleFromGlobalAngle(visangle) - 09 §5.2
FUNC R_ScaleFromGlobalAngle
    push ebx
    mov eax, [esp+8]
    mov ecx, eax
    sub eax, [viewangle]
    add eax, ANG90
    shr eax, ANGLETOFINESHIFT
    mov ebx, [finesine+eax*4]       ; sinea
    sub ecx, [rw_normalangle]
    add ecx, ANG90
    shr ecx, ANGLETOFINESHIFT
    mov eax, [finesine+ecx*4]       ; sineb
    imul dword [projection]
    shrd eax, edx, 16
    mov cl, [detailshift]
    shl eax, cl
    mov ecx, eax                    ; num
    mov eax, [rw_distance]
    imul ebx
    shrd eax, edx, 16               ; den
    mov edx, ecx
    sar edx, 16
    cmp eax, edx
    jle .max
    ccall FixedDiv, ecx, eax
    cmp eax, 64*FRACUNIT
    jg .max
    cmp eax, 256
    jge .r
    mov eax, 256
    jmp .r
.max:
    mov eax, 64*FRACUNIT
.r:
    pop ebx
    ret

; ---------------------------------------------------------------------------
; R_InitTextureMapping - 09 §3.1
FUNC R_InitTextureMapping
    PROLOGUE 8
    ccall FixedDiv, dword [centerxfrac], dword [finetangent+3072*4]
    mov [ebp-4], eax                ; focallength
    xor ebx, ebx
.l1:
    mov eax, [finetangent+ebx*4]
    cmp eax, 2*FRACUNIT
    jle .n1
    mov eax, -1
    jmp .s1
.n1:
    cmp eax, -2*FRACUNIT
    jge .n2
    mov eax, [viewwidth]
    inc eax
    jmp .s1
.n2:
    imul dword [ebp-4]
    shrd eax, edx, 16
    mov ecx, [centerxfrac]
    sub ecx, eax
    add ecx, FRACUNIT-1
    sar ecx, 16
    mov eax, ecx
    cmp eax, -1
    jge .n3
    mov eax, -1
    jmp .s1
.n3:
    mov ecx, [viewwidth]
    inc ecx
    cmp eax, ecx
    jle .s1
    mov eax, ecx
.s1:
    mov [viewangletox+ebx*4], eax
    inc ebx
    cmp ebx, FINEANGLES/2
    jl .l1
    ; xtoviewangle
    xor esi, esi                    ; x
.l2:
    xor ebx, ebx
.w:
    cmp [viewangletox+ebx*4], esi
    jle .wd
    inc ebx
    jmp .w
.wd:
    mov eax, ebx
    shl eax, ANGLETOFINESHIFT
    sub eax, ANG90
    mov [xtoviewangle+esi*4], eax
    inc esi
    cmp esi, [viewwidth]
    jle .l2
    ; fix -1 / viewwidth+1
    xor ebx, ebx
    mov ecx, [viewwidth]
    inc ecx
.l3:
    mov eax, [viewangletox+ebx*4]
    cmp eax, -1
    jne .f1
    mov dword [viewangletox+ebx*4], 0
    jmp .f2
.f1:
    cmp eax, ecx
    jne .f2
    lea eax, [ecx-1]
    mov [viewangletox+ebx*4], eax
.f2:
    inc ebx
    cmp ebx, FINEANGLES/2
    jl .l3
    mov eax, [xtoviewangle]
    mov [clipangle], eax
    EPILOGUE

; R_InitLightTables - zlight (09 §4)
FUNC R_InitLightTables
    PROLOGUE 8
    xor esi, esi                    ; i
.li:
    mov eax, LIGHTLEVELS-1
    sub eax, esi
    shl eax, 2                      ; startmap
    mov [ebp-4], eax
    xor ebx, ebx                    ; j
.lj:
    lea ecx, [ebx+1]
    shl ecx, LIGHTZSHIFT
    ccall FixedDiv, (SCREENWIDTH/2)*FRACUNIT, ecx
    sar eax, LIGHTSCALESHIFT
    cdq
    sub eax, edx
    sar eax, 1                      ; /DISTMAP (scale is positive)
    mov ecx, [ebp-4]
    sub ecx, eax
    jns .c1
    xor ecx, ecx
.c1:
    cmp ecx, NUMCOLORMAPS-1
    jle .c2
    mov ecx, NUMCOLORMAPS-1
.c2:
    shl ecx, 8
    add ecx, [colormaps]
    mov eax, esi
    imul eax, MAXLIGHTZ
    add eax, ebx
    mov [zlight+eax*4], ecx
    inc ebx
    cmp ebx, MAXLIGHTZ
    jl .lj
    inc esi
    cmp esi, LIGHTLEVELS
    jl .li
    EPILOGUE

; R_SetViewSize(blocks, detail) - takes effect at the next picture
FUNC R_SetViewSize
    mov dword [setsizeneeded], 1
    mov eax, [esp+4]
    mov [setblocks], eax
    mov eax, [esp+8]
    mov [setdetail], eax
    ret

; R_ExecuteSetViewSize - 09 §2
FUNC R_ExecuteSetViewSize
    PROLOGUE 8
    mov dword [setsizeneeded], 0
    mov eax, [setblocks]
    cmp eax, 3                      ; guard (settings always give 3..11)
    jge .g1
    mov eax, 3
    mov [setblocks], eax
.g1:
    cmp eax, 11
    jl .small
    mov dword [scaledviewwidth], SCREENWIDTH
    mov dword [viewheight], SCREENHEIGHT
    jmp .sz
.small:
    mov ecx, eax
    shl ecx, 5
    mov [scaledviewwidth], ecx
    imul eax, 168
    cdq
    mov ecx, 10
    idiv ecx
    and eax, ~7
    mov [viewheight], eax
.sz:
    mov ecx, [setdetail]
    mov [detailshift], ecx
    mov eax, [scaledviewwidth]
    sar eax, cl
    mov [viewwidth], eax
    sar eax, 1
    mov [centerx], eax
    shl eax, 16
    mov [centerxfrac], eax
    mov [projection], eax
    mov eax, [viewheight]
    sar eax, 1
    mov [centery], eax
    shl eax, 16
    mov [centeryfrac], eax
    test ecx, ecx
    jnz .low
    mov dword [colfunc], R_DrawColumn
    mov dword [basecolfunc], R_DrawColumn
    mov dword [fuzzcolfunc], R_DrawFuzzColumn
    mov dword [transcolfunc], R_DrawTranslatedColumn
    mov dword [spanfunc], R_DrawSpan
    jmp .f
.low:
    mov dword [colfunc], R_DrawColumnLow
    mov dword [basecolfunc], R_DrawColumnLow
    mov dword [fuzzcolfunc], R_DrawFuzzColumnLow
    mov dword [transcolfunc], R_DrawTranslatedColumnLow
    mov dword [spanfunc], R_DrawSpanLow
.f:
    ccall R_InitBuffer, dword [scaledviewwidth], dword [viewheight]
    call R_InitTextureMapping
    ; psprite scales
    mov eax, [viewwidth]
    shl eax, 16
    cdq
    mov ecx, SCREENWIDTH
    idiv ecx
    mov [pspritescale], eax
    mov eax, SCREENWIDTH*FRACUNIT
    cdq
    idiv dword [viewwidth]
    mov [pspriteiscale], eax
    ; screenheightarray
    xor ecx, ecx
    mov ax, [viewheight]
.sh:
    mov [screenheightarray+ecx*2], ax
    inc ecx
    cmp ecx, [viewwidth]
    jl .sh
    ; yslope
    mov eax, [viewwidth]
    mov ecx, [detailshift]
    shl eax, cl
    sar eax, 1
    shl eax, 16
    mov [ebp-4], eax                ; (viewwidth<<detailshift)/2*FRACUNIT
    xor ebx, ebx
.ys:
    mov eax, [viewheight]
    sar eax, 1
    mov ecx, ebx
    sub ecx, eax
    shl ecx, 16
    add ecx, FRACUNIT/2
    mov eax, ecx
    sar eax, 31
    xor ecx, eax
    sub ecx, eax
    ccall FixedDiv, dword [ebp-4], ecx
    mov [yslope+ebx*4], eax
    inc ebx
    cmp ebx, [viewheight]
    jl .ys
    ; distscale
    xor ebx, ebx
.ds:
    mov eax, [xtoviewangle+ebx*4]
    shr eax, ANGLETOFINESHIFT
    mov ecx, [finesine+8192+eax*4]
    mov eax, ecx
    sar eax, 31
    xor ecx, eax
    sub ecx, eax
    ccall FixedDiv, FRACUNIT, ecx
    mov [distscale+ebx*4], eax
    inc ebx
    cmp ebx, [viewwidth]
    jl .ds
    ; scalelight
    mov eax, [viewwidth]
    mov ecx, [detailshift]
    shl eax, cl
    mov [ebp-8], eax                ; viewwidth<<detailshift
    xor esi, esi
.si:
    mov edi, LIGHTLEVELS-1
    sub edi, esi
    shl edi, 2                      ; startmap
    xor ebx, ebx
.sj:
    mov eax, ebx
    imul eax, SCREENWIDTH
    cdq
    idiv dword [ebp-8]
    sar eax, 1
    mov ecx, edi
    sub ecx, eax
    jns .k1
    xor ecx, ecx
.k1:
    cmp ecx, NUMCOLORMAPS-1
    jle .k2
    mov ecx, NUMCOLORMAPS-1
.k2:
    shl ecx, 8
    add ecx, [colormaps]
    mov eax, esi
    imul eax, MAXLIGHTSCALE
    add eax, ebx
    mov [scalelight+eax*4], ecx
    inc ebx
    cmp ebx, MAXLIGHTSCALE
    jl .sj
    inc esi
    cmp esi, LIGHTLEVELS
    jl .si
    EPILOGUE

; ---------------------------------------------------------------------------
; R_Init
FUNC R_Init
    call R_InitData
    ccall I_Print, rm_s_initdata
    ccall R_SetViewSize, dword [screenblocks], dword [detailLevel]
    call R_InitPlanes
    ccall I_Print, rm_s_planes
    call R_InitLightTables
    ccall I_Print, rm_s_light
    call R_InitSkyMap
    ccall I_Print, rm_s_sky
    call R_InitTranslationTables
    ccall I_Print, rm_s_trans
    mov dword [framecount], 0
    ret

; R_SetupFrame(player)
FUNC R_SetupFrame
    push ebx
    push esi
    mov esi, [esp+12]
    mov [viewplayer], esi
    mov ebx, [esi+player_t.mo]
    mov eax, [ebx+mobj_t.x]
    mov [viewx], eax
    mov eax, [ebx+mobj_t.y]
    mov [viewy], eax
    mov eax, [ebx+mobj_t.angle]
    add eax, [viewangleoffset]
    mov [viewangle], eax
    mov eax, [esi+player_t.extralight]
    mov [extralight], eax
    mov eax, [esi+player_t.viewz]
    mov [viewz], eax
    mov eax, [viewangle]
    shr eax, ANGLETOFINESHIFT
    mov ecx, [finesine+eax*4]
    mov [viewsin], ecx
    mov ecx, [finesine+8192+eax*4]
    mov [viewcos], ecx
    mov dword [sscount], 0
    mov eax, [esi+player_t.fixedcolormap]
    test eax, eax
    jz .nofix
    shl eax, 8
    add eax, [colormaps]
    mov [fixedcolormap], eax
    mov dword [walllights], scalelightfixed
    xor ecx, ecx
.fl:
    mov [scalelightfixed+ecx*4], eax
    inc ecx
    cmp ecx, MAXLIGHTSCALE
    jl .fl
    jmp .fc
.nofix:
    mov dword [fixedcolormap], 0
.fc:
    inc dword [framecount]
    inc dword [validcount]
    pop esi
    pop ebx
    ret

; R_RenderPlayerView(player) - 09 §13 steps 2-6
FUNC R_RenderPlayerView
    push dword [esp+4]
    call R_SetupFrame
    add esp, 4
    call R_ClearClipSegs
    call R_ClearDrawSegs
    call R_ClearPlanes
    call R_ClearSprites
    call NetUpdate
    mov eax, [numnodes]
    dec eax
    ccall R_RenderBSPNode, eax
    call NetUpdate
    call R_DrawPlanes
    call NetUpdate
    call R_DrawMasked
    call NetUpdate
    ret

; nothing to do: tables come from the data files
FUNC R_InitPointToAngle
    ret
FUNC R_InitTables
    ret

section .data
rm_s_initdata: db 10, "R_InitData", 10, "R_InitPointToAngle", 10, "R_InitTables", 0
rm_s_planes:   db 10, "R_InitPlanes", 0
rm_s_light:    db 10, "R_InitLightTables", 0
rm_s_sky:      db 10, "R_InitSkyMap", 0
rm_s_trans:    db 10, "R_InitTranslationsTables", 0
align 4
GLOBAL_DATA viewangleoffset
    dd 0
GLOBAL_DATA setblocks
    dd 9
GLOBAL_DATA setdetail
    dd 0

section .bss
alignb 4
rm_tmpnode: resd 4
GLOBAL_DATA viewx
    resd 1
GLOBAL_DATA viewy
    resd 1
GLOBAL_DATA viewz
    resd 1
GLOBAL_DATA viewangle
    resd 1
GLOBAL_DATA viewsin
    resd 1
GLOBAL_DATA viewcos
    resd 1
GLOBAL_DATA viewplayer
    resd 1
GLOBAL_DATA extralight
    resd 1
GLOBAL_DATA fixedcolormap
    resd 1
GLOBAL_DATA framecount
    resd 1
GLOBAL_DATA sscount
    resd 1
GLOBAL_DATA setsizeneeded
    resd 1
GLOBAL_DATA viewwidth
    resd 1
GLOBAL_DATA viewheight
    resd 1
GLOBAL_DATA scaledviewwidth
    resd 1
GLOBAL_DATA viewwindowx
    resd 1
GLOBAL_DATA viewwindowy
    resd 1
GLOBAL_DATA detailshift
    resd 1
GLOBAL_DATA centerx
    resd 1
GLOBAL_DATA centery
    resd 1
GLOBAL_DATA centerxfrac
    resd 1
GLOBAL_DATA centeryfrac
    resd 1
GLOBAL_DATA projection
    resd 1
GLOBAL_DATA clipangle
    resd 1
GLOBAL_DATA pspritescale
    resd 1
GLOBAL_DATA pspriteiscale
    resd 1
GLOBAL_DATA colfunc
    resd 1
GLOBAL_DATA basecolfunc
    resd 1
GLOBAL_DATA fuzzcolfunc
    resd 1
GLOBAL_DATA transcolfunc
    resd 1
GLOBAL_DATA spanfunc
    resd 1
GLOBAL_DATA walllights
    resd 1
GLOBAL_DATA viewangletox
    resd FINEANGLES/2
GLOBAL_DATA xtoviewangle
    resd SCREENWIDTH+1
GLOBAL_DATA yslope
    resd SCREENHEIGHT
GLOBAL_DATA distscale
    resd SCREENWIDTH
GLOBAL_DATA scalelight
    resd LIGHTLEVELS*MAXLIGHTSCALE
GLOBAL_DATA scalelightfixed
    resd MAXLIGHTSCALE
GLOBAL_DATA zlight
    resd LIGHTLEVELS*MAXLIGHTZ
GLOBAL_DATA screenheightarray
    resw SCREENWIDTH
GLOBAL_DATA negonearray
    resw SCREENWIDTH
section .text
