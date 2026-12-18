; ===========================================================================
; p_plats.asm - lifts and the list of active lifts. Spec 08 §8.
; plattype_e: 0 perpetualRaise 1 downWaitUpStay 2 raiseAndChange
;             3 raiseToNearestAndChange 4 blazeDWUS
; plat_e status: 0 up 1 down 2 waiting 3 in_stasis
; ===========================================================================

%define PLATWAIT  3
%define PLATSPEED FRACUNIT

section .text

; internal: S_StartSound(&plat->sector->soundorg, eax)  (esi = plat)
sp_platsound:
    mov ecx, [esi+plat_t.sector]
    add ecx, sector_t.soundorg
    push eax
    push ecx
    call S_StartSound
    add esp, 8
    ret

; void T_PlatRaise(plat_t* plat)  (§8.2)
FUNC T_PlatRaise
    PROLOGUE 0
    mov esi, [ebp+8]
    mov eax, [esi+plat_t.status]
    cmp eax, 0
    je .up
    cmp eax, 1
    je .down
    cmp eax, 2
    je .waiting
    jmp .done
.up:
    ccall T_MovePlane, dword [esi+plat_t.sector], dword [esi+plat_t.speed], dword [esi+plat_t.high], \
          dword [esi+plat_t.crush], 0, 1
    mov ebx, eax
    mov eax, [esi+plat_t.type]
    cmp eax, 2
    je .upsnd
    cmp eax, 3
    jne .upres
.upsnd:
    test dword [leveltime], 7
    jnz .upres
    mov eax, sfx_stnmov
    call sp_platsound
.upres:
    cmp ebx, res_crushed
    jne .uppast
    cmp dword [esi+plat_t.crush], 0
    jne .uppast
    mov eax, [esi+plat_t.wait]
    mov [esi+plat_t.count], eax
    mov dword [esi+plat_t.status], 1
    mov eax, sfx_pstart
    call sp_platsound
    jmp .done
.uppast:
    cmp ebx, res_pastdest
    jne .done
    mov eax, [esi+plat_t.wait]
    mov [esi+plat_t.count], eax
    mov dword [esi+plat_t.status], 2
    mov eax, sfx_pstop
    call sp_platsound
    cmp dword [esi+plat_t.type], 0
    je .done
    ccall P_RemoveActivePlat, esi
    jmp .done
.down:
    ccall T_MovePlane, dword [esi+plat_t.sector], dword [esi+plat_t.speed], dword [esi+plat_t.low], 0, 0, -1
    cmp eax, res_pastdest
    jne .done
    mov eax, [esi+plat_t.wait]
    mov [esi+plat_t.count], eax
    mov dword [esi+plat_t.status], 2
    mov eax, sfx_pstop
    call sp_platsound
    jmp .done
.waiting:
    dec dword [esi+plat_t.count]
    jnz .done
    mov eax, [esi+plat_t.sector]
    mov eax, [eax+sector_t.floorheight]
    mov ecx, 1
    cmp eax, [esi+plat_t.low]
    jne .ws
    xor ecx, ecx
.ws:
    mov [esi+plat_t.status], ecx
    mov eax, sfx_pstart
    call sp_platsound
.done:
    EPILOGUE

; int EV_DoPlat(line_t* line, plattype_e type, int amount)  (§8.1)
FUNC EV_DoPlat
    PROLOGUE 8
    mov dword [ebp-4], -1
    mov dword [ebp-8], 0
    cmp dword [ebp+12], 0
    jne .find
    mov eax, [ebp+8]
    ccall P_ActivateInStasis, dword [eax+line_t.tag]
.find:
    ccall P_FindSectorFromLineTag, dword [ebp+8], dword [ebp-4]
    test eax, eax
    js .done
    mov [ebp-4], eax
    imul eax, eax, sector_t_size
    add eax, [sectors]
    mov edi, eax
    cmp dword [edi+sector_t.specialdata], 0
    jne .find
    mov dword [ebp-8], 1
    ccall Z_Malloc, plat_t_size, PU_LEVSPEC, 0
    mov esi, eax
    ccall P_AddThinker, esi
    mov ebx, [ebp+12]
    mov [esi+plat_t.type], ebx
    mov [esi+plat_t.sector], edi
    mov [edi+sector_t.specialdata], esi
    mov dword [esi+thinker_t.function], T_PlatRaise
    mov dword [esi+plat_t.crush], 0
    mov eax, [ebp+8]
    mov eax, [eax+line_t.tag]
    mov [esi+plat_t.tag], eax
    cmp ebx, 3
    je .nearest
    cmp ebx, 2
    je .change
    cmp ebx, 1
    je .dwus
    cmp ebx, 4
    je .blaze
    test ebx, ebx
    jz .perpetual
    jmp .add
.nearest:
    mov dword [esi+plat_t.speed], PLATSPEED/2
    call .frontflat
    ccall P_FindNextHighestFloor, edi, dword [edi+sector_t.floorheight]
    mov [esi+plat_t.high], eax
    mov dword [esi+plat_t.wait], 0
    mov dword [esi+plat_t.status], 0
    mov dword [edi+sector_t.special], 0
    mov eax, sfx_stnmov
    call sp_platsound
    jmp .add
.change:
    mov dword [esi+plat_t.speed], PLATSPEED/2
    call .frontflat
    mov eax, [ebp+16]
    shl eax, FRACBITS
    add eax, [edi+sector_t.floorheight]
    mov [esi+plat_t.high], eax
    mov dword [esi+plat_t.wait], 0
    mov dword [esi+plat_t.status], 0
    mov eax, sfx_stnmov
    call sp_platsound
    jmp .add
.dwus:
    mov dword [esi+plat_t.speed], PLATSPEED*4
    jmp .dwcommon
.blaze:
    mov dword [esi+plat_t.speed], PLATSPEED*8
.dwcommon:
    call .lowfloor
    mov eax, [edi+sector_t.floorheight]
    mov [esi+plat_t.high], eax
    mov dword [esi+plat_t.wait], 35*PLATWAIT
    mov dword [esi+plat_t.status], 1
    mov eax, sfx_pstart
    call sp_platsound
    jmp .add
.perpetual:
    mov dword [esi+plat_t.speed], PLATSPEED
    call .lowfloor
    ccall P_FindHighestFloorSurrounding, edi
    cmp eax, [edi+sector_t.floorheight]
    jge .ph
    mov eax, [edi+sector_t.floorheight]
.ph:
    mov [esi+plat_t.high], eax
    mov dword [esi+plat_t.wait], 35*PLATWAIT
    call P_Random
    and eax, 1
    mov [esi+plat_t.status], eax
    mov eax, sfx_pstart
    call sp_platsound
.add:
    ccall P_AddActivePlat, esi
    jmp .find
.done:
    mov eax, [ebp-8]
    EPILOGUE
.frontflat:                         ; sec->floorpic = sides[line->sidenum[0]].sector->floorpic
    mov eax, [ebp+8]
    mov eax, [eax+line_t.sidenum]
    imul eax, eax, side_t_size
    add eax, [sides]
    mov eax, [eax+side_t.sector]
    mov eax, [eax+sector_t.floorpic]
    mov [edi+sector_t.floorpic], eax
    ret
.lowfloor:                          ; low = min(lowest surrounding, own floor)
    ccall P_FindLowestFloorSurrounding, edi
    cmp eax, [edi+sector_t.floorheight]
    jle .lf
    mov eax, [edi+sector_t.floorheight]
.lf:
    mov [esi+plat_t.low], eax
    ret

; void P_ActivateInStasis(int tag)
FUNC P_ActivateInStasis
    mov edx, [esp+4]
    xor ecx, ecx
.lp: mov eax, [activeplats+ecx*4]
    test eax, eax
    jz .n
    cmp [eax+plat_t.tag], edx
    jne .n
    cmp dword [eax+plat_t.status], 3
    jne .n
    push dword [eax+plat_t.oldstatus]
    pop dword [eax+plat_t.status]
    mov dword [eax+thinker_t.function], T_PlatRaise
.n: inc ecx
    cmp ecx, MAXPLATS
    jl .lp
    ret

; void EV_StopPlat(line_t* line)
FUNC EV_StopPlat
    mov eax, [esp+4]
    mov edx, [eax+line_t.tag]
    xor ecx, ecx
.lp: mov eax, [activeplats+ecx*4]
    test eax, eax
    jz .n
    cmp dword [eax+plat_t.status], 3
    je .n
    cmp [eax+plat_t.tag], edx
    jne .n
    push dword [eax+plat_t.status]
    pop dword [eax+plat_t.oldstatus]
    mov dword [eax+plat_t.status], 3
    mov dword [eax+thinker_t.function], 0
.n: inc ecx
    cmp ecx, MAXPLATS
    jl .lp
    ret

; void P_AddActivePlat(plat_t* plat)
FUNC P_AddActivePlat
    mov edx, [esp+4]
    xor ecx, ecx
.lp: cmp dword [activeplats+ecx*4], 0
    je .set
    inc ecx
    cmp ecx, MAXPLATS
    jl .lp
    push sp_s_noplats
    call I_Error
.set:
    mov [activeplats+ecx*4], edx
    ret

; void P_RemoveActivePlat(plat_t* plat)
FUNC P_RemoveActivePlat
    mov edx, [esp+4]
    xor ecx, ecx
.lp: cmp [activeplats+ecx*4], edx
    je .found
    inc ecx
    cmp ecx, MAXPLATS
    jl .lp
    push sp_s_cantfindplat
    call I_Error
.found:
    mov eax, [edx+plat_t.sector]
    mov dword [eax+sector_t.specialdata], 0
    mov dword [activeplats+ecx*4], 0
    push edx
    call P_RemoveThinker
    add esp, 4
    ret

section .data
sp_s_noplats:      db "P_AddActivePlat: no more plats!", 0
sp_s_cantfindplat: db "P_RemoveActivePlat: can't find plat!", 0

section .bss
alignb 4
GLOBAL_DATA activeplats
    resd MAXPLATS
section .text
