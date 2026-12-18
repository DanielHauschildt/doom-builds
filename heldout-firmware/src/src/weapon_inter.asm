; =====================================================================
; weapon_inter.asm -- p_inter.c: items, damage, death (p3_)
; Spec chapter 07 §4-§7, chapter 16 §16.5.6, §16.5.7.
; Constants p3_* are defined in weapon.asm.
; =====================================================================

%define p3_BONUSADD   6
%define p3_MAXHEALTH  100

section .data
align 4
maxammo:        dd 200, 50, 300, 50
clipammo:       dd 10, 4, 20, 1
p3_err_ammo:    db "P_GiveAmmo: bad type", 0
p3_err_thing:   db "P_SpecialThing: Unknown gettable thing", 0

section .text

; p3_IsConsole(rdi=player) -> ZF set if it is the local player (clobbers eax)
p3_IsConsole:
        mov     eax, [consoleplayer]
        imul    eax, eax, player_size
        add     eax, players
        cmp     eax, edi
        ret

; p3_PlayerNum(eax=player pointer) -> eax index (clobbers ecx, edx)
p3_PlayerNum:
        sub     eax, players
        xor     edx, edx
        mov     ecx, player_size
        div     ecx
        ret

; ---------------------------------------------------------------------
; P_GiveAmmo(rdi=player, esi=ammo, edx=num) -> eax boolean   §4.1
; ---------------------------------------------------------------------
P_GiveAmmo:
        cmp     esi, am_noammo
        je      .false
        cmp     esi, 0
        jl      .bad
        cmp     esi, NUMAMMO
        jg      .bad
        mov     ecx, esi
        mov     eax, [rdi + player.ammo + rcx*4]
        cmp     eax, [rdi + player.maxammo + rcx*4]
        je      .false
        test    edx, edx
        jz      .half
        imul    edx, [clipammo + rcx*4]
        jmp     .skill
.half:
        mov     edx, [clipammo + rcx*4]
        mov     r8d, edx
        shr     r8d, 31
        add     edx, r8d
        sar     edx, 1
.skill:
        cmp     dword [gameskill], sk_baby
        je      .dbl
        cmp     dword [gameskill], sk_nightmare
        jne     .add
.dbl:
        shl     edx, 1
.add:
        mov     r8d, [rdi + player.ammo + rcx*4]        ; oldammo
        add     edx, r8d
        cmp     edx, [rdi + player.maxammo + rcx*4]
        jle     .st
        mov     edx, [rdi + player.maxammo + rcx*4]
.st:
        mov     [rdi + player.ammo + rcx*4], edx
        test    r8d, r8d
        jnz     .true
        mov     eax, [rdi + player.readyweapon]
        cmp     ecx, am_clip
        je      .clip
        cmp     ecx, am_shell
        je      .shell
        cmp     ecx, am_cell
        je      .cell
        cmp     ecx, am_misl
        je      .misl
        jmp     .true
.clip:
        cmp     eax, wp_fist
        jne     .true
        mov     edx, wp_pistol
        cmp     dword [rdi + player.weaponowned + wp_chaingun*4], 0
        je      .setp
        mov     edx, wp_chaingun
.setp:
        mov     [rdi + player.pendingweapon], edx
        jmp     .true
.shell:
        cmp     eax, wp_fist
        je      .sh1
        cmp     eax, wp_pistol
        jne     .true
.sh1:
        cmp     dword [rdi + player.weaponowned + wp_shotgun*4], 0
        je      .true
        mov     dword [rdi + player.pendingweapon], wp_shotgun
        jmp     .true
.cell:
        cmp     eax, wp_fist
        je      .ce1
        cmp     eax, wp_pistol
        jne     .true
.ce1:
        cmp     dword [rdi + player.weaponowned + wp_plasma*4], 0
        je      .true
        mov     dword [rdi + player.pendingweapon], wp_plasma
        jmp     .true
.misl:
        cmp     eax, wp_fist
        jne     .true
        cmp     dword [rdi + player.weaponowned + wp_missile*4], 0
        je      .true
        mov     dword [rdi + player.pendingweapon], wp_missile
.true:
        mov     eax, 1
        ret
.false:
        xor     eax, eax
        ret
.bad:
        mov     edi, p3_err_ammo
        jmp     I_Error

; ---------------------------------------------------------------------
; P_GiveWeapon(rdi=player, esi=weapon, edx=dropped) -> eax boolean   §4.2
; ---------------------------------------------------------------------
P_GiveWeapon:
        push    rbx
        push    r12
        push    r13
        push    r14
        mov     rbx, rdi
        mov     r12d, esi
        mov     r13d, edx
        mov     eax, r12d
        imul    eax, eax, weaponinfo_t_size
        mov     r14d, [weaponinfo + rax + weaponinfo_t.ammo]
        cmp     dword [netgame], 0
        je      .normal
        cmp     dword [deathmatch], 2
        je      .normal
        test    r13d, r13d
        jnz     .normal
        ; placed weapon in a network game: it stays
        cmp     dword [rbx + player.weaponowned + r12*4], 0
        jne     .false
        add     dword [rbx + player.bonuscount], p3_BONUSADD
        mov     dword [rbx + player.weaponowned + r12*4], 1
        mov     edx, 2
        cmp     dword [deathmatch], 0
        je      .coop
        mov     edx, 5
.coop:
        mov     rdi, rbx
        mov     esi, r14d
        call    P_GiveAmmo
        mov     [rbx + player.pendingweapon], r12d
        mov     rdi, rbx
        call    p3_IsConsole
        jne     .false
        xor     edi, edi
        mov     esi, p3_sfx_wpnup
        call    S_StartSound
.false:
        xor     eax, eax
        jmp     .ret
.normal:
        xor     eax, eax                ; gaveammo
        cmp     r14d, am_noammo
        je      .noammo
        mov     edx, 2
        test    r13d, r13d
        jz      .two
        mov     edx, 1
.two:
        mov     rdi, rbx
        mov     esi, r14d
        call    P_GiveAmmo
.noammo:
        cmp     dword [rbx + player.weaponowned + r12*4], 0
        jne     .ret                    ; gaveweapon false: result = gaveammo
        mov     dword [rbx + player.weaponowned + r12*4], 1
        mov     [rbx + player.pendingweapon], r12d
        mov     eax, 1
.ret:
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; P_GiveBody(rdi=player, esi=num) -> eax boolean   §4.3
; ---------------------------------------------------------------------
P_GiveBody:
        mov     eax, [rdi + player.health]
        cmp     eax, p3_MAXHEALTH
        jge     .false
        add     eax, esi
        cmp     eax, p3_MAXHEALTH
        jle     .st
        mov     eax, p3_MAXHEALTH
.st:
        mov     [rdi + player.health], eax
        mov     ecx, [rdi + player.mo]
        mov     [rcx + mobj.health], eax
        mov     eax, 1
        ret
.false:
        xor     eax, eax
        ret

; ---------------------------------------------------------------------
; P_GiveArmor(rdi=player, esi=armortype) -> eax boolean
; ---------------------------------------------------------------------
P_GiveArmor:
        imul    eax, esi, 100
        cmp     [rdi + player.armorpoints], eax
        jge     .false
        mov     [rdi + player.armortype], esi
        mov     [rdi + player.armorpoints], eax
        mov     eax, 1
        ret
.false:
        xor     eax, eax
        ret

; ---------------------------------------------------------------------
; P_GiveCard(rdi=player, esi=card)
; ---------------------------------------------------------------------
P_GiveCard:
        mov     ecx, esi
        cmp     dword [rdi + player.cards + rcx*4], 0
        jne     .ret
        mov     dword [rdi + player.bonuscount], p3_BONUSADD
        mov     dword [rdi + player.cards + rcx*4], 1
.ret:
        ret

; ---------------------------------------------------------------------
; P_GivePower(rdi=player, esi=power) -> eax boolean
; ---------------------------------------------------------------------
P_GivePower:
        mov     ecx, esi
        cmp     ecx, pw_invulnerability
        jne     .n1
        mov     dword [rdi + player.powers + rcx*4], INVULNTICS
        jmp     .true
.n1:
        cmp     ecx, pw_invisibility
        jne     .n2
        mov     dword [rdi + player.powers + rcx*4], INVISTICS
        mov     eax, [rdi + player.mo]
        or      dword [rax + mobj.flags], MF_SHADOW
        jmp     .true
.n2:
        cmp     ecx, pw_infrared
        jne     .n3
        mov     dword [rdi + player.powers + rcx*4], INFRATICS
        jmp     .true
.n3:
        cmp     ecx, pw_ironfeet
        jne     .n4
        mov     dword [rdi + player.powers + rcx*4], IRONTICS
        jmp     .true
.n4:
        cmp     ecx, pw_strength
        jne     .n5
        push    rdi
        mov     esi, 100
        call    P_GiveBody
        pop     rdi
        mov     dword [rdi + player.powers + pw_strength*4], 1
        jmp     .true
.n5:
        cmp     dword [rdi + player.powers + rcx*4], 0
        jne     .false
        mov     dword [rdi + player.powers + rcx*4], 1
.true:
        mov     eax, 1
        ret
.false:
        xor     eax, eax
        ret

; ---------------------------------------------------------------------
; P_TouchSpecialThing(rdi=special, rsi=toucher)   §5
; rbx special, r12 toucher, r13 player, r14d sound, r15 text slot
; ---------------------------------------------------------------------
%macro P3_MSG 1
        mov     eax, [%1]
        mov     [r13 + player.message], eax
%endmacro

P_TouchSpecialThing:
        push    rbx
        push    r12
        push    r13
        push    r14
        push    r15
        mov     rbx, rdi
        mov     r12, rsi
        mov     eax, [rbx + mobj.z]
        sub     eax, [r12 + mobj.z]
        cmp     eax, [r12 + mobj.height]
        jg      .ret
        cmp     eax, -8*FRACUNIT
        jl      .ret
        mov     r14d, p3_sfx_itemup
        mov     r13d, [r12 + mobj.player]
        cmp     dword [r12 + mobj.health], 0
        jle     .ret
        mov     eax, [rbx + mobj.sprite]
        sub     eax, 55                         ; SPR_ARM1
        cmp     eax, 93-55                      ; .. SPR_SGN2
        ja      .unknown
        mov     eax, [p3_touchtab + rax*4]
        jmp     rax

.unknown:
        mov     edi, p3_err_thing
        call    I_Error

; ---- armor ----
.arm1:
        mov     esi, 1
        mov     r15d, txt_pickup_green_armor
        jmp     .armor
.arm2:
        mov     esi, 2
        mov     r15d, txt_pickup_blue_armor
.armor:
        mov     rdi, r13
        call    P_GiveArmor
        test    eax, eax
        jz      .ret
        jmp     .msg

; ---- bonuses ----
.bon1:
        mov     eax, [r13 + player.health]
        inc     eax
        cmp     eax, 200
        jle     .b1
        mov     eax, 200
.b1:
        mov     [r13 + player.health], eax
        mov     ecx, [r13 + player.mo]
        mov     [rcx + mobj.health], eax
        mov     r15d, txt_pickup_health_bonus
        jmp     .msg
.bon2:
        mov     eax, [r13 + player.armorpoints]
        inc     eax
        cmp     eax, 200
        jle     .b2
        mov     eax, 200
.b2:
        mov     [r13 + player.armorpoints], eax
        cmp     dword [r13 + player.armortype], 0
        jne     .b3
        mov     dword [r13 + player.armortype], 1
.b3:
        mov     r15d, txt_pickup_armor_bonus
        jmp     .msg
.soul:
        mov     eax, [r13 + player.health]
        add     eax, 100
        cmp     eax, 200
        jle     .s1
        mov     eax, 200
.s1:
        mov     [r13 + player.health], eax
        mov     ecx, [r13 + player.mo]
        mov     [rcx + mobj.health], eax
        mov     r15d, txt_pickup_soulsphere
        mov     r14d, p3_sfx_getpow
        jmp     .msg
.mega:
        cmp     dword [gamemode], commercial
        jne     .ret
        mov     dword [r13 + player.health], 200
        mov     ecx, [r13 + player.mo]
        mov     dword [rcx + mobj.health], 200
        mov     rdi, r13
        mov     esi, 2
        call    P_GiveArmor
        mov     r15d, txt_pickup_megasphere
        mov     r14d, p3_sfx_getpow
        jmp     .msg

; ---- keys ----
.bkey:
        mov     esi, it_bluecard
        mov     r15d, txt_pickup_blue_keycard
        jmp     .key
.ykey:
        mov     esi, it_yellowcard
        mov     r15d, txt_pickup_yellow_keycard
        jmp     .key
.rkey:
        mov     esi, it_redcard
        mov     r15d, txt_pickup_red_keycard
        jmp     .key
.bsku:
        mov     esi, it_blueskull
        mov     r15d, txt_pickup_blue_skull_key
        jmp     .key
.ysku:
        mov     esi, it_yellowskull
        mov     r15d, txt_pickup_yellow_skull_key
        jmp     .key
.rsku:
        mov     esi, it_redskull
        mov     r15d, txt_pickup_red_skull_key
.key:
        mov     ecx, esi
        cmp     dword [r13 + player.cards + rcx*4], 0
        jne     .k1
        P3_MSG  r15
.k1:
        mov     rdi, r13
        call    P_GiveCard
        cmp     dword [netgame], 0
        jne     .ret
        jmp     .finish

; ---- medical ----
.stim:
        mov     rdi, r13
        mov     esi, 10
        call    P_GiveBody
        test    eax, eax
        jz      .ret
        mov     r15d, txt_pickup_stimpack
        jmp     .msg
.medi:
        mov     rdi, r13
        mov     esi, 25
        call    P_GiveBody
        test    eax, eax
        jz      .ret
        mov     r15d, txt_pickup_medikit
        cmp     dword [r13 + player.health], 25
        jge     .msg
        mov     r15d, txt_pickup_medikit_when_badly_hurt
        jmp     .msg

; ---- powers ----
.pinv:
        mov     esi, pw_invulnerability
        mov     r15d, txt_pickup_invulnerability
        jmp     .power
.pstr:
        mov     rdi, r13
        mov     esi, pw_strength
        call    P_GivePower
        test    eax, eax
        jz      .ret
        P3_MSG  txt_pickup_berserk_pack
        cmp     dword [r13 + player.readyweapon], wp_fist
        je      .ps1
        mov     dword [r13 + player.pendingweapon], wp_fist
.ps1:
        mov     r14d, p3_sfx_getpow
        jmp     .finish
.pins:
        mov     esi, pw_invisibility
        mov     r15d, txt_pickup_partial_invisibility
        jmp     .power
.suit:
        mov     esi, pw_ironfeet
        mov     r15d, txt_pickup_radiation_suit
        jmp     .power
.pmap:
        mov     esi, pw_allmap
        mov     r15d, txt_pickup_computer_map
        jmp     .power
.pvis:
        mov     esi, pw_infrared
        mov     r15d, txt_pickup_light_visor
.power:
        mov     rdi, r13
        call    P_GivePower
        test    eax, eax
        jz      .ret
        mov     r14d, p3_sfx_getpow
        jmp     .msg

; ---- ammo ----
.clip:
        mov     edx, [rbx + mobj.flags]
        shr     edx, 17                         ; MF_DROPPED
        and     edx, 1
        xor     edx, 1                          ; dropped: half a load (0)
        mov     esi, am_clip
        mov     r15d, txt_pickup_clip
        jmp     .ammo
.ammobox:
        mov     esi, am_clip
        mov     edx, 5
        mov     r15d, txt_pickup_box_of_bullets
        jmp     .ammo
.rock:
        mov     esi, am_misl
        mov     edx, 1
        mov     r15d, txt_pickup_rocket
        jmp     .ammo
.brok:
        mov     esi, am_misl
        mov     edx, 5
        mov     r15d, txt_pickup_box_of_rockets
        jmp     .ammo
.cell:
        mov     esi, am_cell
        mov     edx, 1
        mov     r15d, txt_pickup_energy_cell
        jmp     .ammo
.celp:
        mov     esi, am_cell
        mov     edx, 5
        mov     r15d, txt_pickup_cell_pack
        jmp     .ammo
.shel:
        mov     esi, am_shell
        mov     edx, 1
        mov     r15d, txt_pickup_shells
        jmp     .ammo
.sbox:
        mov     esi, am_shell
        mov     edx, 5
        mov     r15d, txt_pickup_box_of_shells
.ammo:
        mov     rdi, r13
        call    P_GiveAmmo
        test    eax, eax
        jz      .ret
        jmp     .msg
.bpak:
        cmp     dword [r13 + player.backpack], 0
        jne     .bp1
        shl     dword [r13 + player.maxammo + 0*4], 1
        shl     dword [r13 + player.maxammo + 1*4], 1
        shl     dword [r13 + player.maxammo + 2*4], 1
        shl     dword [r13 + player.maxammo + 3*4], 1
        mov     dword [r13 + player.backpack], 1
.bp1:
        xor     r15d, r15d
.bp2:
        mov     rdi, r13
        mov     esi, r15d
        mov     edx, 1
        call    P_GiveAmmo
        inc     r15d
        cmp     r15d, NUMAMMO
        jl      .bp2
        mov     r15d, txt_pickup_backpack
        jmp     .msg

; ---- weapons ----
.bfug:
        mov     esi, wp_bfg
        xor     edx, edx
        mov     r15d, txt_pickup_bfg
        jmp     .weapon
.mgun:
        mov     esi, wp_chaingun
        mov     r15d, txt_pickup_chaingun
        jmp     .weapdrop
.csaw:
        mov     esi, wp_chainsaw
        xor     edx, edx
        mov     r15d, txt_pickup_chainsaw
        jmp     .weapon
.laun:
        mov     esi, wp_missile
        xor     edx, edx
        mov     r15d, txt_pickup_rocket_launcher
        jmp     .weapon
.plas:
        mov     esi, wp_plasma
        xor     edx, edx
        mov     r15d, txt_pickup_plasma_rifle
        jmp     .weapon
.shot:
        mov     esi, wp_shotgun
        mov     r15d, txt_pickup_shotgun
        jmp     .weapdrop
.sgn2:
        mov     esi, wp_supershotgun
        mov     r15d, txt_pickup_super_shotgun
.weapdrop:
        mov     edx, [rbx + mobj.flags]
        shr     edx, 17                         ; MF_DROPPED
        and     edx, 1
.weapon:
        mov     rdi, r13
        call    P_GiveWeapon
        test    eax, eax
        jz      .ret
        mov     r14d, p3_sfx_wpnup
        ; fall through
.msg:
        P3_MSG  r15
.finish:
        test    dword [rbx + mobj.flags], MF_COUNTITEM
        jz      .f1
        inc     dword [r13 + player.itemcount]
.f1:
        mov     rdi, rbx
        call    P_RemoveMobj
        add     dword [r13 + player.bonuscount], p3_BONUSADD
        mov     rdi, r13
        call    p3_IsConsole
        jne     .ret
        cmp     r14d, p3_sfx_getpow
        jne     .f2
        cmp     dword [gameversion], exe_doom_1_2
        jne     .f2
        mov     r14d, p3_sfx_itemup             ; chapter 16: 1.2 plays itemup
.f2:
        xor     edi, edi
        mov     esi, r14d
        call    S_StartSound
.ret:
        pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

section .data
align 4
p3_touchtab:
        dd P_TouchSpecialThing.arm1             ; 55 ARM1
        dd P_TouchSpecialThing.arm2             ; 56 ARM2
        dd P_TouchSpecialThing.unknown          ; 57 BAR1
        dd P_TouchSpecialThing.unknown          ; 58 BEXP
        dd P_TouchSpecialThing.unknown          ; 59 FCAN
        dd P_TouchSpecialThing.bon1             ; 60 BON1
        dd P_TouchSpecialThing.bon2             ; 61 BON2
        dd P_TouchSpecialThing.bkey             ; 62 BKEY
        dd P_TouchSpecialThing.rkey             ; 63 RKEY
        dd P_TouchSpecialThing.ykey             ; 64 YKEY
        dd P_TouchSpecialThing.bsku             ; 65 BSKU
        dd P_TouchSpecialThing.rsku             ; 66 RSKU
        dd P_TouchSpecialThing.ysku             ; 67 YSKU
        dd P_TouchSpecialThing.stim             ; 68 STIM
        dd P_TouchSpecialThing.medi             ; 69 MEDI
        dd P_TouchSpecialThing.soul             ; 70 SOUL
        dd P_TouchSpecialThing.pinv             ; 71 PINV
        dd P_TouchSpecialThing.pstr             ; 72 PSTR
        dd P_TouchSpecialThing.pins             ; 73 PINS
        dd P_TouchSpecialThing.mega             ; 74 MEGA
        dd P_TouchSpecialThing.suit             ; 75 SUIT
        dd P_TouchSpecialThing.pmap             ; 76 PMAP
        dd P_TouchSpecialThing.pvis             ; 77 PVIS
        dd P_TouchSpecialThing.clip             ; 78 CLIP
        dd P_TouchSpecialThing.ammobox          ; 79 AMMO
        dd P_TouchSpecialThing.rock             ; 80 ROCK
        dd P_TouchSpecialThing.brok             ; 81 BROK
        dd P_TouchSpecialThing.cell             ; 82 CELL
        dd P_TouchSpecialThing.celp             ; 83 CELP
        dd P_TouchSpecialThing.shel             ; 84 SHEL
        dd P_TouchSpecialThing.sbox             ; 85 SBOX
        dd P_TouchSpecialThing.bpak             ; 86 BPAK
        dd P_TouchSpecialThing.bfug             ; 87 BFUG
        dd P_TouchSpecialThing.mgun             ; 88 MGUN
        dd P_TouchSpecialThing.csaw             ; 89 CSAW
        dd P_TouchSpecialThing.laun             ; 90 LAUN
        dd P_TouchSpecialThing.plas             ; 91 PLAS
        dd P_TouchSpecialThing.shot             ; 92 SHOT
        dd P_TouchSpecialThing.sgn2             ; 93 SGN2

section .text

; ---------------------------------------------------------------------
; P_KillMobj(rdi=source, rsi=target)   §7
; ---------------------------------------------------------------------
P_KillMobj:
        push    rbx
        push    r12
        push    r13
        mov     r12, rdi
        mov     rbx, rsi
        and     dword [rbx + mobj.flags], ~(MF_SHOOTABLE|MF_FLOAT|MF_SKULLFLY)
        cmp     dword [rbx + mobj.type], p3_MT_SKULL
        je      .f1
        and     dword [rbx + mobj.flags], ~MF_NOGRAVITY
.f1:
        or      dword [rbx + mobj.flags], MF_CORPSE|MF_DROPOFF
        sar     dword [rbx + mobj.height], 2
        ; credit
        test    r12d, r12d
        jz      .nocredit
        mov     r13d, [r12 + mobj.player]
        test    r13d, r13d
        jz      .nocredit
        test    dword [rbx + mobj.flags], MF_COUNTKILL
        jz      .c1
        inc     dword [r13 + player.killcount]
.c1:
        mov     eax, [rbx + mobj.player]
        test    eax, eax
        jz      .victim
        call    p3_PlayerNum
        inc     dword [r13 + player.frags + rax*4]
        jmp     .victim
.nocredit:
        cmp     dword [netgame], 0
        jne     .victim
        test    dword [rbx + mobj.flags], MF_COUNTKILL
        jz      .victim
        inc     dword [players + player.killcount]
.victim:
        mov     r13d, [rbx + mobj.player]
        test    r13d, r13d
        jz      .state
        test    r12d, r12d
        jnz     .v1
        mov     eax, r13d
        call    p3_PlayerNum
        inc     dword [r13 + player.frags + rax*4]
.v1:
        and     dword [rbx + mobj.flags], ~MF_SOLID
        mov     dword [r13 + player.playerstate], PST_DEAD
        mov     rdi, r13
        call    P_DropWeapon
        mov     rdi, r13
        call    p3_IsConsole
        jne     .state
        cmp     dword [automapactive], 0
        je      .state
        call    AM_Stop
.state:
        mov     ecx, [rbx + mobj.info]
        mov     eax, [rcx + mobjinfo_t.spawnhealth]
        neg     eax
        mov     esi, [rcx + mobjinfo_t.deathstate]
        cmp     [rbx + mobj.health], eax
        jge     .set
        mov     eax, [rcx + mobjinfo_t.xdeathstate]
        test    eax, eax
        jz      .set
        mov     esi, eax
.set:
        mov     rdi, rbx
        call    P_SetMobjState
        call    P_Random
        and     eax, 3
        sub     [rbx + mobj.tics], eax
        cmp     dword [rbx + mobj.tics], 1
        jge     .drops
        mov     dword [rbx + mobj.tics], 1
.drops:
        cmp     dword [gameversion], exe_chex
        je      .ret
        mov     eax, [rbx + mobj.type]
        mov     ecx, p3_MT_CLIP
        cmp     eax, p3_MT_WOLFSS
        je      .drop
        cmp     eax, p3_MT_POSSESSED
        je      .drop
        mov     ecx, p3_MT_SHOTGUN
        cmp     eax, p3_MT_SHOTGUY
        je      .drop
        mov     ecx, p3_MT_CHAINGUN
        cmp     eax, p3_MT_CHAINGUY
        jne     .ret
.drop:
        mov     edi, [rbx + mobj.x]
        mov     esi, [rbx + mobj.y]
        mov     edx, ONFLOORZ
        call    P_SpawnMobj
        or      dword [rax + mobj.flags], MF_DROPPED
.ret:
        pop     r13
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; P_DamageMobj(rdi=target, rsi=inflictor, rdx=source, ecx=damage)   §6
; rbx target, r12 inflictor, r13 source, r14d damage, r15 player, ebp angle
; ---------------------------------------------------------------------
P_DamageMobj:
        push    rbx
        push    rbp
        push    r12
        push    r13
        push    r14
        push    r15
        sub     rsp, 8
        mov     rbx, rdi
        mov     r12, rsi
        mov     r13, rdx
        mov     r14d, ecx
        call    dbg_damage
        test    dword [rbx + mobj.flags], MF_SHOOTABLE
        jz      .ret
        cmp     dword [rbx + mobj.health], 0
        jle     .ret
        test    dword [rbx + mobj.flags], MF_SKULLFLY
        jz      .d1
        xor     eax, eax
        mov     [rbx + mobj.momx], eax
        mov     [rbx + mobj.momy], eax
        mov     [rbx + mobj.momz], eax
.d1:
        mov     r15d, [rbx + mobj.player]
        test    r15d, r15d
        jz      .d2
        cmp     dword [gameskill], sk_baby
        jne     .d2
        sar     r14d, 1
.d2:
        ; push (§6.1)
        test    r12d, r12d
        jz      .nopush
        test    dword [rbx + mobj.flags], MF_NOCLIP
        jnz     .nopush
        test    r13d, r13d
        jz      .push
        mov     eax, [r13 + mobj.player]
        test    eax, eax
        jz      .push
        cmp     dword [rax + player.readyweapon], wp_chainsaw
        je      .nopush
.push:
        mov     edi, [r12 + mobj.x]
        mov     esi, [r12 + mobj.y]
        mov     edx, [rbx + mobj.x]
        mov     ecx, [rbx + mobj.y]
        call    R_PointToAngle2
        mov     ebp, eax
        imul    eax, r14d, (FRACUNIT>>3)*100
        mov     ecx, [rbx + mobj.info]
        cdq
        idiv    dword [rcx + mobjinfo_t.mass]
        mov     [rsp], eax                      ; thrust
        cmp     r14d, 40
        jge     .nofall
        cmp     r14d, [rbx + mobj.health]
        jle     .nofall
        mov     eax, [rbx + mobj.z]
        sub     eax, [r12 + mobj.z]
        cmp     eax, 64*FRACUNIT
        jle     .nofall
        call    P_Random
        test    eax, 1
        jz      .nofall
        add     ebp, ANG180
        shl     dword [rsp], 2
.nofall:
        shr     ebp, ANGLETOFINESHIFT
        mov     eax, [rsp]
        imul    dword [p3_finecosine + rbp*4]
        shrd    eax, edx, 16
        add     [rbx + mobj.momx], eax
        mov     eax, [rsp]
        imul    dword [finesine + rbp*4]
        shrd    eax, edx, 16
        add     [rbx + mobj.momy], eax
.nopush:
        ; player's part (§6.2)
        test    r15d, r15d
        jz      .body
        mov     eax, [rbx + mobj.subsector]
        mov     eax, [rax + subsector.sector]
        cmp     dword [rax + sector.special], 11
        jne     .p1
        cmp     r14d, [rbx + mobj.health]
        jl      .p1
        mov     r14d, [rbx + mobj.health]
        dec     r14d
.p1:
        cmp     r14d, 1000
        jge     .p2
        test    dword [r15 + player.cheats], CF_GODMODE
        jnz     .ret
        cmp     dword [r15 + player.powers + pw_invulnerability*4], 0
        jne     .ret
.p2:
        mov     ecx, [r15 + player.armortype]
        test    ecx, ecx
        jz      .p3
        mov     eax, r14d
        cdq
        cmp     ecx, 1
        jne     .half
        mov     ecx, 3
        idiv    ecx
        jmp     .saved
.half:
        mov     ecx, 2
        idiv    ecx
.saved:
        cmp     [r15 + player.armorpoints], eax
        jg      .p25
        mov     eax, [r15 + player.armorpoints]
        mov     dword [r15 + player.armortype], 0
.p25:
        sub     [r15 + player.armorpoints], eax
        sub     r14d, eax
.p3:
        sub     [r15 + player.health], r14d
        cmp     dword [r15 + player.health], 0
        jge     .p4
        mov     dword [r15 + player.health], 0
.p4:
        mov     [r15 + player.attacker], r13d
        mov     eax, [r15 + player.damagecount]
        add     eax, r14d
        cmp     eax, 100
        jle     .p5
        mov     eax, 100
.p5:
        mov     [r15 + player.damagecount], eax
.body:
        sub     [rbx + mobj.health], r14d
        cmp     dword [rbx + mobj.health], 0
        jg      .alive
        mov     rdi, r13
        mov     rsi, rbx
        call    P_KillMobj
        jmp     .ret
.alive:
        call    P_Random
        mov     ecx, [rbx + mobj.info]
        cmp     eax, [rcx + mobjinfo_t.painchance]
        jge     .nopain
        test    dword [rbx + mobj.flags], MF_SKULLFLY
        jnz     .nopain
        or      dword [rbx + mobj.flags], MF_JUSTHIT
        mov     rdi, rbx
        mov     esi, [rcx + mobjinfo_t.painstate]
        call    P_SetMobjState
.nopain:
        mov     dword [rbx + mobj.reactiontime], 0
        ; revenge
        cmp     dword [rbx + mobj.threshold], 0
        je      .r1
        cmp     dword [rbx + mobj.type], p3_MT_VILE
        jne     .ret
.r1:
        test    r13d, r13d
        jz      .ret
        cmp     r13d, ebx
        jne     .r2
        cmp     dword [gameversion], exe_doom_1_2       ; 16.5.6
        jne     .ret
.r2:
        cmp     dword [r13 + mobj.type], p3_MT_VILE
        je      .ret
        mov     [rbx + mobj.target], r13d
        mov     dword [rbx + mobj.threshold], 100
        mov     ecx, [rbx + mobj.info]
        mov     eax, [rcx + mobjinfo_t.spawnstate]
        shl     eax, 5
        add     eax, states
        cmp     [rbx + mobj.state], eax
        jne     .ret
        mov     esi, [rcx + mobjinfo_t.seestate]
        test    esi, esi
        jz      .ret
        mov     rdi, rbx
        call    P_SetMobjState
.ret:
        add     rsp, 8
        pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbp
        pop     rbx
        ret
