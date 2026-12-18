; =====================================================================
; enemy_act.asm -- p_enemy.c part 2: monster attacks, pain/death,
; arch-vile, revenant, mancubus, lost soul, pain elemental, bosses,
; Icon of Sin (module p2_, constants in enemy.asm)
; =====================================================================

section .text

; ---------------------------------------------------------------------
; p2_Bullet(rdi = actor, esi = angle, edx = slope): one monster bullet:
; spread 20, damage roll 5 x 3, then fire over gun range.
; ---------------------------------------------------------------------
p2_Bullet:
        push    rbx
        push    r12
        push    r13
        push    r14
        mov     rbx, rdi
        mov     r12d, esi
        mov     r13d, edx
        call    p2_Spread
        shl     eax, 20
        add     r12d, eax
        call    P_Random
        xor     edx, edx
        mov     ecx, 5
        div     ecx
        lea     r14d, [rdx+1]
        lea     r14d, [r14+r14*2]
        mov     rdi, rbx
        mov     esi, r12d
        mov     edx, MISSILERANGE
        mov     ecx, r13d
        mov     r8d, r14d
        call    P_LineAttack
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; A_PosAttack: face, aim, pistol sound, 1 bullet
A_PosAttack:
        push    rbx
        push    r12
        push    r13
        mov     rbx, rdi
        cmp     dword [rbx+mobj.target], 0
        je      .ret
        call    A_FaceTarget
        mov     r12d, [rbx+mobj.angle]
        mov     rdi, rbx
        mov     esi, r12d
        mov     edx, MISSILERANGE
        call    P_AimLineAttack
        mov     r13d, eax
        mov     rdi, rbx
        mov     esi, p2_sfx_pistol
        call    S_StartSound
        mov     rdi, rbx
        mov     esi, r12d
        mov     edx, r13d
        call    p2_Bullet
.ret:   pop     r13
        pop     r12
        pop     rbx
        ret

; p2_ShotgunAttack(rdi = actor, esi = bullets): shotgn sound, face, aim, n bullets
p2_ShotgunAttack:
        push    rbx
        push    r12
        push    r13
        push    r14
        mov     rbx, rdi
        mov     r14d, esi
        cmp     dword [rbx+mobj.target], 0
        je      .ret
        mov     esi, p2_sfx_shotgn
        call    S_StartSound
        mov     rdi, rbx
        call    A_FaceTarget
        mov     r12d, [rbx+mobj.angle]
        mov     rdi, rbx
        mov     esi, r12d
        mov     edx, MISSILERANGE
        call    P_AimLineAttack
        mov     r13d, eax
.lp:    mov     rdi, rbx
        mov     esi, r12d
        mov     edx, r13d
        call    p2_Bullet
        dec     r14d
        jnz     .lp
.ret:   pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

A_SPosAttack:
        mov     esi, 3
        jmp     p2_ShotgunAttack
A_CPosAttack:
        mov     esi, 1
        jmp     p2_ShotgunAttack

; p2_Refire(rdi = actor, esi = limit)
p2_Refire:
        push    rbx
        push    r12
        mov     rbx, rdi
        mov     r12d, esi
        call    A_FaceTarget
        call    P_Random
        cmp     eax, r12d
        jl      .ret
        mov     eax, [rbx+mobj.target]
        test    eax, eax
        jz      .see
        cmp     dword [rax+mobj.health], 0
        jle     .see
        mov     rdi, rbx
        mov     esi, eax
        call    P_CheckSight
        test    eax, eax
        jnz     .ret
.see:   mov     eax, [rbx+mobj.info]
        mov     esi, [rax+mobjinfo_t.seestate]
        mov     rdi, rbx
        call    P_SetMobjState
.ret:   pop     r12
        pop     rbx
        ret

A_CPosRefire:
        mov     esi, 40
        jmp     p2_Refire
A_SpidRefire:
        mov     esi, 10
        jmp     p2_Refire

; p2_FaceMissile(rdi = actor, esi = type): if target: face, launch missile
p2_FaceMissile:
        push    rbx
        push    r12
        mov     rbx, rdi
        mov     r12d, esi
        cmp     dword [rbx+mobj.target], 0
        je      .ret
        call    A_FaceTarget
        mov     rdi, rbx
        mov     esi, [rbx+mobj.target]
        mov     edx, r12d
        call    P_SpawnMissile
.ret:   pop     r12
        pop     rbx
        ret

A_BspiAttack:
        mov     esi, p2_MT_ARACHPLAZ
        jmp     p2_FaceMissile
A_CyberAttack:
        mov     esi, p2_MT_ROCKET
        jmp     p2_FaceMissile

; ---------------------------------------------------------------------
; p2_MeleeMissile(rdi = actor, esi = strike sound or 0, edx = roll
; modulo, ecx = roll factor, r8d = missile type or -1, r9d = face first)
; ---------------------------------------------------------------------
p2_MeleeMissile:
        push    rbx
        push    r12
        push    r13
        push    r14
        push    r15
        mov     rbx, rdi
        mov     r12d, esi
        mov     r13d, edx
        mov     r14d, ecx
        mov     r15d, r8d
        cmp     dword [rbx+mobj.target], 0
        je      .ret
        test    r9d, r9d
        jz      .noface
        call    A_FaceTarget
.noface:
        mov     rdi, rbx
        call    P_CheckMeleeRange
        test    eax, eax
        jz      .missile
        test    r12d, r12d
        jz      .nosnd
        mov     rdi, rbx
        mov     esi, r12d
        call    S_StartSound
.nosnd: call    P_Random
        xor     edx, edx
        div     r13d
        inc     edx
        imul    edx, r14d
        mov     ecx, edx
        mov     edi, [rbx+mobj.target]
        mov     rsi, rbx
        mov     rdx, rbx
        call    P_DamageMobj
        jmp     .ret
.missile:
        test    r15d, r15d
        js      .ret
        mov     rdi, rbx
        mov     esi, [rbx+mobj.target]
        mov     edx, r15d
        call    P_SpawnMissile
.ret:   pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

A_TroopAttack:
        mov     esi, p2_sfx_claw
        mov     edx, 8
        mov     ecx, 3
        mov     r8d, p2_MT_TROOPSHOT
        mov     r9d, 1
        jmp     p2_MeleeMissile
A_HeadAttack:
        xor     esi, esi
        mov     edx, 6
        mov     ecx, 10
        mov     r8d, p2_MT_HEADSHOT
        mov     r9d, 1
        jmp     p2_MeleeMissile
A_BruisAttack:
        mov     esi, p2_sfx_claw
        mov     edx, 8
        mov     ecx, 10
        mov     r8d, p2_MT_BRUISERSHOT
        xor     r9d, r9d
        jmp     p2_MeleeMissile

; A_SargAttack: demon bite (chapter 16 §16.5.5 for version 1.2)
A_SargAttack:
        cmp     dword [gameversion], exe_doom_1_5
        jl      .v12
        xor     esi, esi
        mov     edx, 10
        mov     ecx, 4
        mov     r8d, -1
        mov     r9d, 1
        jmp     p2_MeleeMissile
.v12:   push    rbx
        mov     rbx, rdi
        cmp     dword [rbx+mobj.target], 0
        je      .ret
        call    A_FaceTarget
        call    P_Random
        xor     edx, edx
        mov     ecx, 10
        div     ecx
        inc     edx
        shl     edx, 2
        mov     r8d, edx
        mov     rdi, rbx
        mov     esi, [rbx+mobj.angle]
        mov     edx, MELEERANGE
        xor     ecx, ecx
        call    P_LineAttack
.ret:   pop     rbx
        ret

; ---------------------------------------------------------------------
; Revenant
; ---------------------------------------------------------------------
A_SkelWhoosh:
        push    rbx
        mov     rbx, rdi
        cmp     dword [rbx+mobj.target], 0
        je      .ret
        call    A_FaceTarget
        mov     rdi, rbx
        mov     esi, p2_sfx_skeswg
        call    S_StartSound
.ret:   pop     rbx
        ret

A_SkelFist:
        push    rbx
        push    r12
        mov     rbx, rdi
        cmp     dword [rbx+mobj.target], 0
        je      .ret
        call    A_FaceTarget
        mov     rdi, rbx
        call    P_CheckMeleeRange
        test    eax, eax
        jz      .ret
        call    P_Random
        xor     edx, edx
        mov     ecx, 10
        div     ecx
        inc     edx
        imul    r12d, edx, 6
        mov     rdi, rbx
        mov     esi, p2_sfx_skepch
        call    S_StartSound
        mov     edi, [rbx+mobj.target]
        mov     rsi, rbx
        mov     rdx, rbx
        mov     ecx, r12d
        call    P_DamageMobj
.ret:   pop     r12
        pop     rbx
        ret

A_SkelMissile:
        push    rbx
        mov     rbx, rdi
        cmp     dword [rbx+mobj.target], 0
        je      .ret
        call    A_FaceTarget
        add     dword [rbx+mobj.z], 16*FRACUNIT
        mov     rdi, rbx
        mov     esi, [rbx+mobj.target]
        mov     edx, p2_MT_TRACER
        call    P_SpawnMissile
        sub     dword [rbx+mobj.z], 16*FRACUNIT
        mov     ecx, [rax+mobj.momx]
        add     [rax+mobj.x], ecx
        mov     ecx, [rax+mobj.momy]
        add     [rax+mobj.y], ecx
        mov     ecx, [rbx+mobj.target]
        mov     [rax+mobj.tracer], ecx
.ret:   pop     rbx
        ret

A_Tracer:
        push    rbx
        push    r12
        push    r13
        mov     rbx, rdi
        test    dword [gametic], 3
        jnz     .ret
        ; spawn a puff of smoke behind the rocket
        mov     edi, [rbx+mobj.x]
        mov     esi, [rbx+mobj.y]
        mov     edx, [rbx+mobj.z]
        call    P_SpawnPuff
        mov     edi, [rbx+mobj.x]
        sub     edi, [rbx+mobj.momx]
        mov     esi, [rbx+mobj.y]
        sub     esi, [rbx+mobj.momy]
        mov     edx, [rbx+mobj.z]
        mov     ecx, p2_MT_SMOKE
        call    P_SpawnMobj
        mov     r12, rax
        mov     dword [r12+mobj.momz], FRACUNIT
        call    P_Random
        and     eax, 3
        sub     [r12+mobj.tics], eax
        cmp     dword [r12+mobj.tics], 1
        jge     .t1
        mov     dword [r12+mobj.tics], 1
.t1:    ; adjust direction
        mov     r12d, [rbx+mobj.tracer]
        test    r12d, r12d
        jz      .ret
        cmp     dword [r12+mobj.health], 0
        jle     .ret
        mov     edi, [rbx+mobj.x]
        mov     esi, [rbx+mobj.y]
        mov     edx, [r12+mobj.x]
        mov     ecx, [r12+mobj.y]
        call    R_PointToAngle2         ; eax = exact
        mov     ecx, [rbx+mobj.angle]
        cmp     eax, ecx
        je      .mom
        mov     edx, eax
        sub     edx, ecx
        cmp     edx, 0x80000000
        jbe     .ccw
        sub     ecx, p2_TRACEANGLE
        mov     edx, eax
        sub     edx, ecx
        cmp     edx, 0x80000000
        jae     .st
        mov     ecx, eax
        jmp     .st
.ccw:   add     ecx, p2_TRACEANGLE
        mov     edx, eax
        sub     edx, ecx
        cmp     edx, 0x80000000
        jbe     .st
        mov     ecx, eax
.st:    mov     [rbx+mobj.angle], ecx
.mom:   shr     ecx, ANGLETOFINESHIFT
        mov     r13d, ecx
        mov     eax, [rbx+mobj.info]
        mov     edi, [rax+mobjinfo_t.speed]
        mov     esi, [p2_FINECOS+r13*4]
        call    FixedMul
        mov     [rbx+mobj.momx], eax
        mov     eax, [rbx+mobj.info]
        mov     edi, [rax+mobjinfo_t.speed]
        mov     esi, [finesine+r13*4]
        call    FixedMul
        mov     [rbx+mobj.momy], eax
        ; change slope
        mov     edi, [r12+mobj.x]
        sub     edi, [rbx+mobj.x]
        mov     esi, [r12+mobj.y]
        sub     esi, [rbx+mobj.y]
        call    P_AproxDistance
        mov     edi, eax
        mov     eax, [rbx+mobj.info]
        mov     esi, [rax+mobjinfo_t.speed]
        call    p2_Div
        cmp     eax, 1
        jge     .d1
        mov     eax, 1
.d1:    mov     esi, eax
        mov     edi, [r12+mobj.z]
        add     edi, 40*FRACUNIT
        sub     edi, [rbx+mobj.z]
        call    p2_Div
        cmp     eax, [rbx+mobj.momz]
        jge     .up
        sub     dword [rbx+mobj.momz], FRACUNIT/8
        jmp     .ret
.up:    add     dword [rbx+mobj.momz], FRACUNIT/8
.ret:   pop     r13
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; Arch-vile
; ---------------------------------------------------------------------
; PIT_VileCheck(rdi = thing) -> eax (0 = corpse found, stop)
PIT_VileCheck:
        push    rbx
        mov     rbx, rdi
        mov     eax, 1
        test    dword [rbx+mobj.flags], MF_CORPSE
        jz      .ret
        cmp     dword [rbx+mobj.tics], -1
        jne     .ret
        mov     ecx, [rbx+mobj.info]
        cmp     dword [rcx+mobjinfo_t.raisestate], 0
        je      .ret
        mov     edx, [rcx+mobjinfo_t.radius]
        add     edx, [mobjinfo+p2_MT_VILE*mobjinfo_t_size+mobjinfo_t.radius]
        mov     ecx, [rbx+mobj.x]
        sub     ecx, [p2_viletryx]
        P2_ABS  ecx, r8d
        cmp     ecx, edx
        jg      .ret
        mov     ecx, [rbx+mobj.y]
        sub     ecx, [p2_viletryy]
        P2_ABS  ecx, r8d
        cmp     ecx, edx
        jg      .ret
        mov     [p2_corpsehit], ebx
        mov     dword [rbx+mobj.momx], 0
        mov     dword [rbx+mobj.momy], 0
        shl     dword [rbx+mobj.height], 2
        mov     rdi, rbx
        mov     esi, [rbx+mobj.x]
        mov     edx, [rbx+mobj.y]
        call    P_CheckPosition
        sar     dword [rbx+mobj.height], 2
        test    eax, eax
        setz    al
        movzx   eax, al
.ret:   pop     rbx
        ret

A_VileChase:
        push    rbx
        push    rbp
        push    r12
        push    r13
        push    r14
        push    r15
        mov     rbx, rdi
        mov     eax, [rbx+mobj.movedir]
        cmp     eax, p2_DI_NODIR
        jae     .chase
        ; check for corpses to raise
        mov     ecx, [rbx+mobj.info]
        mov     ecx, [rcx+mobjinfo_t.speed]
        mov     edx, ecx
        imul    edx, [p2_xspeed+rax*4]
        add     edx, [rbx+mobj.x]
        mov     [p2_viletryx], edx
        imul    ecx, [p2_yspeed+rax*4]
        add     ecx, [rbx+mobj.y]
        mov     [p2_viletryy], ecx
        mov     eax, edx
        sub     eax, [bmaporgx]
        lea     r12d, [rax-MAXRADIUS*2]
        sar     r12d, MAPBLOCKSHIFT             ; xl
        lea     r13d, [rax+MAXRADIUS*2]
        sar     r13d, MAPBLOCKSHIFT             ; xh
        mov     eax, ecx
        sub     eax, [bmaporgy]
        lea     r14d, [rax-MAXRADIUS*2]
        sar     r14d, MAPBLOCKSHIFT             ; yl
        lea     r15d, [rax+MAXRADIUS*2]
        sar     r15d, MAPBLOCKSHIFT             ; yh
        mov     [p2_vileobj], ebx
.bx:    cmp     r12d, r13d
        jg      .chase
        mov     ebp, r14d
.by:    cmp     ebp, r15d
        jg      .nbx
        mov     edi, r12d
        mov     esi, ebp
        mov     edx, PIT_VileCheck
        call    P_BlockThingsIterator
        test    eax, eax
        jz      .found
        inc     ebp
        jmp     .by
.nbx:   inc     r12d
        jmp     .bx
.found: ; got one!
        mov     r12d, [rbx+mobj.target]
        mov     eax, [p2_corpsehit]
        mov     [rbx+mobj.target], eax
        mov     rdi, rbx
        call    A_FaceTarget
        mov     [rbx+mobj.target], r12d
        mov     rdi, rbx
        mov     esi, p2_S_VILE_HEAL1
        call    P_SetMobjState
        mov     r12d, [p2_corpsehit]
        mov     rdi, r12
        mov     esi, p2_sfx_slop
        call    S_StartSound
        mov     r13d, [r12+mobj.info]
        mov     rdi, r12
        mov     esi, [r13+mobjinfo_t.raisestate]
        call    P_SetMobjState
        shl     dword [r12+mobj.height], 2
        mov     eax, [r13+mobjinfo_t.flags]
        mov     [r12+mobj.flags], eax
        mov     eax, [r13+mobjinfo_t.spawnhealth]
        mov     [r12+mobj.health], eax
        mov     dword [r12+mobj.target], 0
        jmp     .ret
.chase: mov     rdi, rbx
        call    A_Chase
.ret:   pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbp
        pop     rbx
        ret

A_VileStart:
        mov     esi, p2_sfx_vilatk
        jmp     S_StartSound

A_StartFire:
        mov     esi, p2_sfx_flamst
        jmp     p2_SoundFire
A_FireCrackle:
        mov     esi, p2_sfx_flame
p2_SoundFire:
        push    rbx
        mov     rbx, rdi
        call    S_StartSound
        mov     rdi, rbx
        pop     rbx
        ; fall through to A_Fire

; A_Fire(rdi = fire): keep the fire in front of the victim
A_Fire:
        push    rbx
        push    r12
        mov     rbx, rdi
        mov     r12d, [rbx+mobj.tracer]
        test    r12d, r12d
        jz      .ret
        mov     edi, [rbx+mobj.target]
        test    edi, edi
        jz      .ret                    ; (cannot happen for arch-vile fire)
        mov     rsi, r12
        call    P_CheckSight
        test    eax, eax
        jz      .ret
        mov     rdi, rbx
        call    P_UnsetThingPosition
        mov     eax, [r12+mobj.angle]
        shr     eax, ANGLETOFINESHIFT
        mov     edi, 24*FRACUNIT
        mov     esi, [p2_FINECOS+rax*4]
        call    FixedMul
        add     eax, [r12+mobj.x]
        mov     [rbx+mobj.x], eax
        mov     eax, [r12+mobj.angle]
        shr     eax, ANGLETOFINESHIFT
        mov     edi, 24*FRACUNIT
        mov     esi, [finesine+rax*4]
        call    FixedMul
        add     eax, [r12+mobj.y]
        mov     [rbx+mobj.y], eax
        mov     eax, [r12+mobj.z]
        mov     [rbx+mobj.z], eax
        mov     rdi, rbx
        call    P_SetThingPosition
.ret:   pop     r12
        pop     rbx
        ret

; A_VileTarget: spawn the fire at (target x, target x) -- original mistake kept
A_VileTarget:
        push    rbx
        push    r12
        mov     rbx, rdi
        cmp     dword [rbx+mobj.target], 0
        je      .ret
        call    A_FaceTarget
        mov     eax, [rbx+mobj.target]
        mov     edi, [rax+mobj.x]
        mov     esi, [rax+mobj.x]
        mov     edx, [rax+mobj.z]
        mov     ecx, p2_MT_FIRE
        call    P_SpawnMobj
        mov     r12, rax
        mov     [rbx+mobj.tracer], r12d
        mov     [r12+mobj.target], ebx
        mov     eax, [rbx+mobj.target]
        mov     [r12+mobj.tracer], eax
        mov     rdi, r12
        call    A_Fire
.ret:   pop     r12
        pop     rbx
        ret

A_VileAttack:
        push    rbx
        push    r12
        mov     rbx, rdi
        cmp     dword [rbx+mobj.target], 0
        je      .ret
        call    A_FaceTarget
        mov     rdi, rbx
        mov     esi, [rbx+mobj.target]
        call    P_CheckSight
        test    eax, eax
        jz      .ret
        mov     rdi, rbx
        mov     esi, p2_sfx_barexp
        call    S_StartSound
        mov     edi, [rbx+mobj.target]
        mov     rsi, rbx
        mov     rdx, rbx
        mov     ecx, 20
        call    P_DamageMobj
        mov     r12d, [rbx+mobj.target]
        mov     eax, [r12+mobj.info]
        mov     esi, [rax+mobjinfo_t.mass]
        mov     edi, 1000*FRACUNIT
        call    p2_Div
        mov     [r12+mobj.momz], eax
        mov     r12d, [rbx+mobj.tracer]
        test    r12d, r12d
        jz      .ret
        ; move the fire between the vile and the victim
        mov     eax, [rbx+mobj.angle]
        shr     eax, ANGLETOFINESHIFT
        mov     edi, 24*FRACUNIT
        mov     esi, [p2_FINECOS+rax*4]
        call    FixedMul
        mov     ecx, [rbx+mobj.target]
        mov     edx, [rcx+mobj.x]
        sub     edx, eax
        mov     [r12+mobj.x], edx
        mov     eax, [rbx+mobj.angle]
        shr     eax, ANGLETOFINESHIFT
        mov     edi, 24*FRACUNIT
        mov     esi, [finesine+rax*4]
        call    FixedMul
        mov     ecx, [rbx+mobj.target]
        mov     edx, [rcx+mobj.y]
        sub     edx, eax
        mov     [r12+mobj.y], edx
        mov     rdi, r12
        mov     rsi, rbx
        mov     edx, 70
        call    P_RadiusAttack
.ret:   pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; Mancubus
; ---------------------------------------------------------------------
A_FatRaise:
        push    rbx
        mov     rbx, rdi
        call    A_FaceTarget
        mov     rdi, rbx
        mov     esi, p2_sfx_manatk
        call    S_StartSound
        pop     rbx
        ret

; p2_FatShot(rdi = actor, esi = turn (0 = straight shot, untouched))
p2_FatShot:
        push    rbx
        push    r12
        push    r13
        mov     rbx, rdi
        mov     r12d, esi
        mov     esi, [rbx+mobj.target]
        test    esi, esi
        jnz     .t
        mov     esi, p2_nulltarget
.t:     mov     rdi, rbx
        mov     edx, p2_MT_FATSHOT
        call    P_SpawnMissile
        test    r12d, r12d
        jz      .ret
        mov     r13, rax
        add     [r13+mobj.angle], r12d
        mov     r12d, [r13+mobj.angle]
        shr     r12d, ANGLETOFINESHIFT
        mov     eax, [r13+mobj.info]
        mov     edi, [rax+mobjinfo_t.speed]
        mov     esi, [p2_FINECOS+r12*4]
        call    FixedMul
        mov     [r13+mobj.momx], eax
        mov     eax, [r13+mobj.info]
        mov     edi, [rax+mobjinfo_t.speed]
        mov     esi, [finesine+r12*4]
        call    FixedMul
        mov     [r13+mobj.momy], eax
.ret:   pop     r13
        pop     r12
        pop     rbx
        ret

A_FatAttack1:
        push    rbx
        mov     rbx, rdi
        call    A_FaceTarget
        add     dword [rbx+mobj.angle], p2_FATSPREAD
        mov     rdi, rbx
        xor     esi, esi
        call    p2_FatShot
        mov     rdi, rbx
        mov     esi, p2_FATSPREAD
        call    p2_FatShot
        pop     rbx
        ret

A_FatAttack2:
        push    rbx
        mov     rbx, rdi
        call    A_FaceTarget
        sub     dword [rbx+mobj.angle], p2_FATSPREAD
        mov     rdi, rbx
        xor     esi, esi
        call    p2_FatShot
        mov     rdi, rbx
        mov     esi, -p2_FATSPREAD*2
        call    p2_FatShot
        pop     rbx
        ret

A_FatAttack3:
        push    rbx
        mov     rbx, rdi
        call    A_FaceTarget
        mov     rdi, rbx
        mov     esi, -p2_FATSPREAD/2
        call    p2_FatShot
        mov     rdi, rbx
        mov     esi, p2_FATSPREAD/2
        call    p2_FatShot
        pop     rbx
        ret

; ---------------------------------------------------------------------
; Lost soul, pain elemental
; ---------------------------------------------------------------------
A_SkullAttack:
        push    rbx
        push    r12
        mov     rbx, rdi
        mov     r12d, [rbx+mobj.target]
        test    r12d, r12d
        jz      .ret
        or      dword [rbx+mobj.flags], MF_SKULLFLY
        mov     eax, [rbx+mobj.info]
        mov     esi, [rax+mobjinfo_t.attacksound]
        mov     rdi, rbx
        call    S_StartSound
        mov     rdi, rbx
        call    A_FaceTarget
        mov     eax, [rbx+mobj.angle]
        shr     eax, ANGLETOFINESHIFT
        mov     edi, p2_SKULLSPEED
        mov     esi, [p2_FINECOS+rax*4]
        call    FixedMul
        mov     [rbx+mobj.momx], eax
        mov     eax, [rbx+mobj.angle]
        shr     eax, ANGLETOFINESHIFT
        mov     edi, p2_SKULLSPEED
        mov     esi, [finesine+rax*4]
        call    FixedMul
        mov     [rbx+mobj.momy], eax
        mov     edi, [r12+mobj.x]
        sub     edi, [rbx+mobj.x]
        mov     esi, [r12+mobj.y]
        sub     esi, [rbx+mobj.y]
        call    P_AproxDistance
        mov     edi, eax
        mov     esi, p2_SKULLSPEED
        call    p2_Div
        cmp     eax, 1
        jge     .d1
        mov     eax, 1
.d1:    mov     esi, eax
        mov     edi, [r12+mobj.height]
        sar     edi, 1
        add     edi, [r12+mobj.z]
        sub     edi, [rbx+mobj.z]
        call    p2_Div
        mov     [rbx+mobj.momz], eax
.ret:   pop     r12
        pop     rbx
        ret

; A_PainShootSkull(rdi = actor, esi = angle)
A_PainShootSkull:
        push    rbx
        push    r12
        push    r13
        push    r14
        mov     rbx, rdi
        mov     r12d, esi
        ; count total number of skulls currently on the level
        xor     ecx, ecx
        mov     eax, [thinkercap+thinker.next]
.cnt:   cmp     eax, thinkercap
        je      .counted
        cmp     dword [rax+thinker.function], P_MobjThinker
        jne     .nx
        cmp     dword [rax+mobj.type], p2_MT_SKULL
        jne     .nx
        inc     ecx
.nx:    mov     eax, [rax+thinker.next]
        jmp     .cnt
.counted:
        cmp     ecx, 20
        jg      .ret
        ; prestep = 4 units + 3*(radius + skull radius)/2
        mov     eax, [rbx+mobj.info]
        mov     eax, [rax+mobjinfo_t.radius]
        add     eax, [mobjinfo+p2_MT_SKULL*mobjinfo_t_size+mobjinfo_t.radius]
        imul    eax, eax, 3
        mov     edx, eax
        shr     edx, 31
        add     eax, edx
        sar     eax, 1
        add     eax, 4*FRACUNIT
        mov     r13d, eax
        shr     r12d, ANGLETOFINESHIFT
        mov     edi, r13d
        mov     esi, [p2_FINECOS+r12*4]
        call    FixedMul
        add     eax, [rbx+mobj.x]
        mov     r14d, eax
        mov     edi, r13d
        mov     esi, [finesine+r12*4]
        call    FixedMul
        add     eax, [rbx+mobj.y]
        mov     esi, eax
        mov     edi, r14d
        mov     edx, [rbx+mobj.z]
        add     edx, 8*FRACUNIT
        mov     ecx, p2_MT_SKULL
        call    P_SpawnMobj
        mov     r13, rax
        ; check for movements
        mov     rdi, r13
        mov     esi, [r13+mobj.x]
        mov     edx, [r13+mobj.y]
        call    P_TryMove
        test    eax, eax
        jnz     .ok
        ; kill it immediately
        mov     rdi, r13
        mov     rsi, rbx
        mov     rdx, rbx
        mov     ecx, 10000
        call    P_DamageMobj
        jmp     .ret
.ok:    mov     eax, [rbx+mobj.target]
        mov     [r13+mobj.target], eax
        mov     rdi, r13
        call    A_SkullAttack
.ret:   pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

A_PainAttack:
        push    rbx
        mov     rbx, rdi
        cmp     dword [rbx+mobj.target], 0
        je      .ret
        call    A_FaceTarget
        mov     rdi, rbx
        mov     esi, [rbx+mobj.angle]
        call    A_PainShootSkull
.ret:   pop     rbx
        ret

A_PainDie:
        push    rbx
        mov     rbx, rdi
        call    A_Fall
        mov     rdi, rbx
        mov     esi, [rbx+mobj.angle]
        add     esi, ANG90
        call    A_PainShootSkull
        mov     rdi, rbx
        mov     esi, [rbx+mobj.angle]
        add     esi, ANG180
        call    A_PainShootSkull
        mov     rdi, rbx
        mov     esi, [rbx+mobj.angle]
        add     esi, ANG270
        call    A_PainShootSkull
        pop     rbx
        ret

; ---------------------------------------------------------------------
; Pain and death
; ---------------------------------------------------------------------
A_Scream:
        mov     eax, [rdi+mobj.info]
        mov     esi, [rax+mobjinfo_t.deathsound]
        test    esi, esi
        jz      .ret
        mov     edx, p2_sfx_podth1
        mov     ecx, p2_sfx_bgdth1
        jmp     p2_PlayVariant
.ret:   ret

A_XScream:
        mov     esi, p2_sfx_slop
        jmp     S_StartSound

A_Pain:
        mov     eax, [rdi+mobj.info]
        mov     esi, [rax+mobjinfo_t.painsound]
        test    esi, esi
        jz      .ret
        jmp     S_StartSound
.ret:   ret

A_Fall:
        and     dword [rdi+mobj.flags], ~MF_SOLID
        ret

A_Explode:
        mov     esi, [rdi+mobj.target]
        mov     edx, 128
        jmp     P_RadiusAttack

A_PlayerScream:
        mov     esi, p2_sfx_pldeth
        cmp     dword [gamemode], commercial
        jne     .s
        cmp     dword [rdi+mobj.health], -50
        jge     .s
        mov     esi, p2_sfx_pdiehi
.s:     jmp     S_StartSound

; p2_OtherAlive(rdi = mo) -> eax = 1 if another object of its type has health
p2_OtherAlive:
        mov     ecx, [rdi+mobj.type]
        mov     eax, [thinkercap+thinker.next]
.lp:    cmp     eax, thinkercap
        je      .none
        cmp     dword [rax+thinker.function], P_MobjThinker
        jne     .nx
        cmp     eax, edi
        je      .nx
        cmp     [rax+mobj.type], ecx
        jne     .nx
        cmp     dword [rax+mobj.health], 0
        jg      .yes
.nx:    mov     eax, [rax+thinker.next]
        jmp     .lp
.yes:   mov     eax, 1
        ret
.none:  xor     eax, eax
        ret

; p2_TagFloor(edi = tag, esi = floor type), p2_TagDoor(edi = tag, esi = door type)
p2_TagFloor:
        mov     [p2_junkline+line.tag], edi
        mov     edi, p2_junkline
        jmp     EV_DoFloor
p2_TagDoor:
        mov     [p2_junkline+line.tag], edi
        mov     edi, p2_junkline
        jmp     EV_DoDoor

A_KeenDie:
        push    rbx
        mov     rbx, rdi
        call    A_Fall
        mov     rdi, rbx
        call    p2_OtherAlive
        test    eax, eax
        jnz     .ret
        mov     edi, 666
        mov     esi, p2_DOOR_open
        call    p2_TagDoor
.ret:   pop     rbx
        ret

; A_BossDeath (chapter 06 §7.1, chapter 16 §16.5.2)
A_BossDeath:
        push    rbx
        mov     rbx, rdi
        mov     eax, [rbx+mobj.type]
        mov     ecx, [gameepisode]
        mov     edx, [gamemap]
        cmp     dword [gamemode], commercial
        jne     .doom
        cmp     edx, 7
        jne     .ret
        cmp     eax, p2_MT_FATSO
        je      .chk
        cmp     eax, p2_MT_BABY
        je      .chk
        jmp     .ret
.doom:  cmp     dword [gameversion], exe_ultimate
        jge     .ult
        ; before Ultimate Doom: any boss on map 8, baron only in episode 1
        cmp     edx, 8
        jne     .ret
        cmp     eax, p2_MT_BRUISER
        jne     .chk
        cmp     ecx, 1
        jne     .ret
        jmp     .chk
.ult:   cmp     ecx, 1
        jne     .u2
        cmp     edx, 8
        jne     .ret
        cmp     eax, p2_MT_BRUISER
        jne     .ret
        jmp     .chk
.u2:    cmp     ecx, 2
        jne     .u3
        cmp     edx, 8
        jne     .ret
        cmp     eax, p2_MT_CYBORG
        jne     .ret
        jmp     .chk
.u3:    cmp     ecx, 3
        jne     .u4
        cmp     edx, 8
        jne     .ret
        cmp     eax, p2_MT_SPIDER
        jne     .ret
        jmp     .chk
.u4:    cmp     ecx, 4
        jne     .udef
        cmp     edx, 6
        jne     .u48
        cmp     eax, p2_MT_CYBORG
        jne     .ret
        jmp     .chk
.u48:   cmp     edx, 8
        jne     .ret
        cmp     eax, p2_MT_SPIDER
        jne     .ret
        jmp     .chk
.udef:  cmp     edx, 8
        jne     .ret
.chk:   ; make sure there is a player alive for victory
        xor     ecx, ecx
.pl:    cmp     ecx, MAXPLAYERS
        je      .ret
        cmp     dword [playeringame+rcx*4], 0
        je      .pn
        imul    edx, ecx, player_size
        cmp     dword [players+rdx+player.health], 0
        jg      .alive
.pn:    inc     ecx
        jmp     .pl
.alive: mov     rdi, rbx
        call    p2_OtherAlive
        test    eax, eax
        jnz     .ret
        ; victory!
        mov     eax, [rbx+mobj.type]
        cmp     dword [gamemode], commercial
        jne     .vd
        cmp     dword [gamemap], 7
        jne     .exit
        cmp     eax, p2_MT_FATSO
        jne     .v2
        mov     edi, 666
        mov     esi, p2_FLOOR_lowerFloorToLowest
        call    p2_TagFloor
        jmp     .ret
.v2:    cmp     eax, p2_MT_BABY
        jne     .exit
        mov     edi, 667
        mov     esi, p2_FLOOR_raiseToTexture
        call    p2_TagFloor
        jmp     .ret
.vd:    mov     ecx, [gameepisode]
        cmp     ecx, 1
        jne     .v4
        mov     edi, 666
        mov     esi, p2_FLOOR_lowerFloorToLowest
        call    p2_TagFloor
        jmp     .ret
.v4:    cmp     ecx, 4
        jne     .exit
        mov     edx, [gamemap]
        cmp     edx, 6
        jne     .v48
        mov     edi, 666
        mov     esi, p2_DOOR_blazeOpen
        call    p2_TagDoor
        jmp     .ret
.v48:   cmp     edx, 8
        jne     .exit
        mov     edi, 666
        mov     esi, p2_FLOOR_lowerFloorToLowest
        call    p2_TagFloor
        jmp     .ret
.exit:  call    G_ExitLevel
.ret:   pop     rbx
        ret

; ---------------------------------------------------------------------
; Icon of Sin
; ---------------------------------------------------------------------
A_BrainAwake:
        mov     dword [numbraintargets], 0
        mov     dword [braintargeton], 0
        mov     eax, [thinkercap+thinker.next]
.lp:    cmp     eax, thinkercap
        je      .done
        cmp     dword [rax+thinker.function], P_MobjThinker
        jne     .nx
        cmp     dword [rax+mobj.type], p2_MT_BOSSTARGET
        jne     .nx
        mov     ecx, [numbraintargets]
        cmp     ecx, p2_MAXBRAINTARGETS
        jae     .nx
        mov     [braintargets+rcx*4], eax
        inc     ecx
        mov     [numbraintargets], ecx
.nx:    mov     eax, [rax+thinker.next]
        jmp     .lp
.done:  xor     edi, edi
        mov     esi, p2_sfx_bossit
        jmp     S_StartSound

A_BrainPain:
        xor     edi, edi
        mov     esi, p2_sfx_bospn
        jmp     S_StartSound

; p2_BrainExplosion(edi = x, esi = y): one draw for height, rocket,
; draw for momz, state Icon explosion 1, draw for duration
p2_BrainExplosion:
        push    rbx
        push    r12
        push    r13
        mov     r12d, edi
        mov     r13d, esi
        call    P_Random
        shl     eax, FRACBITS+1
        add     eax, 128
        mov     edx, eax
        mov     edi, r12d
        mov     esi, r13d
        mov     ecx, p2_MT_ROCKET
        call    P_SpawnMobj
        mov     rbx, rax
        call    P_Random
        shl     eax, 9
        mov     [rbx+mobj.momz], eax
        mov     rdi, rbx
        mov     esi, p2_S_BRAINEXPLODE1
        call    P_SetMobjState
        call    P_Random
        and     eax, 7
        sub     [rbx+mobj.tics], eax
        cmp     dword [rbx+mobj.tics], 1
        jge     .ret
        mov     dword [rbx+mobj.tics], 1
.ret:   pop     r13
        pop     r12
        pop     rbx
        ret

A_BrainScream:
        push    rbx
        push    r12
        mov     rbx, rdi
        mov     r12d, [rbx+mobj.x]
        sub     r12d, 196*FRACUNIT
.lp:    mov     eax, [rbx+mobj.x]
        add     eax, 320*FRACUNIT
        cmp     r12d, eax
        jge     .done
        mov     edi, r12d
        mov     esi, [rbx+mobj.y]
        sub     esi, 320*FRACUNIT
        call    p2_BrainExplosion
        add     r12d, 8*FRACUNIT
        jmp     .lp
.done:  xor     edi, edi
        mov     esi, p2_sfx_bosdth
        call    S_StartSound
        pop     r12
        pop     rbx
        ret

A_BrainExplode:
        push    rbx
        mov     rbx, rdi
        call    p2_Spread
        shl     eax, 11
        add     eax, [rbx+mobj.x]
        mov     edi, eax
        mov     esi, [rbx+mobj.y]
        call    p2_BrainExplosion
        pop     rbx
        ret

A_BrainDie:
        jmp     G_ExitLevel

A_BrainSpit:
        push    rbx
        push    r12
        push    r13
        mov     rbx, rdi
        cmp     dword [numbraintargets], 0
        jle     .ret                    ; no target spots: do nothing (13.2 #24)
        xor     dword [p2_brain_easy], 1
        cmp     dword [gameskill], sk_easy
        jg      .go
        cmp     dword [p2_brain_easy], 0
        je      .ret
.go:    ; shoot a cube at current target
        mov     eax, [braintargeton]
        mov     r12d, [braintargets+rax*4]
        inc     eax
        xor     edx, edx
        div     dword [numbraintargets]
        mov     [braintargeton], edx
        mov     rdi, rbx
        mov     rsi, r12
        mov     edx, p2_MT_SPAWNSHOT
        call    P_SpawnMissile
        mov     r13, rax
        mov     [r13+mobj.target], r12d
        mov     edi, [r12+mobj.y]
        sub     edi, [rbx+mobj.y]
        mov     esi, [r13+mobj.momy]
        call    p2_Div
        mov     edi, eax
        mov     eax, [r13+mobj.state]
        mov     esi, [rax+state_t.tics]
        call    p2_Div
        mov     [r13+mobj.reactiontime], eax
        xor     edi, edi
        mov     esi, p2_sfx_bospit
        call    S_StartSound
.ret:   pop     r13
        pop     r12
        pop     rbx
        ret

A_SpawnSound:
        push    rbx
        mov     rbx, rdi
        mov     esi, p2_sfx_boscub
        call    S_StartSound
        mov     rdi, rbx
        pop     rbx
        ; fall through to A_SpawnFly

A_SpawnFly:
        push    rbx
        push    r12
        push    r13
        mov     rbx, rdi
        dec     dword [rbx+mobj.reactiontime]
        jnz     .ret                    ; still flying
        mov     r12d, [rbx+mobj.target]
        test    r12d, r12d
        jnz     .t
        mov     r12d, p2_nulltarget
.t:     ; first spawn teleport fog
        mov     edi, [r12+mobj.x]
        mov     esi, [r12+mobj.y]
        mov     edx, [r12+mobj.z]
        mov     ecx, p2_MT_SPAWNFIRE
        call    P_SpawnMobj
        mov     rdi, rax
        mov     esi, p2_sfx_telept
        call    S_StartSound
        ; randomly select monster to spawn
        call    P_Random
        mov     ecx, p2_spawntable
.sel:   cmp     eax, [rcx]
        jl      .got
        add     ecx, 8
        jmp     .sel
.got:   mov     ecx, [rcx+4]
        mov     edi, [r12+mobj.x]
        mov     esi, [r12+mobj.y]
        mov     edx, [r12+mobj.z]
        call    P_SpawnMobj
        mov     r13, rax
        mov     rdi, r13
        mov     esi, 1
        call    P_LookForPlayers
        test    eax, eax
        jz      .tele
        mov     eax, [r13+mobj.info]
        mov     esi, [rax+mobjinfo_t.seestate]
        mov     rdi, r13
        call    P_SetMobjState
.tele:  ; telefrag anything in this spot
        mov     rdi, r13
        mov     esi, [r13+mobj.x]
        mov     edx, [r13+mobj.y]
        call    P_TeleportMove
        ; remove self (i.e., cube)
        mov     rdi, rbx
        call    P_RemoveMobj
.ret:   pop     r13
        pop     r12
        pop     rbx
        ret

section .data
align 4
p2_spawntable:  ; (draw limit, type)
        dd 50, p2_MT_TROOP
        dd 90, p2_MT_SERGEANT
        dd 120, p2_MT_SHADOWS
        dd 130, p2_MT_PAIN
        dd 160, p2_MT_HEAD
        dd 162, p2_MT_VILE
        dd 172, p2_MT_UNDEAD
        dd 192, p2_MT_BABY
        dd 222, p2_MT_FATSO
        dd 246, p2_MT_KNIGHT
        dd 0x7fffffff, p2_MT_BRUISER
section .text
