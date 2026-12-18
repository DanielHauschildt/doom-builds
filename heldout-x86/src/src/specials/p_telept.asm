; ===========================================================================
; p_telept.asm - EV_Teleport. Spec 08 §9.
; ===========================================================================

section .text

; int EV_Teleport(line_t* line, int side, mobj_t* thing)
FUNC EV_Teleport
    PROLOGUE 16
    mov edi, [ebp+16]               ; thing
    test dword [edi+mobj_t.flags], MF_MISSILE
    jnz .fail
    cmp dword [ebp+12], 1
    je .fail
    mov eax, [ebp+8]
    mov eax, [eax+line_t.tag]
    mov [ebp-4], eax                ; tag
    mov esi, [sectors]
    xor ebx, ebx
.slp:
    cmp ebx, [numsectors]
    jge .fail
    mov eax, [ebp-4]
    cmp [esi+sector_t.tag], eax
    jne .snext
    ; first teleport destination (in order of creation) in this sector
    mov edx, [thinkercap+thinker_t.next]
.tlp:
    test edx, edx
    jz .snext
    cmp edx, thinkercap
    je .snext
    cmp dword [edx+thinker_t.function], P_MobjThinker
    jne .tnext
    cmp dword [edx+mobj_t.type], MT_TELEPORT_DESTINATION
    jne .tnext
    mov eax, [edx+mobj_t.subsector]
    cmp [eax+subsector_t.sector], esi
    je .found
.tnext:
    mov edx, [edx+thinker_t.next]
    jmp .tlp
.snext:
    add esi, sector_t_size
    inc ebx
    jmp .slp

.found:
    mov esi, edx                    ; m (destination)
    mov eax, [edi+mobj_t.x]
    mov [ebp-8], eax                ; oldx
    mov eax, [edi+mobj_t.y]
    mov [ebp-12], eax               ; oldy
    mov eax, [edi+mobj_t.z]
    mov [ebp-16], eax               ; oldz
    ccall P_TeleportMove, edi, dword [esi+mobj_t.x], dword [esi+mobj_t.y]
    test eax, eax
    jz .fail
    mov eax, [edi+mobj_t.floorz]
    mov [edi+mobj_t.z], eax
    mov ecx, [edi+mobj_t.player]
    test ecx, ecx
    jz .fog1
    add eax, [ecx+player_t.viewheight]
    mov [ecx+player_t.viewz], eax
.fog1:
    ccall P_SpawnMobj, dword [ebp-8], dword [ebp-12], dword [ebp-16], MT_TELEPORT_FOG
    ccall S_StartSound, eax, sfx_telept
    ; fog 20 units in front of the destination
    mov ebx, [esi+mobj_t.angle]
    shr ebx, ANGLETOFINESHIFT
    mov ecx, [finesine+ebx*4]
    imul ecx, ecx, 20
    add ecx, [esi+mobj_t.y]
    mov eax, [finecosine+ebx*4]
    imul eax, eax, 20
    add eax, [esi+mobj_t.x]
    ccall P_SpawnMobj, eax, ecx, dword [edi+mobj_t.z], MT_TELEPORT_FOG
    ccall S_StartSound, eax, sfx_telept
    cmp dword [edi+mobj_t.player], 0
    je .noreact
    mov dword [edi+mobj_t.reactiontime], 18
.noreact:
    mov eax, [esi+mobj_t.angle]
    mov [edi+mobj_t.angle], eax
    xor eax, eax
    mov [edi+mobj_t.momx], eax
    mov [edi+mobj_t.momy], eax
    mov [edi+mobj_t.momz], eax
    mov eax, 1
    jmp .ret
.fail:
    xor eax, eax
.ret:
    EPILOGUE
