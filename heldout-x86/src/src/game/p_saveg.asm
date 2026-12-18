; ===========================================================================
; p_saveg.asm - saved games (p_saveg.c + G_DoSaveGame/G_DoLoadGame)
;   spec 12 §4-§6. Slot n lives at I_SaveAreaLBA() + n*0x2C000/512.
; ===========================================================================
section .text

%define SAVEGAMESIZE  0x2C000
%define SAVESECTORS   (SAVEGAMESIZE/512)
%define SV_BUFSIZE    0x400000
%define MAXCEILINGS   30

; sv_getbuf -> eax = save buffer (allocated once)
sv_getbuf:
    mov eax, [sv_buffer]
    test eax, eax
    jnz .r
    ccall Z_Malloc, SV_BUFSIZE, PU_STATIC, 0
    mov [sv_buffer], eax
.r: ret

; sv_pad: edi = save_p; pads with zeros to a multiple of 4 from the buffer start
sv_pad:
.l: mov eax, edi
    sub eax, [sv_buffer]
    test eax, 3
    jz .r
    mov byte [edi], 0
    inc edi
    jmp .l
.r: ret

; sv_upad: esi = load pointer, skip to a multiple of 4
sv_upad:
    mov eax, esi
    sub eax, [sv_buffer]
    add eax, 3
    and eax, ~3
    add eax, [sv_buffer]
    mov esi, eax
    ret

; sv_disk(write, slot, sectors) - transfers sv_buffer in chunks of 128 sectors
sv_disk:
    PROLOGUE
    call I_SaveAreaLBA
    imul ebx, [ebp+12], SAVESECTORS
    add ebx, eax                    ; lba
    mov esi, [sv_buffer]
    mov edi, [ebp+16]
.l: test edi, edi
    jz .d
    mov ecx, edi
    cmp ecx, 128
    jbe .c
    mov ecx, 128
.c: push ecx
    ccall I_DiskIO, dword [ebp+8], ebx, ecx, esi
    pop ecx
    add ebx, ecx
    sub edi, ecx
    shl ecx, 9
    add esi, ecx
    jmp .l
.d: EPILOGUE

; ---------------------------------------------------------------------------
; P_ArchivePlayers - 12 §5.2   (edi = save_p, in/out)
P_ArchivePlayers:
    push ebx
    push esi
    xor ebx, ebx
.pl:
    cmp dword [playeringame + ebx*4], 0
    je .n
    call sv_pad
    mov esi, ebx
    imul esi, player_t_size
    add esi, players
    push edi
    mov ecx, player_t_size/4
    rep movsd
    pop edx
    mov dword [edx+player_t.mo], 0
    mov dword [edx+player_t.message], 0
    mov dword [edx+player_t.attacker], 0
    xor ecx, ecx
.ps:
    mov eax, [edx + player_t.psprites + ecx]
    test eax, eax
    jz .psn
    sub eax, states
    push edx
    xor edx, edx
    push ecx
    mov ecx, state_t_size
    div ecx
    pop ecx
    pop edx
    mov [edx + player_t.psprites + ecx], eax
.psn:
    add ecx, pspdef_t_size
    cmp ecx, 2*pspdef_t_size
    jb .ps
.n: inc ebx
    cmp ebx, MAXPLAYERS
    jb .pl
    pop esi
    pop ebx
    ret

P_UnArchivePlayers:                 ; esi = load pointer
    push ebx
    push edi
    xor ebx, ebx
.pl:
    cmp dword [playeringame + ebx*4], 0
    je .n
    call sv_upad
    mov edi, ebx
    imul edi, player_t_size
    add edi, players
    push edi
    mov ecx, player_t_size/4
    rep movsd
    pop edx
    mov dword [edx+player_t.mo], 0
    mov dword [edx+player_t.message], 0
    mov dword [edx+player_t.attacker], 0
    xor ecx, ecx
.ps:
    mov eax, [edx + player_t.psprites + ecx]
    test eax, eax
    jz .psn
    imul eax, state_t_size
    add eax, states
    mov [edx + player_t.psprites + ecx], eax
.psn:
    add ecx, pspdef_t_size
    cmp ecx, 2*pspdef_t_size
    jb .ps
.n: inc ebx
    cmp ebx, MAXPLAYERS
    jb .pl
    pop edi
    pop ebx
    ret

; ---------------------------------------------------------------------------
; P_ArchiveWorld - 12 §5.3
%macro SVW_SAR 1
    mov eax, %1
    sar eax, FRACBITS
    stosw
%endmacro
%macro SVW 1
    mov eax, %1
    stosw
%endmacro

P_ArchiveWorld:
    push ebx
    push esi
    mov esi, [sectors]
    mov ebx, [numsectors]
.sl: test ebx, ebx
    jz .lines
    SVW_SAR [esi+sector_t.floorheight]
    SVW_SAR [esi+sector_t.ceilingheight]
    SVW [esi+sector_t.floorpic]
    SVW [esi+sector_t.ceilingpic]
    SVW [esi+sector_t.lightlevel]
    SVW [esi+sector_t.special]
    SVW [esi+sector_t.tag]
    add esi, sector_t_size
    dec ebx
    jmp .sl
.lines:
    mov esi, [lines]
    mov ebx, [numlines]
.ll: test ebx, ebx
    jz .done
    SVW [esi+line_t.flags]
    SVW [esi+line_t.special]
    SVW [esi+line_t.tag]
    xor ecx, ecx
.sd: mov eax, [esi+line_t.sidenum+ecx*4]
    cmp eax, -1
    je .sdn
    imul edx, eax, side_t_size
    add edx, [sides]
    SVW_SAR [edx+side_t.textureoffset]
    SVW_SAR [edx+side_t.rowoffset]
    SVW [edx+side_t.toptexture]
    SVW [edx+side_t.bottomtexture]
    SVW [edx+side_t.midtexture]
.sdn: inc ecx
    cmp ecx, 2
    jb .sd
    add esi, line_t_size
    dec ebx
    jmp .ll
.done:
    pop esi
    pop ebx
    ret

%macro SVR_SHL 1
    movsx eax, word [esi]
    add esi, 2
    shl eax, FRACBITS
    mov %1, eax
%endmacro
%macro SVR 1
    movsx eax, word [esi]
    add esi, 2
    mov %1, eax
%endmacro

P_UnArchiveWorld:                   ; esi = load pointer
    push ebx
    push edi
    mov edi, [sectors]
    mov ebx, [numsectors]
.sl: test ebx, ebx
    jz .lines
    SVR_SHL [edi+sector_t.floorheight]
    SVR_SHL [edi+sector_t.ceilingheight]
    SVR [edi+sector_t.floorpic]
    SVR [edi+sector_t.ceilingpic]
    SVR [edi+sector_t.lightlevel]
    SVR [edi+sector_t.special]
    SVR [edi+sector_t.tag]
    mov dword [edi+sector_t.specialdata], 0
    mov dword [edi+sector_t.soundtarget], 0
    add edi, sector_t_size
    dec ebx
    jmp .sl
.lines:
    mov edi, [lines]
    mov ebx, [numlines]
.ll: test ebx, ebx
    jz .done
    SVR [edi+line_t.flags]
    SVR [edi+line_t.special]
    SVR [edi+line_t.tag]
    xor ecx, ecx
.sd: mov eax, [edi+line_t.sidenum+ecx*4]
    cmp eax, -1
    je .sdn
    imul edx, eax, side_t_size
    add edx, [sides]
    SVR_SHL [edx+side_t.textureoffset]
    SVR_SHL [edx+side_t.rowoffset]
    SVR [edx+side_t.toptexture]
    SVR [edx+side_t.bottomtexture]
    SVR [edx+side_t.midtexture]
.sdn: inc ecx
    cmp ecx, 2
    jb .sd
    add edi, line_t_size
    dec ebx
    jmp .ll
.done:
    pop edi
    pop ebx
    ret

; ---------------------------------------------------------------------------
; P_ArchiveThinkers - objects, 12 §5.4
P_ArchiveThinkers:
    push ebx
    push esi
    mov ebx, [thinkercap + thinker_t.next]
.l: cmp ebx, thinkercap
    je .d
    cmp dword [ebx+thinker_t.function], P_MobjThinker
    jne .n
    mov al, 1
    stosb
    call sv_pad
    mov edx, edi
    mov esi, ebx
    mov ecx, 154
    rep movsb
    xor eax, eax
    mov [edx+0], eax
    mov [edx+4], eax
    mov [edx+8], eax
    mov [edx+24], eax
    mov [edx+28], eax
    mov [edx+44], eax
    mov [edx+48], eax
    mov [edx+52], eax
    mov [edx+56], eax
    mov [edx+60], eax
    mov [edx+84], eax
    mov [edx+92], eax
    mov [edx+120], eax
    mov [edx+150], eax
    mov eax, [edx+mobj_t.state]
    sub eax, states
    push edx
    xor edx, edx
    mov ecx, state_t_size
    div ecx
    pop edx
    mov [edx+mobj_t.state], eax
    mov eax, [edx+mobj_t.player]
    test eax, eax
    jz .n
    sub eax, players
    push edx
    xor edx, edx
    mov ecx, player_t_size
    div ecx
    pop edx
    inc eax
    mov [edx+mobj_t.player], eax
.n: mov ebx, [ebx+thinker_t.next]
    jmp .l
.d: mov al, 0
    stosb
    pop esi
    pop ebx
    ret

P_UnArchiveThinkers:                ; esi = load pointer
    PROLOGUE 4
    mov [ebp-4], esi
    ; remove all current thinkers
    mov ebx, [thinkercap + thinker_t.next]
.rl: cmp ebx, thinkercap
    je .rd
    mov esi, [ebx+thinker_t.next]
    cmp dword [ebx+thinker_t.function], P_MobjThinker
    jne .zf
    ccall P_RemoveMobj, ebx
    jmp .rn
.zf: ccall Z_Free, ebx
.rn: mov ebx, esi
    jmp .rl
.rd:
    call P_InitThinkers
    mov esi, [ebp-4]
.l: movzx eax, byte [esi]
    inc esi
    test eax, eax
    jz .done
    cmp eax, 1
    je .mobj
    push eax
    push sv_s_badclass
    call I_Error
.mobj:
    call sv_upad
    ccall Z_Malloc, mobj_t_size, PU_LEVEL, 0
    mov ebx, eax
    mov edi, eax
    mov ecx, 154
    rep movsb
    xor eax, eax
    mov [ebx+0], eax
    mov [ebx+4], eax
    mov [ebx+8], eax
    mov [ebx+24], eax
    mov [ebx+28], eax
    mov [ebx+44], eax
    mov [ebx+48], eax
    mov [ebx+52], eax
    mov [ebx+56], eax
    mov [ebx+60], eax
    mov [ebx+84], eax
    mov [ebx+92], eax
    mov [ebx+120], eax
    mov [ebx+150], ax
    mov [ebx+152], eax
    mov [ebx+156], eax
    imul eax, [ebx+mobj_t.state], state_t_size
    add eax, states
    mov [ebx+mobj_t.state], eax
    mov eax, [ebx+mobj_t.player]
    test eax, eax
    jz .np
    dec eax
    imul eax, player_t_size
    add eax, players
    mov [ebx+mobj_t.player], eax
    mov [eax+player_t.mo], ebx
.np:
    ccall P_SetThingPosition, ebx
    imul eax, [ebx+mobj_t.type], mobjinfo_t_size
    add eax, mobjinfo
    mov [ebx+mobj_t.info], eax
    mov eax, [ebx+mobj_t.subsector]
    test eax, eax
    jz .nss
    mov eax, [eax+subsector_t.sector]
    mov ecx, [eax+sector_t.floorheight]
    mov [ebx+mobj_t.floorz], ecx
    mov ecx, [eax+sector_t.ceilingheight]
    mov [ebx+mobj_t.ceilingz], ecx
.nss:
    mov dword [ebx+thinker_t.function], P_MobjThinker
    ccall P_AddThinker, ebx
    jmp .l
.done:
    mov [sv_loadp], esi
    EPILOGUE

; ---------------------------------------------------------------------------
; P_ArchiveSpecials - movers, 12 §5.5
; sv_wmover: ebx = thinker, ecx = size, edx = kind, eax = offset of sector field
sv_wmover:
    push esi
    push eax
    push ecx
    mov al, dl
    stosb
    call sv_pad
    pop ecx
    mov edx, edi
    mov esi, ebx
    rep movsb
    xor eax, eax
    mov [edx], eax
    mov [edx+4], eax
    cmp dword [edx+8], 0
    setne al
    mov [edx+8], eax
    pop ecx                          ; sector offset
    mov eax, [edx+ecx]
    sub eax, [sectors]
    push edx
    xor edx, edx
    push ecx
    mov ecx, sector_t_size
    div ecx
    pop ecx
    pop edx
    mov [edx+ecx], eax
    pop esi
    ret

P_ArchiveSpecials:
    push ebx
    push esi
    mov ebx, [thinkercap + thinker_t.next]
.l: cmp ebx, thinkercap
    je .d
    mov eax, [ebx+thinker_t.function]
    test eax, eax
    jnz .f
    ; paused: only ceilings in the active list are stored
    xor ecx, ecx
.ac: cmp [activeceilings + ecx*4], ebx
    je .ceil
    inc ecx
    cmp ecx, MAXCEILINGS
    jb .ac
    jmp .n
.f: cmp eax, T_MoveCeiling
    je .ceil
    cmp eax, T_VerticalDoor
    je .door
    cmp eax, T_MoveFloor
    je .floor
    cmp eax, T_PlatRaise
    je .plat
    cmp eax, T_LightFlash
    je .flash
    cmp eax, T_StrobeFlash
    je .strobe
    cmp eax, T_Glow
    je .glow
    jmp .n
.ceil: mov ecx, ceiling_t_size
    mov edx, 0
    mov eax, ceiling_t.sector
    call sv_wmover
    jmp .n
.door: mov ecx, vldoor_t_size
    mov edx, 1
    mov eax, vldoor_t.sector
    call sv_wmover
    jmp .n
.floor:
    mov al, 2
    stosb
    call sv_pad
    xor eax, eax
    stosd
    stosd
    mov eax, 1
    stosd
    mov eax, [ebx+floormove_t.type]
    stosd
    mov eax, [ebx+floormove_t.crush]
    stosd
    mov eax, [ebx+floormove_t.sector]
    sub eax, [sectors]
    xor edx, edx
    mov ecx, sector_t_size
    div ecx
    stosd
    mov eax, [ebx+floormove_t.direction]
    stosd
    mov eax, [ebx+floormove_t.newspecial]
    stosd
    mov eax, [ebx+floormove_t.texture]
    stosw
    mov eax, [ebx+floormove_t.floordestheight]
    stosd
    mov eax, [ebx+floormove_t.speed]
    stosd
    jmp .n
.plat: mov ecx, plat_t_size
    mov edx, 3
    mov eax, plat_t.sector
    call sv_wmover
    jmp .n
.flash: mov ecx, 36
    mov edx, 4
    mov eax, lightflash_t.sector
    call sv_wmover
    jmp .n
.strobe: mov ecx, 36
    mov edx, 5
    mov eax, strobe_t.sector
    call sv_wmover
    jmp .n
.glow: mov ecx, 28
    mov edx, 6
    mov eax, glow_t.sector
    call sv_wmover
.n: mov ebx, [ebx+thinker_t.next]
    jmp .l
.d: mov al, 7
    stosb
    pop esi
    pop ebx
    ret

; sv_rmover: esi = load ptr (after pad), ecx = bytes to copy, edx = alloc size,
; eax = sector field offset -> ebx = new thinker (sector fixed, specialdata NOT set)
sv_rmover:
    push eax
    push ecx
    ccall Z_Malloc, edx, PU_LEVEL, 0
    mov ebx, eax
    mov edi, eax
    pop ecx
    rep movsb
    pop ecx
    imul eax, [ebx+ecx], sector_t_size
    add eax, [sectors]
    mov [ebx+ecx], eax
    mov dword [ebx], 0
    mov dword [ebx+4], 0
    ret

P_UnArchiveSpecials:                ; esi = load pointer -> esi after
    PROLOGUE
.l: movzx eax, byte [esi]
    inc esi
    cmp eax, 7
    je .done
    cmp eax, 6
    ja .bad
    push eax
    call sv_upad
    pop eax
    jmp [sv_rtab + eax*4]
.bad:
    push eax
    push sv_s_badspec
    call I_Error
.ceil:
    mov ecx, ceiling_t_size
    mov edx, ceiling_t_size
    mov eax, ceiling_t.sector
    call sv_rmover
    mov eax, [ebx+ceiling_t.sector]
    mov [eax+sector_t.specialdata], ebx
    cmp dword [ebx+thinker_t.function], 0
    je .c0
    mov dword [ebx+thinker_t.function], T_MoveCeiling
.c0: ccall P_AddThinker, ebx
    ccall P_AddActiveCeiling, ebx
    jmp .l
.door:
    mov ecx, vldoor_t_size
    mov edx, vldoor_t_size
    mov eax, vldoor_t.sector
    call sv_rmover
    mov eax, [ebx+vldoor_t.sector]
    mov [eax+sector_t.specialdata], ebx
    mov dword [ebx+thinker_t.function], T_VerticalDoor
    ccall P_AddThinker, ebx
    jmp .l
.floor:
    ccall Z_Malloc, floormove_t_size, PU_LEVEL, 0
    mov ebx, eax
    mov eax, [esi+12]
    mov [ebx+floormove_t.type], eax
    mov eax, [esi+16]
    mov [ebx+floormove_t.crush], eax
    imul eax, [esi+20], sector_t_size
    add eax, [sectors]
    mov [ebx+floormove_t.sector], eax
    mov [eax+sector_t.specialdata], ebx
    mov eax, [esi+24]
    mov [ebx+floormove_t.direction], eax
    mov eax, [esi+28]
    mov [ebx+floormove_t.newspecial], eax
    movsx eax, word [esi+32]
    mov [ebx+floormove_t.texture], eax
    mov eax, [esi+34]
    mov [ebx+floormove_t.floordestheight], eax
    mov eax, [esi+38]
    mov [ebx+floormove_t.speed], eax
    add esi, 42
    mov dword [ebx+thinker_t.function], T_MoveFloor
    ccall P_AddThinker, ebx
    jmp .l
.plat:
    mov ecx, plat_t_size
    mov edx, plat_t_size
    mov eax, plat_t.sector
    call sv_rmover
    mov eax, [ebx+plat_t.sector]
    mov [eax+sector_t.specialdata], ebx
    cmp dword [ebx+thinker_t.function], 0
    je .p0
    mov dword [ebx+thinker_t.function], T_PlatRaise
.p0: ccall P_AddThinker, ebx
    ccall P_AddActivePlat, ebx
    jmp .l
.flash:
    mov ecx, 36
    mov edx, lightflash_t_size
    mov eax, lightflash_t.sector
    call sv_rmover
    mov dword [ebx+thinker_t.function], T_LightFlash
    ccall P_AddThinker, ebx
    jmp .l
.strobe:
    mov ecx, 36
    mov edx, strobe_t_size
    mov eax, strobe_t.sector
    call sv_rmover
    mov dword [ebx+thinker_t.function], T_StrobeFlash
    ccall P_AddThinker, ebx
    jmp .l
.glow:
    mov ecx, 28
    mov edx, glow_t_size
    mov eax, glow_t.sector
    call sv_rmover
    mov dword [ebx+thinker_t.function], T_Glow
    ccall P_AddThinker, ebx
    jmp .l
.done:
    mov [sv_loadp], esi
    EPILOGUE

; ---------------------------------------------------------------------------
; G_DoSaveGame() - 12 §4.2, §5.1
FUNC G_DoSaveGame
    PROLOGUE
    call sv_getbuf
    mov edi, eax
    mov esi, savedescription
    mov ecx, 24
    rep movsb
    push edi
    xor eax, eax
    mov ecx, 4
    rep stosd
    pop edi
    mov eax, [gameversion]
    movzx eax, byte [g_demovers + eax]
    ccall M_Sprintf, edi, sv_s_version, eax
    add edi, 16
    mov al, [gameskill]
    stosb
    mov al, [gameepisode]
    stosb
    mov al, [gamemap]
    stosb
    xor ecx, ecx
.pg: mov al, [playeringame + ecx*4]
    stosb
    inc ecx
    cmp ecx, 4
    jb .pg
    mov eax, [leveltime]
    shr eax, 16
    stosb
    mov eax, [leveltime]
    shr eax, 8
    stosb
    mov eax, [leveltime]
    stosb
    call P_ArchivePlayers
    call P_ArchiveWorld
    call P_ArchiveThinkers
    call P_ArchiveSpecials
    mov al, 0x1d
    stosb
    mov ebx, edi
    sub ebx, [sv_buffer]            ; length
    cmp ebx, SAVEGAMESIZE
    jle .ok
    push sv_s_overrun
    call I_Error
.ok:
    ; zero the rest of the last sector
    lea ecx, [ebx+511]
    and ecx, ~511
    sub ecx, ebx
    xor eax, eax
    rep stosb
    lea eax, [ebx+511]
    shr eax, 9
    ccall sv_disk, 1, dword [savegameslot], eax
    ccall I_Printf, sv_s_saved, dword [savegameslot], ebx
    mov dword [gameaction], ga_nothing
    mov byte [savedescription], 0
    mov eax, [consoleplayer]
    imul eax, player_t_size
    mov dword [players + eax + player_t.message], txt_GAME_SAVED
    call R_FillBackScreen
    EPILOGUE

; G_DoLoadGame() - 12 §6.1
FUNC G_DoLoadGame
    PROLOGUE
    mov dword [gameaction], ga_nothing
    call sv_getbuf
    ccall sv_disk, 0, dword [g_loadslot], SAVESECTORS
    mov esi, [sv_buffer]
    ; a slot without a saved game counts as a missing file
    ccall strncmp8, esi
    mov eax, [gameversion]
    movzx eax, byte [g_demovers + eax]
    ccall M_Sprintf, sv_vcheck, sv_s_version, eax
    mov esi, [sv_buffer]
    lea eax, [esi+24]
    ccall strcmp, eax, sv_vcheck
    test eax, eax
    jnz .ret
    movzx eax, byte [esi+40]
    mov [gameskill], eax
    movzx eax, byte [esi+41]
    mov [gameepisode], eax
    movzx eax, byte [esi+42]
    mov [gamemap], eax
    xor ecx, ecx
.pg: movzx eax, byte [esi+43+ecx]
    mov [playeringame + ecx*4], eax
    inc ecx
    cmp ecx, 4
    jb .pg
    ccall G_InitNew, dword [gameskill], dword [gameepisode], dword [gamemap]
    mov esi, [sv_buffer]
    movzx eax, byte [esi+47]
    shl eax, 16
    movzx ecx, byte [esi+48]
    shl ecx, 8
    add eax, ecx
    movzx ecx, byte [esi+49]
    add eax, ecx
    mov [leveltime], eax
    add esi, 50
    call P_UnArchivePlayers
    call P_UnArchiveWorld
    call P_UnArchiveThinkers
    mov esi, [sv_loadp]
    call P_UnArchiveSpecials
    mov esi, [sv_loadp]
    cmp byte [esi], 0x1d
    je .good
    push sv_s_bad
    call I_Error
.good:
    ccall I_Printf, sv_s_loaded, dword [g_loadslot]
    cmp dword [setsizeneeded], 0
    je .ns
    call R_ExecuteSetViewSize
.ns:
    call R_FillBackScreen
.ret:
    EPILOGUE

; strncmp8(buf): fatal error unless buf+24 starts with "version "
strncmp8:
    mov eax, [esp+4]
    cmp dword [eax+24], 'vers'
    jne .bad
    cmp dword [eax+28], 'ion '
    jne .bad
    ret
.bad:
    push dword [g_loadslot]
    push sv_s_noread
    call I_Error

; G_ReadSaveDescription(int slot, char *dest) - for the menu: copies the
; description (max 23 chars + 0) and returns 1 if the slot holds a game
FUNC G_ReadSaveDescription
    PROLOGUE
    call I_SaveAreaLBA
    imul ecx, [ebp+8], SAVESECTORS
    add eax, ecx
    ccall I_DiskIO, 0, eax, 1, sv_sector
    mov edi, [ebp+12]
    mov byte [edi], 0
    xor eax, eax
    cmp dword [sv_sector+24], 'vers'
    jne .r
    cmp dword [sv_sector+28], 'ion '
    jne .r
    ccall strncpy, edi, sv_sector, 23
    mov byte [edi+23], 0
    mov eax, 1
.r: EPILOGUE

section .data
align 4
sv_rtab: dd P_UnArchiveSpecials.ceil, P_UnArchiveSpecials.door, P_UnArchiveSpecials.floor
         dd P_UnArchiveSpecials.plat, P_UnArchiveSpecials.flash, P_UnArchiveSpecials.strobe
         dd P_UnArchiveSpecials.glow
sv_s_version:  db "version %d", 0
sv_s_overrun:  db "Savegame buffer overrun", 0
sv_s_bad:      db "Bad savegame", 0
sv_s_noread:   db "Couldn't read file doomsav%d.dsg", 0
sv_loadp: dd 0
sv_s_badclass: db "Unknown tclass %i in savegame", 0
sv_s_badspec:  db "P_UnarchiveSpecials:Unknown tclass %i in savegame", 0
sv_s_saved:    db "G_DoSaveGame: slot %d, %d bytes", 10, 0
sv_s_loaded:   db "G_DoLoadGame: slot %d loaded", 10, 0
section .bss
alignb 4
sv_buffer: resd 1
sv_vcheck: resb 32
sv_sector: resb 512
section .text
