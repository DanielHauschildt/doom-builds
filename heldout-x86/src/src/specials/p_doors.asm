; ===========================================================================
; p_doors.asm - doors. Spec 08 §5.2 - §5.5.
; vldoor_e: 0 normal 1 close30ThenOpen 2 close 3 open 4 raiseIn5Mins
;           5 blazeRaise 6 blazeOpen 7 blazeClose
; ===========================================================================

%define VDOORSPEED (FRACUNIT*2)
%define VDOORWAIT  150

section .text

; internal: S_StartSound(&[esi+vldoor_t.sector]->soundorg, sfx)  (eax = sfx)
sp_doorsound:
    mov ecx, [esi+vldoor_t.sector]
    add ecx, sector_t.soundorg
    push eax
    push ecx
    call S_StartSound
    add esp, 8
    ret

; void T_VerticalDoor(vldoor_t* door)  (§5.3)
FUNC T_VerticalDoor
    PROLOGUE 0
    mov esi, [ebp+8]
    mov eax, [esi+vldoor_t.direction]
    mov ebx, [esi+vldoor_t.type]
    cmp eax, 0
    je .waiting
    cmp eax, 2
    je .initwait
    cmp eax, -1
    je .down
    cmp eax, 1
    je .up
    jmp .done

.waiting:
    dec dword [esi+vldoor_t.topcountdown]
    jnz .done
    cmp ebx, 5
    jne .w0
    mov dword [esi+vldoor_t.direction], -1
    mov eax, sfx_bdcls
    call sp_doorsound
    jmp .done
.w0: cmp ebx, 0
    jne .w1
    mov dword [esi+vldoor_t.direction], -1
    mov eax, sfx_dorcls
    call sp_doorsound
    jmp .done
.w1: cmp ebx, 1
    jne .done
    mov dword [esi+vldoor_t.direction], 1
    mov eax, sfx_doropn
    call sp_doorsound
    jmp .done

.initwait:
    dec dword [esi+vldoor_t.topcountdown]
    jnz .done
    cmp ebx, 4
    jne .done
    mov dword [esi+vldoor_t.direction], 1
    mov dword [esi+vldoor_t.type], 0
    mov eax, sfx_doropn
    call sp_doorsound
    jmp .done

.down:
    mov edi, [esi+vldoor_t.sector]
    ccall T_MovePlane, edi, dword [esi+vldoor_t.speed], dword [edi+sector_t.floorheight], 0, 1, -1
    cmp eax, res_pastdest
    jne .dncrush
    cmp ebx, 5
    je .dnblaze
    cmp ebx, 7
    je .dnblaze
    cmp ebx, 0
    je .dnend
    cmp ebx, 2
    je .dnend
    cmp ebx, 1
    jne .done
    mov dword [esi+vldoor_t.direction], 0
    mov dword [esi+vldoor_t.topcountdown], 35*30
    jmp .done
.dnblaze:
    mov dword [edi+sector_t.specialdata], 0
    ccall P_RemoveThinker, esi
    mov eax, sfx_bdcls
    call sp_doorsound
    jmp .done
.dnend:
    mov dword [edi+sector_t.specialdata], 0
    ccall P_RemoveThinker, esi
    jmp .done
.dncrush:
    cmp eax, res_crushed
    jne .done
    cmp ebx, 7
    je .done
    cmp ebx, 2
    je .done
    mov dword [esi+vldoor_t.direction], 1
    mov eax, sfx_doropn
    call sp_doorsound
    jmp .done

.up:
    mov edi, [esi+vldoor_t.sector]
    ccall T_MovePlane, edi, dword [esi+vldoor_t.speed], dword [esi+vldoor_t.topheight], 0, 1, 1
    cmp eax, res_pastdest
    jne .done
    cmp ebx, 5
    je .upwait
    cmp ebx, 0
    je .upwait
    cmp ebx, 1
    je .upend
    cmp ebx, 6
    je .upend
    cmp ebx, 3
    jne .done
.upend:
    mov dword [edi+sector_t.specialdata], 0
    ccall P_RemoveThinker, esi
    jmp .done
.upwait:
    mov dword [esi+vldoor_t.direction], 0
    mov eax, [esi+vldoor_t.topwait]
    mov [esi+vldoor_t.topcountdown], eax
.done:
    EPILOGUE

; int EV_DoLockedDoor(line_t* line, vldoor_e type, mobj_t* thing)  (§5.2)
FUNC EV_DoLockedDoor
    PROLOGUE 0
    mov esi, [ebp+8]
    mov eax, [ebp+16]
    mov edi, [eax+mobj_t.player]
    test edi, edi
    jz .fail
    mov eax, [esi+line_t.special]
    cmp eax, 99
    je .blue
    cmp eax, 133
    je .blue
    cmp eax, 134
    je .red
    cmp eax, 135
    je .red
    cmp eax, 136
    je .yellow
    cmp eax, 137
    je .yellow
    jmp .go
.blue:
    mov eax, it_bluecard
    mov ecx, txt_NEED_BLUE_KEY_FOR_SWITCH
    jmp .check
.red:
    mov eax, it_redcard
    mov ecx, txt_NEED_RED_KEY_FOR_SWITCH
    jmp .check
.yellow:
    mov eax, it_yellowcard
    mov ecx, txt_NEED_YELLOW_KEY_FOR_SWITCH
.check:
    cmp dword [edi+player_t.cards+eax*4], 0
    jne .go
    cmp dword [edi+player_t.cards+eax*4+12], 0      ; skull = card + 3
    jne .go
    mov [edi+player_t.message], ecx
    ccall S_StartSound, 0, sfx_oof
.fail:
    xor eax, eax
    jmp .ret
.go:
    ccall EV_DoDoor, esi, dword [ebp+12]
.ret:
    EPILOGUE

; int EV_DoDoor(line_t* line, vldoor_e type)  (§5.2)
FUNC EV_DoDoor
    PROLOGUE 8
    mov dword [ebp-4], -1
    mov dword [ebp-8], 0
.next:
    ccall P_FindSectorFromLineTag, dword [ebp+8], dword [ebp-4]
    test eax, eax
    js .done
    mov [ebp-4], eax
    imul eax, eax, sector_t_size
    add eax, [sectors]
    mov edi, eax
    cmp dword [edi+sector_t.specialdata], 0
    jne .next
    mov dword [ebp-8], 1
    ccall Z_Malloc, vldoor_t_size, PU_LEVSPEC, 0
    mov esi, eax
    ccall P_AddThinker, esi
    mov [edi+sector_t.specialdata], esi
    mov dword [esi+thinker_t.function], T_VerticalDoor
    mov [esi+vldoor_t.sector], edi
    mov ebx, [ebp+12]
    mov [esi+vldoor_t.type], ebx
    mov dword [esi+vldoor_t.topwait], VDOORWAIT
    mov dword [esi+vldoor_t.speed], VDOORSPEED
    cmp ebx, 7
    je .blazeclose
    cmp ebx, 2
    je .close
    cmp ebx, 1
    je .close30
    cmp ebx, 5
    je .blazeopen
    cmp ebx, 6
    je .blazeopen
    cmp ebx, 0
    je .open
    cmp ebx, 3
    je .open
    jmp .next
.blazeclose:
    call .lowest4
    mov dword [esi+vldoor_t.direction], -1
    mov dword [esi+vldoor_t.speed], VDOORSPEED*4
    mov eax, sfx_bdcls
    call sp_doorsound
    jmp .next
.close:
    call .lowest4
    mov dword [esi+vldoor_t.direction], -1
    mov eax, sfx_dorcls
    call sp_doorsound
    jmp .next
.close30:
    mov eax, [edi+sector_t.ceilingheight]
    mov [esi+vldoor_t.topheight], eax
    mov dword [esi+vldoor_t.direction], -1
    mov eax, sfx_dorcls
    call sp_doorsound
    jmp .next
.blazeopen:
    mov dword [esi+vldoor_t.direction], 1
    call .lowest4
    mov dword [esi+vldoor_t.speed], VDOORSPEED*4
    cmp eax, [edi+sector_t.ceilingheight]
    je .next
    mov eax, sfx_bdopn
    call sp_doorsound
    jmp .next
.open:
    mov dword [esi+vldoor_t.direction], 1
    call .lowest4
    cmp eax, [edi+sector_t.ceilingheight]
    je .next
    mov eax, sfx_doropn
    call sp_doorsound
    jmp .next
.done:
    mov eax, [ebp-8]
    EPILOGUE
.lowest4:                           ; topheight = lowest ceiling - 4 units -> eax
    ccall P_FindLowestCeilingSurrounding, edi
    sub eax, 4*FRACUNIT
    mov [esi+vldoor_t.topheight], eax
    ret

; void EV_VerticalDoor(line_t* line, mobj_t* thing)  (§5.4)
FUNC EV_VerticalDoor
    PROLOGUE 0
    mov ebx, [ebp+8]                ; line
    mov eax, [ebp+12]
    mov edx, [eax+mobj_t.player]
    mov eax, [ebx+line_t.special]
    cmp eax, 26
    je .blue
    cmp eax, 32
    je .blue
    cmp eax, 27
    je .yellow
    cmp eax, 34
    je .yellow
    cmp eax, 28
    je .red
    cmp eax, 33
    je .red
    jmp .keyok
.blue:
    mov eax, it_bluecard
    mov ecx, txt_NEED_BLUE_KEY_FOR_DOOR
    jmp .check
.yellow:
    mov eax, it_yellowcard
    mov ecx, txt_NEED_YELLOW_KEY_FOR_DOOR
    jmp .check
.red:
    mov eax, it_redcard
    mov ecx, txt_NEED_RED_KEY_FOR_DOOR
.check:
    test edx, edx
    jz .done
    cmp dword [edx+player_t.cards+eax*4], 0
    jne .keyok
    cmp dword [edx+player_t.cards+eax*4+12], 0
    jne .keyok
    mov [edx+player_t.message], ecx
    ccall S_StartSound, 0, sfx_oof
    jmp .done
.keyok:
    mov eax, [ebx+line_t.sidenum+4]
    cmp eax, -1
    jne .twosided
    ccall I_Error, sp_s_drone
.twosided:
    imul eax, eax, side_t_size
    add eax, [sides]
    mov edi, [eax+side_t.sector]    ; sec
    mov esi, [edi+sector_t.specialdata]
    test esi, esi
    jz .new
    mov eax, [ebx+line_t.special]
    cmp eax, 1
    je .reuse
    cmp eax, 26
    je .reuse
    cmp eax, 27
    je .reuse
    cmp eax, 28
    je .reuse
    cmp eax, 117
    jne .new
.reuse:
    cmp dword [esi+vldoor_t.direction], -1
    jne .reclose
    mov dword [esi+vldoor_t.direction], 1
    jmp .done
.reclose:
    mov eax, [ebp+12]
    cmp dword [eax+mobj_t.player], 0
    je .done
    mov dword [esi+vldoor_t.direction], -1
    jmp .done
.new:
    ; sound first
    mov eax, sfx_doropn
    mov ecx, [ebx+line_t.special]
    cmp ecx, 117
    je .bz
    cmp ecx, 118
    jne .snd
.bz: mov eax, sfx_bdopn
.snd:
    lea ecx, [edi+sector_t.soundorg]
    ccall S_StartSound, ecx, eax
    ccall Z_Malloc, vldoor_t_size, PU_LEVSPEC, 0
    mov esi, eax
    ccall P_AddThinker, esi
    mov [edi+sector_t.specialdata], esi
    mov dword [esi+thinker_t.function], T_VerticalDoor
    mov [esi+vldoor_t.sector], edi
    mov dword [esi+vldoor_t.direction], 1
    mov dword [esi+vldoor_t.speed], VDOORSPEED
    mov dword [esi+vldoor_t.topwait], VDOORWAIT
    mov eax, [ebx+line_t.special]
    cmp eax, 1
    je .tnormal
    cmp eax, 26
    je .tnormal
    cmp eax, 27
    je .tnormal
    cmp eax, 28
    je .tnormal
    cmp eax, 31
    je .topen
    cmp eax, 32
    je .topen
    cmp eax, 33
    je .topen
    cmp eax, 34
    je .topen
    cmp eax, 117
    je .tblazeraise
    cmp eax, 118
    jne .top
    mov dword [esi+vldoor_t.type], 6
    mov dword [ebx+line_t.special], 0
    mov dword [esi+vldoor_t.speed], VDOORSPEED*4
    jmp .top
.tnormal:
    mov dword [esi+vldoor_t.type], 0
    jmp .top
.topen:
    mov dword [esi+vldoor_t.type], 3
    mov dword [ebx+line_t.special], 0
    jmp .top
.tblazeraise:
    mov dword [esi+vldoor_t.type], 5
    mov dword [esi+vldoor_t.speed], VDOORSPEED*4
.top:
    ccall P_FindLowestCeilingSurrounding, edi
    sub eax, 4*FRACUNIT
    mov [esi+vldoor_t.topheight], eax
.done:
    EPILOGUE

; void P_SpawnDoorCloseIn30(sector_t* sec)  (§5.5)
FUNC P_SpawnDoorCloseIn30
    PROLOGUE 0
    mov edi, [ebp+8]
    ccall Z_Malloc, vldoor_t_size, PU_LEVSPEC, 0
    mov esi, eax
    ccall P_AddThinker, esi
    mov [edi+sector_t.specialdata], esi
    mov dword [edi+sector_t.special], 0
    mov dword [esi+thinker_t.function], T_VerticalDoor
    mov [esi+vldoor_t.sector], edi
    mov dword [esi+vldoor_t.direction], 0
    mov dword [esi+vldoor_t.type], 0
    mov dword [esi+vldoor_t.speed], VDOORSPEED
    mov dword [esi+vldoor_t.topcountdown], 30*35
    EPILOGUE

; void P_SpawnDoorRaiseIn5Mins(sector_t* sec, int secnum)  (§5.5)
FUNC P_SpawnDoorRaiseIn5Mins
    PROLOGUE 0
    mov edi, [ebp+8]
    ccall Z_Malloc, vldoor_t_size, PU_LEVSPEC, 0
    mov esi, eax
    ccall P_AddThinker, esi
    mov [edi+sector_t.specialdata], esi
    mov dword [edi+sector_t.special], 0
    mov dword [esi+thinker_t.function], T_VerticalDoor
    mov [esi+vldoor_t.sector], edi
    mov dword [esi+vldoor_t.direction], 2
    mov dword [esi+vldoor_t.type], 4
    mov dword [esi+vldoor_t.speed], VDOORSPEED
    ccall P_FindLowestCeilingSurrounding, edi
    sub eax, 4*FRACUNIT
    mov [esi+vldoor_t.topheight], eax
    mov dword [esi+vldoor_t.topwait], VDOORWAIT
    mov dword [esi+vldoor_t.topcountdown], 5*60*35
    EPILOGUE

section .data
sp_s_drone: db "EV_VerticalDoor: DR special type on 1-sided linedef", 0
section .text
