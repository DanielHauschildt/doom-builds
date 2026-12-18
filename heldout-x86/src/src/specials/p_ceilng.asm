; ===========================================================================
; p_ceilng.asm - ceilings and the list of active ceilings. Spec 08 §7.
; ceiling_e: 0 lowerToFloor 1 raiseToHighest 2 lowerAndCrush 3 crushAndRaise
;            4 fastCrushAndRaise 5 silentCrushAndRaise
; ===========================================================================

section .text

; void T_MoveCeiling(ceiling_t* ceiling)  (§7.2)
FUNC T_MoveCeiling
    PROLOGUE 0
    mov esi, [ebp+8]
    mov edi, [esi+ceiling_t.sector]
    mov eax, [esi+ceiling_t.direction]
    cmp eax, 1
    je .up
    cmp eax, -1
    je .down
    jmp .done
.up:
    ccall T_MovePlane, edi, dword [esi+ceiling_t.speed], dword [esi+ceiling_t.topheight], 0, 1, 1
    mov ebx, eax
    call .stnmov
    cmp ebx, res_pastdest
    jne .done
    mov eax, [esi+ceiling_t.type]
    cmp eax, 1
    jne .u5
    ccall P_RemoveActiveCeiling, esi
    jmp .done
.u5: cmp eax, 5
    jne .u34
    lea ecx, [edi+sector_t.soundorg]
    ccall S_StartSound, ecx, sfx_pstop
    jmp .ugo
.u34: cmp eax, 3
    je .ugo
    cmp eax, 4
    jne .done
.ugo:
    mov dword [esi+ceiling_t.direction], -1
    jmp .done
.down:
    ccall T_MovePlane, edi, dword [esi+ceiling_t.speed], dword [esi+ceiling_t.bottomheight], \
          dword [esi+ceiling_t.crush], 1, -1
    mov ebx, eax
    call .stnmov
    mov eax, [esi+ceiling_t.type]
    cmp ebx, res_pastdest
    jne .dcrush
    cmp eax, 5
    jne .d3
    lea ecx, [edi+sector_t.soundorg]
    ccall S_StartSound, ecx, sfx_pstop
    jmp .dspeed
.d3: cmp eax, 3
    jne .d4
.dspeed:
    mov dword [esi+ceiling_t.speed], FRACUNIT
    jmp .dup
.d4: cmp eax, 4
    jne .d02
.dup:
    mov dword [esi+ceiling_t.direction], 1
    jmp .done
.d02: cmp eax, 2
    je .dremove
    test eax, eax
    jnz .done
.dremove:
    ccall P_RemoveActiveCeiling, esi
    jmp .done
.dcrush:
    cmp ebx, res_crushed
    jne .done
    cmp eax, 5
    je .slow
    cmp eax, 3
    je .slow
    cmp eax, 2
    jne .done
.slow:
    mov dword [esi+ceiling_t.speed], FRACUNIT/8
.done:
    EPILOGUE
.stnmov:                            ; every 8th tic, all but silent
    test dword [leveltime], 7
    jnz .sr
    cmp dword [esi+ceiling_t.type], 5
    je .sr
    lea ecx, [edi+sector_t.soundorg]
    ccall S_StartSound, ecx, sfx_stnmov
.sr: ret

; int EV_DoCeiling(line_t* line, ceiling_e type)  (§7.1)
FUNC EV_DoCeiling
    PROLOGUE 8
    mov dword [ebp-4], -1
    mov dword [ebp-8], 0
    mov eax, [ebp+12]
    cmp eax, 3
    jb .find
    cmp eax, 5
    ja .find
    ccall P_ActivateInStasisCeiling, dword [ebp+8]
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
    ccall Z_Malloc, ceiling_t_size, PU_LEVSPEC, 0
    mov esi, eax
    ccall P_AddThinker, esi
    mov [edi+sector_t.specialdata], esi
    mov dword [esi+thinker_t.function], T_MoveCeiling
    mov [esi+ceiling_t.sector], edi
    mov dword [esi+ceiling_t.crush], 0
    mov ebx, [ebp+12]
    cmp ebx, 4
    je .fast
    cmp ebx, 3
    je .crush
    cmp ebx, 5
    je .crush
    cmp ebx, 2
    je .lower
    cmp ebx, 0
    je .lower
    cmp ebx, 1
    jne .common
    ccall P_FindHighestCeilingSurrounding, edi
    mov [esi+ceiling_t.topheight], eax
    mov dword [esi+ceiling_t.direction], 1
    mov dword [esi+ceiling_t.speed], FRACUNIT
    jmp .common
.fast:
    mov dword [esi+ceiling_t.crush], 1
    mov eax, [edi+sector_t.ceilingheight]
    mov [esi+ceiling_t.topheight], eax
    mov eax, [edi+sector_t.floorheight]
    add eax, 8*FRACUNIT
    mov [esi+ceiling_t.bottomheight], eax
    mov dword [esi+ceiling_t.direction], -1
    mov dword [esi+ceiling_t.speed], FRACUNIT*2
    jmp .common
.crush:
    mov dword [esi+ceiling_t.crush], 1
    mov eax, [edi+sector_t.ceilingheight]
    mov [esi+ceiling_t.topheight], eax
.lower:
    mov eax, [edi+sector_t.floorheight]
    test ebx, ebx
    jz .l0
    add eax, 8*FRACUNIT
.l0:
    mov [esi+ceiling_t.bottomheight], eax
    mov dword [esi+ceiling_t.direction], -1
    mov dword [esi+ceiling_t.speed], FRACUNIT
.common:
    mov eax, [edi+sector_t.tag]
    mov [esi+ceiling_t.tag], eax
    mov [esi+ceiling_t.type], ebx
    ccall P_AddActiveCeiling, esi
    jmp .find
.done:
    mov eax, [ebp-8]
    EPILOGUE

; void P_AddActiveCeiling(ceiling_t* c)  (§7.3: if full, not listed)
FUNC P_AddActiveCeiling
    mov edx, [esp+4]
    xor ecx, ecx
.lp: cmp dword [activeceilings+ecx*4], 0
    je .set
    inc ecx
    cmp ecx, MAXCEILINGS
    jl .lp
    ret
.set:
    mov [activeceilings+ecx*4], edx
    ret

; void P_RemoveActiveCeiling(ceiling_t* c)
FUNC P_RemoveActiveCeiling
    mov edx, [esp+4]
    xor ecx, ecx
.lp: cmp [activeceilings+ecx*4], edx
    je .found
    inc ecx
    cmp ecx, MAXCEILINGS
    jl .lp
    ret
.found:
    mov eax, [edx+ceiling_t.sector]
    mov dword [eax+sector_t.specialdata], 0
    mov dword [activeceilings+ecx*4], 0
    push edx
    call P_RemoveThinker
    add esp, 4
    ret

; void P_ActivateInStasisCeiling(line_t* line)
FUNC P_ActivateInStasisCeiling
    mov eax, [esp+4]
    mov edx, [eax+line_t.tag]
    xor ecx, ecx
.lp: mov eax, [activeceilings+ecx*4]
    test eax, eax
    jz .n
    cmp [eax+ceiling_t.tag], edx
    jne .n
    cmp dword [eax+ceiling_t.direction], 0
    jne .n
    push dword [eax+ceiling_t.olddirection]
    pop dword [eax+ceiling_t.direction]
    mov dword [eax+thinker_t.function], T_MoveCeiling
.n: inc ecx
    cmp ecx, MAXCEILINGS
    jl .lp
    ret

; int EV_CeilingCrushStop(line_t* line)
FUNC EV_CeilingCrushStop
    mov eax, [esp+4]
    mov edx, [eax+line_t.tag]
    push ebx
    xor ebx, ebx                    ; rtn
    xor ecx, ecx
.lp: mov eax, [activeceilings+ecx*4]
    test eax, eax
    jz .n
    cmp [eax+ceiling_t.tag], edx
    jne .n
    cmp dword [eax+ceiling_t.direction], 0
    je .n
    push dword [eax+ceiling_t.direction]
    pop dword [eax+ceiling_t.olddirection]
    mov dword [eax+thinker_t.function], 0
    mov dword [eax+ceiling_t.direction], 0
    mov ebx, 1
.n: inc ecx
    cmp ecx, MAXCEILINGS
    jl .lp
    mov eax, ebx
    pop ebx
    ret

section .bss
alignb 4
GLOBAL_DATA activeceilings
    resd MAXCEILINGS
section .text
