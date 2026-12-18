; ===========================================================================
; p_inter.asm - getting things, damage and death (spec chapter 07 §4-§7)
; Port of linuxdoom 1.10 p_inter.c.
; ===========================================================================

%define BONUSADD   6
%define MAXHEALTH  100
%define BASETHRESHOLD 100

section .data
align 4
GLOBAL_DATA maxammo
    dd 200, 50, 300, 50
GLOBAL_DATA clipammo
    dd 10, 4, 20, 1
cb_str_badammo: db "P_GiveAmmo: bad type %i", 0
cb_str_unknown: db "P_SpecialThing: Unknown gettable thing", 0

section .text

; P_GiveAmmo(player, ammo, num) - spec 07 §4.1
FUNC P_GiveAmmo
    PROLOGUE
    mov ebx, [ebp+8]
    mov esi, [ebp+12]
    cmp esi, am_noammo
    je .false
    cmp esi, NUMAMMO
    jbe .ok
    ccall I_Error, cb_str_badammo, esi
.ok:
    mov eax, [ebx+player_t.ammo+esi*4]
    cmp eax, [ebx+player_t.maxammo+esi*4]
    je .false
    mov eax, [ebp+16]
    test eax, eax
    jz .half
    imul eax, [clipammo+esi*4]
    jmp .sk
.half:
    mov eax, [clipammo+esi*4]
    cdq
    sub eax, edx
    sar eax, 1
.sk:
    cmp dword [gameskill], sk_baby
    je .dbl
    cmp dword [gameskill], sk_nightmare
    jne .add
.dbl:
    shl eax, 1
.add:
    mov edi, [ebx+player_t.ammo+esi*4]     ; oldammo
    add eax, edi
    cmp eax, [ebx+player_t.maxammo+esi*4]
    jle .st
    mov eax, [ebx+player_t.maxammo+esi*4]
.st:
    mov [ebx+player_t.ammo+esi*4], eax
    test edi, edi
    jnz .true
    mov eax, [ebx+player_t.readyweapon]
    cmp esi, am_clip
    jne .sh
    cmp eax, wp_fist
    jne .true
    mov ecx, wp_pistol
    cmp dword [ebx+player_t.weaponowned+wp_chaingun*4], 0
    je .setp
    mov ecx, wp_chaingun
    jmp .setp
.sh:
    cmp esi, am_shell
    jne .ce
    cmp eax, wp_fist
    je .sh2
    cmp eax, wp_pistol
    jne .true
.sh2:
    cmp dword [ebx+player_t.weaponowned+wp_shotgun*4], 0
    je .true
    mov ecx, wp_shotgun
    jmp .setp
.ce:
    cmp esi, am_cell
    jne .mi
    cmp eax, wp_fist
    je .ce2
    cmp eax, wp_pistol
    jne .true
.ce2:
    cmp dword [ebx+player_t.weaponowned+wp_plasma*4], 0
    je .true
    mov ecx, wp_plasma
    jmp .setp
.mi:
    cmp esi, am_misl
    jne .true
    cmp eax, wp_fist
    jne .true
    cmp dword [ebx+player_t.weaponowned+wp_missile*4], 0
    je .true
    mov ecx, wp_missile
.setp:
    mov [ebx+player_t.pendingweapon], ecx
.true:
    mov eax, 1
    jmp .ret
.false:
    xor eax, eax
.ret:
    EPILOGUE

; P_GiveWeapon(player, weapon, dropped) - spec 07 §4.2
FUNC P_GiveWeapon
    PROLOGUE 4
    mov ebx, [ebp+8]
    mov esi, [ebp+12]
    imul edi, esi, weaponinfo_t_size
    mov edi, [weaponinfo+edi+weaponinfo_t.ammo]
    cmp dword [netgame], 0
    je .normal
    cmp dword [deathmatch], 2
    je .normal
    cmp dword [ebp+16], 0
    jne .normal
    ; placed weapon in a network game
    cmp dword [ebx+player_t.weaponowned+esi*4], 0
    jne .false
    add dword [ebx+player_t.bonuscount], BONUSADD
    mov dword [ebx+player_t.weaponowned+esi*4], 1
    mov eax, 2
    cmp dword [deathmatch], 0
    je .co
    mov eax, 5
.co:
    ccall P_GiveAmmo, ebx, edi, eax
    mov [ebx+player_t.pendingweapon], esi
    imul eax, [consoleplayer], player_t_size
    add eax, players
    cmp eax, ebx
    jne .false
    ccall S_StartSound, 0, sfx_wpnup
    jmp .false
.normal:
    mov dword [ebp-4], 0
    cmp edi, am_noammo
    je .nw
    mov eax, 2
    cmp dword [ebp+16], 0
    je .g
    mov eax, 1
.g:
    ccall P_GiveAmmo, ebx, edi, eax
    mov [ebp-4], eax
.nw:
    cmp dword [ebx+player_t.weaponowned+esi*4], 0
    jne .old
    mov dword [ebx+player_t.weaponowned+esi*4], 1
    mov [ebx+player_t.pendingweapon], esi
    mov eax, 1
    jmp .ret
.old:
    mov eax, [ebp-4]
    test eax, eax
    setnz al
    movzx eax, al
    jmp .ret
.false:
    xor eax, eax
.ret:
    EPILOGUE

; P_GiveBody(player, num) - spec 07 §4.3
FUNC P_GiveBody
    mov ecx, [esp+4]
    xor eax, eax
    mov edx, [ecx+player_t.health]
    cmp edx, MAXHEALTH
    jge .r
    add edx, [esp+8]
    cmp edx, MAXHEALTH
    jle .s
    mov edx, MAXHEALTH
.s:
    mov [ecx+player_t.health], edx
    mov ecx, [ecx+player_t.mo]
    mov [ecx+mobj_t.health], edx
    mov eax, 1
.r:
    ret

; P_GiveArmor(player, armortype)
FUNC P_GiveArmor
    mov ecx, [esp+4]
    mov edx, [esp+8]
    imul edx, edx, 100
    xor eax, eax
    cmp [ecx+player_t.armorpoints], edx
    jge .r
    mov eax, [esp+8]
    mov [ecx+player_t.armortype], eax
    mov [ecx+player_t.armorpoints], edx
    mov eax, 1
.r:
    ret

; P_GiveCard(player, card)
FUNC P_GiveCard
    mov ecx, [esp+4]
    mov edx, [esp+8]
    cmp dword [ecx+player_t.cards+edx*4], 0
    jne .r
    mov dword [ecx+player_t.bonuscount], BONUSADD
    mov dword [ecx+player_t.cards+edx*4], 1
.r:
    ret

; P_GivePower(player, power)
FUNC P_GivePower
    mov ecx, [esp+4]
    mov edx, [esp+8]
    mov eax, INVULNTICS
    cmp edx, pw_invulnerability
    je .set
    cmp edx, pw_invisibility
    jne .a
    mov eax, [ecx+player_t.mo]
    or dword [eax+mobj_t.flags], MF_SHADOW
    mov eax, INVISTICS
    jmp .set
.a:
    mov eax, INFRATICS
    cmp edx, pw_infrared
    je .set
    mov eax, IRONTICS
    cmp edx, pw_ironfeet
    je .set
    cmp edx, pw_strength
    jne .b
    push edx
    push ecx
    ccall P_GiveBody, ecx, 100
    pop ecx
    pop edx
    mov eax, 1
    jmp .set
.b:
    xor eax, eax
    cmp dword [ecx+player_t.powers+edx*4], 0
    jne .r
    mov eax, 1
.set:
    mov [ecx+player_t.powers+edx*4], eax
    mov eax, 1
.r:
    ret

; ---------------------------------------------------------------------------
; P_TouchSpecialThing(special, toucher) - spec 07 §5
; esi special, edi player, ebx sound
FUNC P_TouchSpecialThing
    PROLOGUE
    mov esi, [ebp+8]
    mov ecx, [ebp+12]
    mov eax, [esi+mobj_t.z]
    sub eax, [ecx+mobj_t.z]
    cmp eax, [ecx+mobj_t.height]
    jg .ret
    cmp eax, -8*FRACUNIT
    jl .ret
    mov ebx, sfx_itemup
    mov edi, [ecx+mobj_t.player]
    cmp dword [ecx+mobj_t.health], 0
    jle .ret
    mov eax, [esi+mobj_t.sprite]
    sub eax, SPR_ARM1
    cmp eax, SPR_SGN2-SPR_ARM1
    ja .unknown
    jmp [.table+eax*4]
.unknown:
    ccall I_Error, cb_str_unknown
    jmp .ret

[section .data]
align 4
.table:
    dd .arm1, .arm2, .unknown, .unknown, .unknown, .bon1, .bon2, .bkey, .rkey, .ykey
    dd .bsku, .rsku, .ysku, .stim, .medi, .soul, .pinv, .pstr, .pins, .mega
    dd .suit, .pmap, .pvis, .clip, .ammo, .rock, .brok, .cell, .celp, .shel
    dd .sbox, .bpak, .bfug, .mgun, .csaw, .laun, .plas, .shot, .sgn2
__SECT__

.arm1:
    ccall P_GiveArmor, edi, 1
    test eax, eax
    jz .ret
    mov dword [edi+player_t.message], txt_PICKUP_GREEN_ARMOR
    jmp .got
.arm2:
    ccall P_GiveArmor, edi, 2
    test eax, eax
    jz .ret
    mov dword [edi+player_t.message], txt_PICKUP_BLUE_ARMOR
    jmp .got
.bon1:
    mov eax, [edi+player_t.health]
    inc eax
    cmp eax, 200
    jle .b1
    mov eax, 200
.b1:
    mov [edi+player_t.health], eax
    mov ecx, [edi+player_t.mo]
    mov [ecx+mobj_t.health], eax
    mov dword [edi+player_t.message], txt_PICKUP_HEALTH_BONUS
    jmp .got
.bon2:
    mov eax, [edi+player_t.armorpoints]
    inc eax
    cmp eax, 200
    jle .b2
    mov eax, 200
.b2:
    mov [edi+player_t.armorpoints], eax
    cmp dword [edi+player_t.armortype], 0
    jne .b3
    mov dword [edi+player_t.armortype], 1
.b3:
    mov dword [edi+player_t.message], txt_PICKUP_ARMOR_BONUS
    jmp .got
.soul:
    mov eax, [edi+player_t.health]
    add eax, 100
    cmp eax, 200
    jle .s1
    mov eax, 200
.s1:
    mov [edi+player_t.health], eax
    mov ecx, [edi+player_t.mo]
    mov [ecx+mobj_t.health], eax
    mov dword [edi+player_t.message], txt_PICKUP_SOULSPHERE
    mov ebx, sfx_getpow
    jmp .got
.mega:
    cmp dword [gamemode], commercial
    jne .ret
    mov dword [edi+player_t.health], 200
    mov ecx, [edi+player_t.mo]
    mov dword [ecx+mobj_t.health], 200
    ccall P_GiveArmor, edi, 2
    mov dword [edi+player_t.message], txt_PICKUP_MEGASPHERE
    mov ebx, sfx_getpow
    jmp .got
.bkey:
    mov ecx, it_bluecard
    mov edx, txt_PICKUP_BLUE_KEYCARD
    jmp .key
.ykey:
    mov ecx, it_yellowcard
    mov edx, txt_PICKUP_YELLOW_KEYCARD
    jmp .key
.rkey:
    mov ecx, it_redcard
    mov edx, txt_PICKUP_RED_KEYCARD
    jmp .key
.bsku:
    mov ecx, it_blueskull
    mov edx, txt_PICKUP_BLUE_SKULL_KEY
    jmp .key
.ysku:
    mov ecx, it_yellowskull
    mov edx, txt_PICKUP_YELLOW_SKULL_KEY
    jmp .key
.rsku:
    mov ecx, it_redskull
    mov edx, txt_PICKUP_RED_SKULL_KEY
.key:
    cmp dword [edi+player_t.cards+ecx*4], 0
    jne .k1
    mov [edi+player_t.message], edx
.k1:
    ccall P_GiveCard, edi, ecx
    cmp dword [netgame], 0
    jne .ret
    jmp .got
.stim:
    ccall P_GiveBody, edi, 10
    test eax, eax
    jz .ret
    mov dword [edi+player_t.message], txt_PICKUP_STIMPACK
    jmp .got
.medi:
    ccall P_GiveBody, edi, 25
    test eax, eax
    jz .ret
    mov eax, txt_PICKUP_MEDIKIT
    cmp dword [edi+player_t.health], 25
    jge .m1
    mov eax, txt_PICKUP_MEDIKIT_WHEN_BADLY_HURT
.m1:
    mov [edi+player_t.message], eax
    jmp .got
.pinv:
    mov ecx, pw_invulnerability
    mov edx, txt_PICKUP_INVULNERABILITY
    jmp .power
.pstr:
    ccall P_GivePower, edi, pw_strength
    test eax, eax
    jz .ret
    mov dword [edi+player_t.message], txt_PICKUP_BERSERK_PACK
    cmp dword [edi+player_t.readyweapon], wp_fist
    je .p1
    mov dword [edi+player_t.pendingweapon], wp_fist
.p1:
    mov ebx, sfx_getpow
    jmp .got
.pins:
    mov ecx, pw_invisibility
    mov edx, txt_PICKUP_PARTIAL_INVISIBILITY
    jmp .power
.suit:
    mov ecx, pw_ironfeet
    mov edx, txt_PICKUP_RADIATION_SUIT
    jmp .power
.pmap:
    mov ecx, pw_allmap
    mov edx, txt_PICKUP_COMPUTER_MAP
    jmp .power
.pvis:
    mov ecx, pw_infrared
    mov edx, txt_PICKUP_LIGHT_VISOR
.power:
    push edx
    ccall P_GivePower, edi, ecx
    pop edx
    test eax, eax
    jz .ret
    mov [edi+player_t.message], edx
    mov ebx, sfx_getpow
    jmp .got
.clip:
    xor eax, eax
    test dword [esi+mobj_t.flags], MF_DROPPED
    jnz .c1
    mov eax, 1
.c1:
    mov ecx, am_clip
    mov edx, txt_PICKUP_CLIP
    jmp .ammo_g
.ammo:
    mov eax, 5
    mov ecx, am_clip
    mov edx, txt_PICKUP_BOX_OF_BULLETS
    jmp .ammo_g
.rock:
    mov eax, 1
    mov ecx, am_misl
    mov edx, txt_PICKUP_ROCKET
    jmp .ammo_g
.brok:
    mov eax, 5
    mov ecx, am_misl
    mov edx, txt_PICKUP_BOX_OF_ROCKETS
    jmp .ammo_g
.cell:
    mov eax, 1
    mov ecx, am_cell
    mov edx, txt_PICKUP_ENERGY_CELL
    jmp .ammo_g
.celp:
    mov eax, 5
    mov ecx, am_cell
    mov edx, txt_PICKUP_CELL_PACK
    jmp .ammo_g
.shel:
    mov eax, 1
    mov ecx, am_shell
    mov edx, txt_PICKUP_SHELLS
    jmp .ammo_g
.sbox:
    mov eax, 5
    mov ecx, am_shell
    mov edx, txt_PICKUP_BOX_OF_SHELLS
.ammo_g:
    push edx
    ccall P_GiveAmmo, edi, ecx, eax
    pop edx
    test eax, eax
    jz .ret
    mov [edi+player_t.message], edx
    jmp .got
.bpak:
    cmp dword [edi+player_t.backpack], 0
    jne .bp1
    shl dword [edi+player_t.maxammo+0], 1
    shl dword [edi+player_t.maxammo+4], 1
    shl dword [edi+player_t.maxammo+8], 1
    shl dword [edi+player_t.maxammo+12], 1
    mov dword [edi+player_t.backpack], 1
.bp1:
    ccall P_GiveAmmo, edi, 0, 1
    ccall P_GiveAmmo, edi, 1, 1
    ccall P_GiveAmmo, edi, 2, 1
    ccall P_GiveAmmo, edi, 3, 1
    mov dword [edi+player_t.message], txt_PICKUP_BACKPACK
    jmp .got
.bfug:
    mov ecx, wp_bfg
    mov edx, txt_PICKUP_BFG
    xor eax, eax
    jmp .weap
.mgun:
    mov ecx, wp_chaingun
    mov edx, txt_PICKUP_CHAINGUN
    jmp .weapd
.csaw:
    mov ecx, wp_chainsaw
    mov edx, txt_PICKUP_CHAINSAW
    xor eax, eax
    jmp .weap
.laun:
    mov ecx, wp_missile
    mov edx, txt_PICKUP_ROCKET_LAUNCHER
    xor eax, eax
    jmp .weap
.plas:
    mov ecx, wp_plasma
    mov edx, txt_PICKUP_PLASMA_RIFLE
    xor eax, eax
    jmp .weap
.shot:
    mov ecx, wp_shotgun
    mov edx, txt_PICKUP_SHOTGUN
    jmp .weapd
.sgn2:
    mov ecx, wp_supershotgun
    mov edx, txt_PICKUP_SUPER_SHOTGUN
.weapd:
    mov eax, [esi+mobj_t.flags]
    and eax, MF_DROPPED
.weap:
    push edx
    ccall P_GiveWeapon, edi, ecx, eax
    pop edx
    test eax, eax
    jz .ret
    mov [edi+player_t.message], edx
    mov ebx, sfx_wpnup
.got:
    test dword [esi+mobj_t.flags], MF_COUNTITEM
    jz .g1
    inc dword [edi+player_t.itemcount]
.g1:
    ccall P_RemoveMobj, esi
    add dword [edi+player_t.bonuscount], BONUSADD
    imul eax, [consoleplayer], player_t_size
    add eax, players
    cmp eax, edi
    jne .ret
    cmp ebx, sfx_getpow                 ; 16.6: version 1.2 plays itemup
    jne .g2
    cmp dword [gameversion], exe_doom_1_2
    jne .g2
    mov ebx, sfx_itemup
.g2:
    ccall S_StartSound, 0, ebx
.ret:
    EPILOGUE

; ---------------------------------------------------------------------------
; P_KillMobj(source, target) - spec 07 §7
FUNC P_KillMobj
    PROLOGUE
    mov ebx, [ebp+8]
    mov esi, [ebp+12]
    and dword [esi+mobj_t.flags], ~(MF_SHOOTABLE|MF_FLOAT|MF_SKULLFLY)
    cmp dword [esi+mobj_t.type], MT_LOST_SOUL
    je .a
    and dword [esi+mobj_t.flags], ~MF_NOGRAVITY
.a:
    or dword [esi+mobj_t.flags], MF_CORPSE|MF_DROPOFF
    sar dword [esi+mobj_t.height], 2
    test ebx, ebx
    jz .nos
    mov edi, [ebx+mobj_t.player]
    test edi, edi
    jz .nos
    test dword [esi+mobj_t.flags], MF_COUNTKILL
    jz .b
    inc dword [edi+player_t.killcount]
.b:
    mov eax, [esi+mobj_t.player]
    test eax, eax
    jz .pl
    sub eax, players
    xor edx, edx
    mov ecx, player_t_size
    div ecx
    inc dword [edi+player_t.frags+eax*4]
    jmp .pl
.nos:
    cmp dword [netgame], 0
    jne .pl
    test dword [esi+mobj_t.flags], MF_COUNTKILL
    jz .pl
    inc dword [players+player_t.killcount]
.pl:
    mov edi, [esi+mobj_t.player]
    test edi, edi
    jz .state
    test ebx, ebx
    jnz .c
    mov eax, edi
    sub eax, players
    xor edx, edx
    mov ecx, player_t_size
    div ecx
    inc dword [edi+player_t.frags+eax*4]
.c:
    and dword [esi+mobj_t.flags], ~MF_SOLID
    mov dword [edi+player_t.playerstate], PST_DEAD
    ccall P_DropWeapon, edi
    imul eax, [consoleplayer], player_t_size
    add eax, players
    cmp eax, edi
    jne .state
    cmp dword [automapactive], 0
    je .state
    call AM_Stop
.state:
    mov ecx, [esi+mobj_t.info]
    mov eax, [ecx+mobjinfo_t.spawnhealth]
    neg eax
    cmp [esi+mobj_t.health], eax
    jge .death
    mov eax, [ecx+mobjinfo_t.xdeathstate]
    test eax, eax
    jnz .set
.death:
    mov eax, [ecx+mobjinfo_t.deathstate]
.set:
    ccall P_SetMobjState, esi, eax
    call P_Random
    and eax, 3
    sub [esi+mobj_t.tics], eax
    cmp dword [esi+mobj_t.tics], 1
    jge .d
    mov dword [esi+mobj_t.tics], 1
.d:
    cmp dword [gameversion], exe_chex           ; 16.5.7
    je .ret
    mov eax, [esi+mobj_t.type]
    mov ecx, MT_CLIP
    cmp eax, MT_ZOMBIEMAN
    je .drop
    cmp eax, MT_SS_SOLDIER
    je .drop
    mov ecx, MT_SHOTGUN_PICKUP
    cmp eax, MT_SHOTGUN_GUY
    je .drop
    mov ecx, MT_CHAINGUN_PICKUP
    cmp eax, MT_CHAINGUNNER
    jne .ret
.drop:
    ccall P_SpawnMobj, dword [esi+mobj_t.x], dword [esi+mobj_t.y], ONFLOORZ, ecx
    test eax, eax
    jz .ret
    or dword [eax+mobj_t.flags], MF_DROPPED
.ret:
    EPILOGUE

; P_DamageMobj(target, inflictor, source, damage) - spec 07 §6
; esi target, edi player, ebx damage; locals: ang -4, thrust -8
FUNC P_DamageMobj
    PROLOGUE 8
    mov esi, [ebp+8]
    mov ebx, [ebp+20]
    test dword [esi+mobj_t.flags], MF_SHOOTABLE
    jz .ret
    cmp dword [esi+mobj_t.health], 0
    jle .ret
    test dword [esi+mobj_t.flags], MF_SKULLFLY
    jz .a
    xor eax, eax
    mov [esi+mobj_t.momx], eax
    mov [esi+mobj_t.momy], eax
    mov [esi+mobj_t.momz], eax
.a:
    mov edi, [esi+mobj_t.player]
    test edi, edi
    jz .b
    cmp dword [gameskill], sk_baby
    jne .b
    sar ebx, 1
.b:
    ; 6.1 push
    mov ecx, [ebp+12]
    test ecx, ecx
    jz .c
    test dword [esi+mobj_t.flags], MF_NOCLIP
    jnz .c
    mov edx, [ebp+16]
    test edx, edx
    jz .push
    mov edx, [edx+mobj_t.player]
    test edx, edx
    jz .push
    cmp dword [edx+player_t.readyweapon], wp_chainsaw
    je .c
.push:
    ccall R_PointToAngle2, dword [ecx+mobj_t.x], dword [ecx+mobj_t.y], dword [esi+mobj_t.x], dword [esi+mobj_t.y]
    mov [ebp-4], eax
    imul eax, ebx, (FRACUNIT>>3)*100
    mov ecx, [esi+mobj_t.info]
    cdq
    idiv dword [ecx+mobjinfo_t.mass]
    mov [ebp-8], eax
    cmp ebx, 40
    jge .t
    cmp ebx, [esi+mobj_t.health]
    jle .t
    mov ecx, [ebp+12]
    mov eax, [esi+mobj_t.z]
    sub eax, [ecx+mobj_t.z]
    cmp eax, 64*FRACUNIT
    jle .t
    call P_Random
    test eax, 1
    jz .t
    add dword [ebp-4], ANG180
    shl dword [ebp-8], 2
.t:
    mov ecx, [ebp-4]
    shr ecx, ANGLETOFINESHIFT
    mov eax, [ebp-8]
    imul dword [finecosine+ecx*4]
    shrd eax, edx, 16
    add [esi+mobj_t.momx], eax
    mov eax, [ebp-8]
    imul dword [finesine+ecx*4]
    shrd eax, edx, 16
    add [esi+mobj_t.momy], eax
.c:
    ; 6.2 player's part
    test edi, edi
    jz .hp
    mov eax, [esi+mobj_t.subsector]
    mov eax, [eax+subsector_t.sector]
    cmp dword [eax+sector_t.special], 11
    jne .g
    cmp ebx, [esi+mobj_t.health]
    jl .g
    mov ebx, [esi+mobj_t.health]
    dec ebx
.g:
    cmp ebx, 1000
    jge .arm
    test dword [edi+player_t.cheats], CF_GODMODE
    jnz .ret
    cmp dword [edi+player_t.powers+pw_invulnerability*4], 0
    jne .ret
.arm:
    mov ecx, [edi+player_t.armortype]
    test ecx, ecx
    jz .h
    mov eax, ebx
    cdq
    cmp ecx, 1
    jne .half
    mov ecx, 3
    idiv ecx
    jmp .s
.half:
    mov ecx, 2
    idiv ecx
.s:
    cmp [edi+player_t.armorpoints], eax
    jg .s2
    mov eax, [edi+player_t.armorpoints]
    mov dword [edi+player_t.armortype], 0
.s2:
    sub [edi+player_t.armorpoints], eax
    sub ebx, eax
.h:
    mov eax, [edi+player_t.health]
    sub eax, ebx
    jge .h2
    xor eax, eax
.h2:
    mov [edi+player_t.health], eax
    mov eax, [ebp+16]
    mov [edi+player_t.attacker], eax
    mov eax, [edi+player_t.damagecount]
    add eax, ebx
    cmp eax, 100
    jle .h3
    mov eax, 100
.h3:
    mov [edi+player_t.damagecount], eax
.hp:
    sub [esi+mobj_t.health], ebx
    cmp dword [esi+mobj_t.health], 0
    jg .pain
    ccall P_KillMobj, dword [ebp+16], esi
    jmp .ret
.pain:
    call P_Random
    mov ecx, [esi+mobj_t.info]
    cmp eax, [ecx+mobjinfo_t.painchance]
    jge .r
    test dword [esi+mobj_t.flags], MF_SKULLFLY
    jnz .r
    or dword [esi+mobj_t.flags], MF_JUSTHIT
    ccall P_SetMobjState, esi, dword [ecx+mobjinfo_t.painstate]
.r:
    mov dword [esi+mobj_t.reactiontime], 0
    cmp dword [esi+mobj_t.threshold], 0
    je .rv
    cmp dword [esi+mobj_t.type], MT_ARCH_VILE
    jne .ret
.rv:
    mov edx, [ebp+16]
    test edx, edx
    jz .ret
    cmp edx, esi
    jne .rv2
    cmp dword [gameversion], exe_doom_1_2        ; 16.5.6
    jne .ret
.rv2:
    cmp dword [edx+mobj_t.type], MT_ARCH_VILE
    je .ret
    mov [esi+mobj_t.target], edx
    mov dword [esi+mobj_t.threshold], BASETHRESHOLD
    mov ecx, [esi+mobj_t.info]
    imul eax, [ecx+mobjinfo_t.spawnstate], state_t_size
    add eax, states
    cmp [esi+mobj_t.state], eax
    jne .ret
    mov eax, [ecx+mobjinfo_t.seestate]
    test eax, eax
    jz .ret
    ccall P_SetMobjState, esi, eax
.ret:
    EPILOGUE

section .text
