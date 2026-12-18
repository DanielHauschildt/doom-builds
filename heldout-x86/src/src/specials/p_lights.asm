; ===========================================================================
; p_lights.asm - changing lights. Spec 08 §4.
; ===========================================================================

%define GLOWSPEED    8
%define STROBEBRIGHT 5

section .text

; internal: allocate a light thinker of size eax with function edx -> eax
sp_newlight:
    push edx
    ccall Z_Malloc, eax, PU_LEVSPEC, 0
    pop edx
    mov [eax+thinker_t.function], edx
    push eax
    ccall P_AddThinker, eax
    pop eax
    ret

; void T_FireFlicker(fireflicker_t* flick)  (§4.3)
FUNC T_FireFlicker
    PROLOGUE 0
    mov esi, [ebp+8]
    dec dword [esi+fireflicker_t.count]
    jnz .done
    call P_Random
    and eax, 3
    shl eax, 4                      ; amount
    mov edi, [esi+fireflicker_t.sector]
    mov ecx, [edi+sector_t.lightlevel]
    sub ecx, eax
    cmp ecx, [esi+fireflicker_t.minlight]
    jge .bright
    mov ecx, [esi+fireflicker_t.minlight]
    jmp .set
.bright:
    mov ecx, [esi+fireflicker_t.maxlight]
    sub ecx, eax
.set:
    mov [edi+sector_t.lightlevel], ecx
    mov dword [esi+fireflicker_t.count], 4
.done:
    EPILOGUE

; void P_SpawnFireFlicker(sector_t* sector)
FUNC P_SpawnFireFlicker
    PROLOGUE 0
    mov edi, [ebp+8]
    mov dword [edi+sector_t.special], 0
    mov eax, fireflicker_t_size
    mov edx, T_FireFlicker
    call sp_newlight
    mov esi, eax
    mov [esi+fireflicker_t.sector], edi
    mov eax, [edi+sector_t.lightlevel]
    mov [esi+fireflicker_t.maxlight], eax
    ccall P_FindMinSurroundingLight, edi, eax
    add eax, 16
    mov [esi+fireflicker_t.minlight], eax
    mov dword [esi+fireflicker_t.count], 4
    EPILOGUE

; void T_LightFlash(lightflash_t* flash)  (§4.1)
FUNC T_LightFlash
    PROLOGUE 0
    mov esi, [ebp+8]
    dec dword [esi+lightflash_t.count]
    jnz .done
    mov edi, [esi+lightflash_t.sector]
    mov eax, [edi+sector_t.lightlevel]
    cmp eax, [esi+lightflash_t.maxlight]
    jne .tobright
    mov eax, [esi+lightflash_t.minlight]
    mov [edi+sector_t.lightlevel], eax
    call P_Random
    and eax, [esi+lightflash_t.mintime]
    jmp .cnt
.tobright:
    mov eax, [esi+lightflash_t.maxlight]
    mov [edi+sector_t.lightlevel], eax
    call P_Random
    and eax, [esi+lightflash_t.maxtime]
.cnt:
    inc eax
    mov [esi+lightflash_t.count], eax
.done:
    EPILOGUE

; void P_SpawnLightFlash(sector_t* sector)
FUNC P_SpawnLightFlash
    PROLOGUE 0
    mov edi, [ebp+8]
    mov dword [edi+sector_t.special], 0
    mov eax, lightflash_t_size
    mov edx, T_LightFlash
    call sp_newlight
    mov esi, eax
    mov [esi+lightflash_t.sector], edi
    mov eax, [edi+sector_t.lightlevel]
    mov [esi+lightflash_t.maxlight], eax
    ccall P_FindMinSurroundingLight, edi, eax
    mov [esi+lightflash_t.minlight], eax
    mov dword [esi+lightflash_t.maxtime], 64
    mov dword [esi+lightflash_t.mintime], 7
    call P_Random
    and eax, 64
    inc eax
    mov [esi+lightflash_t.count], eax
    EPILOGUE

; void T_StrobeFlash(strobe_t* flash)  (§4.2)
FUNC T_StrobeFlash
    PROLOGUE 0
    mov esi, [ebp+8]
    dec dword [esi+strobe_t.count]
    jnz .done
    mov edi, [esi+strobe_t.sector]
    mov eax, [edi+sector_t.lightlevel]
    cmp eax, [esi+strobe_t.minlight]
    jne .todark
    mov eax, [esi+strobe_t.maxlight]
    mov [edi+sector_t.lightlevel], eax
    mov eax, [esi+strobe_t.brighttime]
    mov [esi+strobe_t.count], eax
    jmp .done
.todark:
    mov eax, [esi+strobe_t.minlight]
    mov [edi+sector_t.lightlevel], eax
    mov eax, [esi+strobe_t.darktime]
    mov [esi+strobe_t.count], eax
.done:
    EPILOGUE

; void P_SpawnStrobeFlash(sector_t* sector, int fastOrSlow, int inSync)
FUNC P_SpawnStrobeFlash
    PROLOGUE 0
    mov edi, [ebp+8]
    mov eax, strobe_t_size
    mov edx, T_StrobeFlash
    call sp_newlight
    mov esi, eax
    mov [esi+strobe_t.sector], edi
    mov eax, [ebp+12]
    mov [esi+strobe_t.darktime], eax
    mov dword [esi+strobe_t.brighttime], STROBEBRIGHT
    mov eax, [edi+sector_t.lightlevel]
    mov [esi+strobe_t.maxlight], eax
    ccall P_FindMinSurroundingLight, edi, eax
    cmp eax, [esi+strobe_t.maxlight]
    jne .m
    xor eax, eax
.m: mov [esi+strobe_t.minlight], eax
    mov dword [edi+sector_t.special], 0
    mov eax, 1
    cmp dword [ebp+16], 0
    jne .c
    call P_Random
    and eax, 7
    inc eax
.c: mov [esi+strobe_t.count], eax
    EPILOGUE

; void EV_StartLightStrobing(line_t* line)  (§4.5)
FUNC EV_StartLightStrobing
    PROLOGUE 4
    mov dword [ebp-4], -1
.next:
    ccall P_FindSectorFromLineTag, dword [ebp+8], dword [ebp-4]
    test eax, eax
    js .done
    mov [ebp-4], eax
    imul eax, eax, sector_t_size
    add eax, [sectors]
    cmp dword [eax+sector_t.specialdata], 0
    jne .next
    ccall P_SpawnStrobeFlash, eax, 35, 0
    jmp .next
.done:
    EPILOGUE

; void EV_TurnTagLightsOff(line_t* line)  (§4.5)
FUNC EV_TurnTagLightsOff
    PROLOGUE 0
    mov eax, [ebp+8]
    mov edx, [eax+line_t.tag]
    mov esi, [sectors]
    xor edi, edi
.slp:
    cmp edi, [numsectors]
    jge .done
    cmp [esi+sector_t.tag], edx
    jne .snext
    push edx
    ccall P_FindMinSurroundingLight, esi, dword [esi+sector_t.lightlevel]
    pop edx
    mov [esi+sector_t.lightlevel], eax
.snext:
    add esi, sector_t_size
    inc edi
    jmp .slp
.done:
    EPILOGUE

; void EV_LightTurnOn(line_t* line, int bright)  (§4.5)
FUNC EV_LightTurnOn
    PROLOGUE 4
    mov eax, [ebp+8]
    mov eax, [eax+line_t.tag]
    mov [ebp-4], eax
    mov esi, [sectors]
    xor edi, edi
.slp:
    cmp edi, [numsectors]
    jge .done
    mov eax, [ebp-4]
    cmp [esi+sector_t.tag], eax
    jne .snext
    cmp dword [ebp+12], 0
    jne .set
    xor ebx, ebx
.llp:                               ; highest neighbor light above "bright"
    cmp ebx, [esi+sector_t.linecount]
    jge .set
    call sp_neighbor
    inc ebx
    test eax, eax
    jz .llp
    mov eax, [eax+sector_t.lightlevel]
    cmp eax, [ebp+12]
    jle .llp
    mov [ebp+12], eax
    jmp .llp
.set:
    mov eax, [ebp+12]
    mov [esi+sector_t.lightlevel], eax
.snext:
    add esi, sector_t_size
    inc edi
    jmp .slp
.done:
    EPILOGUE

; void T_Glow(glow_t* g)  (§4.4)
FUNC T_Glow
    mov edx, [esp+4]
    mov ecx, [edx+glow_t.sector]
    mov eax, [edx+glow_t.direction]
    cmp eax, -1
    je .down
    cmp eax, 1
    jne .r
    mov eax, [ecx+sector_t.lightlevel]
    add eax, GLOWSPEED
    cmp eax, [edx+glow_t.maxlight]
    jl .set
    sub eax, GLOWSPEED
    mov dword [edx+glow_t.direction], -1
    jmp .set
.down:
    mov eax, [ecx+sector_t.lightlevel]
    sub eax, GLOWSPEED
    cmp eax, [edx+glow_t.minlight]
    jg .set
    add eax, GLOWSPEED
    mov dword [edx+glow_t.direction], 1
.set:
    mov [ecx+sector_t.lightlevel], eax
.r: ret

; void P_SpawnGlowingLight(sector_t* sector)
FUNC P_SpawnGlowingLight
    PROLOGUE 0
    mov edi, [ebp+8]
    mov eax, glow_t_size
    mov edx, T_Glow
    call sp_newlight
    mov esi, eax
    mov [esi+glow_t.sector], edi
    ccall P_FindMinSurroundingLight, edi, dword [edi+sector_t.lightlevel]
    mov [esi+glow_t.minlight], eax
    mov eax, [edi+sector_t.lightlevel]
    mov [esi+glow_t.maxlight], eax
    mov dword [esi+glow_t.direction], -1
    mov dword [edi+sector_t.special], 0
    EPILOGUE
