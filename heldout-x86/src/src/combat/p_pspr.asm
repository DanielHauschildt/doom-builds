; ===========================================================================
; p_pspr.asm - weapon pictures and weapon actions (spec chapter 07 §1-§3)
; Port of linuxdoom 1.10 p_pspr.c. Weapon actions are A_X(player_t*, pspdef_t*).
; ===========================================================================

%define LOWERSPEED  (6*FRACUNIT)
%define RAISESPEED  (6*FRACUNIT)
%define WEAPONBOTTOM (128*FRACUNIT)
%define WEAPONTOP   (32*FRACUNIT)
%define BFGCELLS    40

section .bss
alignb 4
GLOBAL_DATA bulletslope
    resd 1

section .text

; cb_winfo: eax = &weaponinfo[player->readyweapon]  (player in ebx)
%macro CB_WINFO 0
    imul eax, [ebx+player_t.readyweapon], weaponinfo_t_size
    add eax, weaponinfo
%endmacro

; P_SetPsprite(player, position, stnum) - spec 07 §1.1
FUNC P_SetPsprite
    PROLOGUE
    mov ebx, [ebp+8]
    mov eax, [ebp+12]
    shl eax, 4
    lea esi, [ebx+player_t.psprites+eax]
    mov edi, [ebp+16]
.loop:
    test edi, edi
    jnz .s
    mov dword [esi+pspdef_t.state], 0
    jmp .ret
.s:
    imul edi, edi, state_t_size
    add edi, states
    mov [esi+pspdef_t.state], edi
    mov eax, [edi+state_t.tics]
    mov [esi+pspdef_t.tics], eax
    mov eax, [edi+state_t.misc1]
    test eax, eax
    jz .a
    shl eax, FRACBITS
    mov [esi+pspdef_t.sx], eax
    mov eax, [edi+state_t.misc2]
    shl eax, FRACBITS
    mov [esi+pspdef_t.sy], eax
.a:
    mov eax, [edi+state_t.action]
    test eax, eax
    jz .n
    ccall eax, ebx, esi
    cmp dword [esi+pspdef_t.state], 0
    je .ret
.n:
    mov eax, [esi+pspdef_t.state]
    mov edi, [eax+state_t.nextstate]
    cmp dword [esi+pspdef_t.tics], 0
    je .loop
.ret:
    EPILOGUE

; P_BringUpWeapon(player) - spec 07 §2.1
FUNC P_BringUpWeapon
    PROLOGUE
    mov ebx, [ebp+8]
    mov eax, [ebx+player_t.pendingweapon]
    cmp eax, wp_nochange
    jne .a
    mov eax, [ebx+player_t.readyweapon]
    mov [ebx+player_t.pendingweapon], eax
.a:
    cmp eax, wp_chainsaw
    jne .b
    ccall S_StartSound, dword [ebx+player_t.mo], sfx_sawup
    mov eax, [ebx+player_t.pendingweapon]
.b:
    imul eax, eax, weaponinfo_t_size
    mov esi, [weaponinfo+eax+weaponinfo_t.upstate]
    mov dword [ebx+player_t.pendingweapon], wp_nochange
    mov dword [ebx+player_t.psprites+ps_weapon*pspdef_t_size+pspdef_t.sy], WEAPONBOTTOM
    ccall P_SetPsprite, ebx, ps_weapon, esi
    EPILOGUE

; P_CheckAmmo(player) - spec 07 §2.5
FUNC P_CheckAmmo
    PROLOGUE
    mov ebx, [ebp+8]
    CB_WINFO
    mov ecx, [eax+weaponinfo_t.ammo]
    mov edx, 1
    mov eax, [ebx+player_t.readyweapon]
    cmp eax, wp_bfg
    jne .c1
    mov edx, BFGCELLS
    jmp .c2
.c1:
    cmp eax, wp_supershotgun
    jne .c2
    mov edx, 2
.c2:
    cmp ecx, am_noammo
    je .yes
    cmp [ebx+player_t.ammo+ecx*4], edx
    jge .yes
    ; choose a new weapon
    mov esi, wp_plasma
    cmp dword [ebx+player_t.weaponowned+wp_plasma*4], 0
    je .w2
    cmp dword [ebx+player_t.ammo+am_cell*4], 0
    je .w2
    cmp dword [gamemode], shareware
    jne .set
.w2:
    mov esi, wp_supershotgun
    cmp dword [ebx+player_t.weaponowned+wp_supershotgun*4], 0
    je .w3
    cmp dword [ebx+player_t.ammo+am_shell*4], 2
    jle .w3
    cmp dword [gamemode], commercial
    je .set
.w3:
    mov esi, wp_chaingun
    cmp dword [ebx+player_t.weaponowned+wp_chaingun*4], 0
    je .w4
    cmp dword [ebx+player_t.ammo+am_clip*4], 0
    jne .set
.w4:
    mov esi, wp_shotgun
    cmp dword [ebx+player_t.weaponowned+wp_shotgun*4], 0
    je .w5
    cmp dword [ebx+player_t.ammo+am_shell*4], 0
    jne .set
.w5:
    mov esi, wp_pistol
    cmp dword [ebx+player_t.ammo+am_clip*4], 0
    jne .set
    mov esi, wp_chainsaw
    cmp dword [ebx+player_t.weaponowned+wp_chainsaw*4], 0
    jne .set
    mov esi, wp_missile
    cmp dword [ebx+player_t.weaponowned+wp_missile*4], 0
    je .w8
    cmp dword [ebx+player_t.ammo+am_misl*4], 0
    jne .set
.w8:
    mov esi, wp_bfg
    cmp dword [ebx+player_t.weaponowned+wp_bfg*4], 0
    je .w9
    cmp dword [ebx+player_t.ammo+am_cell*4], 40
    jle .w9
    cmp dword [gamemode], shareware
    jne .set
.w9:
    mov esi, wp_fist
.set:
    mov [ebx+player_t.pendingweapon], esi
    CB_WINFO
    ccall P_SetPsprite, ebx, ps_weapon, dword [eax+weaponinfo_t.downstate]
    xor eax, eax
    jmp .ret
.yes:
    mov eax, 1
.ret:
    EPILOGUE

; P_FireWeapon(player) - spec 07 §2.4
FUNC P_FireWeapon
    PROLOGUE
    mov ebx, [ebp+8]
    ccall P_CheckAmmo, ebx
    test eax, eax
    jz .ret
    ccall P_SetMobjState, dword [ebx+player_t.mo], S_PLAYER_ATTACK_1
    CB_WINFO
    ccall P_SetPsprite, ebx, ps_weapon, dword [eax+weaponinfo_t.atkstate]
    mov eax, [ebx+player_t.mo]
    ccall P_NoiseAlert, eax, eax
.ret:
    EPILOGUE

; P_DropWeapon(player)
FUNC P_DropWeapon
    push ebx
    mov ebx, [esp+8]
    CB_WINFO
    ccall P_SetPsprite, ebx, ps_weapon, dword [eax+weaponinfo_t.downstate]
    pop ebx
    ret

; A_WeaponReady(player, psp) - spec 07 §2.3
FUNC A_WeaponReady
    PROLOGUE
    mov ebx, [ebp+8]
    mov esi, [ebp+12]
    mov edi, [ebx+player_t.mo]
    mov eax, [edi+mobj_t.state]
    cmp eax, states+S_PLAYER_ATTACK_1*state_t_size
    je .p
    cmp eax, states+S_PLAYER_ATTACK_2*state_t_size
    jne .1
.p:
    ccall P_SetMobjState, edi, S_PLAYER
.1:
    cmp dword [ebx+player_t.readyweapon], wp_chainsaw
    jne .2
    cmp dword [esi+pspdef_t.state], states+S_CHAINSAW_READY*state_t_size
    jne .2
    ccall S_StartSound, edi, sfx_sawidl
.2:
    cmp dword [ebx+player_t.pendingweapon], wp_nochange
    jne .lower
    cmp dword [ebx+player_t.health], 0
    jne .3
.lower:
    CB_WINFO
    ccall P_SetPsprite, ebx, ps_weapon, dword [eax+weaponinfo_t.downstate]
    jmp .ret
.3:
    test byte [ebx+player_t.cmd+ticcmd_t.buttons], BT_ATTACK
    jz .4
    cmp dword [ebx+player_t.attackdown], 0
    je .fire
    mov eax, [ebx+player_t.readyweapon]
    cmp eax, wp_missile
    je .bob
    cmp eax, wp_bfg
    je .bob
.fire:
    mov dword [ebx+player_t.attackdown], 1
    ccall P_FireWeapon, ebx
    jmp .ret
.4:
    mov dword [ebx+player_t.attackdown], 0
.bob:
    mov ecx, [leveltime]
    shl ecx, 7
    and ecx, FINEMASK
    mov eax, [ebx+player_t.bob]
    imul dword [finecosine+ecx*4]
    shrd eax, edx, 16
    add eax, FRACUNIT
    mov [esi+pspdef_t.sx], eax
    and ecx, FINEANGLES/2-1
    mov eax, [ebx+player_t.bob]
    imul dword [finesine+ecx*4]
    shrd eax, edx, 16
    add eax, WEAPONTOP
    mov [esi+pspdef_t.sy], eax
.ret:
    EPILOGUE

; A_ReFire(player, psp) - spec 07 §2.6
FUNC A_ReFire
    push ebx
    mov ebx, [esp+8]
    test byte [ebx+player_t.cmd+ticcmd_t.buttons], BT_ATTACK
    jz .no
    cmp dword [ebx+player_t.pendingweapon], wp_nochange
    jne .no
    cmp dword [ebx+player_t.health], 0
    je .no
    inc dword [ebx+player_t.refire]
    ccall P_FireWeapon, ebx
    pop ebx
    ret
.no:
    mov dword [ebx+player_t.refire], 0
    ccall P_CheckAmmo, ebx
    pop ebx
    ret

FUNC A_CheckReload
    mov eax, [esp+4]
    ccall P_CheckAmmo, eax
    ret

; A_Lower(player, psp) - spec 07 §2.2
FUNC A_Lower
    push ebx
    mov ebx, [esp+8]
    mov ecx, [esp+12]
    add dword [ecx+pspdef_t.sy], LOWERSPEED
    cmp dword [ecx+pspdef_t.sy], WEAPONBOTTOM
    jl .r
    cmp dword [ebx+player_t.playerstate], PST_DEAD
    jne .a
    mov dword [ecx+pspdef_t.sy], WEAPONBOTTOM
    jmp .r
.a:
    cmp dword [ebx+player_t.health], 0
    jne .b
    ccall P_SetPsprite, ebx, ps_weapon, 0
    jmp .r
.b:
    mov eax, [ebx+player_t.pendingweapon]
    mov [ebx+player_t.readyweapon], eax
    ccall P_BringUpWeapon, ebx
.r:
    pop ebx
    ret

; A_Raise(player, psp) - spec 07 §2.1
FUNC A_Raise
    push ebx
    mov ebx, [esp+8]
    mov ecx, [esp+12]
    sub dword [ecx+pspdef_t.sy], RAISESPEED
    cmp dword [ecx+pspdef_t.sy], WEAPONTOP
    jg .r
    mov dword [ecx+pspdef_t.sy], WEAPONTOP
    CB_WINFO
    ccall P_SetPsprite, ebx, ps_weapon, dword [eax+weaponinfo_t.readystate]
.r:
    pop ebx
    ret

; A_GunFlash(player, psp) - spec 07 §2.7
FUNC A_GunFlash
    push ebx
    mov ebx, [esp+8]
    ccall P_SetMobjState, dword [ebx+player_t.mo], S_PLAYER_ATTACK_2
    CB_WINFO
    ccall P_SetPsprite, ebx, ps_flash, dword [eax+weaponinfo_t.flashstate]
    pop ebx
    ret

; A_Punch(player, psp) - spec 07 §3.4
FUNC A_Punch
    PROLOGUE
    mov ebx, [ebp+8]
    mov esi, [ebx+player_t.mo]
    call P_Random
    xor edx, edx
    mov ecx, 10
    div ecx
    lea edi, [edx*2+2]
    cmp dword [ebx+player_t.powers+pw_strength*4], 0
    je .a
    imul edi, edi, 10
.a:
    call cb_spread
    shl eax, 18
    add eax, [esi+mobj_t.angle]
    mov ebx, eax
    ccall P_AimLineAttack, esi, ebx, MELEERANGE
    ccall P_LineAttack, esi, ebx, MELEERANGE, eax, edi
    cmp dword [linetarget], 0
    je .ret
    ccall S_StartSound, esi, sfx_punch
    mov ecx, [linetarget]
    ccall R_PointToAngle2, dword [esi+mobj_t.x], dword [esi+mobj_t.y], dword [ecx+mobj_t.x], dword [ecx+mobj_t.y]
    mov [esi+mobj_t.angle], eax
.ret:
    EPILOGUE

; A_Saw(player, psp) - spec 07 §3.5
FUNC A_Saw
    PROLOGUE
    mov ebx, [ebp+8]
    mov esi, [ebx+player_t.mo]
    call P_Random
    xor edx, edx
    mov ecx, 10
    div ecx
    lea edi, [edx*2+2]
    call cb_spread
    shl eax, 18
    add eax, [esi+mobj_t.angle]
    mov ebx, eax
    ccall P_AimLineAttack, esi, ebx, MELEERANGE+1
    ccall P_LineAttack, esi, ebx, MELEERANGE+1, eax, edi
    cmp dword [linetarget], 0
    jne .hit
    ccall S_StartSound, esi, sfx_sawful
    jmp .ret
.hit:
    ccall S_StartSound, esi, sfx_sawhit
    mov ecx, [linetarget]
    ccall R_PointToAngle2, dword [esi+mobj_t.x], dword [esi+mobj_t.y], dword [ecx+mobj_t.x], dword [ecx+mobj_t.y]
    mov edx, [esi+mobj_t.angle]
    mov ecx, eax
    sub ecx, edx
    cmp ecx, ANG180
    jbe .le
    cmp ecx, 0xFCCCCCCD
    jae .a2
    add eax, ANG90/21
    mov [esi+mobj_t.angle], eax
    jmp .fl
.a2:
    sub edx, ANG90/20
    mov [esi+mobj_t.angle], edx
    jmp .fl
.le:
    cmp ecx, ANG90/20
    jbe .a4
    sub eax, ANG90/21
    mov [esi+mobj_t.angle], eax
    jmp .fl
.a4:
    add edx, ANG90/20
    mov [esi+mobj_t.angle], edx
.fl:
    or dword [esi+mobj_t.flags], MF_JUSTATTACKED
.ret:
    EPILOGUE

; cb_useammo(player in ebx, count): ammo[weaponinfo[ready].ammo] -= count
%macro CB_USEAMMO 1
    CB_WINFO
    mov eax, [eax+weaponinfo_t.ammo]
    sub dword [ebx+player_t.ammo+eax*4], %1
%endmacro

FUNC A_FireMissile
    push ebx
    mov ebx, [esp+8]
    CB_USEAMMO 1
    ccall P_SpawnPlayerMissile, dword [ebx+player_t.mo], MT_ROCKET
    pop ebx
    ret

FUNC A_FireBFG
    push ebx
    mov ebx, [esp+8]
    CB_USEAMMO BFGCELLS
    ccall P_SpawnPlayerMissile, dword [ebx+player_t.mo], MT_BFG_SHOT
    pop ebx
    ret

FUNC A_FirePlasma
    push ebx
    push esi
    mov ebx, [esp+12]
    CB_USEAMMO 1
    CB_WINFO
    mov esi, [eax+weaponinfo_t.flashstate]
    call P_Random
    and eax, 1
    add esi, eax
    ccall P_SetPsprite, ebx, ps_flash, esi
    ccall P_SpawnPlayerMissile, dword [ebx+player_t.mo], MT_PLASMA_SHOT
    pop esi
    pop ebx
    ret

; P_BulletSlope(mo) - spec 07 §3.1
FUNC P_BulletSlope
    PROLOGUE
    mov esi, [ebp+8]
    mov ebx, [esi+mobj_t.angle]
    ccall P_AimLineAttack, esi, ebx, 16*64*FRACUNIT
    mov [bulletslope], eax
    cmp dword [linetarget], 0
    jne .ret
    add ebx, 1<<26
    ccall P_AimLineAttack, esi, ebx, 16*64*FRACUNIT
    mov [bulletslope], eax
    cmp dword [linetarget], 0
    jne .ret
    sub ebx, 2<<26
    ccall P_AimLineAttack, esi, ebx, 16*64*FRACUNIT
    mov [bulletslope], eax
.ret:
    EPILOGUE

; P_GunShot(mo, accurate) - spec 07 §3.2
FUNC P_GunShot
    PROLOGUE
    mov esi, [ebp+8]
    call P_Random
    xor edx, edx
    mov ecx, 3
    div ecx
    inc edx
    imul edi, edx, 5
    mov ebx, [esi+mobj_t.angle]
    cmp dword [ebp+12], 0
    jne .a
    call cb_spread
    shl eax, 18
    add ebx, eax
.a:
    ccall P_LineAttack, esi, ebx, MISSILERANGE, dword [bulletslope], edi
    EPILOGUE

; cb_fireprep(player, sound, usage): sound, body attack 2, use ammo, flash
; (spec 07 §3.3 steps 1, 3, 4, 5; not for the chaingun)
cb_fireprep:
    PROLOGUE
    mov ebx, [ebp+8]
    mov esi, [ebx+player_t.mo]
    ccall S_StartSound, esi, dword [ebp+12]
    ccall P_SetMobjState, esi, S_PLAYER_ATTACK_2
    mov ecx, [ebp+16]
    CB_USEAMMO ecx
    CB_WINFO
    ccall P_SetPsprite, ebx, ps_flash, dword [eax+weaponinfo_t.flashstate]
    ccall P_BulletSlope, esi
    EPILOGUE

FUNC A_FirePistol
    push ebx
    mov ebx, [esp+8]
    ccall cb_fireprep, ebx, sfx_pistol, 1
    xor eax, eax
    cmp dword [ebx+player_t.refire], 0
    sete al
    ccall P_GunShot, dword [ebx+player_t.mo], eax
    pop ebx
    ret

FUNC A_FireShotgun
    push ebx
    push esi
    mov ebx, [esp+12]
    ccall cb_fireprep, ebx, sfx_shotgn, 1
    mov esi, 7
.l:
    ccall P_GunShot, dword [ebx+player_t.mo], 0
    dec esi
    jnz .l
    pop esi
    pop ebx
    ret

; A_FireShotgun2 - 20 pellets, 5 draws each
FUNC A_FireShotgun2
    PROLOGUE 8
    mov ebx, [ebp+8]
    ccall cb_fireprep, ebx, sfx_dshtgn, 2
    mov esi, [ebx+player_t.mo]
    mov dword [ebp-4], 20
.l:
    call P_Random
    xor edx, edx
    mov ecx, 3
    div ecx
    inc edx
    imul edi, edx, 5
    call cb_spread
    shl eax, 19
    add eax, [esi+mobj_t.angle]
    mov [ebp-8], eax
    call cb_spread
    shl eax, 5
    add eax, [bulletslope]
    ccall P_LineAttack, esi, dword [ebp-8], MISSILERANGE, eax, edi
    dec dword [ebp-4]
    jnz .l
    EPILOGUE

; A_FireCGun(player, psp)
FUNC A_FireCGun
    PROLOGUE
    mov ebx, [ebp+8]
    mov esi, [ebx+player_t.mo]
    ccall S_StartSound, esi, sfx_pistol
    CB_WINFO
    mov eax, [eax+weaponinfo_t.ammo]
    cmp dword [ebx+player_t.ammo+eax*4], 0
    je .ret
    ccall P_SetMobjState, esi, S_PLAYER_ATTACK_2
    CB_USEAMMO 1
    mov eax, [ebp+12]
    mov eax, [eax+pspdef_t.state]
    sub eax, states+S_CHAINGUN_FIRE_1*state_t_size
    cdq
    mov ecx, state_t_size
    idiv ecx
    mov edi, eax
    CB_WINFO
    add edi, [eax+weaponinfo_t.flashstate]
    ccall P_SetPsprite, ebx, ps_flash, edi
    ccall P_BulletSlope, esi
    xor eax, eax
    cmp dword [ebx+player_t.refire], 0
    sete al
    ccall P_GunShot, esi, eax
.ret:
    EPILOGUE

FUNC A_Light0
    mov eax, [esp+4]
    mov dword [eax+player_t.extralight], 0
    ret

FUNC A_Light1
    mov eax, [esp+4]
    mov dword [eax+player_t.extralight], 1
    ret

FUNC A_Light2
    mov eax, [esp+4]
    mov dword [eax+player_t.extralight], 2
    ret

; A_BFGSpray(mo) - spec 07 §3.7 (object action); locals: damage -4, j -8, victim -12
FUNC A_BFGSpray
    PROLOGUE 12
    mov esi, [ebp+8]
    mov edi, [esi+mobj_t.target]
    test edi, edi
    jnz .t
    mov edi, cb_nullmobj
.t:
    xor ebx, ebx
.l:
    cmp ebx, 40
    jge .ret
    imul eax, ebx, ANG90/40
    add eax, [esi+mobj_t.angle]
    sub eax, ANG90/2
    ccall P_AimLineAttack, edi, eax, 16*64*FRACUNIT
    mov ecx, [linetarget]
    test ecx, ecx
    jz .n
    mov [ebp-12], ecx
    mov eax, [ecx+mobj_t.height]
    sar eax, 2
    add eax, [ecx+mobj_t.z]
    ccall P_SpawnMobj, dword [ecx+mobj_t.x], dword [ecx+mobj_t.y], eax, MT_BFG_HIT
    mov dword [ebp-4], 0
    mov dword [ebp-8], 15
.d:
    call P_Random
    and eax, 7
    inc eax
    add [ebp-4], eax
    dec dword [ebp-8]
    jnz .d
    mov eax, [esi+mobj_t.target]
    ccall P_DamageMobj, dword [ebp-12], eax, eax, dword [ebp-4]
.n:
    inc ebx
    jmp .l
.ret:
    EPILOGUE

FUNC A_BFGsound
    mov eax, [esp+4]
    ccall S_StartSound, dword [eax+player_t.mo], sfx_bfg
    ret

FUNC A_OpenShotgun2
    mov eax, [esp+4]
    ccall S_StartSound, dword [eax+player_t.mo], sfx_dbopn
    ret

FUNC A_LoadShotgun2
    mov eax, [esp+4]
    ccall S_StartSound, dword [eax+player_t.mo], sfx_dbload
    ret

FUNC A_CloseShotgun2
    push ebx
    mov ebx, [esp+8]
    ccall S_StartSound, dword [ebx+player_t.mo], sfx_dbcls
    mov eax, [esp+12]
    ccall A_ReFire, ebx, eax
    pop ebx
    ret

; P_SetupPsprites(player) - spec 07 §1.3
FUNC P_SetupPsprites
    mov eax, [esp+4]
    mov dword [eax+player_t.psprites+0*pspdef_t_size+pspdef_t.state], 0
    mov dword [eax+player_t.psprites+1*pspdef_t_size+pspdef_t.state], 0
    mov ecx, [eax+player_t.readyweapon]
    mov [eax+player_t.pendingweapon], ecx
    ccall P_BringUpWeapon, eax
    ret

; P_MovePsprites(player) - spec 07 §1.2
FUNC P_MovePsprites
    PROLOGUE
    mov ebx, [ebp+8]
    xor edi, edi
.l:
    mov esi, edi
    shl esi, 4
    lea esi, [ebx+player_t.psprites+esi]
    mov eax, [esi+pspdef_t.state]
    test eax, eax
    jz .n
    cmp dword [esi+pspdef_t.tics], -1
    je .n
    dec dword [esi+pspdef_t.tics]
    jnz .n
    ccall P_SetPsprite, ebx, edi, dword [eax+state_t.nextstate]
.n:
    inc edi
    cmp edi, NUMPSPRITES
    jl .l
    mov eax, [ebx+player_t.psprites+ps_weapon*pspdef_t_size+pspdef_t.sx]
    mov [ebx+player_t.psprites+ps_flash*pspdef_t_size+pspdef_t.sx], eax
    mov eax, [ebx+player_t.psprites+ps_weapon*pspdef_t_size+pspdef_t.sy]
    mov [ebx+player_t.psprites+ps_flash*pspdef_t_size+pspdef_t.sy], eax
    EPILOGUE

section .text
