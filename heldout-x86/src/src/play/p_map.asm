; ===========================================================================
; p_map.asm - position checks, moves, sliding, aiming, shots, use, blasts,
;   moving sectors (p_map.c). spec 05 §3-§12, §14.1
; ===========================================================================
section .text

%define MAXSPECHIT_ALLOC 1024

; ---------------------------------------------------------------------------
; PIT_CheckLine(line_t*) (05 §3.3)
PIT_CheckLine:
    push ebx
    mov ebx, [esp+8]
    mov eax, [tmbbox + BOXRIGHT*4]
    cmp eax, [ebx + line_t.bbox + BOXLEFT*4]
    jle .true
    mov eax, [tmbbox + BOXLEFT*4]
    cmp eax, [ebx + line_t.bbox + BOXRIGHT*4]
    jge .true
    mov eax, [tmbbox + BOXTOP*4]
    cmp eax, [ebx + line_t.bbox + BOXBOTTOM*4]
    jle .true
    mov eax, [tmbbox + BOXBOTTOM*4]
    cmp eax, [ebx + line_t.bbox + BOXTOP*4]
    jge .true
    ccall P_BoxOnLineSide, tmbbox, ebx
    cmp eax, -1
    jne .true
    cmp dword [ebx + line_t.backsector], 0
    je .false
    mov ecx, [tmthing]
    test dword [ecx + mobj_t.flags], MF_MISSILE
    jnz .open
    test dword [ebx + line_t.flags], ML_BLOCKING
    jnz .false
    cmp dword [ecx + mobj_t.player], 0
    jne .open
    test dword [ebx + line_t.flags], ML_BLOCKMONSTERS
    jnz .false
.open:
    ccall P_LineOpening, ebx
    mov eax, [opentop]
    cmp eax, [tmceilingz]
    jge .o1
    mov [tmceilingz], eax
    mov [ceilingline], ebx
.o1:
    mov eax, [openbottom]
    cmp eax, [tmfloorz]
    jle .o2
    mov [tmfloorz], eax
.o2:
    mov eax, [lowfloor]
    cmp eax, [tmdropoffz]
    jge .o3
    mov [tmdropoffz], eax
.o3:
    cmp dword [ebx + line_t.special], 0
    je .true
    mov ecx, [numspechit]
    cmp ecx, MAXSPECHIT_ALLOC
    jae .nostore
    mov [spechit + ecx*4], ebx
.nostore:
    inc ecx
    mov [numspechit], ecx
    cmp ecx, 9
    jb .true
    cmp ecx, 14
    ja .true
    ; 05 §14.1: value of the 9th..14th touched line
    mov eax, ebx
    sub eax, [lines]
    xor edx, edx
    push ecx
    mov ecx, line_t_size
    div ecx
    pop ecx
    imul eax, 62
    add eax, 0x01C09C98
    cmp ecx, 13
    jb .bbox
    je .crush
    mov dword [nofit], 0
    jmp .true
.crush:
    mov [crushchange], eax
    jmp .true
.bbox:
    mov [tmbbox + ecx*4 - 9*4], eax
.true:
    mov eax, 1
    pop ebx
    ret
.false:
    xor eax, eax
    pop ebx
    ret

; PIT_CheckThing(mobj_t*) (05 §3.2)
PIT_CheckThing:
    push ebx
    push esi
    mov ebx, [esp+12]               ; thing
    mov esi, [tmthing]
    test dword [ebx + mobj_t.flags], MF_SOLID|MF_SPECIAL|MF_SHOOTABLE
    jz .true
    mov ecx, [ebx + mobj_t.radius]
    add ecx, [esi + mobj_t.radius]  ; blockdist
    mov eax, [ebx + mobj_t.x]
    sub eax, [tmx]
    cdq
    xor eax, edx
    sub eax, edx
    cmp eax, ecx
    jge .true
    mov eax, [ebx + mobj_t.y]
    sub eax, [tmy]
    cdq
    xor eax, edx
    sub eax, edx
    cmp eax, ecx
    jge .true
    cmp ebx, esi
    je .true
    mov eax, [esi + mobj_t.flags]
    test eax, MF_SKULLFLY
    jz .nskull
    ; charging lost soul
    call P_Random
    and eax, 7
    inc eax
    mov ecx, [esi + mobj_t.info]
    imul eax, [ecx + mobjinfo_t.damage]
    ccall P_DamageMobj, ebx, esi, esi, eax
    mov esi, [tmthing]              ; may have changed (05 §0.2)
    and dword [esi + mobj_t.flags], ~MF_SKULLFLY
    xor eax, eax
    mov [esi + mobj_t.momx], eax
    mov [esi + mobj_t.momy], eax
    mov [esi + mobj_t.momz], eax
    mov ecx, [esi + mobj_t.info]
    ccall P_SetMobjState, esi, dword [ecx + mobjinfo_t.spawnstate]
    jmp .false
.nskull:
    test eax, MF_MISSILE
    jz .nmissile
    mov eax, [ebx + mobj_t.z]
    add eax, [ebx + mobj_t.height]
    cmp [esi + mobj_t.z], eax
    jg .true
    mov eax, [esi + mobj_t.z]
    add eax, [esi + mobj_t.height]
    cmp eax, [ebx + mobj_t.z]
    jl .true
    mov ecx, [esi + mobj_t.target]
    test ecx, ecx
    jz .mdmg
    mov eax, [ecx + mobj_t.type]
    mov edx, [ebx + mobj_t.type]
    cmp eax, edx
    je .same
    cmp eax, MT_HELL_KNIGHT
    jne .m2
    cmp edx, MT_BARON
    je .same
.m2:
    cmp eax, MT_BARON
    jne .mdmg
    cmp edx, MT_HELL_KNIGHT
    jne .mdmg
.same:
    cmp ebx, ecx
    je .true
    cmp edx, MT_PLAYER
    jne .false
.mdmg:
    mov eax, [ebx + mobj_t.flags]
    test eax, MF_SHOOTABLE
    jnz .hit
    test eax, MF_SOLID
    jz .true
    jmp .false
.hit:
    call P_Random
    and eax, 7
    inc eax
    mov ecx, [esi + mobj_t.info]
    imul eax, [ecx + mobjinfo_t.damage]
    ccall P_DamageMobj, ebx, esi, dword [esi + mobj_t.target], eax
    jmp .false
.nmissile:
    mov eax, [ebx + mobj_t.flags]
    test eax, MF_SPECIAL
    jz .solid
    push eax                        ; solid flag before touching
    test dword [tmflags], MF_PICKUP
    jz .nopick
    ccall P_TouchSpecialThing, ebx, esi
.nopick:
    pop eax
.solid:
    test eax, MF_SOLID
    jnz .false
.true:
    mov eax, 1
    pop esi
    pop ebx
    ret
.false:
    xor eax, eax
    pop esi
    pop ebx
    ret

; pm_settm(thing, x, y): step 1 of the position check (05 §3.1)
pm_settm:
    push ebx
    mov ebx, [esp+8]
    mov [tmthing], ebx
    mov eax, [ebx + mobj_t.flags]
    mov [tmflags], eax
    mov eax, [esp+12]
    mov edx, [esp+16]
    mov [tmx], eax
    mov [tmy], edx
    mov ecx, [ebx + mobj_t.radius]
    lea ebx, [edx + ecx]
    mov [tmbbox + BOXTOP*4], ebx
    mov ebx, edx
    sub ebx, ecx
    mov [tmbbox + BOXBOTTOM*4], ebx
    lea ebx, [eax + ecx]
    mov [tmbbox + BOXRIGHT*4], ebx
    mov ebx, eax
    sub ebx, ecx
    mov [tmbbox + BOXLEFT*4], ebx
    ccall R_PointInSubsector, eax, edx
    mov dword [ceilingline], 0
    mov eax, [eax + subsector_t.sector]
    mov ecx, [eax + sector_t.floorheight]
    mov [tmfloorz], ecx
    mov [tmdropoffz], ecx
    mov ecx, [eax + sector_t.ceilingheight]
    mov [tmceilingz], ecx
    inc dword [validcount]
    mov dword [numspechit], 0
    pop ebx
    ret

; pm_blockrange: computes block range of tmbbox widened by eax into
; [pm_xl], [pm_xh], [pm_yl], [pm_yh]
pm_blockrange:
    mov ecx, [tmbbox + BOXLEFT*4]
    sub ecx, [bmaporgx]
    sub ecx, eax
    sar ecx, MAPBLOCKSHIFT
    mov [pm_xl], ecx
    mov ecx, [tmbbox + BOXRIGHT*4]
    sub ecx, [bmaporgx]
    add ecx, eax
    sar ecx, MAPBLOCKSHIFT
    mov [pm_xh], ecx
    mov ecx, [tmbbox + BOXBOTTOM*4]
    sub ecx, [bmaporgy]
    sub ecx, eax
    sar ecx, MAPBLOCKSHIFT
    mov [pm_yl], ecx
    mov ecx, [tmbbox + BOXTOP*4]
    sub ecx, [bmaporgy]
    add ecx, eax
    sar ecx, MAPBLOCKSHIFT
    mov [pm_yh], ecx
    ret

; pm_iterate(func, isthings): columns low..high, rows low..high within.
; bounds copied to locals first. returns eax = 0 if func stopped.
pm_iterate:
    PROLOGUE 16
    mov eax, [pm_xl]
    mov [ebp-4], eax
    mov eax, [pm_xh]
    mov [ebp-8], eax
    mov eax, [pm_yl]
    mov [ebp-12], eax
    mov eax, [pm_yh]
    mov [ebp-16], eax
    mov esi, [ebp-4]
.bx:
    cmp esi, [ebp-8]
    jg .true
    mov edi, [ebp-12]
.by:
    cmp edi, [ebp-16]
    jg .nbx
    cmp dword [ebp+12], 0
    je .lines
    ccall P_BlockThingsIterator, esi, edi, dword [ebp+8]
    jmp .chk
.lines:
    ccall P_BlockLinesIterator, esi, edi, dword [ebp+8]
.chk:
    test eax, eax
    jz .out
    inc edi
    jmp .by
.nbx:
    inc esi
    jmp .bx
.true:
    mov eax, 1
.out:
    EPILOGUE

; P_CheckPosition(thing, x, y) -> bool (05 §3)
FUNC P_CheckPosition
    ccall pm_settm, dword [esp+12], dword [esp+12], dword [esp+12]
    test dword [tmflags], MF_NOCLIP
    jnz .true
    mov eax, MAXRADIUS
    call pm_blockrange
    ccall pm_iterate, PIT_CheckThing, 1
    test eax, eax
    jz .r
    xor eax, eax
    call pm_blockrange
    ccall pm_iterate, PIT_CheckLine, 0
    ret
.true:
    mov eax, 1
.r: ret

; P_TryMove(thing, x, y) -> bool (05 §4)
FUNC P_TryMove
    PROLOGUE 8
    mov ebx, [ebp+8]
    mov dword [floatok], 0
    ccall P_CheckPosition, ebx, dword [ebp+12], dword [ebp+16]
    test eax, eax
    jz .ret
    mov ecx, [ebx + mobj_t.flags]
    test ecx, MF_NOCLIP
    jnz .move
    mov eax, [tmceilingz]
    sub eax, [tmfloorz]
    cmp eax, [ebx + mobj_t.height]
    jl .fail
    mov dword [floatok], 1
    test ecx, MF_TELEPORT
    jnz .tele
    mov eax, [tmceilingz]
    sub eax, [ebx + mobj_t.z]
    cmp eax, [ebx + mobj_t.height]
    jl .fail
    mov eax, [tmfloorz]
    sub eax, [ebx + mobj_t.z]
    cmp eax, 24*FRACUNIT
    jg .fail
.tele:
    test ecx, MF_DROPOFF|MF_FLOAT
    jnz .move
    mov eax, [tmfloorz]
    sub eax, [tmdropoffz]
    cmp eax, 24*FRACUNIT
    jg .fail
.move:
    ccall P_UnsetThingPosition, ebx
    mov eax, [ebx + mobj_t.x]
    mov [ebp-4], eax
    mov eax, [ebx + mobj_t.y]
    mov [ebp-8], eax
    mov eax, [tmfloorz]
    mov [ebx + mobj_t.floorz], eax
    mov eax, [tmceilingz]
    mov [ebx + mobj_t.ceilingz], eax
    mov eax, [ebp+12]
    mov [ebx + mobj_t.x], eax
    mov eax, [ebp+16]
    mov [ebx + mobj_t.y], eax
    ccall P_SetThingPosition, ebx
    test dword [ebx + mobj_t.flags], MF_TELEPORT|MF_NOCLIP
    jnz .true
.spec:
    mov eax, [numspechit]
    lea ecx, [eax-1]
    mov [numspechit], ecx
    test eax, eax
    jz .true
    cmp ecx, MAXSPECHIT_ALLOC
    jae .spec
    mov esi, [spechit + ecx*4]
    ccall P_PointOnLineSide, dword [ebx + mobj_t.x], dword [ebx + mobj_t.y], esi
    mov edi, eax
    ccall P_PointOnLineSide, dword [ebp-4], dword [ebp-8], esi
    cmp eax, edi
    je .spec
    cmp dword [esi + line_t.special], 0
    je .spec
    mov ecx, esi
    sub ecx, [lines]
    push eax
    mov eax, ecx
    xor edx, edx
    mov ecx, line_t_size
    div ecx
    pop ecx
    ccall P_CrossSpecialLine, eax, ecx, ebx
    jmp .spec
.true:
    mov eax, 1
    jmp .ret
.fail:
    xor eax, eax
.ret:
    EPILOGUE

; PIT_StompThing(mobj_t*) (05 §5)
PIT_StompThing:
    push ebx
    push esi
    mov ebx, [esp+12]
    mov esi, [tmthing]
    test dword [ebx + mobj_t.flags], MF_SHOOTABLE
    jz .true
    mov ecx, [ebx + mobj_t.radius]
    add ecx, [esi + mobj_t.radius]
    mov eax, [ebx + mobj_t.x]
    sub eax, [tmx]
    cdq
    xor eax, edx
    sub eax, edx
    cmp eax, ecx
    jge .true
    mov eax, [ebx + mobj_t.y]
    sub eax, [tmy]
    cdq
    xor eax, edx
    sub eax, edx
    cmp eax, ecx
    jge .true
    cmp ebx, esi
    je .true
    cmp dword [esi + mobj_t.player], 0
    jne .stomp
    cmp dword [gamemap], 30
    je .stomp
    xor eax, eax
    jmp .r
.stomp:
    ccall P_DamageMobj, ebx, esi, esi, 10000
.true:
    mov eax, 1
.r:
    pop esi
    pop ebx
    ret

; P_TeleportMove(thing, x, y) -> bool
FUNC P_TeleportMove
    push ebx
    mov ebx, [esp+8]
    ccall pm_settm, ebx, dword [esp+16], dword [esp+16]
    mov eax, MAXRADIUS
    call pm_blockrange
    ccall pm_iterate, PIT_StompThing, 1
    test eax, eax
    jz .r
    ccall P_UnsetThingPosition, ebx
    mov eax, [tmfloorz]
    mov [ebx + mobj_t.floorz], eax
    mov eax, [tmceilingz]
    mov [ebx + mobj_t.ceilingz], eax
    mov eax, [esp+12]
    mov [ebx + mobj_t.x], eax
    mov eax, [esp+16]
    mov [ebx + mobj_t.y], eax
    ccall P_SetThingPosition, ebx
    mov eax, 1
.r:
    pop ebx
    ret

; ---------------------------------------------------------------- sliding
; P_HitSlideLine(line_t*) (05 §6 step 5)
FUNC P_HitSlideLine
    push ebx
    push esi
    push edi
    mov ebx, [esp+16]
    mov eax, [ebx + line_t.slopetype]
    cmp eax, ST_HORIZONTAL
    jne .nh
    mov dword [tmymove], 0
    jmp .r
.nh:
    cmp eax, ST_VERTICAL
    jne .diag
    mov dword [tmxmove], 0
    jmp .r
.diag:
    mov eax, [slidemo]
    ccall P_PointOnLineSide, dword [eax + mobj_t.x], dword [eax + mobj_t.y], ebx
    mov esi, eax
    ccall R_PointToAngle2, 0, 0, dword [ebx + line_t.dx], dword [ebx + line_t.dy]
    cmp esi, 1
    jne .s0
    add eax, ANG180
.s0:
    mov esi, eax                    ; lineangle
    ccall R_PointToAngle2, 0, 0, dword [tmxmove], dword [tmymove]
    sub eax, esi                    ; deltaangle
    cmp eax, ANG180
    jbe .d0
    add eax, ANG180
.d0:
    shr eax, ANGLETOFINESHIFT
    mov edi, eax
    shr esi, ANGLETOFINESHIFT
    ccall P_AproxDistance, dword [tmxmove], dword [tmymove]
    imul dword [finecosine + edi*4]
    shrd eax, edx, 16
    mov edi, eax                    ; newlen
    imul dword [finecosine + esi*4]
    shrd eax, edx, 16
    mov [tmxmove], eax
    mov eax, edi
    imul dword [finesine + esi*4]
    shrd eax, edx, 16
    mov [tmymove], eax
.r:
    pop edi
    pop esi
    pop ebx
    ret

; PTR_SlideTraverse(intercept_t*)
PTR_SlideTraverse:
    push ebx
    push esi
    mov eax, [esp+12]
    cmp dword [eax + intercept_t.isaline], 0
    jne .line
    push pm_s_notline
    call I_Error
.line:
    mov ebx, [eax + intercept_t.d]
    mov esi, [slidemo]
    test dword [ebx + line_t.flags], ML_TWOSIDED
    jnz .two
    ccall P_PointOnLineSide, dword [esi + mobj_t.x], dword [esi + mobj_t.y], ebx
    test eax, eax
    jnz .true
    jmp .block
.two:
    ccall P_LineOpening, ebx
    mov eax, [esi + mobj_t.height]
    cmp [openrange], eax
    jl .block
    mov ecx, [opentop]
    sub ecx, [esi + mobj_t.z]
    cmp ecx, eax
    jl .block
    mov ecx, [openbottom]
    sub ecx, [esi + mobj_t.z]
    cmp ecx, 24*FRACUNIT
    jg .block
.true:
    mov eax, 1
    pop esi
    pop ebx
    ret
.block:
    mov eax, [esp+12]
    mov eax, [eax + intercept_t.frac]
    cmp eax, [bestslidefrac]
    jge .f
    mov ecx, [bestslidefrac]
    mov [secondslidefrac], ecx
    mov ecx, [bestslideline]
    mov [secondslideline], ecx
    mov [bestslidefrac], eax
    mov [bestslideline], ebx
.f:
    xor eax, eax
    pop esi
    pop ebx
    ret

; P_SlideMove(mobj_t*) (05 §6)
FUNC P_SlideMove
    PROLOGUE 20
    ; -4 hitcount -8 leadx -12 leady -16 trailx -20 traily
    mov ebx, [ebp+8]
    mov [slidemo], ebx
    mov dword [ebp-4], 0
.retry:
    inc dword [ebp-4]
    cmp dword [ebp-4], 3
    je .stairstep
    mov eax, [ebx + mobj_t.x]
    mov ecx, [ebx + mobj_t.radius]
    lea edx, [eax + ecx]
    sub eax, ecx
    cmp dword [ebx + mobj_t.momx], 0
    jg .x0
    xchg eax, edx
.x0:                                ; edx = lead, eax = trail
    mov [ebp-8], edx
    mov [ebp-16], eax
    mov eax, [ebx + mobj_t.y]
    lea edx, [eax + ecx]
    sub eax, ecx
    cmp dword [ebx + mobj_t.momy], 0
    jg .y0
    xchg eax, edx
.y0:
    mov [ebp-12], edx
    mov [ebp-20], eax
    mov dword [bestslidefrac], FRACUNIT+1
    ; three traces
    mov eax, [ebp-8]
    add eax, [ebx + mobj_t.momx]
    mov edx, [ebp-12]
    add edx, [ebx + mobj_t.momy]
    ccall P_PathTraverse, dword [ebp-8], dword [ebp-12], eax, edx, PT_ADDLINES, PTR_SlideTraverse
    mov eax, [ebp-16]
    add eax, [ebx + mobj_t.momx]
    mov edx, [ebp-12]
    add edx, [ebx + mobj_t.momy]
    ccall P_PathTraverse, dword [ebp-16], dword [ebp-12], eax, edx, PT_ADDLINES, PTR_SlideTraverse
    mov eax, [ebp-8]
    add eax, [ebx + mobj_t.momx]
    mov edx, [ebp-20]
    add edx, [ebx + mobj_t.momy]
    ccall P_PathTraverse, dword [ebp-8], dword [ebp-20], eax, edx, PT_ADDLINES, PTR_SlideTraverse
    cmp dword [bestslidefrac], FRACUNIT+1
    je .stairstep
    sub dword [bestslidefrac], 0x800
    mov esi, [bestslidefrac]
    test esi, esi
    jle .nomove
    mov eax, [ebx + mobj_t.momx]
    imul esi
    shrd eax, edx, 16
    add eax, [ebx + mobj_t.x]
    mov edi, eax
    mov eax, [ebx + mobj_t.momy]
    imul esi
    shrd eax, edx, 16
    add eax, [ebx + mobj_t.y]
    ccall P_TryMove, ebx, edi, eax
    test eax, eax
    jz .stairstep
.nomove:
    mov esi, [bestslidefrac]
    add esi, 0x800
    neg esi
    add esi, FRACUNIT
    cmp esi, FRACUNIT
    jle .c1
    mov esi, FRACUNIT
.c1:
    mov [bestslidefrac], esi
    test esi, esi
    jle .done
    mov eax, [ebx + mobj_t.momx]
    imul esi
    shrd eax, edx, 16
    mov [tmxmove], eax
    mov eax, [ebx + mobj_t.momy]
    imul esi
    shrd eax, edx, 16
    mov [tmymove], eax
    ccall P_HitSlideLine, dword [bestslideline]
    mov eax, [tmxmove]
    mov [ebx + mobj_t.momx], eax
    mov edx, [tmymove]
    mov [ebx + mobj_t.momy], edx
    add eax, [ebx + mobj_t.x]
    add edx, [ebx + mobj_t.y]
    ccall P_TryMove, ebx, eax, edx
    test eax, eax
    jz .retry
    jmp .done
.stairstep:
    mov eax, [ebx + mobj_t.y]
    add eax, [ebx + mobj_t.momy]
    ccall P_TryMove, ebx, dword [ebx + mobj_t.x], eax
    test eax, eax
    jnz .done
    mov eax, [ebx + mobj_t.x]
    add eax, [ebx + mobj_t.momx]
    ccall P_TryMove, ebx, eax, dword [ebx + mobj_t.y]
.done:
    EPILOGUE

; ---------------------------------------------------------------- aiming / shots
; pm_dist: eax = FixedMul(attackrange, in->frac) for intercept in ecx
%macro PM_DIST 0
    mov eax, [attackrange]
    imul dword [ecx + intercept_t.frac]
    shrd eax, edx, 16
%endmacro

; PTR_AimTraverse(intercept_t*) (05 §8)
PTR_AimTraverse:
    push ebx
    push esi
    push edi
    mov ecx, [esp+16]
    mov ebx, [ecx + intercept_t.d]
    cmp dword [ecx + intercept_t.isaline], 0
    je .thing
    test dword [ebx + line_t.flags], ML_TWOSIDED
    jz .false
    ccall P_LineOpening, ebx
    mov eax, [openbottom]
    cmp eax, [opentop]
    jge .false
    mov ecx, [esp+16]
    PM_DIST
    mov edi, eax                    ; dist
    mov esi, [ebx + line_t.backsector]
    mov edx, [ebx + line_t.frontsector]
    test esi, esi
    jz .fdiff
    mov eax, [edx + sector_t.floorheight]
    cmp eax, [esi + sector_t.floorheight]
    je .ceil
.fdiff:
    mov eax, [openbottom]
    sub eax, [shootz]
    ccall FixedDiv, eax, edi
    cmp eax, [bottomslope]
    jle .ceil
    mov [bottomslope], eax
.ceil:
    test esi, esi
    jz .cdiff
    mov edx, [ebx + line_t.frontsector]
    mov eax, [edx + sector_t.ceilingheight]
    cmp eax, [esi + sector_t.ceilingheight]
    je .chk
.cdiff:
    mov eax, [opentop]
    sub eax, [shootz]
    ccall FixedDiv, eax, edi
    cmp eax, [topslope]
    jge .chk
    mov [topslope], eax
.chk:
    mov eax, [topslope]
    cmp eax, [bottomslope]
    jle .false
    jmp .true
.thing:
    cmp ebx, [shootthing]
    je .true
    test dword [ebx + mobj_t.flags], MF_SHOOTABLE
    jz .true
    PM_DIST
    mov edi, eax
    mov eax, [ebx + mobj_t.z]
    add eax, [ebx + mobj_t.height]
    sub eax, [shootz]
    ccall FixedDiv, eax, edi
    cmp eax, [bottomslope]
    jl .true
    mov esi, eax                    ; thingtopslope
    mov eax, [ebx + mobj_t.z]
    sub eax, [shootz]
    ccall FixedDiv, eax, edi
    cmp eax, [topslope]
    jg .true
    cmp esi, [topslope]
    jle .t1
    mov esi, [topslope]
.t1:
    cmp eax, [bottomslope]
    jge .t2
    mov eax, [bottomslope]
.t2:
    add eax, esi
    cdq
    sub eax, edx
    sar eax, 1
    mov [aimslope], eax
    mov [linetarget], ebx
.false:
    xor eax, eax
    jmp .r
.true:
    mov eax, 1
.r:
    pop edi
    pop esi
    pop ebx
    ret

; pm_tracesetup(t1, angle, distance): sets shootthing, shootz, attackrange,
; returns eax = x2, edx = y2 ; t1 = 0 uses a zero object (05 §8)
pm_tracesetup:
    push ebx
    push esi
    mov ebx, [esp+12]
    test ebx, ebx
    jnz .ok
    mov ebx, pm_nullmobj
.ok:
    mov eax, [esp+12]
    mov [shootthing], eax
    mov eax, [ebx + mobj_t.height]
    sar eax, 1
    add eax, [ebx + mobj_t.z]
    add eax, 8*FRACUNIT
    mov [shootz], eax
    mov eax, [esp+20]
    mov [attackrange], eax
    mov esi, [esp+16]
    shr esi, ANGLETOFINESHIFT
    mov ecx, eax
    sar ecx, FRACBITS
    mov eax, ecx
    imul eax, [finecosine + esi*4]
    add eax, [ebx + mobj_t.x]
    imul ecx, [finesine + esi*4]
    add ecx, [ebx + mobj_t.y]
    mov edx, ecx
    mov [pm_tx], eax
    mov [pm_ty], edx
    mov eax, [ebx + mobj_t.x]
    mov [pm_sx], eax
    mov eax, [ebx + mobj_t.y]
    mov [pm_sy], eax
    pop esi
    pop ebx
    ret

; P_AimLineAttack(t1, angle, distance) -> slope (05 §8)
FUNC P_AimLineAttack
    ccall pm_tracesetup, dword [esp+12], dword [esp+12], dword [esp+12]
    mov dword [topslope], 100*FRACUNIT/160
    mov dword [bottomslope], -(100*FRACUNIT/160)
    mov dword [linetarget], 0
    ccall P_PathTraverse, dword [pm_sx], dword [pm_sy], dword [pm_tx], dword [pm_ty], PT_ADDLINES|PT_ADDTHINGS, PTR_AimTraverse
    xor eax, eax
    cmp dword [linetarget], 0
    je .r
    mov eax, [aimslope]
.r: ret

; pm_hitpoint: ecx = intercept, eax = distance to back off (fixed)
; computes pm_hx, pm_hy, pm_hz (05 §9 "Hit point")
pm_hitpoint:
    push ebx
    push ecx
    ccall FixedDiv, eax, dword [attackrange]
    pop ecx
    mov ebx, [ecx + intercept_t.frac]
    sub ebx, eax                    ; frac
    mov eax, [trace + divline_t.dx]
    imul ebx
    shrd eax, edx, 16
    add eax, [trace + divline_t.x]
    mov [pm_hx], eax
    mov eax, [trace + divline_t.dy]
    imul ebx
    shrd eax, edx, 16
    add eax, [trace + divline_t.y]
    mov [pm_hy], eax
    mov eax, ebx
    imul dword [attackrange]
    shrd eax, edx, 16
    imul dword [aimslope]
    shrd eax, edx, 16
    add eax, [shootz]
    mov [pm_hz], eax
    pop ebx
    ret

; PTR_ShootTraverse(intercept_t*) (05 §9)
PTR_ShootTraverse:
    push ebx
    push esi
    push edi
    mov ecx, [esp+16]
    mov ebx, [ecx + intercept_t.d]
    cmp dword [ecx + intercept_t.isaline], 0
    je .thing
    cmp dword [ebx + line_t.special], 0
    je .nospec
    ccall P_ShootSpecialLine, dword [shootthing], ebx
.nospec:
    test dword [ebx + line_t.flags], ML_TWOSIDED
    jz .hitline
    ccall P_LineOpening, ebx
    mov ecx, [esp+16]
    PM_DIST
    mov edi, eax
    mov esi, [ebx + line_t.backsector]
    test esi, esi
    jz .fdiff
    mov edx, [ebx + line_t.frontsector]
    mov eax, [edx + sector_t.floorheight]
    cmp eax, [esi + sector_t.floorheight]
    je .ceil
.fdiff:
    mov eax, [openbottom]
    sub eax, [shootz]
    ccall FixedDiv, eax, edi
    cmp eax, [aimslope]
    jg .hitline
.ceil:
    test esi, esi
    jz .cdiff
    mov edx, [ebx + line_t.frontsector]
    mov eax, [edx + sector_t.ceilingheight]
    cmp eax, [esi + sector_t.ceilingheight]
    je .true
.cdiff:
    mov eax, [opentop]
    sub eax, [shootz]
    ccall FixedDiv, eax, edi
    cmp eax, [aimslope]
    jl .hitline
    jmp .true
.hitline:
    mov ecx, [esp+16]
    mov eax, 4*FRACUNIT
    call pm_hitpoint
    mov edx, [ebx + line_t.frontsector]
    mov eax, [edx + sector_t.ceilingpic]
    cmp eax, [skyflatnum]
    jne .puff
    mov eax, [pm_hz]
    cmp eax, [edx + sector_t.ceilingheight]
    jg .false
    mov edx, [ebx + line_t.backsector]
    test edx, edx
    jz .puff
    mov eax, [edx + sector_t.ceilingpic]
    cmp eax, [skyflatnum]
    je .false
.puff:
    ccall P_SpawnPuff, dword [pm_hx], dword [pm_hy], dword [pm_hz]
    jmp .false
.thing:
    cmp ebx, [shootthing]
    je .true
    test dword [ebx + mobj_t.flags], MF_SHOOTABLE
    jz .true
    PM_DIST
    mov edi, eax
    mov eax, [ebx + mobj_t.z]
    add eax, [ebx + mobj_t.height]
    sub eax, [shootz]
    ccall FixedDiv, eax, edi
    cmp eax, [aimslope]
    jl .true
    mov eax, [ebx + mobj_t.z]
    sub eax, [shootz]
    ccall FixedDiv, eax, edi
    cmp eax, [aimslope]
    jg .true
    mov ecx, [esp+16]
    mov eax, 10*FRACUNIT
    call pm_hitpoint
    test dword [ebx + mobj_t.flags], MF_NOBLOOD
    jz .blood
    ccall P_SpawnPuff, dword [pm_hx], dword [pm_hy], dword [pm_hz]
    jmp .dmg
.blood:
    ccall P_SpawnBlood, dword [pm_hx], dword [pm_hy], dword [pm_hz], dword [la_damage]
.dmg:
    mov eax, [la_damage]
    test eax, eax
    jz .false
    ccall P_DamageMobj, ebx, dword [shootthing], dword [shootthing], eax
.false:
    xor eax, eax
    jmp .r
.true:
    mov eax, 1
.r:
    pop edi
    pop esi
    pop ebx
    ret

; P_LineAttack(t1, angle, distance, slope, damage) (05 §9)
FUNC P_LineAttack
    ccall pm_tracesetup, dword [esp+12], dword [esp+12], dword [esp+12]
    mov eax, [esp+16]
    mov [aimslope], eax
    mov eax, [esp+20]
    mov [la_damage], eax
    ccall P_PathTraverse, dword [pm_sx], dword [pm_sy], dword [pm_tx], dword [pm_ty], PT_ADDLINES|PT_ADDTHINGS, PTR_ShootTraverse
    ret

; ---------------------------------------------------------------- use
; PTR_UseTraverse(intercept_t*) (05 §10)
PTR_UseTraverse:
    push ebx
    mov eax, [esp+8]
    mov ebx, [eax + intercept_t.d]
    cmp dword [ebx + line_t.special], 0
    jne .spec
    ccall P_LineOpening, ebx
    cmp dword [openrange], 0
    jg .true
    ccall S_StartSound, dword [usething], sfx_noway
    jmp .false
.spec:
    mov ecx, [usething]
    ccall P_PointOnLineSide, dword [ecx + mobj_t.x], dword [ecx + mobj_t.y], ebx
    ccall P_UseSpecialLine, dword [usething], ebx, eax
.false:
    xor eax, eax
    pop ebx
    ret
.true:
    mov eax, 1
    pop ebx
    ret

; P_UseLines(player_t*)
FUNC P_UseLines
    push ebx
    push esi
    mov eax, [esp+12]
    mov ebx, [eax + player_t.mo]
    mov [usething], ebx
    mov esi, [ebx + mobj_t.angle]
    shr esi, ANGLETOFINESHIFT
    mov eax, [finecosine + esi*4]
    imul eax, USERANGE>>FRACBITS
    add eax, [ebx + mobj_t.x]
    mov edx, [finesine + esi*4]
    imul edx, USERANGE>>FRACBITS
    add edx, [ebx + mobj_t.y]
    ccall P_PathTraverse, dword [ebx + mobj_t.x], dword [ebx + mobj_t.y], eax, edx, PT_ADDLINES, PTR_UseTraverse
    pop esi
    pop ebx
    ret

; ---------------------------------------------------------------- blasts
; PIT_RadiusAttack(mobj_t*) (05 §11)
PIT_RadiusAttack:
    push ebx
    mov ebx, [esp+8]
    test dword [ebx + mobj_t.flags], MF_SHOOTABLE
    jz .true
    mov eax, [ebx + mobj_t.type]
    cmp eax, MT_CYBERDEMON
    je .true
    cmp eax, MT_SPIDER_MASTERMIND
    je .true
    mov ecx, [bombspot]
    mov eax, [ebx + mobj_t.x]
    sub eax, [ecx + mobj_t.x]
    cdq
    xor eax, edx
    sub eax, edx
    push eax
    mov eax, [ebx + mobj_t.y]
    sub eax, [ecx + mobj_t.y]
    cdq
    xor eax, edx
    sub eax, edx
    pop edx
    cmp edx, eax
    jle .m
    mov eax, edx
.m:
    sub eax, [ebx + mobj_t.radius]
    sar eax, FRACBITS
    jns .p
    xor eax, eax
.p:
    cmp eax, [bombdamage]
    jge .true
    push eax
    ccall P_CheckSight, ebx, dword [bombspot]
    pop ecx
    test eax, eax
    jz .true
    mov eax, [bombdamage]
    sub eax, ecx
    ccall P_DamageMobj, ebx, dword [bombspot], dword [bombsource], eax
.true:
    mov eax, 1
    pop ebx
    ret

; P_RadiusAttack(spot, source, damage) - 13.2 #6: no MAXRADIUS margin
FUNC P_RadiusAttack
    PROLOGUE 16
    mov eax, [ebp+8]
    mov [bombspot], eax
    mov eax, [ebp+12]
    mov [bombsource], eax
    mov eax, [ebp+16]
    mov [bombdamage], eax
    shl eax, FRACBITS               ; dist
    mov ebx, [ebp+8]
    mov ecx, [ebx + mobj_t.y]
    add ecx, eax
    sub ecx, [bmaporgy]
    sar ecx, MAPBLOCKSHIFT
    mov [ebp-4], ecx                ; yh
    mov ecx, [ebx + mobj_t.y]
    sub ecx, eax
    sub ecx, [bmaporgy]
    sar ecx, MAPBLOCKSHIFT
    mov [ebp-8], ecx                ; yl
    mov ecx, [ebx + mobj_t.x]
    add ecx, eax
    sub ecx, [bmaporgx]
    sar ecx, MAPBLOCKSHIFT
    mov [ebp-12], ecx               ; xh
    mov ecx, [ebx + mobj_t.x]
    sub ecx, eax
    sub ecx, [bmaporgx]
    sar ecx, MAPBLOCKSHIFT
    mov [ebp-16], ecx               ; xl
    mov edi, [ebp-8]
.y:
    cmp edi, [ebp-4]
    jg .done
    mov esi, [ebp-16]
.x:
    cmp esi, [ebp-12]
    jg .ny
    ccall P_BlockThingsIterator, esi, edi, PIT_RadiusAttack
    inc esi
    jmp .x
.ny:
    inc edi
    jmp .y
.done:
    EPILOGUE

; ---------------------------------------------------------------- sector change
; P_ThingHeightClip(mobj_t*) -> bool (05 §12 steps 1-3)
FUNC P_ThingHeightClip
    push ebx
    push esi
    mov ebx, [esp+12]
    xor esi, esi
    mov eax, [ebx + mobj_t.z]
    cmp eax, [ebx + mobj_t.floorz]
    sete al
    movzx esi, al
    ccall P_CheckPosition, ebx, dword [ebx + mobj_t.x], dword [ebx + mobj_t.y]
    mov eax, [tmfloorz]
    mov [ebx + mobj_t.floorz], eax
    mov ecx, [tmceilingz]
    mov [ebx + mobj_t.ceilingz], ecx
    test esi, esi
    jz .air
    mov [ebx + mobj_t.z], eax
    jmp .fit
.air:
    mov edx, [ebx + mobj_t.z]
    add edx, [ebx + mobj_t.height]
    cmp edx, ecx
    jle .fit
    sub ecx, [ebx + mobj_t.height]
    mov [ebx + mobj_t.z], ecx
.fit:
    mov eax, [ebx + mobj_t.ceilingz]
    sub eax, [ebx + mobj_t.floorz]
    cmp eax, [ebx + mobj_t.height]
    setge al
    movzx eax, al
    pop esi
    pop ebx
    ret

; PIT_ChangeSector(mobj_t*) (05 §12)
PIT_ChangeSector:
    push ebx
    push esi
    mov ebx, [esp+12]
    ccall P_ThingHeightClip, ebx
    test eax, eax
    jnz .true
    cmp dword [ebx + mobj_t.health], 0
    jg .alive
    ccall P_SetMobjState, ebx, S_CRUSHED_REMAINS
    and dword [ebx + mobj_t.flags], ~MF_SOLID
    mov dword [ebx + mobj_t.height], 0
    mov dword [ebx + mobj_t.radius], 0
    jmp .true
.alive:
    test dword [ebx + mobj_t.flags], MF_DROPPED
    jz .nd
    ccall P_RemoveMobj, ebx
    jmp .true
.nd:
    test dword [ebx + mobj_t.flags], MF_SHOOTABLE
    jz .true
    mov dword [nofit], 1
    cmp dword [crushchange], 0
    je .true
    test dword [leveltime], 3
    jnz .true
    ccall P_DamageMobj, ebx, 0, 0, 10
    mov eax, [ebx + mobj_t.height]
    cdq
    sub eax, edx
    sar eax, 1
    add eax, [ebx + mobj_t.z]
    ccall P_SpawnMobj, dword [ebx + mobj_t.x], dword [ebx + mobj_t.y], eax, MT_BLOOD
    mov esi, eax
    call P_Random
    push eax
    call P_Random
    pop ecx
    sub ecx, eax
    shl ecx, 12
    mov [esi + mobj_t.momx], ecx
    call P_Random
    push eax
    call P_Random
    pop ecx
    sub ecx, eax
    shl ecx, 12
    mov [esi + mobj_t.momy], ecx
.true:
    mov eax, 1
    pop esi
    pop ebx
    ret

; P_ChangeSector(sector_t*, crunch) -> nofit
FUNC P_ChangeSector
    PROLOGUE
    mov ebx, [ebp+8]
    mov dword [nofit], 0
    mov eax, [ebp+12]
    mov [crushchange], eax
    mov esi, [ebx + sector_t.blockbox + BOXLEFT*4]
.x:
    cmp esi, [ebx + sector_t.blockbox + BOXRIGHT*4]
    jg .done
    mov edi, [ebx + sector_t.blockbox + BOXBOTTOM*4]
.y:
    cmp edi, [ebx + sector_t.blockbox + BOXTOP*4]
    jg .nx
    ccall P_BlockThingsIterator, esi, edi, PIT_ChangeSector
    inc edi
    jmp .y
.nx:
    inc esi
    jmp .x
.done:
    mov eax, [nofit]
    EPILOGUE

section .data
pm_s_notline: db "PTR_SlideTraverse: not a line?", 0

section .bss
alignb 4
GLOBAL_DATA tmbbox
    resd 4
GLOBAL_DATA tmthing
    resd 1
GLOBAL_DATA tmflags
    resd 1
GLOBAL_DATA tmx
    resd 1
GLOBAL_DATA tmy
    resd 1
GLOBAL_DATA floatok
    resd 1
GLOBAL_DATA tmfloorz
    resd 1
GLOBAL_DATA tmceilingz
    resd 1
GLOBAL_DATA tmdropoffz
    resd 1
GLOBAL_DATA ceilingline
    resd 1
GLOBAL_DATA numspechit
    resd 1
GLOBAL_DATA spechit
    resd MAXSPECHIT_ALLOC
GLOBAL_DATA linetarget
    resd 1
GLOBAL_DATA shootthing
    resd 1
GLOBAL_DATA shootz
    resd 1
GLOBAL_DATA la_damage
    resd 1
GLOBAL_DATA attackrange
    resd 1
GLOBAL_DATA aimslope
    resd 1
GLOBAL_DATA topslope
    resd 1
GLOBAL_DATA bottomslope
    resd 1
GLOBAL_DATA usething
    resd 1
GLOBAL_DATA bombsource
    resd 1
GLOBAL_DATA bombspot
    resd 1
GLOBAL_DATA bombdamage
    resd 1
GLOBAL_DATA crushchange
    resd 1
GLOBAL_DATA nofit
    resd 1
GLOBAL_DATA slidemo
    resd 1
GLOBAL_DATA bestslidefrac
    resd 1
GLOBAL_DATA secondslidefrac
    resd 1
GLOBAL_DATA bestslideline
    resd 1
GLOBAL_DATA secondslideline
    resd 1
GLOBAL_DATA tmxmove
    resd 1
GLOBAL_DATA tmymove
    resd 1
pm_xl: resd 1
pm_xh: resd 1
pm_yl: resd 1
pm_yh: resd 1
pm_sx: resd 1
pm_sy: resd 1
pm_tx: resd 1
pm_ty: resd 1
pm_hx: resd 1
pm_hy: resd 1
pm_hz: resd 1
pm_nullmobj: resb mobj_t_size

section .text
