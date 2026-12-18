; =====================================================================
; weapon.asm -- p_pspr.c: player weapon sprites and weapon actions (p3_)
; Spec chapter 07 §1-§3, §10.
; =====================================================================

; ---- constants (state / type / sound numbers of the unpatched tables) ----
%define p3_S_PLAY        149
%define p3_S_PLAY_ATK1   154
%define p3_S_PLAY_ATK2   155
%define p3_S_SAW         67
%define p3_S_CHAIN1      52
%define p3_MT_VILE       3
%define p3_MT_SKULL      18
%define p3_MT_WOLFSS     23
%define p3_MT_POSSESSED  1
%define p3_MT_SHOTGUY    2
%define p3_MT_CHAINGUY   10
%define p3_MT_ROCKET     33
%define p3_MT_PLASMA     34
%define p3_MT_BFG        35
%define p3_MT_EXTRABFG   42
%define p3_MT_CLIP       63
%define p3_MT_CHAINGUN   73
%define p3_MT_SHOTGUN    77
%define p3_sfx_pistol    1
%define p3_sfx_shotgn    2
%define p3_sfx_dshtgn    4
%define p3_sfx_dbopn     5
%define p3_sfx_dbcls     6
%define p3_sfx_dbload    7
%define p3_sfx_bfg       9
%define p3_sfx_sawup     10
%define p3_sfx_sawidl    11
%define p3_sfx_sawful    12
%define p3_sfx_sawhit    13
%define p3_sfx_itemup    32
%define p3_sfx_wpnup     33
%define p3_sfx_punch     83
%define p3_sfx_getpow    93
%define p3_BFGCELLS      40
%define p3_LOWERSPEED    (6*FRACUNIT)
%define p3_RAISESPEED    (6*FRACUNIT)
%define p3_finecosine    (finesine+2048*4)

; weapon picture / flash picture inside a player
%define p3_PSPW (player.psprites + ps_weapon*pspdef_size)
%define p3_PSPF (player.psprites + ps_flash*pspdef_size)


section .bss
alignb 4
bulletslope:    resd 1
swingx:         resd 1
swingy:         resd 1
alignb 16
p3_nullmobj:    resb mobj_size          ; stands in for a missing BFG shooter

section .text

; ---------------------------------------------------------------------
; P_SetPsprite(rdi=player, esi=position, edx=stnum)
; ---------------------------------------------------------------------
P_SetPsprite:
        push    rbx
        push    r12
        push    r13
        mov     rbx, rdi
        mov     eax, esi
        shl     eax, 4
        lea     r12, [rbx + player.psprites + rax]
        mov     r13d, edx
.loop:
        test    r13d, r13d
        jz      .null
        mov     eax, r13d
        shl     eax, 5
        lea     rcx, [states + rax]
        mov     [r12 + pspdef.state], ecx
        mov     eax, [rcx + state_t.tics]
        mov     [r12 + pspdef.tics], eax
        mov     eax, [rcx + state_t.misc1]
        test    eax, eax
        jz      .nomisc
        shl     eax, FRACBITS
        mov     [r12 + pspdef.sx], eax
        mov     eax, [rcx + state_t.misc2]
        shl     eax, FRACBITS
        mov     [r12 + pspdef.sy], eax
.nomisc:
        mov     eax, [rcx + state_t.action]
        test    eax, eax
        jz      .noact
        mov     rdi, rbx
        mov     rsi, r12
        call    rax
        cmp     dword [r12 + pspdef.state], 0
        je      .done
.noact:
        mov     eax, [r12 + pspdef.state]
        mov     r13d, [rax + state_t.nextstate]
        cmp     dword [r12 + pspdef.tics], 0
        je      .loop
        jmp     .done
.null:
        mov     dword [r12 + pspdef.state], 0
.done:
        pop     r13
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; P_CalcSwing(rdi=player)  (unused by the game, kept for completeness)
; ---------------------------------------------------------------------
P_CalcSwing:
        mov     ecx, [leveltime]
        imul    ecx, ecx, FINEANGLES/70
        mov     edx, ecx
        and     ecx, FINEMASK
        mov     eax, [rdi + player.bob]
        imul    dword [finesine + rcx*4]
        shrd    eax, edx, 16
        mov     [swingx], eax
        mov     ecx, [leveltime]
        imul    ecx, ecx, FINEANGLES/70
        add     ecx, FINEANGLES/2
        and     ecx, FINEMASK
        mov     eax, [swingx]
        imul    dword [finesine + rcx*4]
        shrd    eax, edx, 16
        neg     eax
        mov     [swingy], eax
        ret

; ---------------------------------------------------------------------
; P_BringUpWeapon(rdi=player)   §2.1
; ---------------------------------------------------------------------
P_BringUpWeapon:
        push    rbx
        mov     rbx, rdi
        mov     eax, [rbx + player.pendingweapon]
        cmp     eax, wp_nochange
        jne     .a
        mov     eax, [rbx + player.readyweapon]
        mov     [rbx + player.pendingweapon], eax
.a:
        cmp     eax, wp_chainsaw
        jne     .b
        mov     edi, [rbx + player.mo]
        mov     esi, p3_sfx_sawup
        call    S_StartSound
.b:
        mov     eax, [rbx + player.pendingweapon]
        imul    eax, eax, weaponinfo_t_size
        mov     edx, [weaponinfo + rax + weaponinfo_t.upstate]
        mov     dword [rbx + player.pendingweapon], wp_nochange
        mov     dword [rbx + p3_PSPW + pspdef.sy], WEAPONBOTTOM
        mov     rdi, rbx
        xor     esi, esi
        call    P_SetPsprite
        pop     rbx
        ret

; ---------------------------------------------------------------------
; P_CheckAmmo(rdi=player) -> eax boolean   §2.5
; ---------------------------------------------------------------------
P_CheckAmmo:
        push    rbx
        mov     rbx, rdi
        mov     ecx, [rbx + player.readyweapon]
        mov     eax, ecx
        imul    eax, eax, weaponinfo_t_size
        mov     eax, [weaponinfo + rax + weaponinfo_t.ammo]
        mov     edx, 1
        cmp     ecx, wp_bfg
        jne     .n1
        mov     edx, p3_BFGCELLS
        jmp     .n2
.n1:
        cmp     ecx, wp_supershotgun
        jne     .n2
        mov     edx, 2
.n2:
        cmp     eax, am_noammo
        je      .ok
        cmp     [rbx + player.ammo + rax*4], edx
        jge     .ok
        ; choose a new weapon
        cmp     dword [rbx + player.weaponowned + wp_plasma*4], 0
        je      .s2
        cmp     dword [rbx + player.ammo + am_cell*4], 0
        je      .s2
        cmp     dword [gamemode], shareware
        je      .s2
        mov     eax, wp_plasma
        jmp     .set
.s2:
        cmp     dword [rbx + player.weaponowned + wp_supershotgun*4], 0
        je      .s3
        cmp     dword [rbx + player.ammo + am_shell*4], 2
        jle     .s3
        cmp     dword [gamemode], commercial
        jne     .s3
        mov     eax, wp_supershotgun
        jmp     .set
.s3:
        cmp     dword [rbx + player.weaponowned + wp_chaingun*4], 0
        je      .s4
        cmp     dword [rbx + player.ammo + am_clip*4], 0
        je      .s4
        mov     eax, wp_chaingun
        jmp     .set
.s4:
        cmp     dword [rbx + player.weaponowned + wp_shotgun*4], 0
        je      .s5
        cmp     dword [rbx + player.ammo + am_shell*4], 0
        je      .s5
        mov     eax, wp_shotgun
        jmp     .set
.s5:
        cmp     dword [rbx + player.ammo + am_clip*4], 0
        je      .s6
        mov     eax, wp_pistol
        jmp     .set
.s6:
        cmp     dword [rbx + player.weaponowned + wp_chainsaw*4], 0
        je      .s7
        mov     eax, wp_chainsaw
        jmp     .set
.s7:
        cmp     dword [rbx + player.weaponowned + wp_missile*4], 0
        je      .s8
        cmp     dword [rbx + player.ammo + am_misl*4], 0
        je      .s8
        mov     eax, wp_missile
        jmp     .set
.s8:
        cmp     dword [rbx + player.weaponowned + wp_bfg*4], 0
        je      .s9
        cmp     dword [rbx + player.ammo + am_cell*4], 40
        jle     .s9
        cmp     dword [gamemode], shareware
        je      .s9
        mov     eax, wp_bfg
        jmp     .set
.s9:
        mov     eax, wp_fist
.set:
        mov     [rbx + player.pendingweapon], eax
        mov     eax, [rbx + player.readyweapon]
        imul    eax, eax, weaponinfo_t_size
        mov     edx, [weaponinfo + rax + weaponinfo_t.downstate]
        mov     rdi, rbx
        xor     esi, esi
        call    P_SetPsprite
        xor     eax, eax
        pop     rbx
        ret
.ok:
        mov     eax, 1
        pop     rbx
        ret

; ---------------------------------------------------------------------
; P_FireWeapon(rdi=player)   §2.4
; ---------------------------------------------------------------------
P_FireWeapon:
        push    rbx
        mov     rbx, rdi
        call    P_CheckAmmo
        test    eax, eax
        jz      .done
        mov     edi, [rbx + player.mo]
        mov     esi, p3_S_PLAY_ATK1
        call    P_SetMobjState
        mov     eax, [rbx + player.readyweapon]
        imul    eax, eax, weaponinfo_t_size
        mov     edx, [weaponinfo + rax + weaponinfo_t.atkstate]
        mov     rdi, rbx
        xor     esi, esi
        call    P_SetPsprite
        mov     edi, [rbx + player.mo]
        mov     esi, edi
        call    P_NoiseAlert
.done:
        pop     rbx
        ret

; ---------------------------------------------------------------------
; P_DropWeapon(rdi=player)
; ---------------------------------------------------------------------
P_DropWeapon:
        mov     eax, [rdi + player.readyweapon]
        imul    eax, eax, weaponinfo_t_size
        mov     edx, [weaponinfo + rax + weaponinfo_t.downstate]
        xor     esi, esi
        jmp     P_SetPsprite

; ---------------------------------------------------------------------
; A_WeaponReady(rdi=player, rsi=psp)   §2.3
; ---------------------------------------------------------------------
A_WeaponReady:
        push    rbx
        push    r12
        mov     rbx, rdi
        mov     r12, rsi
        mov     edi, [rbx + player.mo]
        mov     eax, [rdi + mobj.state]
        cmp     eax, states + p3_S_PLAY_ATK1*state_t_size
        je      .setplay
        cmp     eax, states + p3_S_PLAY_ATK2*state_t_size
        jne     .n1
.setplay:
        mov     esi, p3_S_PLAY
        call    P_SetMobjState
.n1:
        cmp     dword [rbx + player.readyweapon], wp_chainsaw
        jne     .n2
        cmp     dword [r12 + pspdef.state], states + p3_S_SAW*state_t_size
        jne     .n2
        mov     edi, [rbx + player.mo]
        mov     esi, p3_sfx_sawidl
        call    S_StartSound
.n2:
        cmp     dword [rbx + player.pendingweapon], wp_nochange
        jne     .lower
        cmp     dword [rbx + player.health], 0
        je      .lower
        test    byte [rbx + player.cmd + ticcmd.buttons], BT_ATTACK
        jz      .noatk
        cmp     dword [rbx + player.attackdown], 0
        je      .fire
        mov     eax, [rbx + player.readyweapon]
        cmp     eax, wp_missile
        je      .bob
        cmp     eax, wp_bfg
        je      .bob
.fire:
        mov     dword [rbx + player.attackdown], 1
        mov     rdi, rbx
        call    P_FireWeapon
        jmp     .done
.noatk:
        mov     dword [rbx + player.attackdown], 0
.bob:
        mov     ecx, [leveltime]
        shl     ecx, 7
        and     ecx, FINEMASK
        mov     eax, [rbx + player.bob]
        imul    dword [p3_finecosine + rcx*4]
        shrd    eax, edx, 16
        add     eax, FRACUNIT
        mov     [r12 + pspdef.sx], eax
        and     ecx, FINEANGLES/2-1
        mov     eax, [rbx + player.bob]
        imul    dword [finesine + rcx*4]
        shrd    eax, edx, 16
        add     eax, WEAPONTOP
        mov     [r12 + pspdef.sy], eax
        jmp     .done
.lower:
        mov     rdi, rbx
        call    P_DropWeapon
.done:
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; A_ReFire(rdi=player, rsi=psp)   §2.6
; ---------------------------------------------------------------------
A_ReFire:
        push    rbx
        mov     rbx, rdi
        test    byte [rbx + player.cmd + ticcmd.buttons], BT_ATTACK
        jz      .no
        cmp     dword [rbx + player.pendingweapon], wp_nochange
        jne     .no
        cmp     dword [rbx + player.health], 0
        je      .no
        inc     dword [rbx + player.refire]
        mov     rdi, rbx
        call    P_FireWeapon
        pop     rbx
        ret
.no:
        mov     dword [rbx + player.refire], 0
        mov     rdi, rbx
        call    P_CheckAmmo
        pop     rbx
        ret

; A_CheckReload(rdi=player, rsi=psp)
A_CheckReload:
        call    P_CheckAmmo
        ret

; ---------------------------------------------------------------------
; A_Lower(rdi=player, rsi=psp)   §2.2
; ---------------------------------------------------------------------
A_Lower:
        add     dword [rsi + pspdef.sy], p3_LOWERSPEED
        cmp     dword [rsi + pspdef.sy], WEAPONBOTTOM
        jl      .ret
        cmp     dword [rdi + player.playerstate], PST_DEAD
        jne     .alive
        mov     dword [rsi + pspdef.sy], WEAPONBOTTOM
        ret
.alive:
        cmp     dword [rdi + player.health], 0
        jne     .change
        xor     esi, esi
        xor     edx, edx
        jmp     P_SetPsprite
.change:
        mov     eax, [rdi + player.pendingweapon]
        mov     [rdi + player.readyweapon], eax
        jmp     P_BringUpWeapon
.ret:
        ret

; ---------------------------------------------------------------------
; A_Raise(rdi=player, rsi=psp)   §2.1
; ---------------------------------------------------------------------
A_Raise:
        sub     dword [rsi + pspdef.sy], p3_RAISESPEED
        cmp     dword [rsi + pspdef.sy], WEAPONTOP
        jg      .ret
        mov     dword [rsi + pspdef.sy], WEAPONTOP
        mov     eax, [rdi + player.readyweapon]
        imul    eax, eax, weaponinfo_t_size
        mov     edx, [weaponinfo + rax + weaponinfo_t.readystate]
        xor     esi, esi
        jmp     P_SetPsprite
.ret:
        ret

; ---------------------------------------------------------------------
; A_GunFlash(rdi=player, rsi=psp)   §2.7
; ---------------------------------------------------------------------
A_GunFlash:
        push    rbx
        mov     rbx, rdi
        mov     edi, [rbx + player.mo]
        mov     esi, p3_S_PLAY_ATK2
        call    P_SetMobjState
        mov     rdi, rbx
        call    p3_SetFlash
        pop     rbx
        ret

; p3_SetFlash(rdi=player): flash picture enters the carried weapon's flash state
p3_SetFlash:
        mov     eax, [rdi + player.readyweapon]
        imul    eax, eax, weaponinfo_t_size
        mov     edx, [weaponinfo + rax + weaponinfo_t.flashstate]
        mov     esi, ps_flash
        jmp     P_SetPsprite

; p3_AmmoPtr(rdi=player) -> rax = address of the ammo count of the carried weapon
p3_AmmoPtr:
        mov     eax, [rdi + player.readyweapon]
        imul    eax, eax, weaponinfo_t_size
        mov     eax, [weaponinfo + rax + weaponinfo_t.ammo]
        lea     rax, [rdi + player.ammo + rax*4]
        ret

; ---------------------------------------------------------------------
; A_Punch(rdi=player, rsi=psp)   §3.4
; ---------------------------------------------------------------------
A_Punch:
        push    rbx
        push    r12
        push    r13
        push    r14
        push    r15
        mov     rbx, rdi
        mov     r13d, [rbx + player.mo]
        call    P_Random
        xor     edx, edx
        mov     ecx, 10
        div     ecx
        lea     r14d, [rdx + 1]
        add     r14d, r14d
        cmp     dword [rbx + player.powers + pw_strength*4], 0
        je      .nob
        imul    r14d, r14d, 10
.nob:
        call    P_Random
        mov     r12d, eax
        call    P_Random
        sub     r12d, eax
        shl     r12d, 18
        mov     r15d, [r13 + mobj.angle]
        add     r15d, r12d
        mov     rdi, r13
        mov     esi, r15d
        mov     edx, MELEERANGE
        call    P_AimLineAttack
        mov     r12d, [linetarget]
        mov     ecx, eax
        mov     rdi, r13
        mov     esi, r15d
        mov     edx, MELEERANGE
        mov     r8d, r14d
        call    P_LineAttack
        test    r12d, r12d
        jz      .done
        mov     rdi, r13
        mov     esi, p3_sfx_punch
        call    S_StartSound
        mov     edi, [r13 + mobj.x]
        mov     esi, [r13 + mobj.y]
        mov     edx, [r12 + mobj.x]
        mov     ecx, [r12 + mobj.y]
        call    R_PointToAngle2
        mov     [r13 + mobj.angle], eax
.done:
        pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; A_Saw(rdi=player, rsi=psp)   §3.5
; ---------------------------------------------------------------------
A_Saw:
        push    rbx
        push    r12
        push    r13
        push    r14
        push    r15
        mov     rbx, rdi
        mov     r13d, [rbx + player.mo]
        call    P_Random
        xor     edx, edx
        mov     ecx, 10
        div     ecx
        lea     r14d, [rdx + 1]
        add     r14d, r14d
        call    P_Random
        mov     r12d, eax
        call    P_Random
        sub     r12d, eax
        shl     r12d, 18
        mov     r15d, [r13 + mobj.angle]
        add     r15d, r12d
        mov     rdi, r13
        mov     esi, r15d
        mov     edx, MELEERANGE+1
        call    P_AimLineAttack
        mov     r12d, [linetarget]
        mov     ecx, eax
        mov     rdi, r13
        mov     esi, r15d
        mov     edx, MELEERANGE+1
        mov     r8d, r14d
        call    P_LineAttack
        test    r12d, r12d
        jnz     .hit
        mov     rdi, r13
        mov     esi, p3_sfx_sawful
        call    S_StartSound
        jmp     .done
.hit:
        mov     rdi, r13
        mov     esi, p3_sfx_sawhit
        call    S_StartSound
        mov     edi, [r13 + mobj.x]
        mov     esi, [r13 + mobj.y]
        mov     edx, [r12 + mobj.x]
        mov     ecx, [r12 + mobj.y]
        call    R_PointToAngle2
        mov     ecx, eax
        sub     ecx, [r13 + mobj.angle]
        cmp     ecx, ANG180
        jbe     .right
        cmp     ecx, 0xFCCCCCCD                 ; -ANG90/20
        jae     .l2
        add     eax, 0x030C30C3                 ; ANG90/21
        mov     [r13 + mobj.angle], eax
        jmp     .flag
.l2:
        sub     dword [r13 + mobj.angle], 0x03333333
        jmp     .flag
.right:
        cmp     ecx, 0x03333333
        jbe     .r2
        sub     eax, 0x030C30C3
        mov     [r13 + mobj.angle], eax
        jmp     .flag
.r2:
        add     dword [r13 + mobj.angle], 0x03333333
.flag:
        or      dword [r13 + mobj.flags], MF_JUSTATTACKED
.done:
        pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; A_FireMissile / A_FireBFG / A_FirePlasma (rdi=player, rsi=psp)   §3.6
; ---------------------------------------------------------------------
A_FireMissile:
        call    p3_AmmoPtr
        dec     dword [rax]
        mov     edi, [rdi + player.mo]
        mov     esi, p3_MT_ROCKET
        jmp     P_SpawnPlayerMissile

A_FireBFG:
        call    p3_AmmoPtr
        sub     dword [rax], p3_BFGCELLS
        mov     edi, [rdi + player.mo]
        mov     esi, p3_MT_BFG
        jmp     P_SpawnPlayerMissile

A_FirePlasma:
        push    rbx
        push    r12
        mov     rbx, rdi
        call    p3_AmmoPtr
        dec     dword [rax]
        mov     eax, [rbx + player.readyweapon]
        imul    eax, eax, weaponinfo_t_size
        mov     r12d, [weaponinfo + rax + weaponinfo_t.flashstate]
        call    P_Random
        and     eax, 1
        lea     edx, [r12 + rax]
        mov     rdi, rbx
        mov     esi, ps_flash
        call    P_SetPsprite
        mov     edi, [rbx + player.mo]
        mov     esi, p3_MT_PLASMA
        call    P_SpawnPlayerMissile
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; P_BulletSlope(rdi=mo)   §3.1
; ---------------------------------------------------------------------
P_BulletSlope:
        push    rbx
        push    r12
        mov     rbx, rdi
        mov     r12d, [rbx + mobj.angle]
        mov     rdi, rbx
        mov     esi, r12d
        mov     edx, 16*64*FRACUNIT
        call    P_AimLineAttack
        mov     [bulletslope], eax
        cmp     dword [linetarget], 0
        jne     .done
        add     r12d, 1<<26
        mov     rdi, rbx
        mov     esi, r12d
        mov     edx, 16*64*FRACUNIT
        call    P_AimLineAttack
        mov     [bulletslope], eax
        cmp     dword [linetarget], 0
        jne     .done
        sub     r12d, 2<<26
        mov     rdi, rbx
        mov     esi, r12d
        mov     edx, 16*64*FRACUNIT
        call    P_AimLineAttack
        mov     [bulletslope], eax
.done:
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; P_GunShot(rdi=mo, esi=accurate)   §3.2
; ---------------------------------------------------------------------
P_GunShot:
        push    rbx
        push    r12
        push    r13
        mov     rbx, rdi
        mov     r12d, esi
        call    P_Random
        xor     edx, edx
        mov     ecx, 3
        div     ecx
        lea     eax, [rdx + 1]
        lea     r13d, [rax + rax*4]
        test    r12d, r12d
        jz      .spread
        xor     r12d, r12d
        jmp     .fire
.spread:
        call    P_Random
        mov     r12d, eax
        call    P_Random
        sub     r12d, eax
        shl     r12d, 18
.fire:
        mov     esi, [rbx + mobj.angle]
        add     esi, r12d
        mov     rdi, rbx
        mov     edx, MISSILERANGE
        mov     ecx, [bulletslope]
        mov     r8d, r13d
        call    P_LineAttack
        pop     r13
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; Common start of the bullet weapons: sound esi already chosen.
; p3_BulletStart(rdi=player, esi=sound, edx=ammo used)
; ---------------------------------------------------------------------
p3_BulletStart:
        push    rbx
        push    r12
        push    r13
        mov     rbx, rdi
        mov     r13d, edx
        mov     r12d, [rbx + player.mo]
        mov     rdi, r12
        call    S_StartSound
        mov     rdi, r12
        mov     esi, p3_S_PLAY_ATK2
        call    P_SetMobjState
        mov     rdi, rbx
        call    p3_AmmoPtr
        sub     [rax], r13d
        mov     rdi, rbx
        call    p3_SetFlash
        mov     rdi, r12
        call    P_BulletSlope
        pop     r13
        pop     r12
        pop     rbx
        ret

; A_FirePistol(rdi=player, rsi=psp)
A_FirePistol:
        push    rbx
        mov     rbx, rdi
        mov     esi, p3_sfx_pistol
        mov     edx, 1
        call    p3_BulletStart
        xor     esi, esi
        cmp     dword [rbx + player.refire], 0
        sete    sil
        mov     edi, [rbx + player.mo]
        call    P_GunShot
        pop     rbx
        ret

; A_FireShotgun(rdi=player, rsi=psp)
A_FireShotgun:
        push    rbx
        push    r12
        mov     rbx, rdi
        mov     esi, p3_sfx_shotgn
        mov     edx, 1
        call    p3_BulletStart
        mov     r12d, 7
.loop:
        mov     edi, [rbx + player.mo]
        xor     esi, esi
        call    P_GunShot
        dec     r12d
        jnz     .loop
        pop     r12
        pop     rbx
        ret

; A_FireShotgun2(rdi=player, rsi=psp)
A_FireShotgun2:
        push    rbx
        push    rbp
        push    r12
        push    r13
        push    r14
        push    r15
        mov     rbx, rdi
        mov     esi, p3_sfx_dshtgn
        mov     edx, 2
        call    p3_BulletStart
        mov     r12d, [rbx + player.mo]
        mov     r13d, 20
.loop:
        call    P_Random
        xor     edx, edx
        mov     ecx, 3
        div     ecx
        lea     eax, [rdx + 1]
        lea     r14d, [rax + rax*4]         ; damage
        call    P_Random
        mov     r15d, eax
        call    P_Random
        sub     r15d, eax
        shl     r15d, 19
        add     r15d, [r12 + mobj.angle]    ; angle
        call    P_Random
        mov     ebp, eax
        call    P_Random
        sub     ebp, eax
        shl     ebp, 5
        add     ebp, [bulletslope]          ; slope
        mov     rdi, r12
        mov     esi, r15d
        mov     edx, MISSILERANGE
        mov     ecx, ebp
        mov     r8d, r14d
        call    P_LineAttack
        dec     r13d
        jnz     .loop
        pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbp
        pop     rbx
        ret

; A_FireCGun(rdi=player, rsi=psp)
A_FireCGun:
        push    rbx
        push    r12
        push    r13
        mov     rbx, rdi
        mov     r13, rsi
        mov     r12d, [rbx + player.mo]
        mov     rdi, r12
        mov     esi, p3_sfx_pistol
        call    S_StartSound
        mov     rdi, rbx
        call    p3_AmmoPtr
        cmp     dword [rax], 0
        je      .done
        mov     rdi, r12
        mov     esi, p3_S_PLAY_ATK2
        call    P_SetMobjState
        mov     rdi, rbx
        call    p3_AmmoPtr
        dec     dword [rax]
        mov     eax, [rbx + player.readyweapon]
        imul    eax, eax, weaponinfo_t_size
        mov     edx, [weaponinfo + rax + weaponinfo_t.flashstate]
        mov     eax, [r13 + pspdef.state]
        sub     eax, states
        sar     eax, 5
        sub     eax, p3_S_CHAIN1
        add     edx, eax
        mov     rdi, rbx
        mov     esi, ps_flash
        call    P_SetPsprite
        mov     rdi, r12
        call    P_BulletSlope
        xor     esi, esi
        cmp     dword [rbx + player.refire], 0
        sete    sil
        mov     rdi, r12
        call    P_GunShot
.done:
        pop     r13
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; Lights (rdi=player, rsi=psp)
; ---------------------------------------------------------------------
A_Light0:
        mov     dword [rdi + player.extralight], 0
        ret
A_Light1:
        mov     dword [rdi + player.extralight], 1
        ret
A_Light2:
        mov     dword [rdi + player.extralight], 2
        ret

; ---------------------------------------------------------------------
; A_BFGSpray(rdi=mo)  -- object action of the BFG shot   §3.7
; ---------------------------------------------------------------------
A_BFGSpray:
        push    rbx
        push    rbp
        push    r12
        push    r13
        push    r14
        push    r15
        mov     rbx, rdi
        xor     r12d, r12d
.loop:
        mov     r14d, [rbx + mobj.target]       ; attacker/cause (may be 0)
        mov     r13, r14
        test    r13d, r13d
        jnz     .have
        mov     r13d, p3_nullmobj
.have:
        imul    esi, r12d, 0x01999999           ; ANG90/40 * i
        add     esi, [rbx + mobj.angle]
        sub     esi, ANG45
        mov     rdi, r13
        mov     edx, 16*64*FRACUNIT
        call    P_AimLineAttack
        mov     r15d, [linetarget]
        test    r15d, r15d
        jz      .next
        mov     edi, [r15 + mobj.x]
        mov     esi, [r15 + mobj.y]
        mov     edx, [r15 + mobj.height]
        sar     edx, 2
        add     edx, [r15 + mobj.z]
        mov     ecx, p3_MT_EXTRABFG
        call    P_SpawnMobj
        xor     ebp, ebp
        mov     r13d, 15
.rnd:
        call    P_Random
        and     eax, 7
        lea     ebp, [rbp + rax + 1]
        dec     r13d
        jnz     .rnd
        mov     rdi, r15
        mov     rsi, r14
        mov     rdx, r14
        mov     ecx, ebp
        call    P_DamageMobj
.next:
        inc     r12d
        cmp     r12d, 40
        jl      .loop
        pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbp
        pop     rbx
        ret

; ---------------------------------------------------------------------
; Sound-only actions (rdi=player, rsi=psp)
; ---------------------------------------------------------------------
A_BFGsound:
        mov     esi, p3_sfx_bfg
        jmp     p3_PlayerSound
A_OpenShotgun2:
        mov     esi, p3_sfx_dbopn
        jmp     p3_PlayerSound
A_LoadShotgun2:
        mov     esi, p3_sfx_dbload
        jmp     p3_PlayerSound
A_CloseShotgun2:
        push    rbx
        push    r12
        mov     rbx, rdi
        mov     r12, rsi
        mov     edi, [rbx + player.mo]
        mov     esi, p3_sfx_dbcls
        call    S_StartSound
        mov     rdi, rbx
        mov     rsi, r12
        call    A_ReFire
        pop     r12
        pop     rbx
        ret

; p3_PlayerSound(rdi=player, esi=sound): sound from the player's body
p3_PlayerSound:
        mov     edi, [rdi + player.mo]
        jmp     S_StartSound

; ---------------------------------------------------------------------
; P_SetupPsprites(rdi=player)   §1.3
; ---------------------------------------------------------------------
P_SetupPsprites:
        mov     dword [rdi + p3_PSPW + pspdef.state], 0
        mov     dword [rdi + p3_PSPF + pspdef.state], 0
        mov     eax, [rdi + player.readyweapon]
        mov     [rdi + player.pendingweapon], eax
        jmp     P_BringUpWeapon

; ---------------------------------------------------------------------
; P_MovePsprites(rdi=player)   §1.2
; ---------------------------------------------------------------------
P_MovePsprites:
        push    rbx
        push    r12
        mov     rbx, rdi
        xor     r12d, r12d
.loop:
        mov     eax, r12d
        shl     eax, 4
        lea     rcx, [rbx + player.psprites + rax]
        mov     edx, [rcx + pspdef.state]
        test    edx, edx
        jz      .next
        cmp     dword [rcx + pspdef.tics], -1
        je      .next
        dec     dword [rcx + pspdef.tics]
        jnz     .next
        mov     edx, [rdx + state_t.nextstate]
        mov     rdi, rbx
        mov     esi, r12d
        call    P_SetPsprite
.next:
        inc     r12d
        cmp     r12d, NUMPSPRITES
        jl      .loop
        mov     eax, [rbx + p3_PSPW + pspdef.sx]
        mov     [rbx + p3_PSPF + pspdef.sx], eax
        mov     eax, [rbx + p3_PSPW + pspdef.sy]
        mov     [rbx + p3_PSPF + pspdef.sy], eax
        pop     r12
        pop     rbx
        ret
