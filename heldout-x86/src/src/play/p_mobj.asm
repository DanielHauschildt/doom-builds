; ===========================================================================
; p_mobj.asm - map objects (p_mobj.c). spec 04 §2-§8
; ===========================================================================
section .text

%define ITEMQUESIZE 128
%define STOPSPEED   0x1000
%define FRICTION    0xe800

; P_SetMobjState(mobj, state) -> bool (04 §2)
FUNC P_SetMobjState
    PROLOGUE 4
    mov ebx, [ebp+8]
    mov esi, [ebp+12]
    mov dword [ebp-4], 1000000      ; endless chain guard
.loop:
    test esi, esi
    jnz .st
    mov dword [ebx + mobj_t.state], 0
    ccall P_RemoveMobj, ebx
    xor eax, eax
    jmp .ret
.st:
    imul edi, esi, state_t_size
    add edi, states
    mov [ebx + mobj_t.state], edi
    mov eax, [edi + state_t.tics]
    mov [ebx + mobj_t.tics], eax
    mov eax, [edi + state_t.sprite]
    mov [ebx + mobj_t.sprite], eax
    mov eax, [edi + state_t.frame]
    mov [ebx + mobj_t.frame], eax
    mov eax, [edi + state_t.action]
    test eax, eax
    jz .noact
    push ebx
    call eax
    add esp, 4
.noact:
    mov esi, [edi + state_t.nextstate]
    cmp dword [ebx + mobj_t.tics], 0
    jne .done
    dec dword [ebp-4]
    jnz .loop
    push pm_s_cycle
    call I_Error
.done:
    mov eax, 1
.ret:
    EPILOGUE

; pm_shorten(mobj): tics -= P_Random()&3, at least 1 (04 §6)
pm_shorten:
    call P_Random
    and eax, 3
    mov edx, [esp+4]
    sub [edx + mobj_t.tics], eax
    cmp dword [edx + mobj_t.tics], 1
    jge .r
    mov dword [edx + mobj_t.tics], 1
.r: ret

; P_ExplodeMissile(mobj) (04 §6.1)
FUNC P_ExplodeMissile
    push ebx
    mov ebx, [esp+8]
    xor eax, eax
    mov [ebx + mobj_t.momx], eax
    mov [ebx + mobj_t.momy], eax
    mov [ebx + mobj_t.momz], eax
    mov eax, [ebx + mobj_t.type]
    imul eax, mobjinfo_t_size
    ccall P_SetMobjState, ebx, dword [mobjinfo + eax + mobjinfo_t.deathstate]
    ccall pm_shorten, ebx
    and dword [ebx + mobj_t.flags], ~MF_MISSILE
    mov eax, [ebx + mobj_t.info]
    mov eax, [eax + mobjinfo_t.deathsound]
    test eax, eax
    jz .r
    ccall S_StartSound, ebx, eax
.r:
    pop ebx
    ret

; P_XYMovement(mobj) (04 §4.1)
FUNC P_XYMovement
    PROLOGUE 12
    ; -4 player, -8 xmove, -12 ymove
    mov ebx, [ebp+8]
    mov eax, [ebx + mobj_t.momx]
    or eax, [ebx + mobj_t.momy]
    jnz .moving
    test dword [ebx + mobj_t.flags], MF_SKULLFLY
    jz .ret
    and dword [ebx + mobj_t.flags], ~MF_SKULLFLY
    xor eax, eax
    mov [ebx + mobj_t.momx], eax
    mov [ebx + mobj_t.momy], eax
    mov [ebx + mobj_t.momz], eax
    mov eax, [ebx + mobj_t.info]
    ccall P_SetMobjState, ebx, dword [eax + mobjinfo_t.spawnstate]
    jmp .ret
.moving:
    mov eax, [ebx + mobj_t.player]
    mov [ebp-4], eax
    mov eax, [ebx + mobj_t.momx]
    cmp eax, MAXMOVE
    jle .c1
    mov eax, MAXMOVE
.c1:
    cmp eax, -MAXMOVE
    jge .c2
    mov eax, -MAXMOVE
.c2:
    mov [ebx + mobj_t.momx], eax
    mov [ebp-8], eax
    mov eax, [ebx + mobj_t.momy]
    cmp eax, MAXMOVE
    jle .c3
    mov eax, MAXMOVE
.c3:
    cmp eax, -MAXMOVE
    jge .c4
    mov eax, -MAXMOVE
.c4:
    mov [ebx + mobj_t.momy], eax
    mov [ebp-12], eax
.step:
    mov eax, [ebp-8]
    mov edx, [ebp-12]
    cmp eax, MAXMOVE/2
    jg .half
    cmp edx, MAXMOVE/2
    jg .half
    add eax, [ebx + mobj_t.x]
    add edx, [ebx + mobj_t.y]
    mov dword [ebp-8], 0
    mov dword [ebp-12], 0
    jmp .try
.half:
    mov esi, eax
    cdq
    sub eax, edx
    sar eax, 1                      ; xmove/2
    add eax, [ebx + mobj_t.x]
    sar esi, 1
    mov [ebp-8], esi
    mov edi, eax
    mov eax, [ebp-12]
    mov esi, eax
    cdq
    sub eax, edx
    sar eax, 1
    add eax, [ebx + mobj_t.y]
    sar esi, 1
    mov [ebp-12], esi
    mov edx, eax
    mov eax, edi
.try:
    ccall P_TryMove, ebx, eax, edx
    test eax, eax
    jnz .next
    cmp dword [ebx + mobj_t.player], 0
    je .np
    ccall P_SlideMove, ebx
    jmp .next
.np:
    test dword [ebx + mobj_t.flags], MF_MISSILE
    jz .stop
    mov eax, [ceilingline]
    test eax, eax
    jz .explode
    mov eax, [eax + line_t.backsector]
    test eax, eax
    jz .explode
    mov eax, [eax + sector_t.ceilingpic]
    cmp eax, [skyflatnum]
    jne .explode
    ccall P_RemoveMobj, ebx
    jmp .ret
.explode:
    ccall P_ExplodeMissile, ebx
    jmp .next
.stop:
    mov dword [ebx + mobj_t.momx], 0
    mov dword [ebx + mobj_t.momy], 0
.next:
    mov eax, [ebp-8]
    or eax, [ebp-12]
    jnz .step
    ; slowing down
    mov esi, [ebp-4]
    test esi, esi
    jz .nocheat
    test dword [esi + player_t.cheats], CF_NOMOMENTUM
    jz .nocheat
    mov dword [ebx + mobj_t.momx], 0
    mov dword [ebx + mobj_t.momy], 0
    jmp .ret
.nocheat:
    test dword [ebx + mobj_t.flags], MF_MISSILE|MF_SKULLFLY
    jnz .ret
    mov eax, [ebx + mobj_t.z]
    cmp eax, [ebx + mobj_t.floorz]
    jg .ret
    test dword [ebx + mobj_t.flags], MF_CORPSE
    jz .fric
    mov eax, [ebx + mobj_t.momx]
    cmp eax, FRACUNIT/4
    jg .corpse
    cmp eax, -(FRACUNIT/4)
    jl .corpse
    mov eax, [ebx + mobj_t.momy]
    cmp eax, FRACUNIT/4
    jg .corpse
    cmp eax, -(FRACUNIT/4)
    jl .corpse
    jmp .fric
.corpse:
    mov eax, [ebx + mobj_t.subsector]
    mov eax, [eax + subsector_t.sector]
    mov eax, [eax + sector_t.floorheight]
    cmp eax, [ebx + mobj_t.floorz]
    jne .ret
.fric:
    mov eax, [ebx + mobj_t.momx]
    cmp eax, -STOPSPEED
    jle .slow
    cmp eax, STOPSPEED
    jge .slow
    mov eax, [ebx + mobj_t.momy]
    cmp eax, -STOPSPEED
    jle .slow
    cmp eax, STOPSPEED
    jge .slow
    test esi, esi
    jz .halt
    cmp byte [esi + player_t.cmd + ticcmd_t.forwardmove], 0
    jne .slow
    cmp byte [esi + player_t.cmd + ticcmd_t.sidemove], 0
    jne .slow
    mov ecx, [esi + player_t.mo]
    mov eax, [ecx + mobj_t.state]
    sub eax, states + S_PLAYER_CHASE_1*state_t_size
    cmp eax, 4*state_t_size
    jae .halt
    ccall P_SetMobjState, ecx, S_PLAYER
.halt:
    mov dword [ebx + mobj_t.momx], 0
    mov dword [ebx + mobj_t.momy], 0
    jmp .ret
.slow:
    mov eax, [ebx + mobj_t.momx]
    mov ecx, FRICTION
    imul ecx
    shrd eax, edx, 16
    mov [ebx + mobj_t.momx], eax
    mov eax, [ebx + mobj_t.momy]
    imul ecx
    shrd eax, edx, 16
    mov [ebx + mobj_t.momy], eax
.ret:
    EPILOGUE

; P_ZMovement(mobj) (04 §4.2, 16 §16.5.1)
FUNC P_ZMovement
    PROLOGUE
    mov ebx, [ebp+8]
    mov esi, [ebx + mobj_t.player]
    test esi, esi
    jz .nostep
    mov eax, [ebx + mobj_t.floorz]
    sub eax, [ebx + mobj_t.z]
    jle .nostep
    sub [esi + player_t.viewheight], eax
    mov eax, VIEWHEIGHT
    sub eax, [esi + player_t.viewheight]
    sar eax, 3
    mov [esi + player_t.deltaviewheight], eax
.nostep:
    mov eax, [ebx + mobj_t.momz]
    add [ebx + mobj_t.z], eax
    mov eax, [ebx + mobj_t.flags]
    test eax, MF_FLOAT
    jz .nofloat
    mov edi, [ebx + mobj_t.target]
    test edi, edi
    jz .nofloat
    test eax, MF_SKULLFLY|MF_INFLOAT
    jnz .nofloat
    mov eax, [ebx + mobj_t.x]
    sub eax, [edi + mobj_t.x]
    mov edx, [ebx + mobj_t.y]
    sub edx, [edi + mobj_t.y]
    ccall P_AproxDistance, eax, edx
    mov ecx, eax                    ; dist
    mov eax, [ebx + mobj_t.height]
    sar eax, 1
    add eax, [edi + mobj_t.z]
    sub eax, [ebx + mobj_t.z]       ; delta
    imul edx, eax, 3
    test eax, eax
    jns .dpos
    neg edx
    cmp ecx, edx
    jge .nofloat
    sub dword [ebx + mobj_t.z], FLOATSPEED
    jmp .nofloat
.dpos:
    jz .nofloat
    cmp ecx, edx
    jge .nofloat
    add dword [ebx + mobj_t.z], FLOATSPEED
.nofloat:
    mov eax, [ebx + mobj_t.z]
    cmp eax, [ebx + mobj_t.floorz]
    jg .air
    ; on or below the floor
    cmp dword [gameversion], exe_ultimate
    jl .v1
    test dword [ebx + mobj_t.flags], MF_SKULLFLY
    jz .v1
    neg dword [ebx + mobj_t.momz]
.v1:
    mov eax, [ebx + mobj_t.momz]
    test eax, eax
    jns .land
    test esi, esi
    jz .z0
    cmp eax, -GRAVITY*8
    jge .z0
    sar eax, 3
    mov [esi + player_t.deltaviewheight], eax
    ccall S_StartSound, ebx, sfx_oof
.z0:
    mov dword [ebx + mobj_t.momz], 0
.land:
    mov eax, [ebx + mobj_t.floorz]
    mov [ebx + mobj_t.z], eax
    cmp dword [gameversion], exe_ultimate
    jge .v2
    test dword [ebx + mobj_t.flags], MF_SKULLFLY
    jz .v2
    neg dword [ebx + mobj_t.momz]
.v2:
    mov eax, [ebx + mobj_t.flags]
    and eax, MF_MISSILE|MF_NOCLIP
    cmp eax, MF_MISSILE
    jne .ceil
    ccall P_ExplodeMissile, ebx
    jmp .ret
.air:
    test dword [ebx + mobj_t.flags], MF_NOGRAVITY
    jnz .ceil
    cmp dword [ebx + mobj_t.momz], 0
    jne .g1
    mov dword [ebx + mobj_t.momz], -GRAVITY*2
    jmp .ceil
.g1:
    sub dword [ebx + mobj_t.momz], GRAVITY
.ceil:
    mov eax, [ebx + mobj_t.z]
    add eax, [ebx + mobj_t.height]
    cmp eax, [ebx + mobj_t.ceilingz]
    jle .ret
    cmp dword [ebx + mobj_t.momz], 0
    jle .c1
    mov dword [ebx + mobj_t.momz], 0
.c1:
    mov eax, [ebx + mobj_t.ceilingz]
    sub eax, [ebx + mobj_t.height]
    mov [ebx + mobj_t.z], eax
    test dword [ebx + mobj_t.flags], MF_SKULLFLY
    jz .c2
    neg dword [ebx + mobj_t.momz]
.c2:
    mov eax, [ebx + mobj_t.flags]
    and eax, MF_MISSILE|MF_NOCLIP
    cmp eax, MF_MISSILE
    jne .ret
    ccall P_ExplodeMissile, ebx
.ret:
    EPILOGUE

; pm_spawnfog(x, y, type, sound): fog at the floor of the sector at x,y
pm_spawnfog:
    push ebx
    ccall R_PointInSubsector, dword [esp+12], dword [esp+12]
    mov eax, [eax + subsector_t.sector]
    ccall P_SpawnMobj, dword [esp+20], dword [esp+20], dword [eax + sector_t.floorheight], dword [esp+16]
    mov ebx, eax
    ccall S_StartSound, ebx, dword [esp+20]
    mov eax, ebx
    pop ebx
    ret

; pm_mapangle(mapthing*) -> eax = ANG45 * (angle/45)
pm_mapangle:
    mov ecx, [esp+4]
    movsx eax, word [ecx + mapthing_t.angle]
    cdq
    mov ecx, 45
    idiv ecx
    imul eax, ANG45
    ret

; P_NightmareRespawn(mobj) (04 §8.1 steps 5-10)
FUNC P_NightmareRespawn
    PROLOGUE 8
    mov ebx, [ebp+8]
    movsx eax, word [ebx + mobj_t.spawnpoint + mapthing_t.x]
    shl eax, FRACBITS
    mov [ebp-4], eax
    movsx eax, word [ebx + mobj_t.spawnpoint + mapthing_t.y]
    shl eax, FRACBITS
    mov [ebp-8], eax
    ccall P_CheckPosition, ebx, dword [ebp-4], dword [ebp-8]
    test eax, eax
    jz .ret
    ccall pm_spawnfog, dword [ebx + mobj_t.x], dword [ebx + mobj_t.y], MT_TELEPORT_FOG, sfx_telept
    ccall pm_spawnfog, dword [ebp-4], dword [ebp-8], MT_TELEPORT_FOG, sfx_telept
    mov eax, [ebx + mobj_t.info]
    mov ecx, ONFLOORZ
    test dword [eax + mobjinfo_t.flags], MF_SPAWNCEILING
    jz .f
    mov ecx, ONCEILINGZ
.f:
    ccall P_SpawnMobj, dword [ebp-4], dword [ebp-8], ecx, dword [ebx + mobj_t.type]
    mov esi, eax
    lea ecx, [ebx + mobj_t.spawnpoint]
    lea edx, [esi + mobj_t.spawnpoint]
    mov eax, [ecx]
    mov [edx], eax
    mov eax, [ecx+4]
    mov [edx+4], eax
    mov ax, [ecx+8]
    mov [edx+8], ax
    ccall pm_mapangle, edx
    mov [esi + mobj_t.angle], eax
    test word [esi + mobj_t.spawnpoint + mapthing_t.options], 8
    jz .na
    or dword [esi + mobj_t.flags], MF_AMBUSH
.na:
    mov dword [esi + mobj_t.reactiontime], 18
    ccall P_RemoveMobj, ebx
.ret:
    EPILOGUE

; P_MobjThinker(mobj) (04 §4)
FUNC P_MobjThinker
    push ebx
    mov ebx, [esp+8]
    mov eax, [ebx + mobj_t.momx]
    or eax, [ebx + mobj_t.momy]
    jnz .xy
    test dword [ebx + mobj_t.flags], MF_SKULLFLY
    jz .z
.xy:
    ccall P_XYMovement, ebx
    cmp dword [ebx + thinker_t.function], -1
    je .r
.z:
    mov eax, [ebx + mobj_t.z]
    cmp eax, [ebx + mobj_t.floorz]
    jne .zm
    cmp dword [ebx + mobj_t.momz], 0
    je .anim
.zm:
    ccall P_ZMovement, ebx
    cmp dword [ebx + thinker_t.function], -1
    je .r
.anim:
    mov eax, [ebx + mobj_t.tics]
    cmp eax, -1
    je .respawn
    dec eax
    mov [ebx + mobj_t.tics], eax
    jnz .r
    mov eax, [ebx + mobj_t.state]
    ccall P_SetMobjState, ebx, dword [eax + state_t.nextstate]
    jmp .r
.respawn:
    test dword [ebx + mobj_t.flags], MF_COUNTKILL
    jz .r
    cmp dword [respawnmonsters], 0
    je .r
    inc dword [ebx + mobj_t.movecount]
    cmp dword [ebx + mobj_t.movecount], 12*35
    jl .r
    test dword [leveltime], 31
    jnz .r
    call P_Random
    cmp eax, 4
    jg .r
    ccall P_NightmareRespawn, ebx
.r:
    pop ebx
    ret

; P_SpawnMobj(x, y, z, type) -> mobj_t* (04 §3.1)
FUNC P_SpawnMobj
    PROLOGUE
    ccall Z_Malloc, mobj_t_size, PU_LEVEL, 0
    mov ebx, eax
    mov eax, [ebp+20]
    mov [ebx + mobj_t.type], eax
    imul esi, eax, mobjinfo_t_size
    add esi, mobjinfo
    mov [ebx + mobj_t.info], esi
    mov eax, [ebp+8]
    mov [ebx + mobj_t.x], eax
    mov eax, [ebp+12]
    mov [ebx + mobj_t.y], eax
    mov eax, [esi + mobjinfo_t.radius]
    mov [ebx + mobj_t.radius], eax
    mov eax, [esi + mobjinfo_t.height]
    mov [ebx + mobj_t.height], eax
    mov eax, [esi + mobjinfo_t.flags]
    mov [ebx + mobj_t.flags], eax
    mov eax, [esi + mobjinfo_t.spawnhealth]
    mov [ebx + mobj_t.health], eax
    cmp dword [gameskill], sk_nightmare
    je .nm
    mov eax, [esi + mobjinfo_t.reactiontime]
    mov [ebx + mobj_t.reactiontime], eax
.nm:
    call P_Random
    and eax, MAXPLAYERS-1
    mov [ebx + mobj_t.lastlook], eax
    imul edi, [esi + mobjinfo_t.spawnstate], state_t_size
    add edi, states
    mov [ebx + mobj_t.state], edi
    mov eax, [edi + state_t.tics]
    mov [ebx + mobj_t.tics], eax
    mov eax, [edi + state_t.sprite]
    mov [ebx + mobj_t.sprite], eax
    mov eax, [edi + state_t.frame]
    mov [ebx + mobj_t.frame], eax
    ccall P_SetThingPosition, ebx
    mov eax, [ebx + mobj_t.subsector]
    mov eax, [eax + subsector_t.sector]
    mov ecx, [eax + sector_t.floorheight]
    mov [ebx + mobj_t.floorz], ecx
    mov edx, [eax + sector_t.ceilingheight]
    mov [ebx + mobj_t.ceilingz], edx
    mov eax, [ebp+16]
    cmp eax, ONFLOORZ
    jne .nf
    mov eax, ecx
    jmp .setz
.nf:
    cmp eax, ONCEILINGZ
    jne .setz
    mov eax, edx
    sub eax, [esi + mobjinfo_t.height]
.setz:
    mov [ebx + mobj_t.z], eax
    mov dword [ebx + thinker_t.function], P_MobjThinker
    ccall P_AddThinker, ebx
    mov eax, ebx
    EPILOGUE

; P_RemoveMobj(mobj) (04 §3.2)
FUNC P_RemoveMobj
    push ebx
    mov ebx, [esp+8]
    mov eax, [ebx + mobj_t.flags]
    test eax, MF_SPECIAL
    jz .noq
    test eax, MF_DROPPED
    jnz .noq
    mov eax, [ebx + mobj_t.type]
    cmp eax, MT_INVULNERABILITY
    je .noq
    cmp eax, MT_PARTIAL_INVISIBILITY
    je .noq
    mov ecx, [iquehead]
    imul edx, ecx, mapthing_t_size
    mov eax, [ebx + mobj_t.spawnpoint]
    mov [itemrespawnque + edx], eax
    mov eax, [ebx + mobj_t.spawnpoint + 4]
    mov [itemrespawnque + edx + 4], eax
    mov ax, [ebx + mobj_t.spawnpoint + 8]
    mov [itemrespawnque + edx + 8], ax
    mov eax, [leveltime]
    mov [itemrespawntime + ecx*4], eax
    inc ecx
    and ecx, ITEMQUESIZE-1
    mov [iquehead], ecx
    cmp ecx, [iquetail]
    jne .noq
    mov eax, [iquetail]
    inc eax
    and eax, ITEMQUESIZE-1
    mov [iquetail], eax
.noq:
    ccall P_UnsetThingPosition, ebx
    ccall S_StopSound, ebx
    mov dword [ebx + mobj_t.pad2], PT_MOBJMAGIC
    ccall P_RemoveThinker, ebx
    pop ebx
    ret

; P_RespawnSpecials() (04 §8.2)
FUNC P_RespawnSpecials
    PROLOGUE
    cmp dword [deathmatch], 2
    jne .ret
    mov ebx, [iquetail]
    cmp ebx, [iquehead]
    je .ret
    mov eax, [leveltime]
    sub eax, [itemrespawntime + ebx*4]
    cmp eax, 30*35
    jl .ret
    imul esi, ebx, mapthing_t_size
    add esi, itemrespawnque
    movsx eax, word [esi + mapthing_t.x]
    shl eax, FRACBITS
    movsx edx, word [esi + mapthing_t.y]
    shl edx, FRACBITS
    push edx
    push eax
    ccall pm_spawnfog, eax, edx, MT_ITEM_FOG, sfx_itmbk
    movsx ecx, word [esi + mapthing_t.type]
    xor edi, edi
    mov edx, mobjinfo
.find:
    cmp [edx + mobjinfo_t.doomednum], ecx
    je .found
    add edx, mobjinfo_t_size
    inc edi
    cmp edi, NUMMOBJTYPES
    jb .find
    push ecx
    push pm_s_resp
    call I_Error
.found:
    pop eax
    pop ecx
    push ecx
    push eax
    mov ecx, ONFLOORZ
    test dword [edx + mobjinfo_t.flags], MF_SPAWNCEILING
    jz .fl
    mov ecx, ONCEILINGZ
.fl:
    pop eax
    pop edx
    ccall P_SpawnMobj, eax, edx, ecx, edi
    mov edi, eax
    mov eax, [esi]
    mov [edi + mobj_t.spawnpoint], eax
    mov eax, [esi+4]
    mov [edi + mobj_t.spawnpoint + 4], eax
    mov ax, [esi+8]
    mov [edi + mobj_t.spawnpoint + 8], ax
    ccall pm_mapangle, esi
    mov [edi + mobj_t.angle], eax
    inc ebx
    and ebx, ITEMQUESIZE-1
    mov [iquetail], ebx
.ret:
    EPILOGUE

; P_SpawnPlayer(mapthing_t*) (04 §7.1)
FUNC P_SpawnPlayer
    PROLOGUE
    mov esi, [ebp+8]
    movsx ebx, word [esi + mapthing_t.type]
    dec ebx                         ; player number
    cmp ebx, MAXPLAYERS
    jae .ret                        ; type 0 or outside 1..4: no body
    cmp dword [playeringame + ebx*4], 0
    je .ret
    imul edi, ebx, player_t_size
    add edi, players
    cmp dword [edi + player_t.playerstate], PST_REBORN
    jne .nr
    ccall G_PlayerReborn, ebx
.nr:
    movsx eax, word [esi + mapthing_t.x]
    shl eax, FRACBITS
    movsx edx, word [esi + mapthing_t.y]
    shl edx, FRACBITS
    ccall P_SpawnMobj, eax, edx, ONFLOORZ, MT_PLAYER
    mov ecx, ebx
    shl ecx, MF_TRANSSHIFT
    add [eax + mobj_t.flags], ecx
    push eax
    ccall pm_mapangle, esi
    mov ecx, eax
    pop eax
    mov [eax + mobj_t.angle], ecx
    mov [eax + mobj_t.player], edi
    mov ecx, [edi + player_t.health]
    mov [eax + mobj_t.health], ecx
    mov [edi + player_t.mo], eax
    xor eax, eax
    mov dword [edi + player_t.playerstate], PST_LIVE
    mov [edi + player_t.refire], eax
    mov [edi + player_t.message], eax
    mov [edi + player_t.damagecount], eax
    mov [edi + player_t.bonuscount], eax
    mov [edi + player_t.extralight], eax
    mov [edi + player_t.fixedcolormap], eax
    mov dword [edi + player_t.viewheight], VIEWHEIGHT
    ccall P_SetupPsprites, edi
    cmp dword [deathmatch], 0
    je .nodm
    xor ecx, ecx
.cards:
    mov dword [edi + player_t.cards + ecx*4], 1
    inc ecx
    cmp ecx, NUMCARDS
    jb .cards
.nodm:
    cmp ebx, [consoleplayer]
    jne .ret
    call ST_Start
    call HU_Start
.ret:
    EPILOGUE

; P_SpawnMapThing(mapthing_t*) (04 §5.2)
FUNC P_SpawnMapThing
    PROLOGUE
    mov esi, [ebp+8]
    movsx ebx, word [esi + mapthing_t.type]
    cmp ebx, 11
    jne .n11
    mov edi, [deathmatch_p]
    cmp edi, deathmatchstarts + 10*mapthing_t_size
    jae .ret
    mov eax, [esi]
    mov [edi], eax
    mov eax, [esi+4]
    mov [edi+4], eax
    mov ax, [esi+8]
    mov [edi+8], ax
    add edi, mapthing_t_size
    mov [deathmatch_p], edi
    jmp .ret
.n11:
    test ebx, ebx
    jle .ret
    cmp ebx, 4
    jg .notplayer
    imul edi, ebx, mapthing_t_size
    add edi, playerstarts - mapthing_t_size
    mov eax, [esi]
    mov [edi], eax
    mov eax, [esi+4]
    mov [edi+4], eax
    mov ax, [esi+8]
    mov [edi+8], ax
    cmp dword [deathmatch], 0
    jne .ret
    ccall P_SpawnPlayer, esi
    jmp .ret
.notplayer:
    movsx eax, word [esi + mapthing_t.options]
    cmp dword [netgame], 0
    jne .net
    test eax, 16
    jnz .ret
.net:
    mov ecx, [gameskill]
    mov edx, 1
    cmp ecx, sk_baby
    je .bit
    mov edx, 4
    cmp ecx, sk_nightmare
    je .bit
    dec ecx
    mov edx, 1
    shl edx, cl
.bit:
    test eax, edx
    jz .ret
    xor edi, edi
    mov edx, mobjinfo
.find:
    cmp [edx + mobjinfo_t.doomednum], ebx
    je .found
    add edx, mobjinfo_t_size
    inc edi
    cmp edi, NUMMOBJTYPES
    jb .find
    movsx eax, word [esi + mapthing_t.y]
    push eax
    movsx eax, word [esi + mapthing_t.x]
    push eax
    push ebx
    push pm_s_unknown
    call I_Error
.found:
    mov eax, [edx + mobjinfo_t.flags]
    cmp dword [deathmatch], 0
    je .ndm
    test eax, MF_NOTDMATCH
    jnz .ret
.ndm:
    cmp dword [nomonsters], 0
    je .nnm
    cmp edi, MT_LOST_SOUL
    je .ret
    test eax, MF_COUNTKILL
    jnz .ret
.nnm:
    mov ecx, ONFLOORZ
    test eax, MF_SPAWNCEILING
    jz .fl
    mov ecx, ONCEILINGZ
.fl:
    movsx eax, word [esi + mapthing_t.x]
    shl eax, FRACBITS
    movsx edx, word [esi + mapthing_t.y]
    shl edx, FRACBITS
    ccall P_SpawnMobj, eax, edx, ecx, edi
    mov ebx, eax
    mov eax, [esi]
    mov [ebx + mobj_t.spawnpoint], eax
    mov eax, [esi+4]
    mov [ebx + mobj_t.spawnpoint + 4], eax
    mov ax, [esi+8]
    mov [ebx + mobj_t.spawnpoint + 8], ax
    mov ecx, [ebx + mobj_t.tics]
    test ecx, ecx
    jle .nt
    call P_Random
    xor edx, edx
    div dword [ebx + mobj_t.tics]
    inc edx
    mov [ebx + mobj_t.tics], edx
.nt:
    mov eax, [ebx + mobj_t.flags]
    test eax, MF_COUNTKILL
    jz .nk
    inc dword [totalkills]
.nk:
    test eax, MF_COUNTITEM
    jz .ni
    inc dword [totalitems]
.ni:
    ccall pm_mapangle, esi
    mov [ebx + mobj_t.angle], eax
    test word [esi + mapthing_t.options], 8
    jz .ret
    or dword [ebx + mobj_t.flags], MF_AMBUSH
.ret:
    EPILOGUE

; P_SpawnPuff(x, y, z) (04 §6.3)
FUNC P_SpawnPuff
    push ebx
    call P_Random
    push eax
    call P_Random
    pop ecx
    sub ecx, eax
    shl ecx, 10
    add ecx, [esp+16]
    ccall P_SpawnMobj, dword [esp+20], dword [esp+20], ecx, MT_BULLET_PUFF
    mov ebx, eax
    mov dword [ebx + mobj_t.momz], FRACUNIT
    ccall pm_shorten, ebx
    cmp dword [attackrange], MELEERANGE
    jne .r
    ccall P_SetMobjState, ebx, S_BULLET_PUFF_3
.r:
    pop ebx
    ret

; P_SpawnBlood(x, y, z, damage) (04 §6.4)
FUNC P_SpawnBlood
    push ebx
    call P_Random
    push eax
    call P_Random
    pop ecx
    sub ecx, eax
    shl ecx, 10
    add ecx, [esp+16]
    ccall P_SpawnMobj, dword [esp+20], dword [esp+20], ecx, MT_BLOOD
    mov ebx, eax
    mov dword [ebx + mobj_t.momz], FRACUNIT*2
    ccall pm_shorten, ebx
    mov eax, [esp+20]
    cmp eax, 12
    jg .r
    cmp eax, 9
    jl .b3
    ccall P_SetMobjState, ebx, S_BLOOD_2
    jmp .r
.b3:
    ccall P_SetMobjState, ebx, S_BLOOD_3
.r:
    pop ebx
    ret

; P_CheckMissileSpawn(mobj) (04 §6.2 launch check)
FUNC P_CheckMissileSpawn
    push ebx
    mov ebx, [esp+8]
    ccall pm_shorten, ebx
    mov eax, [ebx + mobj_t.momx]
    sar eax, 1
    add [ebx + mobj_t.x], eax
    mov eax, [ebx + mobj_t.momy]
    sar eax, 1
    add [ebx + mobj_t.y], eax
    mov eax, [ebx + mobj_t.momz]
    sar eax, 1
    add [ebx + mobj_t.z], eax
    ccall P_TryMove, ebx, dword [ebx + mobj_t.x], dword [ebx + mobj_t.y]
    test eax, eax
    jnz .r
    ccall P_ExplodeMissile, ebx
.r:
    pop ebx
    ret

; P_SpawnMissile(source, dest, type) -> mobj_t* (04 §6.2)
FUNC P_SpawnMissile
    PROLOGUE
    mov esi, [ebp+8]
    mov edi, [ebp+12]
    mov eax, [esi + mobj_t.z]
    add eax, 4*8*FRACUNIT
    ccall P_SpawnMobj, dword [esi + mobj_t.x], dword [esi + mobj_t.y], eax, dword [ebp+16]
    mov ebx, eax
    mov eax, [ebx + mobj_t.info]
    mov eax, [eax + mobjinfo_t.seesound]
    test eax, eax
    jz .ns
    ccall S_StartSound, ebx, eax
.ns:
    mov [ebx + mobj_t.target], esi
    ccall R_PointToAngle2, dword [esi + mobj_t.x], dword [esi + mobj_t.y], dword [edi + mobj_t.x], dword [edi + mobj_t.y]
    test dword [edi + mobj_t.flags], MF_SHADOW
    jz .nsh
    push eax
    call P_Random
    push eax
    call P_Random
    pop ecx
    sub ecx, eax
    shl ecx, 20
    pop eax
    add eax, ecx
.nsh:
    mov [ebx + mobj_t.angle], eax
    shr eax, ANGLETOFINESHIFT
    mov ecx, [ebx + mobj_t.info]
    mov ecx, [ecx + mobjinfo_t.speed]
    push eax
    mov eax, [finecosine + eax*4]
    imul ecx
    shrd eax, edx, 16
    mov [ebx + mobj_t.momx], eax
    pop eax
    mov eax, [finesine + eax*4]
    imul ecx
    shrd eax, edx, 16
    mov [ebx + mobj_t.momy], eax
    mov eax, [edi + mobj_t.x]
    sub eax, [esi + mobj_t.x]
    mov edx, [edi + mobj_t.y]
    sub edx, [esi + mobj_t.y]
    ccall P_AproxDistance, eax, edx
    mov ecx, [ebx + mobj_t.info]
    cdq
    idiv dword [ecx + mobjinfo_t.speed]
    cmp eax, 1
    jge .d1
    mov eax, 1
.d1:
    mov ecx, eax
    mov eax, [edi + mobj_t.z]
    sub eax, [esi + mobj_t.z]
    cdq
    idiv ecx
    mov [ebx + mobj_t.momz], eax
    ccall P_CheckMissileSpawn, ebx
    mov eax, ebx
    EPILOGUE

; P_SpawnPlayerMissile(source, type) (04 §6.2)
FUNC P_SpawnPlayerMissile
    PROLOGUE 8
    mov esi, [ebp+8]
    mov edi, [esi + mobj_t.angle]   ; an
    ccall P_AimLineAttack, esi, edi, 16*64*FRACUNIT
    mov [ebp-4], eax
    cmp dword [linetarget], 0
    jne .have
    add edi, 1<<26
    ccall P_AimLineAttack, esi, edi, 16*64*FRACUNIT
    mov [ebp-4], eax
    cmp dword [linetarget], 0
    jne .have
    sub edi, 2<<26
    ccall P_AimLineAttack, esi, edi, 16*64*FRACUNIT
    mov [ebp-4], eax
    cmp dword [linetarget], 0
    jne .have
    mov edi, [esi + mobj_t.angle]
    mov dword [ebp-4], 0
.have:
    mov eax, [esi + mobj_t.z]
    add eax, 4*8*FRACUNIT
    ccall P_SpawnMobj, dword [esi + mobj_t.x], dword [esi + mobj_t.y], eax, dword [ebp+12]
    mov ebx, eax
    mov eax, [ebx + mobj_t.info]
    mov eax, [eax + mobjinfo_t.seesound]
    test eax, eax
    jz .ns
    ccall S_StartSound, ebx, eax
.ns:
    mov [ebx + mobj_t.target], esi
    mov [ebx + mobj_t.angle], edi
    shr edi, ANGLETOFINESHIFT
    mov ecx, [ebx + mobj_t.info]
    mov ecx, [ecx + mobjinfo_t.speed]
    mov eax, [finecosine + edi*4]
    imul ecx
    shrd eax, edx, 16
    mov [ebx + mobj_t.momx], eax
    mov eax, [finesine + edi*4]
    imul ecx
    shrd eax, edx, 16
    mov [ebx + mobj_t.momy], eax
    mov eax, ecx
    imul dword [ebp-4]
    shrd eax, edx, 16
    mov [ebx + mobj_t.momz], eax
    ccall P_CheckMissileSpawn, ebx
    mov eax, ebx
    EPILOGUE

section .data
pm_s_cycle:   db "P_SetMobjState: endless state cycle", 0
pm_s_resp:    db "P_RespawnSpecials: unknown thing type %d", 0
pm_s_unknown: db "P_SpawnMapThing: Unknown type %i at (%i, %i)", 0

section .bss
alignb 4
GLOBAL_DATA itemrespawnque
    resb ITEMQUESIZE*mapthing_t_size
alignb 4
GLOBAL_DATA itemrespawntime
    resd ITEMQUESIZE
GLOBAL_DATA iquehead
    resd 1
GLOBAL_DATA iquetail
    resd 1

section .text
