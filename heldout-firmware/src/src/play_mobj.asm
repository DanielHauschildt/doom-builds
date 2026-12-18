; =====================================================================
; play_mobj.asm -- p_mobj.c (module p1_)
; =====================================================================


section .bss
alignb 4
itemrespawnque:  resb P1_ITEMQUESIZE*mapthing_size
itemrespawntime: resd P1_ITEMQUESIZE
iquehead:        resd 1
iquetail:        resd 1

section .data
p1_str_statecycle: db "P_SetMobjState: Infinite state cycle detected", 0
p1_str_unknownthing: db "P_SpawnMapThing: Unknown type", 0
p1_str_unknownitem: db "P_RespawnSpecials: Failed to find mobj type", 0

section .text

; p1_ThingAngle: eax = angle in degrees -> eax = ANG45*(deg/45)
p1_ThingAngle:
        cdq
        mov     ecx, 45
        idiv    ecx
        shl     eax, 29
        ret

; p1_CopyMapthing: rsi = src, rdi = dst (5 dwords)
p1_CopyMapthing:
        mov     eax, [rsi]
        mov     [rdi], eax
        mov     eax, [rsi+4]
        mov     [rdi+4], eax
        mov     eax, [rsi+8]
        mov     [rdi+8], eax
        mov     eax, [rsi+12]
        mov     [rdi+12], eax
        mov     eax, [rsi+16]
        mov     [rdi+16], eax
        ret

; p1_FindType: edi = doomednum -> eax = type index or -1
p1_FindType:
        xor     eax, eax
        lea     rcx, [mobjinfo]
.l:     cmp     eax, NUMMOBJTYPES
        jge     .none
        cmp     edi, [rcx+mobjinfo_t.doomednum]
        je      .ret
        inc     eax
        add     rcx, mobjinfo_t_size
        jmp     .l
.none:  mov     eax, -1
.ret:   ret

; p1_ShortenTics: rdi = mobj ; tics -= P_Random()&3, at least 1
p1_ShortenTics:
        push    rbx
        mov     rbx, rdi
        call    P_Random
        and     eax, 3
        sub     [rbx+mobj.tics], eax
        cmp     dword [rbx+mobj.tics], 1
        jge     .ok
        mov     dword [rbx+mobj.tics], 1
.ok:    pop     rbx
        ret

; ---------------------------------------------------------------------
; P_SetMobjState(mobj, state) -> eax
P_SetMobjState:
        push    rbx
        push    r12
        push    r13
        mov     rbx, rdi
        mov     r12d, esi
        xor     r13d, r13d
.loop:  test    r12d, r12d
        jnz     .set
        mov     dword [rbx+mobj.state], 0
        mov     rdi, rbx
        call    P_RemoveMobj
        xor     eax, eax
        jmp     .ret
.set:   inc     r13d
        cmp     r13d, 100000
        ja      .err
        mov     eax, r12d
        shl     rax, 5
        lea     rcx, [states+rax]
        mov     [rbx+mobj.state], ecx
        mov     eax, [rcx+state_t.tics]
        mov     [rbx+mobj.tics], eax
        mov     eax, [rcx+state_t.sprite]
        mov     [rbx+mobj.sprite], eax
        mov     eax, [rcx+state_t.frame]
        mov     [rbx+mobj.frame], eax
        mov     r12d, [rcx+state_t.nextstate]
        mov     eax, [rcx+state_t.action]
        test    eax, eax
        jz      .chk
        mov     rdi, rbx
        call    rax
.chk:   cmp     dword [rbx+mobj.tics], 0
        je      .loop
        mov     eax, 1
.ret:   pop     r13
        pop     r12
        pop     rbx
        ret
.err:   lea     rdi, [p1_str_statecycle]
        call    I_Error

; ---------------------------------------------------------------------
; P_ExplodeMissile(mo)
P_ExplodeMissile:
        push    rbx
        mov     rbx, rdi
        xor     eax, eax
        mov     [rbx+mobj.momx], eax
        mov     [rbx+mobj.momy], eax
        mov     [rbx+mobj.momz], eax
        mov     eax, [rbx+mobj.type]
        imul    eax, eax, mobjinfo_t_size
        mov     esi, [mobjinfo+rax+mobjinfo_t.deathstate]
        call    P_SetMobjState
        mov     rdi, rbx
        call    p1_ShortenTics
        and     dword [rbx+mobj.flags], ~MF_MISSILE
        mov     eax, [rbx+mobj.info]
        mov     esi, [rax+mobjinfo_t.deathsound]
        test    esi, esi
        jz      .ret
        mov     rdi, rbx
        call    S_StartSound
.ret:   pop     rbx
        ret

; ---------------------------------------------------------------------
; P_XYMovement(mo)
P_XYMovement:
        push    rbx
        push    rbp
        push    r12
        push    r13
        push    r14
        push    r15
        sub     rsp, 8
        mov     rbx, rdi
        mov     eax, [rbx+mobj.momx]
        or      eax, [rbx+mobj.momy]
        jnz     .move
        test    dword [rbx+mobj.flags], MF_SKULLFLY
        jz      .ret
        and     dword [rbx+mobj.flags], ~MF_SKULLFLY
        xor     eax, eax
        mov     [rbx+mobj.momx], eax
        mov     [rbx+mobj.momy], eax
        mov     [rbx+mobj.momz], eax
        mov     eax, [rbx+mobj.info]
        mov     esi, [rax+mobjinfo_t.spawnstate]
        mov     rdi, rbx
        call    P_SetMobjState
        jmp     .ret
.move:  mov     ebp, [rbx+mobj.player]
        mov     eax, [rbx+mobj.momx]
        cmp     eax, MAXMOVE
        jle     .x1
        mov     eax, MAXMOVE
        jmp     .x2
.x1:    cmp     eax, -MAXMOVE
        jge     .x2
        mov     eax, -MAXMOVE
.x2:    mov     [rbx+mobj.momx], eax
        mov     r12d, eax
        mov     eax, [rbx+mobj.momy]
        cmp     eax, MAXMOVE
        jle     .y1
        mov     eax, MAXMOVE
        jmp     .y2
.y1:    cmp     eax, -MAXMOVE
        jge     .y2
        mov     eax, -MAXMOVE
.y2:    mov     [rbx+mobj.momy], eax
        mov     r13d, eax
.do:    cmp     r12d, MAXMOVE/2
        jg      .half
        cmp     r13d, MAXMOVE/2
        jg      .half
        mov     r14d, [rbx+mobj.x]
        add     r14d, r12d
        mov     r15d, [rbx+mobj.y]
        add     r15d, r13d
        xor     r12d, r12d
        xor     r13d, r13d
        jmp     .try
.half:  mov     eax, r12d
        cdq
        sub     eax, edx
        sar     eax, 1
        add     eax, [rbx+mobj.x]
        mov     r14d, eax
        mov     eax, r13d
        cdq
        sub     eax, edx
        sar     eax, 1
        add     eax, [rbx+mobj.y]
        mov     r15d, eax
        sar     r12d, 1
        sar     r13d, 1
.try:   mov     rdi, rbx
        mov     esi, r14d
        mov     edx, r15d
        call    P_TryMove
        test    eax, eax
        jnz     .cont
        cmp     dword [rbx+mobj.player], 0
        je      .nopl
        mov     rdi, rbx
        call    P_SlideMove
        jmp     .cont
.nopl:  test    dword [rbx+mobj.flags], MF_MISSILE
        jz      .stop
        mov     eax, [ceilingline]
        test    eax, eax
        jz      .expl
        mov     eax, [rax+line.backsector]
        test    eax, eax
        jz      .expl
        mov     ecx, [skyflatnum]
        cmp     [rax+sector.ceilingpic], ecx
        jne     .expl
        mov     rdi, rbx
        call    P_RemoveMobj
        jmp     .ret
.expl:  mov     rdi, rbx
        call    P_ExplodeMissile
        jmp     .cont
.stop:  mov     dword [rbx+mobj.momx], 0
        mov     dword [rbx+mobj.momy], 0
.cont:  mov     eax, r12d
        or      eax, r13d
        jnz     .do
        ; slowing down
        test    ebp, ebp
        jz      .np
        test    dword [rbp+player.cheats], CF_NOMOMENTUM
        jz      .np
        mov     dword [rbx+mobj.momx], 0
        mov     dword [rbx+mobj.momy], 0
        jmp     .ret
.np:    mov     eax, [rbx+mobj.flags]
        test    eax, MF_MISSILE|MF_SKULLFLY
        jnz     .ret
        mov     ecx, [rbx+mobj.z]
        cmp     ecx, [rbx+mobj.floorz]
        jg      .ret
        test    eax, MF_CORPSE
        jz      .stopchk
        mov     ecx, [rbx+mobj.momx]
        cmp     ecx, FRACUNIT/4
        jg      .corpse
        cmp     ecx, -FRACUNIT/4
        jl      .corpse
        mov     ecx, [rbx+mobj.momy]
        cmp     ecx, FRACUNIT/4
        jg      .corpse
        cmp     ecx, -FRACUNIT/4
        jl      .corpse
        jmp     .stopchk
.corpse:
        mov     eax, [rbx+mobj.subsector]
        mov     eax, [rax+subsector.sector]
        mov     eax, [rax+sector.floorheight]
        cmp     eax, [rbx+mobj.floorz]
        jne     .ret
.stopchk:
        mov     eax, [rbx+mobj.momx]
        cmp     eax, -P1_STOPSPEED
        jle     .fric
        cmp     eax, P1_STOPSPEED
        jge     .fric
        mov     eax, [rbx+mobj.momy]
        cmp     eax, -P1_STOPSPEED
        jle     .fric
        cmp     eax, P1_STOPSPEED
        jge     .fric
        test    ebp, ebp
        jz      .halt
        cmp     byte [rbp+player.cmd+ticcmd.forwardmove], 0
        jne     .fric
        cmp     byte [rbp+player.cmd+ticcmd.sidemove], 0
        jne     .fric
        mov     eax, [rbp+player.mo]
        mov     ecx, [rax+mobj.state]
        sub     ecx, states + P1_S_PLAY_RUN1*state_t_size
        cmp     ecx, 4*state_t_size
        jae     .halt
        mov     rdi, rax
        mov     esi, P1_S_PLAY
        call    P_SetMobjState
.halt:  mov     dword [rbx+mobj.momx], 0
        mov     dword [rbx+mobj.momy], 0
        jmp     .ret
.fric:  mov     eax, [rbx+mobj.momx]
        mov     ecx, P1_FRICTION
        imul    ecx
        shrd    eax, edx, 16
        mov     [rbx+mobj.momx], eax
        mov     eax, [rbx+mobj.momy]
        imul    ecx
        shrd    eax, edx, 16
        mov     [rbx+mobj.momy], eax
.ret:   add     rsp, 8
        pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbp
        pop     rbx
        ret

; ---------------------------------------------------------------------
; P_ZMovement(mo)
P_ZMovement:
        push    rbx
        push    r12
        sub     rsp, 8
        mov     rbx, rdi
        mov     ecx, [rbx+mobj.player]
        test    ecx, ecx
        jz      .a
        mov     eax, [rbx+mobj.z]
        mov     edx, [rbx+mobj.floorz]
        cmp     eax, edx
        jge     .a
        sub     edx, eax
        sub     [rcx+player.viewheight], edx
        mov     eax, VIEWHEIGHT
        sub     eax, [rcx+player.viewheight]
        sar     eax, 3
        mov     [rcx+player.deltaviewheight], eax
.a:     mov     eax, [rbx+mobj.momz]
        add     [rbx+mobj.z], eax
        mov     eax, [rbx+mobj.flags]
        test    eax, MF_FLOAT
        jz      .b
        mov     r12d, [rbx+mobj.target]
        test    r12d, r12d
        jz      .b
        test    eax, MF_SKULLFLY|MF_INFLOAT
        jnz     .b
        mov     edi, [rbx+mobj.x]
        sub     edi, [r12+mobj.x]
        mov     esi, [rbx+mobj.y]
        sub     esi, [r12+mobj.y]
        call    P_AproxDistance
        mov     ecx, [rbx+mobj.height]
        sar     ecx, 1
        add     ecx, [r12+mobj.z]
        sub     ecx, [rbx+mobj.z]       ; delta
        test    ecx, ecx
        jz      .b
        jns     .pos
        lea     edx, [rcx+rcx*2]
        neg     edx
        cmp     eax, edx
        jge     .b
        sub     dword [rbx+mobj.z], 4*FRACUNIT
        jmp     .b
.pos:   lea     edx, [rcx+rcx*2]
        cmp     eax, edx
        jge     .b
        add     dword [rbx+mobj.z], 4*FRACUNIT
.b:     mov     eax, [rbx+mobj.z]
        cmp     eax, [rbx+mobj.floorz]
        jg      .air
        ; ---- on or below the floor
        cmp     dword [gameversion], exe_ultimate
        jl      .n1
        test    dword [rbx+mobj.flags], MF_SKULLFLY
        jz      .n1
        neg     dword [rbx+mobj.momz]
.n1:    mov     eax, [rbx+mobj.momz]
        test    eax, eax
        jns     .n2
        mov     ecx, [rbx+mobj.player]
        test    ecx, ecx
        jz      .n3
        cmp     eax, -GRAVITY*8
        jge     .n3
        sar     eax, 3
        mov     [rcx+player.deltaviewheight], eax
        mov     rdi, rbx
        mov     esi, P1_sfx_oof
        call    S_StartSound
.n3:    mov     dword [rbx+mobj.momz], 0
.n2:    mov     eax, [rbx+mobj.floorz]
        mov     [rbx+mobj.z], eax
        cmp     dword [gameversion], exe_ultimate
        jge     .n4
        test    dword [rbx+mobj.flags], MF_SKULLFLY
        jz      .n4
        neg     dword [rbx+mobj.momz]
.n4:    mov     eax, [rbx+mobj.flags]
        test    eax, MF_MISSILE
        jz      .ceil
        test    eax, MF_NOCLIP
        jnz     .ceil
        mov     rdi, rbx
        call    P_ExplodeMissile
        jmp     .ret
.air:   test    dword [rbx+mobj.flags], MF_NOGRAVITY
        jnz     .ceil
        cmp     dword [rbx+mobj.momz], 0
        jne     .g1
        mov     dword [rbx+mobj.momz], -GRAVITY*2
        jmp     .ceil
.g1:    sub     dword [rbx+mobj.momz], GRAVITY
.ceil:  mov     eax, [rbx+mobj.z]
        add     eax, [rbx+mobj.height]
        cmp     eax, [rbx+mobj.ceilingz]
        jle     .ret
        cmp     dword [rbx+mobj.momz], 0
        jle     .c1
        mov     dword [rbx+mobj.momz], 0
.c1:    mov     eax, [rbx+mobj.ceilingz]
        sub     eax, [rbx+mobj.height]
        mov     [rbx+mobj.z], eax
        mov     eax, [rbx+mobj.flags]
        test    eax, MF_SKULLFLY
        jz      .c2
        neg     dword [rbx+mobj.momz]
.c2:    test    eax, MF_MISSILE
        jz      .ret
        test    eax, MF_NOCLIP
        jnz     .ret
        mov     rdi, rbx
        call    P_ExplodeMissile
.ret:   add     rsp, 8
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; p1_FloorAt: edi = x, esi = y -> eax = floor height of the sector there
p1_FloorAt:
        call    R_PointInSubsector
        mov     eax, [rax+subsector.sector]
        mov     eax, [rax+sector.floorheight]
        ret

; p1_SpawnFog: edi = x, esi = y, edx = sound
p1_SpawnFog:
        push    rbx
        push    r12
        push    r13
        push    r14
        sub     rsp, 8
        mov     r12d, edi
        mov     r13d, esi
        mov     r14d, edx
        mov     ebx, ecx                ; type
        call    p1_FloorAt
        mov     edx, eax
        mov     edi, r12d
        mov     esi, r13d
        mov     ecx, ebx
        call    P_SpawnMobj
        mov     rdi, rax
        mov     esi, r14d
        call    S_StartSound
        add     rsp, 8
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; P_NightmareRespawn(mobj)
P_NightmareRespawn:
        push    rbx
        push    r12
        push    r13
        push    r14
        sub     rsp, 8
        mov     rbx, rdi
        mov     r12d, [rbx+mobj.spawnpoint+mapthing.x]
        shl     r12d, FRACBITS
        mov     r13d, [rbx+mobj.spawnpoint+mapthing.y]
        shl     r13d, FRACBITS
        mov     esi, r12d
        mov     edx, r13d
        call    P_CheckPosition
        test    eax, eax
        jz      .ret
        mov     edi, [rbx+mobj.x]
        mov     esi, [rbx+mobj.y]
        mov     edx, P1_sfx_telept
        mov     ecx, P1_MT_TFOG
        call    p1_SpawnFog
        mov     edi, r12d
        mov     esi, r13d
        mov     edx, P1_sfx_telept
        mov     ecx, P1_MT_TFOG
        call    p1_SpawnFog
        mov     eax, [rbx+mobj.info]
        mov     edx, ONFLOORZ
        test    dword [rax+mobjinfo_t.flags], MF_SPAWNCEILING
        jz      .f
        mov     edx, ONCEILINGZ
.f:     mov     edi, r12d
        mov     esi, r13d
        mov     ecx, [rbx+mobj.type]
        call    P_SpawnMobj
        mov     r14, rax
        lea     rsi, [rbx+mobj.spawnpoint]
        lea     rdi, [r14+mobj.spawnpoint]
        call    p1_CopyMapthing
        mov     eax, [rbx+mobj.spawnpoint+mapthing.angle]
        call    p1_ThingAngle
        mov     [r14+mobj.angle], eax
        test    dword [rbx+mobj.spawnpoint+mapthing.options], 8
        jz      .na
        or      dword [r14+mobj.flags], MF_AMBUSH
.na:    mov     dword [r14+mobj.reactiontime], 18
        mov     rdi, rbx
        call    P_RemoveMobj
.ret:   add     rsp, 8
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; P_MobjThinker(mobj)
P_MobjThinker:
        push    rbx
        mov     rbx, rdi
        mov     eax, [rbx+mobj.momx]
        or      eax, [rbx+mobj.momy]
        jnz     .xy
        test    dword [rbx+mobj.flags], MF_SKULLFLY
        jz      .z
.xy:    mov     rdi, rbx
        call    P_XYMovement
        cmp     dword [rbx+thinker.function], -1
        je      .ret
.z:     mov     eax, [rbx+mobj.z]
        cmp     eax, [rbx+mobj.floorz]
        jne     .zm
        cmp     dword [rbx+mobj.momz], 0
        je      .tics
.zm:    mov     rdi, rbx
        call    P_ZMovement
        cmp     dword [rbx+thinker.function], -1
        je      .ret
.tics:  mov     eax, [rbx+mobj.tics]
        cmp     eax, -1
        je      .resp
        dec     eax
        mov     [rbx+mobj.tics], eax
        jnz     .ret
        mov     eax, [rbx+mobj.state]
        mov     esi, [rax+state_t.nextstate]
        mov     rdi, rbx
        call    P_SetMobjState
        jmp     .ret
.resp:  test    dword [rbx+mobj.flags], MF_COUNTKILL
        jz      .ret
        cmp     dword [respawnmonsters], 0
        je      .ret
        inc     dword [rbx+mobj.movecount]
        cmp     dword [rbx+mobj.movecount], 12*35
        jl      .ret
        test    dword [leveltime], 31
        jnz     .ret
        call    P_Random
        cmp     eax, 4
        jg      .ret
        mov     rdi, rbx
        call    P_NightmareRespawn
.ret:   pop     rbx
        ret

; ---------------------------------------------------------------------
; P_SpawnMobj(x, y, z, type) -> rax
P_SpawnMobj:
        push    rbx
        push    r12
        push    r13
        push    r14
        push    r15
        mov     r12d, edi
        mov     r13d, esi
        mov     r14d, edx
        mov     r15d, ecx
        mov     edi, mobj_size
        call    Z_MallocLevel
        mov     rbx, rax
        mov     [rbx+mobj.type], r15d
        imul    eax, r15d, mobjinfo_t_size
        lea     rcx, [mobjinfo+rax]
        mov     [rbx+mobj.info], ecx
        mov     [rbx+mobj.x], r12d
        mov     [rbx+mobj.y], r13d
        mov     eax, [rcx+mobjinfo_t.radius]
        mov     [rbx+mobj.radius], eax
        mov     eax, [rcx+mobjinfo_t.height]
        mov     [rbx+mobj.height], eax
        mov     eax, [rcx+mobjinfo_t.flags]
        mov     [rbx+mobj.flags], eax
        mov     eax, [rcx+mobjinfo_t.spawnhealth]
        mov     [rbx+mobj.health], eax
        cmp     dword [gameskill], sk_nightmare
        je      .nm
        mov     eax, [rcx+mobjinfo_t.reactiontime]
        mov     [rbx+mobj.reactiontime], eax
.nm:    call    P_Random
        and     eax, MAXPLAYERS-1
        mov     [rbx+mobj.lastlook], eax
        mov     ecx, [rbx+mobj.info]
        mov     eax, [rcx+mobjinfo_t.spawnstate]
        shl     rax, 5
        lea     rdx, [states+rax]
        mov     [rbx+mobj.state], edx
        mov     eax, [rdx+state_t.tics]
        mov     [rbx+mobj.tics], eax
        mov     eax, [rdx+state_t.sprite]
        mov     [rbx+mobj.sprite], eax
        mov     eax, [rdx+state_t.frame]
        mov     [rbx+mobj.frame], eax
        mov     rdi, rbx
        call    P_SetThingPosition
        mov     eax, [rbx+mobj.subsector]
        mov     eax, [rax+subsector.sector]
        mov     ecx, [rax+sector.floorheight]
        mov     [rbx+mobj.floorz], ecx
        mov     edx, [rax+sector.ceilingheight]
        mov     [rbx+mobj.ceilingz], edx
        cmp     r14d, ONFLOORZ
        jne     .c
        mov     [rbx+mobj.z], ecx
        jmp     .t
.c:     cmp     r14d, ONCEILINGZ
        jne     .g
        mov     eax, [rbx+mobj.info]
        sub     edx, [rax+mobjinfo_t.height]
        mov     [rbx+mobj.z], edx
        jmp     .t
.g:     mov     [rbx+mobj.z], r14d
.t:     mov     dword [rbx+thinker.function], P_MobjThinker
        mov     rdi, rbx
        call    P_AddThinker
        mov     rax, rbx
        pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; P_RemoveMobj(mobj)
P_RemoveMobj:
        push    rbx
        mov     rbx, rdi
        mov     eax, [rbx+mobj.flags]
        test    eax, MF_SPECIAL
        jz      .u
        test    eax, MF_DROPPED
        jnz     .u
        mov     eax, [rbx+mobj.type]
        cmp     eax, P1_MT_INV
        je      .u
        cmp     eax, P1_MT_INS
        je      .u
        mov     ecx, [iquehead]
        imul    edi, ecx, mapthing_size
        lea     rdi, [itemrespawnque+rdi]
        lea     rsi, [rbx+mobj.spawnpoint]
        call    p1_CopyMapthing
        mov     ecx, [iquehead]
        mov     eax, [leveltime]
        mov     [itemrespawntime+rcx*4], eax
        inc     ecx
        and     ecx, P1_ITEMQUESIZE-1
        mov     [iquehead], ecx
        cmp     ecx, [iquetail]
        jne     .u
        mov     eax, [iquetail]
        inc     eax
        and     eax, P1_ITEMQUESIZE-1
        mov     [iquetail], eax
.u:     mov     rdi, rbx
        call    P_UnsetThingPosition
        mov     rdi, rbx
        call    S_StopSound
        mov     dword [rbx+mobj.removed], 1
        mov     rdi, rbx
        call    P_RemoveThinker
        pop     rbx
        ret

; P_RespawnSpecials()
P_RespawnSpecials:
        cmp     dword [deathmatch], 2
        jne     .r0
        mov     eax, [iquetail]
        cmp     eax, [iquehead]
        je      .r0
        mov     ecx, [leveltime]
        sub     ecx, [itemrespawntime+rax*4]
        cmp     ecx, 30*35
        jl      .r0
        push    rbx
        push    r12
        push    r13
        push    r14
        push    r15
        imul    eax, eax, mapthing_size
        lea     rbx, [itemrespawnque+rax]
        mov     r12d, [rbx+mapthing.x]
        shl     r12d, FRACBITS
        mov     r13d, [rbx+mapthing.y]
        shl     r13d, FRACBITS
        mov     edi, r12d
        mov     esi, r13d
        mov     edx, P1_sfx_itmbk
        mov     ecx, P1_MT_IFOG
        call    p1_SpawnFog
        mov     edi, [rbx+mapthing.type]
        call    p1_FindType
        cmp     eax, -1
        je      .err
        mov     r14d, eax
        imul    eax, eax, mobjinfo_t_size
        mov     edx, ONFLOORZ
        test    dword [mobjinfo+rax+mobjinfo_t.flags], MF_SPAWNCEILING
        jz      .f
        mov     edx, ONCEILINGZ
.f:     mov     edi, r12d
        mov     esi, r13d
        mov     ecx, r14d
        call    P_SpawnMobj
        mov     r15, rax
        mov     rsi, rbx
        lea     rdi, [r15+mobj.spawnpoint]
        call    p1_CopyMapthing
        mov     eax, [rbx+mapthing.angle]
        call    p1_ThingAngle
        mov     [r15+mobj.angle], eax
        mov     eax, [iquetail]
        inc     eax
        and     eax, P1_ITEMQUESIZE-1
        mov     [iquetail], eax
        pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
.r0:    ret
.err:   lea     rdi, [p1_str_unknownitem]
        call    I_Error

; ---------------------------------------------------------------------
; P_SpawnPlayer(mthing)
P_SpawnPlayer:
        push    rbx
        push    r12
        push    r13
        push    r14
        sub     rsp, 8
        mov     rbx, rdi
        mov     eax, [rbx+mapthing.type]
        dec     eax
        cmp     eax, MAXPLAYERS-1
        ja      .ret
        cmp     dword [playeringame+rax*4], 0
        je      .ret
        mov     r13d, eax
        imul    eax, eax, player_size
        lea     r12, [players+rax]
        cmp     dword [r12+player.playerstate], PST_REBORN
        jne     .a
        mov     edi, r13d
        call    G_PlayerReborn
.a:     mov     edi, [rbx+mapthing.x]
        shl     edi, FRACBITS
        mov     esi, [rbx+mapthing.y]
        shl     esi, FRACBITS
        mov     edx, ONFLOORZ
        xor     ecx, ecx                ; MT_PLAYER
        call    P_SpawnMobj
        mov     r14, rax
        mov     eax, r13d
        shl     eax, MF_TRANSSHIFT
        or      [r14+mobj.flags], eax
        mov     eax, [rbx+mapthing.angle]
        call    p1_ThingAngle
        mov     [r14+mobj.angle], eax
        mov     [r14+mobj.player], r12d
        mov     eax, [r12+player.health]
        mov     [r14+mobj.health], eax
        mov     [r12+player.mo], r14d
        xor     eax, eax
        mov     dword [r12+player.playerstate], PST_LIVE
        mov     [r12+player.refire], eax
        mov     [r12+player.message], eax
        mov     [r12+player.damagecount], eax
        mov     [r12+player.bonuscount], eax
        mov     [r12+player.extralight], eax
        mov     [r12+player.fixedcolormap], eax
        mov     dword [r12+player.viewheight], VIEWHEIGHT
        mov     rdi, r12
        call    P_SetupPsprites
        cmp     dword [deathmatch], 0
        je      .b
        xor     eax, eax
.cards: mov     dword [r12+player.cards+rax*4], 1
        inc     eax
        cmp     eax, NUMCARDS
        jl      .cards
.b:     cmp     r13d, [consoleplayer]
        jne     .ret
        call    ST_Start
        call    HU_Start
.ret:   add     rsp, 8
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; P_SpawnMapThing(mthing)
P_SpawnMapThing:
        push    rbx
        push    r12
        push    r13
        mov     rbx, rdi
        mov     eax, [rbx+mapthing.type]
        cmp     eax, 11
        jne     .n11
        mov     edi, [deathmatch_p]
        cmp     edi, deathmatchstarts + 10*mapthing_size
        jae     .ret
        mov     rsi, rbx
        call    p1_CopyMapthing
        add     dword [deathmatch_p], mapthing_size
        jmp     .ret
.n11:   test    eax, eax
        jle     .ret
        cmp     eax, 4
        jg      .n4
        dec     eax
        imul    eax, eax, mapthing_size
        lea     rdi, [playerstarts+rax]
        mov     rsi, rbx
        call    p1_CopyMapthing
        cmp     dword [deathmatch], 0
        jne     .ret
        mov     rdi, rbx
        call    P_SpawnPlayer
        jmp     .ret
.n4:    cmp     dword [netgame], 0
        jne     .s
        test    dword [rbx+mapthing.options], 16
        jnz     .ret
.s:     mov     ecx, [gameskill]
        cmp     ecx, sk_baby
        jne     .s1
        mov     eax, 1
        jmp     .s3
.s1:    cmp     ecx, sk_nightmare
        jne     .s2
        mov     eax, 4
        jmp     .s3
.s2:    dec     ecx
        mov     eax, 1
        shl     eax, cl
.s3:    test    [rbx+mapthing.options], eax
        jz      .ret
        mov     edi, [rbx+mapthing.type]
        call    p1_FindType
        cmp     eax, -1
        je      .err
        mov     r12d, eax
        imul    eax, eax, mobjinfo_t_size
        mov     r13d, [mobjinfo+rax+mobjinfo_t.flags]
        cmp     dword [deathmatch], 0
        je      .d
        test    r13d, MF_NOTDMATCH
        jnz     .ret
.d:     cmp     dword [nomonsters], 0
        je      .m
        cmp     r12d, P1_MT_SKULL
        je      .ret
        test    r13d, MF_COUNTKILL
        jnz     .ret
.m:     mov     edx, ONFLOORZ
        test    r13d, MF_SPAWNCEILING
        jz      .z
        mov     edx, ONCEILINGZ
.z:     mov     edi, [rbx+mapthing.x]
        shl     edi, FRACBITS
        mov     esi, [rbx+mapthing.y]
        shl     esi, FRACBITS
        mov     ecx, r12d
        call    P_SpawnMobj
        mov     r13, rax
        lea     rdi, [r13+mobj.spawnpoint]
        mov     rsi, rbx
        call    p1_CopyMapthing
        cmp     dword [r13+mobj.tics], 0
        jle     .t
        call    P_Random
        xor     edx, edx
        div     dword [r13+mobj.tics]
        inc     edx
        mov     [r13+mobj.tics], edx
.t:     mov     eax, [r13+mobj.flags]
        test    eax, MF_COUNTKILL
        jz      .k
        inc     dword [totalkills]
.k:     test    eax, MF_COUNTITEM
        jz      .i
        inc     dword [totalitems]
.i:     mov     eax, [rbx+mapthing.angle]
        call    p1_ThingAngle
        mov     [r13+mobj.angle], eax
        test    dword [rbx+mapthing.options], 8
        jz      .ret
        or      dword [r13+mobj.flags], MF_AMBUSH
.ret:   pop     r13
        pop     r12
        pop     rbx
        ret
.err:   lea     rdi, [p1_str_unknownthing]
        call    I_Error

; ---------------------------------------------------------------------
; P_SpawnPuff(x, y, z)
P_SpawnPuff:
        push    rbx
        push    r12
        push    r13
        push    r14
        sub     rsp, 8
        mov     r12d, edi
        mov     r13d, esi
        mov     r14d, edx
        call    P_Random
        mov     ebx, eax
        call    P_Random
        sub     ebx, eax
        shl     ebx, 10
        add     r14d, ebx
        mov     edi, r12d
        mov     esi, r13d
        mov     edx, r14d
        mov     ecx, P1_MT_PUFF
        call    P_SpawnMobj
        mov     rbx, rax
        mov     dword [rbx+mobj.momz], FRACUNIT
        mov     rdi, rbx
        call    p1_ShortenTics
        cmp     dword [attackrange], MELEERANGE
        jne     .ret
        mov     rdi, rbx
        mov     esi, P1_S_PUFF3
        call    P_SetMobjState
.ret:   add     rsp, 8
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; P_SpawnBlood(x, y, z, damage)
P_SpawnBlood:
        push    rbx
        push    r12
        push    r13
        push    r14
        push    r15
        mov     r12d, edi
        mov     r13d, esi
        mov     r14d, edx
        mov     r15d, ecx
        call    P_Random
        mov     ebx, eax
        call    P_Random
        sub     ebx, eax
        shl     ebx, 10
        add     r14d, ebx
        mov     edi, r12d
        mov     esi, r13d
        mov     edx, r14d
        mov     ecx, P1_MT_BLOOD
        call    P_SpawnMobj
        mov     rbx, rax
        mov     dword [rbx+mobj.momz], FRACUNIT*2
        mov     rdi, rbx
        call    p1_ShortenTics
        cmp     r15d, 12
        jg      .ret
        cmp     r15d, 9
        jl      .b3
        mov     rdi, rbx
        mov     esi, P1_S_BLOOD2
        call    P_SetMobjState
        jmp     .ret
.b3:    mov     rdi, rbx
        mov     esi, P1_S_BLOOD3
        call    P_SetMobjState
.ret:   pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; P_CheckMissileSpawn(th)
P_CheckMissileSpawn:
        push    rbx
        mov     rbx, rdi
        call    p1_ShortenTics
        mov     eax, [rbx+mobj.momx]
        sar     eax, 1
        add     [rbx+mobj.x], eax
        mov     eax, [rbx+mobj.momy]
        sar     eax, 1
        add     [rbx+mobj.y], eax
        mov     eax, [rbx+mobj.momz]
        sar     eax, 1
        add     [rbx+mobj.z], eax
        mov     rdi, rbx
        mov     esi, [rbx+mobj.x]
        mov     edx, [rbx+mobj.y]
        call    P_TryMove
        test    eax, eax
        jnz     .ret
        mov     rdi, rbx
        call    P_ExplodeMissile
.ret:   pop     rbx
        ret

; p1_MissileSound: rdi = missile ; plays its see-sound if any
p1_MissileSound:
        mov     eax, [rdi+mobj.info]
        mov     esi, [rax+mobjinfo_t.seesound]
        test    esi, esi
        jz      .r
        jmp     S_StartSound
.r:     ret

; P_SpawnMissile(source, dest, type) -> rax
P_SpawnMissile:
        push    rbx
        push    r12
        push    r13
        push    r14
        push    r15
        mov     r12, rdi
        mov     r13, rsi
        mov     ecx, edx
        mov     edi, [r12+mobj.x]
        mov     esi, [r12+mobj.y]
        mov     edx, [r12+mobj.z]
        add     edx, 32*FRACUNIT
        call    P_SpawnMobj
        mov     rbx, rax
        mov     rdi, rbx
        call    p1_MissileSound
        mov     [rbx+mobj.target], r12d
        mov     edi, [r12+mobj.x]
        mov     esi, [r12+mobj.y]
        mov     edx, [r13+mobj.x]
        mov     ecx, [r13+mobj.y]
        call    R_PointToAngle2
        mov     r14d, eax
        test    dword [r13+mobj.flags], MF_SHADOW
        jz      .b
        call    P_Random
        mov     r15d, eax
        call    P_Random
        sub     r15d, eax
        shl     r15d, 20
        add     r14d, r15d
.b:     mov     [rbx+mobj.angle], r14d
        shr     r14d, ANGLETOFINESHIFT
        mov     ecx, [rbx+mobj.info]
        mov     ecx, [rcx+mobjinfo_t.speed]
        mov     eax, ecx
        imul    dword [finecosine+r14*4]
        shrd    eax, edx, 16
        mov     [rbx+mobj.momx], eax
        mov     eax, ecx
        imul    dword [finesine+r14*4]
        shrd    eax, edx, 16
        mov     [rbx+mobj.momy], eax
        mov     edi, [r13+mobj.x]
        sub     edi, [r12+mobj.x]
        mov     esi, [r13+mobj.y]
        sub     esi, [r12+mobj.y]
        call    P_AproxDistance
        mov     ecx, [rbx+mobj.info]
        mov     ecx, [rcx+mobjinfo_t.speed]
        test    ecx, ecx
        jz      .d1
        cdq
        idiv    ecx
        jmp     .d2
.d1:    mov     eax, 1
.d2:    cmp     eax, 1
        jge     .d3
        mov     eax, 1
.d3:    mov     ecx, eax
        mov     eax, [r13+mobj.z]
        sub     eax, [r12+mobj.z]
        cdq
        idiv    ecx
        mov     [rbx+mobj.momz], eax
        mov     rdi, rbx
        call    P_CheckMissileSpawn
        mov     rax, rbx
        pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; P_SpawnPlayerMissile(source, type) -> rax
P_SpawnPlayerMissile:
        push    rbx
        push    r12
        push    r13
        push    r14
        push    r15
        mov     r12, rdi
        mov     r15d, esi
        mov     r13d, [r12+mobj.angle]
        mov     rdi, r12
        mov     esi, r13d
        mov     edx, 16*64*FRACUNIT
        call    P_AimLineAttack
        mov     r14d, eax
        cmp     dword [linetarget], 0
        jne     .go
        add     r13d, 1<<26
        mov     rdi, r12
        mov     esi, r13d
        mov     edx, 16*64*FRACUNIT
        call    P_AimLineAttack
        mov     r14d, eax
        cmp     dword [linetarget], 0
        jne     .go
        sub     r13d, 2<<26
        mov     rdi, r12
        mov     esi, r13d
        mov     edx, 16*64*FRACUNIT
        call    P_AimLineAttack
        mov     r14d, eax
        cmp     dword [linetarget], 0
        jne     .go
        mov     r13d, [r12+mobj.angle]
        xor     r14d, r14d
.go:    mov     edi, [r12+mobj.x]
        mov     esi, [r12+mobj.y]
        mov     edx, [r12+mobj.z]
        add     edx, 32*FRACUNIT
        mov     ecx, r15d
        call    P_SpawnMobj
        mov     rbx, rax
        mov     rdi, rbx
        call    p1_MissileSound
        mov     [rbx+mobj.target], r12d
        mov     [rbx+mobj.angle], r13d
        shr     r13d, ANGLETOFINESHIFT
        mov     ecx, [rbx+mobj.info]
        mov     ecx, [rcx+mobjinfo_t.speed]
        mov     eax, ecx
        imul    dword [finecosine+r13*4]
        shrd    eax, edx, 16
        mov     [rbx+mobj.momx], eax
        mov     eax, ecx
        imul    dword [finesine+r13*4]
        shrd    eax, edx, 16
        mov     [rbx+mobj.momy], eax
        mov     eax, ecx
        imul    r14d
        shrd    eax, edx, 16
        mov     [rbx+mobj.momz], eax
        mov     rdi, rbx
        call    P_CheckMissileSpawn
        mov     rax, rbx
        pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret
