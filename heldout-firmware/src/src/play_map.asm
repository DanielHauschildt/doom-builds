; =====================================================================
; play_map.asm -- p_map.c (module p1_)
; position checks, moves, sliding, aiming, shots, use, blasts, crushing.
; =====================================================================


section .bss
alignb 4
tmthing:        resd 1
tmflags:        resd 1
tmx:            resd 1
tmy:            resd 1
tmbbox:         resd 4
tmfloorz:       resd 1
tmceilingz:     resd 1
tmdropoffz:     resd 1
floatok:        resd 1
ceilingline:    resd 1
numspechit:     resd 1
linetarget:     resd 1
shootthing:     resd 1
shootz:         resd 1
la_damage:      resd 1
attackrange:    resd 1
aimslope:       resd 1
topslope:       resd 1
bottomslope:    resd 1
usething:       resd 1
bombsource:     resd 1
bombspot:       resd 1
bombdamage:     resd 1
crushchange:    resd 1
nofit:          resd 1
tmxmove:        resd 1
tmymove:        resd 1
bestslidefrac:  resd 1
secondslidefrac: resd 1
bestslideline:  resd 1
secondslideline: resd 1
slidemo:        resd 1
alignb 16
p1_nullmobj:    resb mobj_size
spechit:        resd P1_MAXSPECHIT

section .text

; ---------------------------------------------------------------------
; p1_SetupTm: rdi = thing, esi = x, edx = y.  Step 1 of the position
; check: tmthing, tmflags, tmx, tmy, tmbbox, floor/ceiling of the sector,
; ceilingline = 0, validcount++, numspechit = 0.
p1_SetupTm:
        mov     [tmthing], edi
        mov     eax, [rdi+mobj.flags]
        mov     [tmflags], eax
        mov     [tmx], esi
        mov     [tmy], edx
        mov     eax, [rdi+mobj.radius]
        lea     ecx, [rdx+rax]
        mov     [tmbbox+BOXTOP*4], ecx
        mov     ecx, edx
        sub     ecx, eax
        mov     [tmbbox+BOXBOTTOM*4], ecx
        lea     ecx, [rsi+rax]
        mov     [tmbbox+BOXRIGHT*4], ecx
        mov     ecx, esi
        sub     ecx, eax
        mov     [tmbbox+BOXLEFT*4], ecx
        mov     edi, esi
        mov     esi, edx
        call    R_PointInSubsector
        mov     dword [ceilingline], 0
        mov     eax, [rax+subsector.sector]
        mov     ecx, [rax+sector.floorheight]
        mov     [tmfloorz], ecx
        mov     [tmdropoffz], ecx
        mov     ecx, [rax+sector.ceilingheight]
        mov     [tmceilingz], ecx
        inc     dword [validcount]
        mov     dword [numspechit], 0
        ret

; p1_TmIterate: edi = margin, r8 = func, r9 = iterator -> eax
; iterates the cells of tmbbox widened by margin.
p1_TmIterate:
        mov     eax, [tmbbox+BOXLEFT*4]
        sub     eax, [bmaporgx]
        sub     eax, edi
        sar     eax, MAPBLOCKSHIFT
        mov     r10d, eax               ; xl
        mov     esi, [tmbbox+BOXRIGHT*4]
        sub     esi, [bmaporgx]
        add     esi, edi
        sar     esi, MAPBLOCKSHIFT      ; xh
        mov     edx, [tmbbox+BOXBOTTOM*4]
        sub     edx, [bmaporgy]
        sub     edx, edi
        sar     edx, MAPBLOCKSHIFT      ; yl
        mov     ecx, [tmbbox+BOXTOP*4]
        sub     ecx, [bmaporgy]
        add     ecx, edi
        sar     ecx, MAPBLOCKSHIFT      ; yh
        mov     edi, r10d
        jmp     p1_BoxIter

; ---------------------------------------------------------------------
; PIT_StompThing(thing) -> eax
PIT_StompThing:
        test    dword [rdi+mobj.flags], MF_SHOOTABLE
        jz      .true
        mov     ecx, [tmthing]
        mov     r8d, [rdi+mobj.radius]
        add     r8d, [rcx+mobj.radius]
        mov     eax, [rdi+mobj.x]
        sub     eax, [tmx]
        P1_ABS  eax, edx
        cmp     eax, r8d
        jge     .true
        mov     eax, [rdi+mobj.y]
        sub     eax, [tmy]
        P1_ABS  eax, edx
        cmp     eax, r8d
        jge     .true
        cmp     rdi, rcx
        je      .true
        cmp     dword [rcx+mobj.player], 0
        jne     .kill
        cmp     dword [gamemap], 30
        jne     .false
.kill:  mov     esi, ecx
        mov     edx, ecx
        mov     ecx, 10000
        call    P_DamageMobj
.true:  mov     eax, 1
        ret
.false: xor     eax, eax
        ret

; P_TeleportMove(thing, x, y) -> eax
P_TeleportMove:
        push    rbx
        push    r12
        push    r13
        mov     rbx, rdi
        mov     r12d, esi
        mov     r13d, edx
        call    p1_SetupTm
        mov     edi, MAXRADIUS
        lea     r8, [PIT_StompThing]
        lea     r9, [P_BlockThingsIterator]
        call    p1_TmIterate
        test    eax, eax
        jz      .ret
        mov     rdi, rbx
        call    P_UnsetThingPosition
        mov     eax, [tmfloorz]
        mov     [rbx+mobj.floorz], eax
        mov     eax, [tmceilingz]
        mov     [rbx+mobj.ceilingz], eax
        mov     [rbx+mobj.x], r12d
        mov     [rbx+mobj.y], r13d
        mov     rdi, rbx
        call    P_SetThingPosition
        mov     eax, 1
.ret:   pop     r13
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; p1_SpechitOverrun(n = edi (count after adding), ld = rsi)  05 §14.1
p1_SpechitOverrun:
        mov     eax, [rsi+line.index]
        imul    eax, eax, 62
        add     eax, 0x01C09C98
        cmp     edi, 12
        jg      .n13
        ; 9..12 -> tmbbox[n-9]
        mov     [tmbbox+rdi*4-9*4], eax
        ret
.n13:   cmp     edi, 13
        jne     .n14
        mov     [crushchange], eax
        ret
.n14:   cmp     edi, 14
        jne     .ret
        mov     dword [nofit], 0
.ret:   ret

; PIT_CheckLine(ld) -> eax
PIT_CheckLine:
        mov     eax, [tmbbox+BOXRIGHT*4]
        cmp     eax, [rdi+line.bbox+BOXLEFT*4]
        jle     .true0
        mov     eax, [tmbbox+BOXLEFT*4]
        cmp     eax, [rdi+line.bbox+BOXRIGHT*4]
        jge     .true0
        mov     eax, [tmbbox+BOXTOP*4]
        cmp     eax, [rdi+line.bbox+BOXBOTTOM*4]
        jle     .true0
        mov     eax, [tmbbox+BOXBOTTOM*4]
        cmp     eax, [rdi+line.bbox+BOXTOP*4]
        jge     .true0
        push    rbx
        mov     rbx, rdi
        lea     rdi, [tmbbox]
        mov     rsi, rbx
        call    P_BoxOnLineSide
        cmp     eax, -1
        jne     .true
        cmp     dword [rbx+line.backsector], 0
        je      .false
        mov     ecx, [tmthing]
        test    dword [rcx+mobj.flags], MF_MISSILE
        jnz     .open
        test    dword [rbx+line.flags], ML_BLOCKING
        jnz     .false
        cmp     dword [rcx+mobj.player], 0
        jne     .open
        test    dword [rbx+line.flags], ML_BLOCKMONSTERS
        jnz     .false
.open:  mov     rdi, rbx
        call    P_LineOpening
        mov     eax, [opentop]
        cmp     eax, [tmceilingz]
        jge     .c1
        mov     [tmceilingz], eax
        mov     [ceilingline], ebx
.c1:    mov     eax, [openbottom]
        cmp     eax, [tmfloorz]
        jle     .c2
        mov     [tmfloorz], eax
.c2:    mov     eax, [lowfloor]
        cmp     eax, [tmdropoffz]
        jge     .c3
        mov     [tmdropoffz], eax
.c3:    cmp     dword [rbx+line.special], 0
        je      .true
        mov     eax, [numspechit]
        cmp     eax, P1_MAXSPECHIT
        jae     .skip
        mov     [spechit+rax*4], ebx
.skip:  inc     eax
        mov     [numspechit], eax
        cmp     eax, 8
        jle     .true
        mov     edi, eax
        mov     rsi, rbx
        call    p1_SpechitOverrun
.true:  pop     rbx
.true0: mov     eax, 1
        ret
.false: pop     rbx
        xor     eax, eax
        ret

; PIT_CheckThing(thing) -> eax
PIT_CheckThing:
        push    rbx
        push    r12
        push    r13
        mov     rbx, rdi
        test    dword [rbx+mobj.flags], MF_SOLID|MF_SPECIAL|MF_SHOOTABLE
        jz      .true
        mov     r12d, [tmthing]
        mov     ecx, [rbx+mobj.radius]
        add     ecx, [r12+mobj.radius]
        mov     eax, [rbx+mobj.x]
        sub     eax, [tmx]
        P1_ABS  eax, edx
        cmp     eax, ecx
        jge     .true
        mov     eax, [rbx+mobj.y]
        sub     eax, [tmy]
        P1_ABS  eax, edx
        cmp     eax, ecx
        jge     .true
        cmp     rbx, r12
        je      .true
        mov     eax, [r12+mobj.flags]
        test    eax, MF_SKULLFLY
        jz      .notskull
        call    P_Random
        and     eax, 7
        inc     eax
        mov     ecx, [r12+mobj.info]
        imul    eax, [rcx+mobjinfo_t.damage]
        mov     rdi, rbx
        mov     rsi, r12
        mov     rdx, r12
        mov     ecx, eax
        call    P_DamageMobj
        mov     edi, [tmthing]          ; may have changed (check within check)
        and     dword [rdi+mobj.flags], ~MF_SKULLFLY
        xor     eax, eax
        mov     [rdi+mobj.momx], eax
        mov     [rdi+mobj.momy], eax
        mov     [rdi+mobj.momz], eax
        mov     ecx, [rdi+mobj.info]
        mov     esi, [rcx+mobjinfo_t.spawnstate]
        call    P_SetMobjState
        jmp     .false
.notskull:
        test    eax, MF_MISSILE
        jz      .notmissile
        mov     ecx, [rbx+mobj.z]
        add     ecx, [rbx+mobj.height]
        cmp     [r12+mobj.z], ecx
        jg      .true
        mov     ecx, [r12+mobj.z]
        add     ecx, [r12+mobj.height]
        cmp     ecx, [rbx+mobj.z]
        jl      .true
        mov     ecx, [r12+mobj.target]
        test    ecx, ecx
        jz      .dmg
        mov     edx, [rcx+mobj.type]
        mov     r8d, [rbx+mobj.type]
        cmp     edx, r8d
        je      .same
        cmp     edx, P1_MT_KNIGHT
        jne     .k2
        cmp     r8d, P1_MT_BRUISER
        je      .same
.k2:    cmp     edx, P1_MT_BRUISER
        jne     .dmg
        cmp     r8d, P1_MT_KNIGHT
        jne     .dmg
.same:  cmp     rbx, rcx
        je      .true
        cmp     r8d, P1_MT_PLAYER
        jne     .false
.dmg:   mov     eax, [rbx+mobj.flags]
        test    eax, MF_SHOOTABLE
        jnz     .shoot
        test    eax, MF_SOLID
        jz      .true
        jmp     .false
.shoot: call    P_Random
        and     eax, 7
        inc     eax
        mov     ecx, [r12+mobj.info]
        imul    eax, [rcx+mobjinfo_t.damage]
        mov     rdi, rbx
        mov     rsi, r12
        mov     edx, [r12+mobj.target]
        mov     ecx, eax
        call    P_DamageMobj
        jmp     .false
.notmissile:
        mov     eax, [rbx+mobj.flags]
        test    eax, MF_SPECIAL
        jz      .plain
        and     eax, MF_SOLID
        mov     r13d, eax
        test    dword [tmflags], MF_PICKUP
        jz      .ns
        mov     rdi, rbx
        mov     rsi, r12
        call    P_TouchSpecialThing
.ns:    test    r13d, r13d
        jnz     .false
        jmp     .true
.plain: test    eax, MF_SOLID
        jnz     .false
.true:  mov     eax, 1
        jmp     .ret
.false: xor     eax, eax
.ret:   pop     r13
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; P_CheckPosition(thing, x, y) -> eax
P_CheckPosition:
        call    p1_SetupTm
        test    dword [tmflags], MF_NOCLIP
        jnz     .true
        mov     edi, MAXRADIUS
        lea     r8, [PIT_CheckThing]
        lea     r9, [P_BlockThingsIterator]
        call    p1_TmIterate
        test    eax, eax
        jz      .ret
        xor     edi, edi
        lea     r8, [PIT_CheckLine]
        lea     r9, [P_BlockLinesIterator]
        jmp     p1_TmIterate
.true:  mov     eax, 1
.ret:   ret

; ---------------------------------------------------------------------
; P_TryMove(thing, x, y) -> eax
P_TryMove:
        push    rbx
        push    rbp
        push    r12
        push    r13
        push    r14
        push    r15
        sub     rsp, 8
        mov     rbx, rdi
        mov     r12d, esi
        mov     r13d, edx
        mov     dword [floatok], 0
        call    P_CheckPosition
        test    eax, eax
        jz      .fail
        mov     eax, [rbx+mobj.flags]
        test    eax, MF_NOCLIP
        jnz     .move
        mov     ecx, [tmceilingz]
        sub     ecx, [tmfloorz]
        cmp     ecx, [rbx+mobj.height]
        jl      .fail
        mov     dword [floatok], 1
        test    eax, MF_TELEPORT
        jnz     .t
        mov     ecx, [tmceilingz]
        sub     ecx, [rbx+mobj.z]
        cmp     ecx, [rbx+mobj.height]
        jl      .fail
        mov     ecx, [tmfloorz]
        sub     ecx, [rbx+mobj.z]
        cmp     ecx, 24*FRACUNIT
        jg      .fail
.t:     test    eax, MF_DROPOFF|MF_FLOAT
        jnz     .move
        mov     ecx, [tmfloorz]
        sub     ecx, [tmdropoffz]
        cmp     ecx, 24*FRACUNIT
        jg      .fail
.move:  mov     rdi, rbx
        call    P_UnsetThingPosition
        mov     r14d, [rbx+mobj.x]
        mov     r15d, [rbx+mobj.y]
        mov     eax, [tmfloorz]
        mov     [rbx+mobj.floorz], eax
        mov     eax, [tmceilingz]
        mov     [rbx+mobj.ceilingz], eax
        mov     [rbx+mobj.x], r12d
        mov     [rbx+mobj.y], r13d
        mov     rdi, rbx
        call    P_SetThingPosition
        test    dword [rbx+mobj.flags], MF_TELEPORT|MF_NOCLIP
        jnz     .ok
.loop:  mov     eax, [numspechit]
        lea     ecx, [rax-1]
        mov     [numspechit], ecx
        test    eax, eax
        jle     .ok
        cmp     ecx, P1_MAXSPECHIT
        jae     .loop
        mov     ebp, [spechit+rcx*4]
        mov     edi, [rbx+mobj.x]
        mov     esi, [rbx+mobj.y]
        mov     rdx, rbp
        call    P_PointOnLineSide
        mov     r12d, eax
        mov     edi, r14d
        mov     esi, r15d
        mov     rdx, rbp
        call    P_PointOnLineSide
        cmp     eax, r12d
        je      .loop
        cmp     dword [rbp+line.special], 0
        je      .loop
        mov     edi, [rbp+line.index]
        mov     esi, eax
        mov     rdx, rbx
        call    P_CrossSpecialLine
        jmp     .loop
.ok:    mov     eax, 1
        jmp     .ret
.fail:  xor     eax, eax
.ret:   add     rsp, 8
        pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbp
        pop     rbx
        ret

; ---------------------------------------------------------------------
; P_ThingHeightClip(thing) -> eax
P_ThingHeightClip:
        push    rbx
        push    r12
        push    r13
        mov     rbx, rdi
        xor     r12d, r12d
        mov     eax, [rbx+mobj.z]
        cmp     eax, [rbx+mobj.floorz]
        sete    r12b
        mov     esi, [rbx+mobj.x]
        mov     edx, [rbx+mobj.y]
        call    P_CheckPosition
        mov     eax, [tmfloorz]
        mov     [rbx+mobj.floorz], eax
        mov     ecx, [tmceilingz]
        mov     [rbx+mobj.ceilingz], ecx
        test    r12d, r12d
        jz      .nf
        mov     [rbx+mobj.z], eax
        jmp     .chk
.nf:    mov     edx, [rbx+mobj.z]
        add     edx, [rbx+mobj.height]
        cmp     edx, ecx
        jle     .chk
        sub     ecx, [rbx+mobj.height]
        mov     [rbx+mobj.z], ecx
.chk:   mov     eax, [rbx+mobj.ceilingz]
        sub     eax, [rbx+mobj.floorz]
        xor     ecx, ecx
        cmp     eax, [rbx+mobj.height]
        setge   cl
        mov     eax, ecx
        pop     r13
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; P_HitSlideLine(ld)
P_HitSlideLine:
        push    rbx
        push    r12
        push    r13
        mov     rbx, rdi
        mov     eax, [rbx+line.slopetype]
        cmp     eax, ST_HORIZONTAL
        jne     .a
        mov     dword [tmymove], 0
        jmp     .ret
.a:     cmp     eax, ST_VERTICAL
        jne     .b
        mov     dword [tmxmove], 0
        jmp     .ret
.b:     mov     ecx, [slidemo]
        mov     edi, [rcx+mobj.x]
        mov     esi, [rcx+mobj.y]
        mov     rdx, rbx
        call    P_PointOnLineSide
        mov     r12d, eax
        xor     edi, edi
        xor     esi, esi
        mov     edx, [rbx+line.dx]
        mov     ecx, [rbx+line.dy]
        call    R_PointToAngle2
        cmp     r12d, 1
        jne     .c
        add     eax, ANG180
.c:     mov     r12d, eax               ; lineangle
        xor     edi, edi
        xor     esi, esi
        mov     edx, [tmxmove]
        mov     ecx, [tmymove]
        call    R_PointToAngle2
        sub     eax, r12d               ; deltaangle
        cmp     eax, ANG180
        jbe     .d
        add     eax, ANG180
.d:     shr     eax, ANGLETOFINESHIFT
        mov     r13d, eax
        shr     r12d, ANGLETOFINESHIFT
        mov     edi, [tmxmove]
        mov     esi, [tmymove]
        call    P_AproxDistance
        imul    dword [finecosine+r13*4]
        shrd    eax, edx, 16
        mov     ecx, eax                ; newlen
        imul    dword [finecosine+r12*4]
        shrd    eax, edx, 16
        mov     [tmxmove], eax
        mov     eax, ecx
        imul    dword [finesine+r12*4]
        shrd    eax, edx, 16
        mov     [tmymove], eax
.ret:   pop     r13
        pop     r12
        pop     rbx
        ret

; PTR_SlideTraverse(in) -> eax
PTR_SlideTraverse:
        push    rbx
        push    r12
        sub     rsp, 8
        mov     r12, rdi
        mov     ebx, [rdi+p1_intercept.d]
        test    dword [rbx+line.flags], ML_TWOSIDED
        jnz     .two
        mov     ecx, [slidemo]
        mov     edi, [rcx+mobj.x]
        mov     esi, [rcx+mobj.y]
        mov     rdx, rbx
        call    P_PointOnLineSide
        test    eax, eax
        jnz     .true
        jmp     .block
.two:   mov     rdi, rbx
        call    P_LineOpening
        mov     ecx, [slidemo]
        mov     eax, [openrange]
        cmp     eax, [rcx+mobj.height]
        jl      .block
        mov     eax, [opentop]
        sub     eax, [rcx+mobj.z]
        cmp     eax, [rcx+mobj.height]
        jl      .block
        mov     eax, [openbottom]
        sub     eax, [rcx+mobj.z]
        cmp     eax, 24*FRACUNIT
        jg      .block
.true:  mov     eax, 1
        jmp     .ret
.block: mov     eax, [r12+p1_intercept.frac]
        cmp     eax, [bestslidefrac]
        jge     .f
        mov     ecx, [bestslidefrac]
        mov     [secondslidefrac], ecx
        mov     ecx, [bestslideline]
        mov     [secondslideline], ecx
        mov     [bestslidefrac], eax
        mov     [bestslideline], ebx
.f:     xor     eax, eax
.ret:   add     rsp, 8
        pop     r12
        pop     rbx
        ret

; P_SlideMove(mo)
P_SlideMove:
        push    rbx
        push    rbp
        push    r12
        push    r13
        push    r14
        push    r15
        sub     rsp, 8
        mov     rbx, rdi
        mov     [slidemo], edi
        xor     r12d, r12d
.retry: inc     r12d
        cmp     r12d, 3
        je      .stairstep
        mov     eax, [rbx+mobj.x]
        mov     ecx, [rbx+mobj.radius]
        cmp     dword [rbx+mobj.momx], 0
        jle     .xneg
        lea     r13d, [rax+rcx]
        mov     r15d, eax
        sub     r15d, ecx
        jmp     .y
.xneg:  mov     r13d, eax
        sub     r13d, ecx
        lea     r15d, [rax+rcx]
.y:     mov     eax, [rbx+mobj.y]
        cmp     dword [rbx+mobj.momy], 0
        jle     .yneg
        lea     r14d, [rax+rcx]
        mov     ebp, eax
        sub     ebp, ecx
        jmp     .tr
.yneg:  mov     r14d, eax
        sub     r14d, ecx
        lea     ebp, [rax+rcx]
.tr:    mov     dword [bestslidefrac], FRACUNIT+1
        ; leadx, leady
        mov     edi, r13d
        mov     esi, r14d
        mov     edx, r13d
        add     edx, [rbx+mobj.momx]
        mov     ecx, r14d
        add     ecx, [rbx+mobj.momy]
        mov     r8d, P1_PT_ADDLINES
        lea     r9, [PTR_SlideTraverse]
        call    P_PathTraverse
        ; trailx, leady
        mov     edi, r15d
        mov     esi, r14d
        mov     edx, r15d
        add     edx, [rbx+mobj.momx]
        mov     ecx, r14d
        add     ecx, [rbx+mobj.momy]
        mov     r8d, P1_PT_ADDLINES
        lea     r9, [PTR_SlideTraverse]
        call    P_PathTraverse
        ; leadx, traily
        mov     edi, r13d
        mov     esi, ebp
        mov     edx, r13d
        add     edx, [rbx+mobj.momx]
        mov     ecx, ebp
        add     ecx, [rbx+mobj.momy]
        mov     r8d, P1_PT_ADDLINES
        lea     r9, [PTR_SlideTraverse]
        call    P_PathTraverse
        cmp     dword [bestslidefrac], FRACUNIT+1
        je      .stairstep
        mov     eax, [bestslidefrac]
        sub     eax, 0x800
        mov     [bestslidefrac], eax
        test    eax, eax
        jle     .rem
        mov     eax, [rbx+mobj.momx]
        imul    dword [bestslidefrac]
        shrd    eax, edx, 16
        add     eax, [rbx+mobj.x]
        mov     [rsp], eax
        mov     eax, [rbx+mobj.momy]
        imul    dword [bestslidefrac]
        shrd    eax, edx, 16
        add     eax, [rbx+mobj.y]
        mov     edx, eax
        mov     esi, [rsp]
        mov     rdi, rbx
        call    P_TryMove
        test    eax, eax
        jz      .stairstep
.rem:   mov     eax, [bestslidefrac]
        add     eax, 0x800
        mov     ecx, FRACUNIT
        sub     ecx, eax
        cmp     ecx, FRACUNIT
        jle     .r2
        mov     ecx, FRACUNIT
.r2:    mov     [bestslidefrac], ecx
        test    ecx, ecx
        jle     .ret
        mov     eax, [rbx+mobj.momx]
        imul    ecx
        shrd    eax, edx, 16
        mov     [tmxmove], eax
        mov     eax, [rbx+mobj.momy]
        imul    dword [bestslidefrac]
        shrd    eax, edx, 16
        mov     [tmymove], eax
        mov     edi, [bestslideline]
        call    P_HitSlideLine
        mov     eax, [tmxmove]
        mov     [rbx+mobj.momx], eax
        mov     ecx, [tmymove]
        mov     [rbx+mobj.momy], ecx
        mov     esi, [rbx+mobj.x]
        add     esi, eax
        mov     edx, [rbx+mobj.y]
        add     edx, ecx
        mov     rdi, rbx
        call    P_TryMove
        test    eax, eax
        jz      .retry
        jmp     .ret
.stairstep:
        mov     rdi, rbx
        mov     esi, [rbx+mobj.x]
        mov     edx, [rbx+mobj.y]
        add     edx, [rbx+mobj.momy]
        call    P_TryMove
        test    eax, eax
        jnz     .ret
        mov     rdi, rbx
        mov     esi, [rbx+mobj.x]
        add     esi, [rbx+mobj.momx]
        mov     edx, [rbx+mobj.y]
        call    P_TryMove
.ret:   add     rsp, 8
        pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbp
        pop     rbx
        ret

; PTR_AimTraverse(in) -> eax
PTR_AimTraverse:
        push    rbx
        push    r12
        push    r13
        mov     r12, rdi
        mov     ebx, [rdi+p1_intercept.d]
        cmp     dword [rdi+p1_intercept.isaline], 0
        je      .thing
        test    dword [rbx+line.flags], ML_TWOSIDED
        jz      .false
        mov     rdi, rbx
        call    P_LineOpening
        mov     eax, [openbottom]
        cmp     eax, [opentop]
        jge     .false
        mov     eax, [attackrange]
        imul    dword [r12+p1_intercept.frac]
        shrd    eax, edx, 16
        mov     r12d, eax               ; dist
        mov     ecx, [rbx+line.frontsector]
        mov     edx, [rbx+line.backsector]
        test    edx, edx
        jz      .fdiff
        mov     eax, [rcx+sector.floorheight]
        cmp     eax, [rdx+sector.floorheight]
        je      .ceil
.fdiff: mov     edi, [openbottom]
        sub     edi, [shootz]
        mov     esi, r12d
        call    FixedDiv
        cmp     eax, [bottomslope]
        jle     .ceil
        mov     [bottomslope], eax
.ceil:  mov     ecx, [rbx+line.frontsector]
        mov     edx, [rbx+line.backsector]
        test    edx, edx
        jz      .cdiff
        mov     eax, [rcx+sector.ceilingheight]
        cmp     eax, [rdx+sector.ceilingheight]
        je      .cmp
.cdiff: mov     edi, [opentop]
        sub     edi, [shootz]
        mov     esi, r12d
        call    FixedDiv
        cmp     eax, [topslope]
        jge     .cmp
        mov     [topslope], eax
.cmp:   mov     eax, [topslope]
        cmp     eax, [bottomslope]
        jle     .false
        jmp     .true
.thing: cmp     ebx, [shootthing]
        je      .true
        test    dword [rbx+mobj.flags], MF_SHOOTABLE
        jz      .true
        mov     eax, [attackrange]
        imul    dword [r12+p1_intercept.frac]
        shrd    eax, edx, 16
        mov     r12d, eax
        ; top slope first, then bottom (both FixedDiv, no side effects)
        mov     edi, [rbx+mobj.z]
        add     edi, [rbx+mobj.height]
        sub     edi, [shootz]
        mov     esi, r12d
        call    FixedDiv
        cmp     eax, [bottomslope]
        jl      .true
        mov     r13d, eax
        mov     edi, [rbx+mobj.z]
        sub     edi, [shootz]
        mov     esi, r12d
        call    FixedDiv
        cmp     eax, [topslope]
        jg      .true
        cmp     r13d, [topslope]
        jle     .a
        mov     r13d, [topslope]
.a:     cmp     eax, [bottomslope]
        jge     .b
        mov     eax, [bottomslope]
.b:     add     eax, r13d
        cdq
        sub     eax, edx
        sar     eax, 1
        mov     [aimslope], eax
        mov     [linetarget], ebx
.false: xor     eax, eax
        jmp     .ret
.true:  mov     eax, 1
.ret:   pop     r13
        pop     r12
        pop     rbx
        ret

; p1_HitPoint: r13d = frac -> r14d = x, r12d = y, r13d = z
p1_HitPoint:
        mov     eax, [trace+8]
        imul    r13d
        shrd    eax, edx, 16
        add     eax, [trace]
        mov     r14d, eax
        mov     eax, [trace+12]
        imul    r13d
        shrd    eax, edx, 16
        add     eax, [trace+4]
        mov     r12d, eax
        mov     eax, r13d
        imul    dword [attackrange]
        shrd    eax, edx, 16
        imul    dword [aimslope]
        shrd    eax, edx, 16
        add     eax, [shootz]
        mov     r13d, eax
        ret

; PTR_ShootTraverse(in) -> eax
PTR_ShootTraverse:
        push    rbx
        push    r12
        push    r13
        push    r14
        push    r15
        mov     r15, rdi
        mov     ebx, [rdi+p1_intercept.d]
        cmp     dword [rdi+p1_intercept.isaline], 0
        je      .thing
        cmp     dword [rbx+line.special], 0
        je      .ns
        mov     edi, [shootthing]
        mov     rsi, rbx
        call    P_ShootSpecialLine
.ns:    test    dword [rbx+line.flags], ML_TWOSIDED
        jz      .hitline
        mov     rdi, rbx
        call    P_LineOpening
        mov     eax, [attackrange]
        imul    dword [r15+p1_intercept.frac]
        shrd    eax, edx, 16
        mov     r12d, eax               ; dist
        mov     ecx, [rbx+line.frontsector]
        mov     edx, [rbx+line.backsector]
        test    edx, edx
        jz      .fdiff
        mov     eax, [rcx+sector.floorheight]
        cmp     eax, [rdx+sector.floorheight]
        je      .ceil
.fdiff: mov     edi, [openbottom]
        sub     edi, [shootz]
        mov     esi, r12d
        call    FixedDiv
        cmp     eax, [aimslope]
        jg      .hitline
.ceil:  mov     ecx, [rbx+line.frontsector]
        mov     edx, [rbx+line.backsector]
        test    edx, edx
        jz      .cdiff
        mov     eax, [rcx+sector.ceilingheight]
        cmp     eax, [rdx+sector.ceilingheight]
        je      .true
.cdiff: mov     edi, [opentop]
        sub     edi, [shootz]
        mov     esi, r12d
        call    FixedDiv
        cmp     eax, [aimslope]
        jl      .hitline
        jmp     .true
.hitline:
        mov     edi, 4*FRACUNIT
        mov     esi, [attackrange]
        call    FixedDiv
        mov     r13d, [r15+p1_intercept.frac]
        sub     r13d, eax
        call    p1_HitPoint
        mov     ecx, [rbx+line.frontsector]
        mov     edx, [skyflatnum]
        cmp     [rcx+sector.ceilingpic], edx
        jne     .puff
        cmp     r13d, [rcx+sector.ceilingheight]
        jg      .false
        mov     ecx, [rbx+line.backsector]
        test    ecx, ecx
        jz      .puff
        cmp     [rcx+sector.ceilingpic], edx
        je      .false
.puff:  mov     edi, r14d
        mov     esi, r12d
        mov     edx, r13d
        call    P_SpawnPuff
        jmp     .false
.thing: cmp     ebx, [shootthing]
        je      .true
        test    dword [rbx+mobj.flags], MF_SHOOTABLE
        jz      .true
        mov     eax, [attackrange]
        imul    dword [r15+p1_intercept.frac]
        shrd    eax, edx, 16
        mov     r12d, eax
        mov     edi, [rbx+mobj.z]
        add     edi, [rbx+mobj.height]
        sub     edi, [shootz]
        mov     esi, r12d
        call    FixedDiv
        cmp     eax, [aimslope]
        jl      .true
        mov     edi, [rbx+mobj.z]
        sub     edi, [shootz]
        mov     esi, r12d
        call    FixedDiv
        cmp     eax, [aimslope]
        jg      .true
        mov     edi, 10*FRACUNIT
        mov     esi, [attackrange]
        call    FixedDiv
        mov     r13d, [r15+p1_intercept.frac]
        sub     r13d, eax
        call    p1_HitPoint
        mov     edi, r14d
        mov     esi, r12d
        mov     edx, r13d
        test    dword [rbx+mobj.flags], MF_NOBLOOD
        jz      .blood
        call    P_SpawnPuff
        jmp     .dmg
.blood: mov     ecx, [la_damage]
        call    P_SpawnBlood
.dmg:   mov     ecx, [la_damage]
        test    ecx, ecx
        jz      .false
        mov     rdi, rbx
        mov     esi, [shootthing]
        mov     edx, esi
        call    P_DamageMobj
.false: xor     eax, eax
        jmp     .ret
.true:  mov     eax, 1
.ret:   pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; p1_AttackSetup(t1 = rdi, angle = esi, distance = edx)
; sets shootthing, shootz, attackrange; returns ecx = x2, edx = y2,
; edi = x1, esi = y1 for the trace.
p1_AttackSetup:
        mov     [shootthing], edi
        test    rdi, rdi
        jnz     .ok
        lea     rdi, [p1_nullmobj]
.ok:    mov     [attackrange], edx
        shr     esi, ANGLETOFINESHIFT
        sar     edx, FRACBITS
        mov     eax, edx
        imul    eax, [finecosine+rsi*4]
        add     eax, [rdi+mobj.x]
        mov     r8d, eax                ; x2
        imul    edx, [finesine+rsi*4]
        add     edx, [rdi+mobj.y]       ; y2
        mov     eax, [rdi+mobj.height]
        sar     eax, 1
        add     eax, [rdi+mobj.z]
        add     eax, 8*FRACUNIT
        mov     [shootz], eax
        mov     ecx, edx
        mov     edx, r8d
        mov     esi, [rdi+mobj.y]
        mov     edi, [rdi+mobj.x]
        ret

; P_AimLineAttack(t1, angle, distance) -> eax slope
P_AimLineAttack:
        call    p1_AttackSetup
        mov     dword [topslope], 100*FRACUNIT/160
        mov     dword [bottomslope], -100*FRACUNIT/160
        mov     dword [linetarget], 0
        mov     r8d, P1_PT_ADDLINES|P1_PT_ADDTHINGS
        lea     r9, [PTR_AimTraverse]
        call    P_PathTraverse
        xor     eax, eax
        cmp     dword [linetarget], 0
        je      .ret
        mov     eax, [aimslope]
.ret:   ret

; P_LineAttack(t1, angle, distance, slope, damage)
P_LineAttack:
        mov     [la_damage], r8d
        mov     [aimslope], ecx
        call    p1_AttackSetup
        mov     r8d, P1_PT_ADDLINES|P1_PT_ADDTHINGS
        lea     r9, [PTR_ShootTraverse]
        jmp     P_PathTraverse

; ---------------------------------------------------------------------
; PTR_UseTraverse(in) -> eax
PTR_UseTraverse:
        push    rbx
        mov     ebx, [rdi+p1_intercept.d]
        cmp     dword [rbx+line.special], 0
        jne     .sp
        mov     rdi, rbx
        call    P_LineOpening
        cmp     dword [openrange], 0
        jg      .true
        mov     edi, [usething]
        mov     esi, P1_sfx_noway
        call    S_StartSound
        jmp     .false
.sp:    mov     ecx, [usething]
        mov     edi, [rcx+mobj.x]
        mov     esi, [rcx+mobj.y]
        mov     rdx, rbx
        call    P_PointOnLineSide
        mov     edx, eax
        mov     edi, [usething]
        mov     rsi, rbx
        call    P_UseSpecialLine
.false: xor     eax, eax
        pop     rbx
        ret
.true:  mov     eax, 1
        pop     rbx
        ret

; P_UseLines(player)
P_UseLines:
        mov     ecx, [rdi+player.mo]
        mov     [usething], ecx
        mov     eax, [rcx+mobj.angle]
        shr     eax, ANGLETOFINESHIFT
        mov     edi, [rcx+mobj.x]
        mov     esi, [rcx+mobj.y]
        mov     edx, [finecosine+rax*4]
        shl     edx, 6
        add     edx, edi
        mov     ecx, [finesine+rax*4]
        shl     ecx, 6
        add     ecx, esi
        mov     r8d, P1_PT_ADDLINES
        lea     r9, [PTR_UseTraverse]
        jmp     P_PathTraverse

; ---------------------------------------------------------------------
; PIT_RadiusAttack(thing) -> eax
PIT_RadiusAttack:
        push    rbx
        push    r12
        sub     rsp, 8
        mov     rbx, rdi
        test    dword [rbx+mobj.flags], MF_SHOOTABLE
        jz      .true
        mov     eax, [rbx+mobj.type]
        cmp     eax, P1_MT_CYBORG
        je      .true
        cmp     eax, P1_MT_SPIDER
        je      .true
        mov     ecx, [bombspot]
        mov     eax, [rbx+mobj.x]
        sub     eax, [rcx+mobj.x]
        P1_ABS  eax, r8d
        mov     edx, [rbx+mobj.y]
        sub     edx, [rcx+mobj.y]
        P1_ABS  edx, r8d
        cmp     eax, edx
        jg      .k
        mov     eax, edx
.k:     sub     eax, [rbx+mobj.radius]
        sar     eax, FRACBITS
        test    eax, eax
        jns     .p
        xor     eax, eax
.p:     cmp     eax, [bombdamage]
        jge     .true
        mov     r12d, eax
        mov     rdi, rbx
        mov     esi, [bombspot]
        call    P_CheckSight
        test    eax, eax
        jz      .true
        mov     rdi, rbx
        mov     esi, [bombspot]
        mov     edx, [bombsource]
        mov     ecx, [bombdamage]
        sub     ecx, r12d
        call    P_DamageMobj
.true:  mov     eax, 1
        add     rsp, 8
        pop     r12
        pop     rbx
        ret

; P_RadiusAttack(spot, source, damage)
; The cells reach exactly damage units from the center (13.2 #6).
P_RadiusAttack:
        push    rbx
        push    rbp
        push    r12
        push    r13
        push    r14
        push    r15
        sub     rsp, 8
        mov     [bombspot], edi
        mov     [bombsource], esi
        mov     [bombdamage], edx
        mov     ecx, edx
        shl     ecx, FRACBITS
        mov     eax, [rdi+mobj.y]
        add     eax, ecx
        sub     eax, [bmaporgy]
        sar     eax, MAPBLOCKSHIFT
        mov     r13d, eax               ; yh
        mov     eax, [rdi+mobj.y]
        sub     eax, ecx
        sub     eax, [bmaporgy]
        sar     eax, MAPBLOCKSHIFT
        mov     r12d, eax               ; yl
        mov     eax, [rdi+mobj.x]
        add     eax, ecx
        sub     eax, [bmaporgx]
        sar     eax, MAPBLOCKSHIFT
        mov     r15d, eax               ; xh
        mov     eax, [rdi+mobj.x]
        sub     eax, ecx
        sub     eax, [bmaporgx]
        sar     eax, MAPBLOCKSHIFT
        mov     r14d, eax               ; xl
        mov     ebp, r12d
.y:     cmp     ebp, r13d
        jg      .done
        mov     ebx, r14d
.x:     cmp     ebx, r15d
        jg      .yn
        mov     edi, ebx
        mov     esi, ebp
        lea     rdx, [PIT_RadiusAttack]
        call    P_BlockThingsIterator
        inc     ebx
        jmp     .x
.yn:    inc     ebp
        jmp     .y
.done:  add     rsp, 8
        pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbp
        pop     rbx
        ret

; ---------------------------------------------------------------------
; PIT_ChangeSector(thing) -> eax
PIT_ChangeSector:
        push    rbx
        push    r12
        sub     rsp, 8
        mov     rbx, rdi
        call    P_ThingHeightClip
        test    eax, eax
        jnz     .true
        cmp     dword [rbx+mobj.health], 0
        jg      .alive
        mov     rdi, rbx
        mov     esi, P1_S_GIBS
        call    P_SetMobjState
        cmp     dword [gameversion], exe_doom_1_2
        je      .keep
        and     dword [rbx+mobj.flags], ~MF_SOLID
.keep:  mov     dword [rbx+mobj.height], 0
        mov     dword [rbx+mobj.radius], 0
        jmp     .true
.alive: mov     eax, [rbx+mobj.flags]
        test    eax, MF_DROPPED
        jz      .nd
        mov     rdi, rbx
        call    P_RemoveMobj
        jmp     .true
.nd:    test    eax, MF_SHOOTABLE
        jz      .true
        mov     dword [nofit], 1
        cmp     dword [crushchange], 0
        je      .true
        test    dword [leveltime], 3
        jnz     .true
        mov     rdi, rbx
        xor     esi, esi
        xor     edx, edx
        mov     ecx, 10
        call    P_DamageMobj
        mov     edi, [rbx+mobj.x]
        mov     esi, [rbx+mobj.y]
        mov     edx, [rbx+mobj.height]
        mov     eax, edx
        shr     eax, 31
        add     edx, eax
        sar     edx, 1
        add     edx, [rbx+mobj.z]
        mov     ecx, P1_MT_BLOOD
        call    P_SpawnMobj
        mov     rbx, rax
        call    P_Random
        mov     r12d, eax
        call    P_Random
        sub     r12d, eax
        shl     r12d, 12
        mov     [rbx+mobj.momx], r12d
        call    P_Random
        mov     r12d, eax
        call    P_Random
        sub     r12d, eax
        shl     r12d, 12
        mov     [rbx+mobj.momy], r12d
.true:  mov     eax, 1
        add     rsp, 8
        pop     r12
        pop     rbx
        ret

; P_ChangeSector(sector, crunch) -> eax nofit
P_ChangeSector:
        mov     dword [nofit], 0
        mov     [crushchange], esi
        mov     eax, edi
        mov     edi, [rax+sector.blockbox+BOXLEFT*4]
        mov     esi, [rax+sector.blockbox+BOXRIGHT*4]
        mov     edx, [rax+sector.blockbox+BOXBOTTOM*4]
        mov     ecx, [rax+sector.blockbox+BOXTOP*4]
        lea     r8, [PIT_ChangeSector]
        lea     r9, [P_BlockThingsIterator]
        call    p1_BoxIter
        mov     eax, [nofit]
        ret
