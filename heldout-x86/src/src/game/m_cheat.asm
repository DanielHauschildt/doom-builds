; ===========================================================================
; m_cheat.asm - cheat recognition and effects (m_cheat.c + st_stuff.c cheats)
;   spec 01 §9, 10 §3.3 (iddt)
; ===========================================================================
section .text

struc cheat_t
  .seq    resd 1
  .pos    resd 1
  .nparam resd 1
  .param  resb 4
endstruc

; cht_Check(cheat_t *c, int key) -> 1 when the cheat completes (01 §9.1)
cht_Check:
    push ebx
    push esi
    mov ebx, [esp+12]
    mov edx, [esp+16]
    mov esi, [ebx+cheat_t.seq]
    mov ecx, [ebx+cheat_t.pos]
    ; length of the letter part
    xor eax, eax
.len: cmp byte [esi+eax], 0
    je .lend
    inc eax
    jmp .len
.lend:
    cmp ecx, eax
    jae .param
    movzx esi, byte [esi+ecx]
    cmp edx, esi
    je .ok
    mov dword [ebx+cheat_t.pos], 0
    jmp .no
.ok: inc ecx
    mov [ebx+cheat_t.pos], ecx
    cmp ecx, eax
    jne .no
    cmp dword [ebx+cheat_t.nparam], 0
    jne .no
    jmp .yes
.param:
    sub ecx, eax
    mov [ebx+cheat_t.param+ecx], dl
    inc ecx
    cmp ecx, [ebx+cheat_t.nparam]
    jae .yes
    add ecx, eax
    mov [ebx+cheat_t.pos], ecx
.no: xor eax, eax
    pop esi
    pop ebx
    ret
.yes:
    mov dword [ebx+cheat_t.pos], 0
    mov eax, 1
    pop esi
    pop ebx
    ret

%macro CHECK 1
    push edx
    push %1
    call cht_Check
    add esp, 4
    pop edx
    test eax, eax
%endmacro

; M_CheatResponder(event_t *ev) - always returns 0 (cheats never keep a key)
FUNC M_CheatResponder
    PROLOGUE
    mov eax, [ebp+8]
    cmp dword [eax+event_t.type], ev_keydown
    jne .ret
    mov edx, [eax+event_t.data1]
    mov ebx, [consoleplayer]
    imul ebx, player_t_size
    add ebx, players
    cmp dword [netgame], 0
    jne .iddt
    cmp dword [gameskill], sk_nightmare
    je .clev
    ; group 1 (first only)
    CHECK cht_god
    jz .g2
    xor dword [ebx+player_t.cheats], CF_GODMODE
    test dword [ebx+player_t.cheats], CF_GODMODE
    jz .godoff
    mov eax, [ebx+player_t.mo]
    test eax, eax
    jz .gm
    mov dword [eax+mobj_t.health], 100
.gm: mov dword [ebx+player_t.health], 100
    mov dword [ebx+player_t.message], txt_CHEAT_GOD_MODE_ON
    jmp .grp2
.godoff:
    mov dword [ebx+player_t.message], txt_CHEAT_GOD_MODE_OFF
    jmp .grp2
.g2:
    CHECK cht_fa
    jz .g3
    call .arsenal
    mov dword [ebx+player_t.message], txt_CHEAT_WEAPONS
    jmp .grp2
.g3:
    CHECK cht_kfa
    jz .g4
    call .arsenal
    lea edi, [ebx+player_t.cards]
    mov eax, 1
    mov ecx, NUMCARDS
    rep stosd
    mov dword [ebx+player_t.message], txt_CHEAT_WEAPONS_AND_KEYS
    jmp .grp2
.g4:
    CHECK cht_mus
    jz .g5
    push edx
    mov dword [ebx+player_t.message], txt_CHEAT_MUSIC
    movzx eax, byte [cht_mus+cheat_t.param]
    movzx ecx, byte [cht_mus+cheat_t.param+1]
    cmp dword [gamemode], commercial
    je .m2
    cmp dword [gameversion], exe_ultimate
    jl .m2
    sub eax, '1'
    imul eax, 9
    sub ecx, '1'
    add eax, ecx
    cmp eax, 31
    jg .nomus
    add eax, mus_e1m1
    jmp .setmus
.m2: sub eax, '0'
    imul eax, 10
    sub ecx, '0'
    add eax, ecx
    cmp eax, 35
    jg .nomus
    add eax, mus_runnin-1
.setmus:
    ccall S_ChangeMusic, eax, 1
    pop edx
    jmp .grp2
.nomus:
    mov dword [ebx+player_t.message], txt_CHEAT_NO_SUCH_MUSIC
    pop edx
    jmp .grp2
.g5:
    mov eax, cht_noclip1
    cmp dword [gamemode], commercial
    jne .g5a
    mov eax, cht_noclip2
.g5a:
    CHECK eax
    jz .grp2
    xor dword [ebx+player_t.cheats], CF_NOCLIP
    mov dword [ebx+player_t.message], txt_CHEAT_NO_CLIPPING_ON
    test dword [ebx+player_t.cheats], CF_NOCLIP
    jnz .grp2
    mov dword [ebx+player_t.message], txt_CHEAT_NO_CLIPPING_OFF
.grp2:
    ; group 2: all six power-ups
    xor esi, esi
.pw: imul eax, esi, cheat_t_size
    add eax, cht_powers
    CHECK eax
    jz .pwn
    cmp dword [ebx+player_t.powers + esi*4], 0
    jne .pwhave
    push edx
    ccall P_GivePower, ebx, esi
    pop edx
    jmp .pwmsg
.pwhave:
    xor eax, eax
    cmp esi, pw_strength
    je .pws
    inc eax
.pws: mov [ebx+player_t.powers + esi*4], eax
.pwmsg:
    mov dword [ebx+player_t.message], txt_CHEAT_POWER_UP_TOGGLED
.pwn: inc esi
    cmp esi, 6
    jb .pw
    ; group 3 (first only)
    CHECK cht_behold
    jz .h2
    mov dword [ebx+player_t.message], txt_CHEAT_POWER_UP_LIST
    jmp .clev
.h2: CHECK cht_choppers
    jz .h3
    mov dword [ebx+player_t.weaponowned + wp_chainsaw*4], 1
    mov dword [ebx+player_t.powers + pw_invulnerability*4], 1
    mov dword [ebx+player_t.message], txt_CHEAT_CHAINSAW
    jmp .clev
.h3: CHECK cht_mypos
    jz .clev
    push edx
    mov eax, [ebx+player_t.mo]
    test eax, eax
    jz .h3n
    ccall M_Sprintf, cht_posbuf, txt_CHEAT_POSITION, dword [eax+mobj_t.angle], dword [eax+mobj_t.x], dword [eax+mobj_t.y]
    mov dword [ebx+player_t.message], cht_posbuf
.h3n: pop edx
.clev:
    ; group 4: level change (01 §9.6)
    CHECK cht_clev
    jz .iddt
    movzx eax, byte [cht_clev+cheat_t.param]
    sub eax, '0'
    movzx ecx, byte [cht_clev+cheat_t.param+1]
    sub ecx, '0'
    cmp dword [gamemode], commercial
    jne .cl1
    imul eax, 10
    add ecx, eax                    ; map
    xor eax, eax                    ; episode 0
    cmp ecx, 1
    jl .iddt
    cmp ecx, 40
    jg .iddt
    jmp .clgo
.cl1:
    cmp eax, 1
    jl .iddt
    mov esi, 3
    cmp dword [gameversion], exe_ultimate
    jl .cl2
    mov esi, 4
.cl2: cmp eax, esi
    jg .iddt
    cmp ecx, 1
    jl .iddt
    cmp ecx, 9
    jg .iddt
.clgo:
    mov dword [ebx+player_t.message], txt_CHEAT_CHANGING_LEVEL
    push edx
    ccall G_DeferedInitNew, dword [gameskill], eax, ecx
    pop edx
.iddt:
    ; automap cheat (10 §3.3)
    cmp dword [automapactive], 0
    je .ret
    cmp dword [deathmatch], 0
    jne .ret
    CHECK cht_iddt
    jz .ret
    call AM_CycleCheat
.ret:
    xor eax, eax
    EPILOGUE

; idfa/idkfa common part (ebx = player)
.arsenal:
    mov dword [ebx+player_t.armorpoints], 200
    mov dword [ebx+player_t.armortype], 2
    lea edi, [ebx+player_t.weaponowned]
    mov eax, 1
    mov ecx, NUMWEAPONS
    rep stosd
    xor ecx, ecx
.ar: mov eax, [ebx+player_t.maxammo + ecx*4]
    mov [ebx+player_t.ammo + ecx*4], eax
    inc ecx
    cmp ecx, NUMAMMO
    jb .ar
    ret

section .data
align 4
%macro CHEAT 2
    dd %1, 0, %2, 0
%endmacro
cht_god:      CHEAT cheatseq_GOD_MODE, 0
cht_fa:       CHEAT cheatseq_AMMO, 0
cht_kfa:      CHEAT cheatseq_AMMO_KEYS, 0
cht_mus:      CHEAT cheatseq_CHANGE_MUSIC, 2
cht_noclip1:  CHEAT cheatseq_NO_CLIPPING_1, 0
cht_noclip2:  CHEAT cheatseq_NO_CLIPPING_2, 0
cht_powers:   CHEAT cheatseq_INVINCIBILITY, 0
              CHEAT cheatseq_BERSERK, 0
              CHEAT cheatseq_INVISIBILITY, 0
              CHEAT cheatseq_RADIATION_SUIT, 0
              CHEAT cheatseq_AUTO_MAP, 0
              CHEAT cheatseq_LITE_AMP_GOGGLES, 0
cht_behold:   CHEAT cheatseq_BEHOLD_MENU, 0
cht_choppers: CHEAT cheatseq_CHAINSAW, 0
cht_mypos:    CHEAT cheatseq_PLAYER_POSITION, 0
cht_clev:     CHEAT cheatseq_LEVEL_WARP, 2
cht_iddt:     CHEAT cheatseq_MAP_CHEAT, 0
section .bss
cht_posbuf: resb 80
section .text
