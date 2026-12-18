; ===========================================================================
; p_user.asm - player movement and think (p_user.c). spec 04 §9
; ===========================================================================
section .text

%define MAXBOB 0x100000
%define ANG5   (ANG90/18)
%define INVERSECOLORMAP 32

; P_Thrust(player, angle, move)
FUNC P_Thrust
    push ebx
    push esi
    mov eax, [esp+12]
    mov ebx, [eax + player_t.mo]
    mov esi, [esp+16]
    shr esi, ANGLETOFINESHIFT
    mov ecx, [esp+20]
    mov eax, [finecosine + esi*4]
    imul ecx
    shrd eax, edx, 16
    add [ebx + mobj_t.momx], eax
    mov eax, [finesine + esi*4]
    imul ecx
    shrd eax, edx, 16
    add [ebx + mobj_t.momy], eax
    pop esi
    pop ebx
    ret

; P_CalcHeight(player) (04 §9.4)
FUNC P_CalcHeight
    push ebx
    push esi
    mov esi, [esp+12]
    mov ebx, [esi + player_t.mo]
    mov eax, [ebx + mobj_t.momx]
    imul eax
    shrd eax, edx, 16
    mov ecx, eax
    mov eax, [ebx + mobj_t.momy]
    imul eax
    shrd eax, edx, 16
    add eax, ecx
    sar eax, 2
    cmp eax, MAXBOB
    jle .b1
    mov eax, MAXBOB
.b1:
    mov [esi + player_t.bob], eax
    test dword [esi + player_t.cheats], CF_NOMOMENTUM
    jnz .air
    cmp dword [onground], 0
    jne .ground
.air:
    mov eax, [ebx + mobj_t.z]
    add eax, [esi + player_t.viewheight]
    mov [esi + player_t.viewz], eax
    jmp .r
.ground:
    cmp dword [esi + player_t.playerstate], PST_LIVE
    jne .calc
    mov eax, [esi + player_t.viewheight]
    add eax, [esi + player_t.deltaviewheight]
    cmp eax, VIEWHEIGHT
    jle .v1
    mov eax, VIEWHEIGHT
    mov dword [esi + player_t.deltaviewheight], 0
.v1:
    cmp eax, VIEWHEIGHT/2
    jge .v2
    mov eax, VIEWHEIGHT/2
    cmp dword [esi + player_t.deltaviewheight], 0
    jg .v2
    mov dword [esi + player_t.deltaviewheight], 1
.v2:
    mov [esi + player_t.viewheight], eax
    mov eax, [esi + player_t.deltaviewheight]
    test eax, eax
    jz .calc
    add eax, FRACUNIT/4
    jnz .v3
    mov eax, 1
.v3:
    mov [esi + player_t.deltaviewheight], eax
.calc:
    imul ecx, [leveltime], FINEANGLES/20
    and ecx, FINEMASK
    mov eax, [esi + player_t.bob]
    cdq
    sub eax, edx
    sar eax, 1
    imul dword [finesine + ecx*4]
    shrd eax, edx, 16
    add eax, [ebx + mobj_t.z]
    add eax, [esi + player_t.viewheight]
    mov ecx, [ebx + mobj_t.ceilingz]
    sub ecx, 4*FRACUNIT
    cmp eax, ecx
    jle .v4
    mov eax, ecx
.v4:
    mov [esi + player_t.viewz], eax
.r:
    pop esi
    pop ebx
    ret

; P_MovePlayer(player) (04 §9.3)
FUNC P_MovePlayer
    push ebx
    push esi
    mov esi, [esp+12]
    mov ebx, [esi + player_t.mo]
    movsx eax, word [esi + player_t.cmd + ticcmd_t.angleturn]
    shl eax, 16
    add [ebx + mobj_t.angle], eax
    xor eax, eax
    mov ecx, [ebx + mobj_t.z]
    cmp ecx, [ebx + mobj_t.floorz]
    setle al
    mov [onground], eax
    test eax, eax
    jz .nothrust
    movsx eax, byte [esi + player_t.cmd + ticcmd_t.forwardmove]
    test eax, eax
    jz .ns1
    shl eax, 11
    ccall P_Thrust, esi, dword [ebx + mobj_t.angle], eax
.ns1:
    movsx eax, byte [esi + player_t.cmd + ticcmd_t.sidemove]
    test eax, eax
    jz .nothrust
    shl eax, 11
    mov ecx, [ebx + mobj_t.angle]
    sub ecx, ANG90
    ccall P_Thrust, esi, ecx, eax
.nothrust:
    mov al, [esi + player_t.cmd + ticcmd_t.forwardmove]
    or al, [esi + player_t.cmd + ticcmd_t.sidemove]
    jz .r
    cmp dword [ebx + mobj_t.state], states + S_PLAYER*state_t_size
    jne .r
    ccall P_SetMobjState, ebx, S_PLAYER_CHASE_1
.r:
    pop esi
    pop ebx
    ret

; P_DeathThink(player) (04 §9.6)
FUNC P_DeathThink
    push ebx
    push esi
    mov esi, [esp+12]
    ccall P_MovePsprites, esi
    mov eax, [esi + player_t.viewheight]
    cmp eax, 6*FRACUNIT
    jle .d1
    sub eax, FRACUNIT
.d1:
    cmp eax, 6*FRACUNIT
    jge .d2
    mov eax, 6*FRACUNIT
.d2:
    mov [esi + player_t.viewheight], eax
    mov dword [esi + player_t.deltaviewheight], 0
    mov ebx, [esi + player_t.mo]
    xor eax, eax
    mov ecx, [ebx + mobj_t.z]
    cmp ecx, [ebx + mobj_t.floorz]
    setle al
    mov [onground], eax
    ccall P_CalcHeight, esi
    mov ecx, [esi + player_t.attacker]
    test ecx, ecx
    jz .noatt
    cmp ecx, ebx
    je .noatt
    ccall R_PointToAngle2, dword [ebx + mobj_t.x], dword [ebx + mobj_t.y], dword [ecx + mobj_t.x], dword [ecx + mobj_t.y]
    mov edx, eax
    sub edx, [ebx + mobj_t.angle]
    cmp edx, ANG5
    jb .face
    cmp edx, -ANG5
    ja .face
    cmp edx, ANG180
    jae .cw
    add dword [ebx + mobj_t.angle], ANG5
    jmp .use
.cw:
    sub dword [ebx + mobj_t.angle], ANG5
    jmp .use
.face:
    mov [ebx + mobj_t.angle], eax
.noatt:
    cmp dword [esi + player_t.damagecount], 0
    je .use
    dec dword [esi + player_t.damagecount]
.use:
    test byte [esi + player_t.cmd + ticcmd_t.buttons], BT_USE
    jz .r
    mov dword [esi + player_t.playerstate], PST_REBORN
.r:
    pop esi
    pop ebx
    ret

; P_PlayerThink(player) (04 §9.2)
FUNC P_PlayerThink
    push ebx
    push esi
    push edi
    mov esi, [esp+16]
    mov ebx, [esi + player_t.mo]
    test dword [esi + player_t.cheats], CF_NOCLIP
    jz .nc
    or dword [ebx + mobj_t.flags], MF_NOCLIP
    jmp .nc2
.nc:
    and dword [ebx + mobj_t.flags], ~MF_NOCLIP
.nc2:
    test dword [ebx + mobj_t.flags], MF_JUSTATTACKED
    jz .nja
    mov word [esi + player_t.cmd + ticcmd_t.angleturn], 0
    mov byte [esi + player_t.cmd + ticcmd_t.forwardmove], 0xc800/512
    mov byte [esi + player_t.cmd + ticcmd_t.sidemove], 0
    and dword [ebx + mobj_t.flags], ~MF_JUSTATTACKED
.nja:
    cmp dword [esi + player_t.playerstate], PST_DEAD
    jne .alive
    ccall P_DeathThink, esi
    jmp .r
.alive:
    cmp dword [ebx + mobj_t.reactiontime], 0
    je .move
    dec dword [ebx + mobj_t.reactiontime]
    jmp .moved
.move:
    ccall P_MovePlayer, esi
.moved:
    ccall P_CalcHeight, esi
    mov ebx, [esi + player_t.mo]
    mov eax, [ebx + mobj_t.subsector]
    mov eax, [eax + subsector_t.sector]
    cmp dword [eax + sector_t.special], 0
    je .nospec
    ccall P_PlayerInSpecialSector, esi
.nospec:
    movzx eax, byte [esi + player_t.cmd + ticcmd_t.buttons]
    test eax, BT_SPECIAL
    jz .nsp
    xor eax, eax
    mov [esi + player_t.cmd + ticcmd_t.buttons], al
.nsp:
    test eax, BT_CHANGE
    jz .nochange
    and eax, BT_WEAPONMASK
    shr eax, BT_WEAPONSHIFT
    mov edi, eax                    ; newweapon
    test edi, edi
    jnz .w1
    cmp dword [esi + player_t.weaponowned + wp_chainsaw*4], 0
    je .w1
    cmp dword [esi + player_t.readyweapon], wp_chainsaw
    jne .saw
    cmp dword [esi + player_t.powers + pw_strength*4], 0
    jne .w1
.saw:
    mov edi, wp_chainsaw
.w1:
    cmp dword [gamemode], commercial
    jne .w2
    cmp edi, wp_shotgun
    jne .w2
    cmp dword [esi + player_t.weaponowned + wp_supershotgun*4], 0
    je .w2
    cmp dword [esi + player_t.readyweapon], wp_supershotgun
    je .w2
    mov edi, wp_supershotgun
.w2:
    cmp dword [esi + player_t.weaponowned + edi*4], 0
    je .nochange
    cmp edi, [esi + player_t.readyweapon]
    je .nochange
    cmp edi, wp_plasma
    je .shw
    cmp edi, wp_bfg
    jne .setw
.shw:
    cmp dword [gamemode], shareware
    je .nochange
.setw:
    mov [esi + player_t.pendingweapon], edi
.nochange:
    test byte [esi + player_t.cmd + ticcmd_t.buttons], BT_USE
    jz .nouse
    cmp dword [esi + player_t.usedown], 0
    jne .used
    ccall P_UseLines, esi
    mov dword [esi + player_t.usedown], 1
    jmp .used
.nouse:
    mov dword [esi + player_t.usedown], 0
.used:
    ccall P_MovePsprites, esi
    ; powers (04 §9.7)
    cmp dword [esi + player_t.powers + pw_strength*4], 0
    je .p1
    inc dword [esi + player_t.powers + pw_strength*4]
.p1:
    cmp dword [esi + player_t.powers + pw_invulnerability*4], 0
    je .p2
    dec dword [esi + player_t.powers + pw_invulnerability*4]
.p2:
    cmp dword [esi + player_t.powers + pw_invisibility*4], 0
    je .p3
    dec dword [esi + player_t.powers + pw_invisibility*4]
    jnz .p3
    mov eax, [esi + player_t.mo]
    and dword [eax + mobj_t.flags], ~MF_SHADOW
.p3:
    cmp dword [esi + player_t.powers + pw_infrared*4], 0
    je .p4
    dec dword [esi + player_t.powers + pw_infrared*4]
.p4:
    cmp dword [esi + player_t.powers + pw_ironfeet*4], 0
    je .p5
    dec dword [esi + player_t.powers + pw_ironfeet*4]
.p5:
    cmp dword [esi + player_t.damagecount], 0
    je .p6
    dec dword [esi + player_t.damagecount]
.p6:
    cmp dword [esi + player_t.bonuscount], 0
    je .p7
    dec dword [esi + player_t.bonuscount]
.p7:
    xor ecx, ecx
    mov eax, [esi + player_t.powers + pw_invulnerability*4]
    test eax, eax
    jz .ir
    cmp eax, 4*32
    jg .inv
    test eax, 8
    jz .setcm
.inv:
    mov ecx, INVERSECOLORMAP
    jmp .setcm
.ir:
    mov eax, [esi + player_t.powers + pw_infrared*4]
    test eax, eax
    jz .setcm
    cmp eax, 4*32
    jg .ir1
    test eax, 8
    jz .setcm
.ir1:
    mov ecx, 1
.setcm:
    mov [esi + player_t.fixedcolormap], ecx
.r:
    pop edi
    pop esi
    pop ebx
    ret

section .bss
alignb 4
GLOBAL_DATA onground
    resd 1

section .text
