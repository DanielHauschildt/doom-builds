; ===========================================================================
; g_game.asm - game flow: commands, tics, new games, levels, exits, demos
;   (g_game.c)  spec 01 §2-§6, 12 §1-§3
; ===========================================================================
section .text

%define TURBOTHRESHOLD 0x32
%define SLOWTURNTICS   6
%define BODYQUESIZE    32
%define DEMOMARKER     0x80

; ---------------------------------------------------------------------------
; G_BuildTiccmd(ticcmd_t *cmd) - 01 §2.5 (keyboard; no mouse/joystick here)
FUNC G_BuildTiccmd
    PROLOGUE 16                     ; -4 strafe, -8 speed, -12 forward, -16 side
    mov edi, [ebp+8]
    mov dword [edi], 0
    mov dword [edi+4], 0
    mov eax, [consoleplayer]
    shl eax, 7
    mov ecx, [maketic]
    and ecx, 127
    add eax, ecx
    mov ax, [consistancy + eax*2]
    mov [edi+ticcmd_t.consistancy], ax
    ; 1. run / strafe
    mov eax, [key_strafe]
    mov eax, [gamekeydown + eax*4]
    mov [ebp-4], eax
    mov eax, [key_speed]
    mov eax, [gamekeydown + eax*4]
    cmp dword [joybspeed], 20
    jl .nsp
    mov eax, 1
.nsp:
    mov [ebp-8], eax
    mov dword [ebp-12], 0
    mov dword [ebp-16], 0
    ; 2. turn held
    mov eax, [key_right]
    mov ecx, [key_left]
    mov eax, [gamekeydown + eax*4]
    or eax, [gamekeydown + ecx*4]
    jz .noturn
    mov eax, [ticdup]
    add [g_turnheld], eax
    jmp .th
.noturn:
    mov dword [g_turnheld], 0
.th:
    mov ebx, 2                      ; tspeed
    cmp dword [g_turnheld], SLOWTURNTICS
    jl .ts
    mov ebx, [ebp-8]
.ts:
    mov esi, [ebp-8]                ; speed
    ; 3. right / left
    cmp dword [ebp-4], 0
    je .turn
    mov eax, [key_right]
    cmp dword [gamekeydown + eax*4], 0
    je .s1
    mov eax, [sidemove + esi*4]
    add [ebp-16], eax
.s1: mov eax, [key_left]
    cmp dword [gamekeydown + eax*4], 0
    je .s2
    mov eax, [sidemove + esi*4]
    sub [ebp-16], eax
.s2: jmp .fwd
.turn:
    mov eax, [key_right]
    cmp dword [gamekeydown + eax*4], 0
    je .t1
    mov eax, [angleturn + ebx*4]
    sub [edi+ticcmd_t.angleturn], ax
.t1: mov eax, [key_left]
    cmp dword [gamekeydown + eax*4], 0
    je .fwd
    mov eax, [angleturn + ebx*4]
    add [edi+ticcmd_t.angleturn], ax
.fwd:
    ; 4. forward / backward
    mov eax, [key_up]
    cmp dword [gamekeydown + eax*4], 0
    je .f1
    mov eax, [forwardmove + esi*4]
    add [ebp-12], eax
.f1: mov eax, [key_down]
    cmp dword [gamekeydown + eax*4], 0
    je .f2
    mov eax, [forwardmove + esi*4]
    sub [ebp-12], eax
.f2:
    ; 5. strafe keys
    mov eax, [key_straferight]
    cmp dword [gamekeydown + eax*4], 0
    je .r1
    mov eax, [sidemove + esi*4]
    add [ebp-16], eax
.r1: mov eax, [key_strafeleft]
    cmp dword [gamekeydown + eax*4], 0
    je .r2
    mov eax, [sidemove + esi*4]
    sub [ebp-16], eax
.r2:
    ; 6. chat letter
    call HU_dequeueChatChar
    mov [edi+ticcmd_t.chatchar], al
    ; 7. fire / use
    mov eax, [key_fire]
    cmp dword [gamekeydown + eax*4], 0
    je .b1
    or byte [edi+ticcmd_t.buttons], BT_ATTACK
.b1: mov eax, [key_use]
    cmp dword [gamekeydown + eax*4], 0
    je .b2
    or byte [edi+ticcmd_t.buttons], BT_USE
    mov dword [g_dclicks], 0
.b2:
    ; 8. weapon keys (lowest held one)
    xor ecx, ecx
.wl:
    mov eax, [key_weapon + ecx*4]
    cmp dword [gamekeydown + eax*4], 0
    jne .wfound
    inc ecx
    cmp ecx, 8
    jb .wl
    jmp .wdone
.wfound:
    shl ecx, BT_WEAPONSHIFT
    or ecx, BT_CHANGE
    or [edi+ticcmd_t.buttons], cl
.wdone:
    ; 12. limits
    mov ecx, [forwardmove+4]        ; MAXPLMOVE
    mov edx, ecx
    neg edx
    mov eax, [ebp-12]
    cmp eax, ecx
    jle .l1
    mov eax, ecx
.l1: cmp eax, edx
    jge .l2
    mov eax, edx
.l2: add [edi+ticcmd_t.forwardmove], al
    mov eax, [ebp-16]
    cmp eax, ecx
    jle .l3
    mov eax, ecx
.l3: cmp eax, edx
    jge .l4
    mov eax, edx
.l4: add [edi+ticcmd_t.sidemove], al
    ; 13. special buttons
    cmp dword [sendpause], 0
    je .sp1
    mov dword [sendpause], 0
    mov byte [edi+ticcmd_t.buttons], BT_SPECIAL | BTS_PAUSE
.sp1:
    cmp dword [sendsave], 0
    je .sp2
    mov dword [sendsave], 0
    mov eax, [savegameslot]
    shl eax, BTS_SAVESHIFT
    or eax, BT_SPECIAL | BTS_SAVEGAME
    mov [edi+ticcmd_t.buttons], al
.sp2:
    ; 14. coarse turning while recording
    cmp dword [demorecording], 0
    je .done
    mov ax, [edi+ticcmd_t.angleturn]
    add ax, [g_carry]
    mov cx, ax
    add cx, 128
    and cx, 0xff00
    sub ax, cx
    mov [g_carry], ax
    mov [edi+ticcmd_t.angleturn], cx
.done:
    EPILOGUE

; ---------------------------------------------------------------------------
; G_Responder(event_t *ev) - 01 §2.2
FUNC G_Responder
    PROLOGUE
    mov esi, [ebp+8]
    ; spy (F12)
    cmp dword [gamestate], GS_LEVEL
    jne .nospy
    cmp dword [esi+event_t.type], ev_keydown
    jne .nospy
    mov eax, [esi+event_t.data1]
    cmp eax, [key_spy]
    jne .nospy
    cmp dword [singledemo], 0
    jne .spy
    cmp dword [deathmatch], 0
    jne .nospy
.spy:
    mov eax, [displayplayer]
.spl:
    inc eax
    and eax, 3
    cmp dword [playeringame + eax*4], 0
    jne .spd
    cmp eax, [consoleplayer]
    jne .spl
.spd:
    mov [displayplayer], eax
    jmp .true
.nospy:
    ; title loop: any key opens the menu
    cmp dword [gameaction], ga_nothing
    jne .notitle
    cmp dword [singledemo], 0
    jne .notitle
    cmp dword [demoplayback], 0
    jne .title
    cmp dword [gamestate], GS_DEMOSCREEN
    jne .notitle
.title:
    mov eax, [esi+event_t.type]
    cmp eax, ev_keydown
    je .menu
    cmp eax, ev_keyup
    je .false
    cmp dword [esi+event_t.data1], 0
    je .false
.menu:
    call M_StartControlPanel
    jmp .true
.notitle:
    cmp dword [gamestate], GS_LEVEL
    jne .nolev
    push esi
    call HU_Responder
    add esp, 4
    test eax, eax
    jnz .true
    push esi
    call M_CheatResponder           ; cheats look but never keep the key
    add esp, 4
    push esi
    call ST_Responder
    add esp, 4
    test eax, eax
    jnz .true
    push esi
    call AM_Responder
    add esp, 4
    test eax, eax
    jnz .true
.nolev:
    cmp dword [gamestate], GS_FINALE
    jne .nofin
    push esi
    call F_Responder
    add esp, 4
    test eax, eax
    jnz .true
.nofin:
    mov eax, [esi+event_t.type]
    mov ecx, [esi+event_t.data1]
    cmp eax, ev_keydown
    jne .ku
    cmp ecx, [key_pause]
    jne .kd
    mov dword [sendpause], 1
    jmp .true
.kd:
    cmp ecx, 256
    jae .true
    mov dword [gamekeydown + ecx*4], 1
    jmp .true
.ku:
    cmp eax, ev_keyup
    jne .false
    cmp ecx, 256
    jae .false
    mov dword [gamekeydown + ecx*4], 0
.false:
    xor eax, eax
    EPILOGUE
.true:
    mov eax, 1
    EPILOGUE

; ---------------------------------------------------------------------------
; G_Ticker() - one tic (01 §3.1-§3.4)
FUNC G_Ticker
    PROLOGUE
%ifdef TESTEXIT
    ; test hook: leave every played level after 3 seconds
    cmp dword [gamestate], GS_LEVEL
    jne .tx
    cmp dword [demoplayback], 0
    jne .tx
    cmp dword [leveltime], 105
    jne .tx
    call G_ExitLevel
.tx:
%endif
    ; reborns
    xor ebx, ebx
.rb:
    cmp dword [playeringame + ebx*4], 0
    je .rbn
    mov eax, ebx
    imul eax, player_t_size
    cmp dword [players + eax + player_t.playerstate], PST_REBORN
    jne .rbn
    push ebx
    call G_DoReborn
    add esp, 4
.rbn:
    inc ebx
    cmp ebx, MAXPLAYERS
    jb .rb
    ; pending actions
.act:
    mov eax, [gameaction]
    cmp eax, ga_nothing
    je .actdone
    cmp eax, ga_screenshot
    ja .actdone
    call [g_actiontab + eax*4]
    jmp .act
.actdone:
    ; commands
    mov esi, [gametic]
    and esi, 15
    xor ebx, ebx
.cmd:
    cmp dword [playeringame + ebx*4], 0
    je .cmdn
    mov edi, ebx
    imul edi, player_t_size
    add edi, players + player_t.cmd
    mov eax, ebx
    shl eax, 4
    add eax, esi
    mov ecx, [netcmds + eax*8]
    mov [edi], ecx
    mov ecx, [netcmds + eax*8 + 4]
    mov [edi+4], ecx
    cmp dword [demoplayback], 0
    je .nodemo
    push edi
    call G_ReadDemoTiccmd
    add esp, 4
.nodemo:
    ; turbo warning
    movsx eax, byte [edi+ticcmd_t.forwardmove]
    cmp eax, TURBOTHRESHOLD
    jle .noturbo
    mov dword [turbodetected + ebx*4], 1
.noturbo:
    mov eax, [gametic]
    test eax, 31
    jnz .noturbomsg
    shr eax, 5
    and eax, 3
    cmp eax, ebx
    jne .noturbomsg
    cmp dword [turbodetected + ebx*4], 0
    je .noturbomsg
    ccall M_Sprintf, g_turbomessage, txt_TURBO, dword [g_player_names + ebx*4]
    mov eax, [consoleplayer]
    imul eax, player_t_size
    mov dword [players + eax + player_t.message], g_turbomessage
    mov dword [turbodetected + ebx*4], 0
.noturbomsg:
    ; consistency (network game, not during playback)
    cmp dword [netgame], 0
    je .cmdn
    cmp dword [demoplayback], 0
    jne .cmdn
    mov ecx, ebx
    shl ecx, 7
    mov eax, [gametic]
    and eax, 127
    add ecx, eax                    ; index into consistancy
    cmp dword [gametic], 128
    jle .cstore
    movzx eax, word [consistancy + ecx*2]
    movzx edx, word [edi+ticcmd_t.consistancy]
    cmp eax, edx
    je .cstore
    push eax
    push edx
    push g_s_consist
    call I_Error
.cstore:
    mov eax, ebx
    imul eax, player_t_size
    mov eax, [players + eax + player_t.mo]
    test eax, eax
    jz .crnd
    mov eax, [eax+mobj_t.x]
    jmp .cst
.crnd:
    mov eax, [rndindex]
.cst:
    and eax, 0xff
    mov [consistancy + ecx*2], ax
.cmdn:
    inc ebx
    cmp ebx, MAXPLAYERS
    jb .cmd
    ; pause / save buttons
    xor ebx, ebx
.sb:
    cmp dword [playeringame + ebx*4], 0
    je .sbn
    mov eax, ebx
    imul eax, player_t_size
    movzx eax, byte [players + eax + player_t.cmd + ticcmd_t.buttons]
    test al, BT_SPECIAL
    jz .sbn
    mov ecx, eax
    and ecx, BT_SPECIALMASK
    cmp ecx, BTS_PAUSE
    jne .sb2
    xor dword [paused], 1
    jz .resume
    call S_PauseSound
    jmp .sbn
.resume:
    call S_ResumeSound
    jmp .sbn
.sb2:
    cmp ecx, BTS_SAVEGAME
    jne .sbn
    cmp byte [savedescription], 0
    jne .hasdesc
    ccall strcpy, savedescription, txt_SAVE_NAME_IN_NETWORK_GAME
    mov eax, ebx
    imul eax, player_t_size
    movzx eax, byte [players + eax + player_t.cmd + ticcmd_t.buttons]
.hasdesc:
    and eax, BTS_SAVEMASK
    shr eax, BTS_SAVESHIFT
    mov [savegameslot], eax
    mov dword [gameaction], ga_savegame
.sbn:
    inc ebx
    cmp ebx, MAXPLAYERS
    jb .sb
    ; phase work
    mov eax, [gamestate]
    cmp eax, GS_LEVEL
    jne .p1
    call P_Ticker
    call ST_Ticker
    call AM_Ticker
    call HU_Ticker
    jmp .pd
.p1: cmp eax, GS_INTERMISSION
    jne .p2
    call WI_Ticker
    jmp .pd
.p2: cmp eax, GS_FINALE
    jne .p3
    call F_Ticker
    jmp .pd
.p3: cmp eax, GS_DEMOSCREEN
    jne .pd
    call D_PageTicker
.pd:
    EPILOGUE

g_act_nothing:
    ret
g_act_victory:
    call F_StartFinale
    ret
g_act_screenshot:
    call G_DoScreenShot
    mov dword [gameaction], ga_nothing
    ret

FUNC G_DoScreenShot
    mov eax, [consoleplayer]
    imul eax, player_t_size
    mov dword [players + eax + player_t.message], txt_SCREENSHOT
    ccall I_Printf, g_s_shot
    ret

FUNC G_ScreenShot
    mov dword [gameaction], ga_screenshot
    ret

; ---------------------------------------------------------------------------
; players (01 §5, 04 §7)
; G_PlayerFinishLevel(int player) - 01 §6.2 step 1
FUNC G_PlayerFinishLevel
    push edi
    mov edi, [esp+8]
    imul edi, player_t_size
    add edi, players
    push edi
    lea edi, [edi+player_t.powers]
    xor eax, eax
    mov ecx, NUMPOWERS+NUMCARDS
    rep stosd
    pop edi
    mov eax, [edi+player_t.mo]
    test eax, eax
    jz .nm
    and dword [eax+mobj_t.flags], ~MF_SHADOW
.nm:
    mov dword [edi+player_t.extralight], 0
    mov dword [edi+player_t.fixedcolormap], 0
    mov dword [edi+player_t.damagecount], 0
    mov dword [edi+player_t.bonuscount], 0
    pop edi
    ret

; G_PlayerReborn(int player) - starting values (04 §7.4)
FUNC G_PlayerReborn
    PROLOGUE 32
    mov ebx, [ebp+8]
    imul ebx, player_t_size
    add ebx, players
    ; keep frags, kills, items, secrets
    lea esi, [ebx+player_t.frags]
    lea edi, [ebp-32]
    mov ecx, 4
    rep movsd
    mov eax, [ebx+player_t.killcount]
    mov [ebp-16], eax
    mov eax, [ebx+player_t.itemcount]
    mov [ebp-12], eax
    mov eax, [ebx+player_t.secretcount]
    mov [ebp-8], eax
    mov edi, ebx
    xor eax, eax
    mov ecx, player_t_size/4
    rep stosd
    lea esi, [ebp-32]
    lea edi, [ebx+player_t.frags]
    mov ecx, 4
    rep movsd
    mov eax, [ebp-16]
    mov [ebx+player_t.killcount], eax
    mov eax, [ebp-12]
    mov [ebx+player_t.itemcount], eax
    mov eax, [ebp-8]
    mov [ebx+player_t.secretcount], eax
    mov dword [ebx+player_t.usedown], 1
    mov dword [ebx+player_t.attackdown], 1
    mov dword [ebx+player_t.playerstate], PST_LIVE
    mov dword [ebx+player_t.health], 100
    mov dword [ebx+player_t.readyweapon], wp_pistol
    mov dword [ebx+player_t.pendingweapon], wp_pistol
    mov dword [ebx+player_t.weaponowned + wp_fist*4], 1
    mov dword [ebx+player_t.weaponowned + wp_pistol*4], 1
    mov dword [ebx+player_t.ammo + am_clip*4], 50
    mov dword [ebx+player_t.maxammo + 0], 200
    mov dword [ebx+player_t.maxammo + 4], 50
    mov dword [ebx+player_t.maxammo + 8], 300
    mov dword [ebx+player_t.maxammo + 12], 50
    EPILOGUE

; G_CheckSpot(int playernum, mapthing_t *mthing) - 04 §7.2 "testing a start"
FUNC G_CheckSpot
    PROLOGUE 8
    mov ebx, [ebp+8]
    mov esi, [ebp+12]
    movsx eax, word [esi+mapthing_t.x]
    shl eax, FRACBITS
    mov [ebp-4], eax
    movsx eax, word [esi+mapthing_t.y]
    shl eax, FRACBITS
    mov [ebp-8], eax
    mov edi, ebx
    imul edi, player_t_size
    add edi, players
    cmp dword [edi+player_t.mo], 0
    jne .normal
    ; while the level loads: free unless a lower player's body stands there
    xor ecx, ecx
.fl:
    cmp ecx, ebx
    jge .true
    cmp dword [playeringame + ecx*4], 0
    je .fn
    mov eax, ecx
    imul eax, player_t_size
    mov eax, [players + eax + player_t.mo]
    test eax, eax
    jz .fn
    mov edx, [eax+mobj_t.x]
    cmp edx, [ebp-4]
    jne .fn
    mov edx, [eax+mobj_t.y]
    cmp edx, [ebp-8]
    je .false
.fn: inc ecx
    jmp .fl
.normal:
    ccall P_CheckPosition, dword [edi+player_t.mo], dword [ebp-4], dword [ebp-8]
    test eax, eax
    jz .false
    ; body queue
    mov eax, [bodyqueslot]
    cmp eax, BODYQUESIZE
    jl .nq
    and eax, BODYQUESIZE-1
    push dword [bodyque + eax*4]
    call P_RemoveMobj
    add esp, 4
.nq:
    mov eax, [bodyqueslot]
    and eax, BODYQUESIZE-1
    mov ecx, [edi+player_t.mo]
    mov [bodyque + eax*4], ecx
    inc dword [bodyqueslot]
    ; teleport fog
    ccall R_PointInSubsector, dword [ebp-4], dword [ebp-8]
    mov eax, [eax+subsector_t.sector]
    push MT_TELEPORT_FOG
    push dword [eax+sector_t.floorheight]
    movsx eax, word [esi+mapthing_t.angle]
    cdq
    mov ecx, 45
    idiv ecx
    imul eax, ANG45
    sar eax, ANGLETOFINESHIFT
    mov ecx, eax
    mov eax, [finesine + ecx*4]
    imul eax, 20
    add eax, [ebp-8]
    push eax
    mov eax, [finecosine + ecx*4]
    imul eax, 20
    add eax, [ebp-4]
    push eax
    call P_SpawnMobj
    add esp, 16
    mov ecx, [consoleplayer]
    imul ecx, player_t_size
    cmp dword [players + ecx + player_t.viewz], 1
    je .true
    ccall S_StartSound, eax, sfx_telept
.true:
    mov eax, 1
    EPILOGUE
.false:
    xor eax, eax
    EPILOGUE

; G_DeathMatchSpawnPlayer(int playernum) - 04 §7.3
FUNC G_DeathMatchSpawnPlayer
    PROLOGUE
    mov eax, [deathmatch_p]
    sub eax, deathmatchstarts
    xor edx, edx
    mov ecx, mapthing_t_size
    div ecx
    mov esi, eax                    ; selections
    cmp esi, 4
    jge .ok
    push esi
    push g_s_dmspots
    call I_Error
.ok:
    mov ebx, 20
.try:
    call P_Random
    xor edx, edx
    div esi
    imul edi, edx, mapthing_t_size
    add edi, deathmatchstarts
    ccall G_CheckSpot, dword [ebp+8], edi
    test eax, eax
    jz .next
    mov eax, [ebp+8]
    inc eax
    mov [edi+mapthing_t.type], ax
    ccall P_SpawnPlayer, edi
    EPILOGUE
.next:
    dec ebx
    jnz .try
    imul eax, [ebp+8], mapthing_t_size
    add eax, playerstarts
    ccall P_SpawnPlayer, eax
    EPILOGUE

; G_DoReborn(int playernum) - 01 §5.1, 04 §7.2
FUNC G_DoReborn
    PROLOGUE
    cmp dword [netgame], 0
    jne .net
    mov dword [gameaction], ga_loadlevel
    EPILOGUE
.net:
    mov ebx, [ebp+8]
    mov eax, ebx
    imul eax, player_t_size
    mov eax, [players + eax + player_t.mo]
    test eax, eax
    jz .nomo
    mov dword [eax+mobj_t.player], 0
.nomo:
    cmp dword [deathmatch], 0
    je .coop
    push ebx
    call G_DeathMatchSpawnPlayer
    add esp, 4
    EPILOGUE
.coop:
    imul esi, ebx, mapthing_t_size
    add esi, playerstarts
    ccall G_CheckSpot, ebx, esi
    test eax, eax
    jz .others
    ccall P_SpawnPlayer, esi
    EPILOGUE
.others:
    xor edi, edi
.ol:
    imul esi, edi, mapthing_t_size
    add esi, playerstarts
    ccall G_CheckSpot, ebx, esi
    test eax, eax
    jz .on
    lea eax, [ebx+1]
    mov [esi+mapthing_t.type], ax
    ccall P_SpawnPlayer, esi
    lea eax, [edi+1]
    mov [esi+mapthing_t.type], ax
    EPILOGUE
.on:
    inc edi
    cmp edi, MAXPLAYERS
    jb .ol
    imul esi, ebx, mapthing_t_size
    add esi, playerstarts
    ccall P_SpawnPlayer, esi
    EPILOGUE

; ---------------------------------------------------------------------------
; new games and levels (01 §4)
; G_DeferedInitNew(skill, episode, map)
FUNC G_DeferedInitNew
    mov eax, [esp+4]
    mov [g_d_skill], eax
    mov eax, [esp+8]
    mov [g_d_episode], eax
    mov eax, [esp+12]
    mov [g_d_map], eax
    mov dword [gameaction], ga_newgame
    ret

FUNC G_DoNewGame
    xor eax, eax
    mov [demoplayback], eax
    mov [netdemo], eax
    mov [netgame], eax
    mov [deathmatch], eax
    mov [playeringame+4], eax
    mov [playeringame+8], eax
    mov [playeringame+12], eax
    mov [respawnparm], eax
    mov [fastparm], eax
    mov [nomonsters], eax
    mov [consoleplayer], eax
    ccall G_InitNew, dword [g_d_skill], dword [g_d_episode], dword [g_d_map]
    mov dword [gameaction], ga_nothing
    ret

; G_InitNew(skill, episode, map) - 01 §4.1
FUNC G_InitNew
    PROLOGUE
    cmp dword [paused], 0
    je .np
    mov dword [paused], 0
    call S_ResumeSound
.np:
    mov ebx, [ebp+8]                ; skill
    cmp ebx, sk_nightmare
    jle .s1
    mov ebx, sk_nightmare
.s1:
    mov esi, [ebp+12]               ; episode
    cmp dword [gameversion], exe_ultimate
    jl .old
    test esi, esi
    jnz .e2
    mov esi, 4
    jmp .e2
.old:
    cmp esi, 1
    jge .o1
    mov esi, 1
.o1: cmp esi, 3
    jle .e2
    mov esi, 3
.e2:
    cmp dword [gamemode], shareware
    jne .e3
    cmp esi, 1
    jle .e3
    mov esi, 1
.e3:
    mov edi, [ebp+16]               ; map
    cmp edi, 1
    jge .m1
    mov edi, 1
.m1: cmp dword [gamemode], commercial
    je .m2
    cmp edi, 9
    jle .m2
    mov edi, 9
.m2:
    call M_ClearRandom
    xor eax, eax
    cmp ebx, sk_nightmare
    je .resp
    cmp dword [respawnparm], 0
    je .nresp
.resp: mov eax, 1
.nresp:
    mov [respawnmonsters], eax
    ; fast monsters (01 §4.4)
    cmp dword [fastparm], 0
    jne .fast
    cmp ebx, sk_nightmare
    jne .slowchk
    cmp dword [gameskill], sk_nightmare
    jne .fast
    jmp .fdone
.slowchk:
    cmp dword [gameskill], sk_nightmare
    jne .fdone
    mov ecx, 477
.sl: imul eax, ecx, state_t_size
    shl dword [states + eax + state_t.tics], 1
    inc ecx
    cmp ecx, 489
    jle .sl
    mov dword [mobjinfo + MT_BARON_SHOT*mobjinfo_t_size + mobjinfo_t.speed], 15*FRACUNIT
    mov dword [mobjinfo + MT_CACODEMON_SHOT*mobjinfo_t_size + mobjinfo_t.speed], 10*FRACUNIT
    mov dword [mobjinfo + MT_IMP_SHOT*mobjinfo_t_size + mobjinfo_t.speed], 10*FRACUNIT
    jmp .fdone
.fast:
    mov ecx, 477
.fl: imul eax, ecx, state_t_size
    sar dword [states + eax + state_t.tics], 1
    inc ecx
    cmp ecx, 489
    jle .fl
    mov dword [mobjinfo + MT_BARON_SHOT*mobjinfo_t_size + mobjinfo_t.speed], 20*FRACUNIT
    mov dword [mobjinfo + MT_CACODEMON_SHOT*mobjinfo_t_size + mobjinfo_t.speed], 20*FRACUNIT
    mov dword [mobjinfo + MT_IMP_SHOT*mobjinfo_t_size + mobjinfo_t.speed], 20*FRACUNIT
.fdone:
    xor ecx, ecx
.rb: imul eax, ecx, player_t_size
    mov dword [players + eax + player_t.playerstate], PST_REBORN
    inc ecx
    cmp ecx, MAXPLAYERS
    jb .rb
    mov dword [usergame], 1
    mov dword [paused], 0
    mov dword [demoplayback], 0
    mov dword [automapactive], 0
    mov dword [viewactive], 1
    mov [gameepisode], esi
    mov [gamemap], edi
    mov [gameskill], ebx
    ; sky (01 §4.1 step 10)
    mov eax, g_s_sky3
    cmp dword [gamemode], commercial
    jne .d1sky
    cmp edi, 21
    jge .skyset
    mov eax, g_s_sky2
    cmp edi, 12
    jge .skyset
    mov eax, g_s_sky1
    jmp .skyset
.d1sky:
    mov eax, g_s_sky1
    cmp esi, 2
    jne .k3
    mov eax, g_s_sky2
.k3: cmp esi, 3
    jne .k4
    mov eax, g_s_sky3
.k4: cmp esi, 4
    jne .skyset
    mov eax, g_s_sky4
.skyset:
    push eax
    call R_TextureNumForName
    add esp, 4
    mov [skytexture], eax
    call G_DoLoadLevel
    EPILOGUE

; G_DoLoadLevel() - 01 §4.2
FUNC G_DoLoadLevel
    PROLOGUE
    mov eax, [gametic]
    mov [levelstarttic], eax
    cmp dword [wipegamestate], GS_LEVEL
    jne .w
    mov dword [wipegamestate], -1
.w:
    mov dword [gamestate], GS_LEVEL
    xor ebx, ebx
.pl:
    mov edi, ebx
    imul edi, player_t_size
    add edi, players
    cmp dword [playeringame + ebx*4], 0
    je .nd
    cmp dword [edi+player_t.playerstate], PST_DEAD
    jne .nd
    mov dword [edi+player_t.playerstate], PST_REBORN
.nd:
    lea edi, [edi+player_t.frags]
    xor eax, eax
    mov ecx, 4
    rep stosd
    mov dword [turbodetected + ebx*4], 0
    inc ebx
    cmp ebx, MAXPLAYERS
    jb .pl
    ccall R_FlatNumForName, g_s_skyflat
    mov [skyflatnum], eax
    ccall I_Printf, g_s_levstart, dword [gameepisode], dword [gamemap], dword [gameskill], dword [gametic]
    ccall P_SetupLevel, dword [gameepisode], dword [gamemap], 0, dword [gameskill]
    mov eax, [consoleplayer]
    mov [displayplayer], eax
    call I_GetTime
    mov [starttime], eax
    mov dword [gameaction], ga_nothing
    mov edi, gamekeydown
    xor eax, eax
    mov ecx, 256
    rep stosd
    mov [sendpause], eax
    mov [sendsave], eax
    mov [paused], eax
    EPILOGUE

; ---------------------------------------------------------------------------
; exits and intermission (01 §6)
FUNC G_ExitLevel
    mov dword [secretexit], 0
    mov dword [gameaction], ga_completed
    ret

FUNC G_SecretExitLevel
    mov dword [secretexit], 1
    cmp dword [gamemode], commercial
    jne .s
    ccall W_CheckNumForName, g_s_map31
    cmp eax, 0
    jge .s
    mov dword [secretexit], 0
.s: mov dword [gameaction], ga_completed
    ret

; G_DoCompleted() - 01 §6.2, §6.3
FUNC G_DoCompleted
    PROLOGUE
    mov dword [gameaction], ga_nothing
    xor ebx, ebx
.fl:
    cmp dword [playeringame + ebx*4], 0
    je .fn
    push ebx
    call G_PlayerFinishLevel
    add esp, 4
.fn: inc ebx
    cmp ebx, MAXPLAYERS
    jb .fl
    cmp dword [automapactive], 0
    je .noam
    call AM_Stop
.noam:
    cmp dword [gamemode], commercial
    je .c
    cmp dword [gamemap], 8
    jne .m9
    mov dword [gameaction], ga_victory
    EPILOGUE
.m9:
    cmp dword [gamemap], 9
    jne .c
    xor ecx, ecx
.ds: imul eax, ecx, player_t_size
    mov dword [players + eax + player_t.didsecret], 1
    inc ecx
    cmp ecx, MAXPLAYERS
    jb .ds
.c:
    mov eax, [consoleplayer]
    imul eax, player_t_size
    mov eax, [players + eax + player_t.didsecret]
    mov [wminfo + wbstartstruct_t.didsecret], eax
    mov eax, [gameepisode]
    dec eax
    mov [wminfo + wbstartstruct_t.epsd], eax
    mov eax, [gamemap]
    dec eax
    mov [wminfo + wbstartstruct_t.last], eax
    mov ecx, [gamemap]
    cmp dword [gamemode], commercial
    jne .d1next
    cmp dword [secretexit], 0
    je .c2norm
    cmp ecx, 15
    jne .c2s31
    mov dword [wminfo + wbstartstruct_t.next], 30
    jmp .nextdone
.c2s31:
    cmp ecx, 31
    jne .nextdone
    mov dword [wminfo + wbstartstruct_t.next], 31
    jmp .nextdone
.c2norm:
    cmp ecx, 31
    je .to16
    cmp ecx, 32
    je .to16
    mov [wminfo + wbstartstruct_t.next], ecx
    jmp .nextdone
.to16:
    mov dword [wminfo + wbstartstruct_t.next], 15
    jmp .nextdone
.d1next:
    cmp dword [secretexit], 0
    je .d1norm
    mov dword [wminfo + wbstartstruct_t.next], 8
    jmp .nextdone
.d1norm:
    cmp ecx, 9
    je .d1m9
    mov [wminfo + wbstartstruct_t.next], ecx
    jmp .nextdone
.d1m9:
    mov eax, [gameepisode]
    dec eax
    cmp eax, 4
    jae .nextdone
    mov eax, [g_secretreturn + eax*4]
    mov [wminfo + wbstartstruct_t.next], eax
.nextdone:
    mov eax, [totalkills]
    mov [wminfo + wbstartstruct_t.maxkills], eax
    mov eax, [totalitems]
    mov [wminfo + wbstartstruct_t.maxitems], eax
    mov eax, [totalsecret]
    mov [wminfo + wbstartstruct_t.maxsecret], eax
    mov dword [wminfo + wbstartstruct_t.maxfrags], 0
    ; par time (01 §6.5)
    cmp dword [gamemode], commercial
    jne .pd1
    mov eax, [gamemap]
    add eax, 39
    jmp .pget
.pd1:
    imul eax, [gameepisode], 10
    add eax, [gamemap]
.pget:
    xor edx, edx
    cmp eax, 0
    jl .pset
    cmp eax, G_PARTAB_N
    jge .pset
    mov edx, [g_partab + eax*4]
.pset:
    mov [wminfo + wbstartstruct_t.partime], edx
    mov eax, [consoleplayer]
    mov [wminfo + wbstartstruct_t.pnum], eax
    xor ebx, ebx
.wp:
    mov esi, ebx
    imul esi, player_t_size
    add esi, players
    imul edi, ebx, wbplayerstruct_t_size
    add edi, wminfo + wbstartstruct_t.plyr
    mov eax, [playeringame + ebx*4]
    mov [edi+wbplayerstruct_t.in], eax
    mov eax, [esi+player_t.killcount]
    mov [edi+wbplayerstruct_t.skills], eax
    mov eax, [esi+player_t.itemcount]
    mov [edi+wbplayerstruct_t.sitems], eax
    mov eax, [esi+player_t.secretcount]
    mov [edi+wbplayerstruct_t.ssecret], eax
    mov eax, [leveltime]
    mov [edi+wbplayerstruct_t.stime], eax
    lea esi, [esi+player_t.frags]
    lea edi, [edi+wbplayerstruct_t.frags]
    mov ecx, 4
    rep movsd
    inc ebx
    cmp ebx, MAXPLAYERS
    jb .wp
    mov dword [gamestate], GS_INTERMISSION
    mov dword [viewactive], 0
    mov dword [automapactive], 0
    ccall I_Printf, g_s_levend, dword [gameepisode], dword [gamemap], dword [leveltime], dword [gametic]
    ccall WI_Start, wminfo
    EPILOGUE

; G_WorldDone() - 01 §6.4
FUNC G_WorldDone
    mov dword [gameaction], ga_worlddone
    cmp dword [secretexit], 0
    je .n
    mov eax, [consoleplayer]
    imul eax, player_t_size
    mov dword [players + eax + player_t.didsecret], 1
.n:
    cmp dword [gamemode], commercial
    jne .r
    mov eax, [gamemap]
    cmp eax, 15
    je .sec
    cmp eax, 31
    je .sec
    cmp eax, 6
    je .fin
    cmp eax, 11
    je .fin
    cmp eax, 20
    je .fin
    cmp eax, 30
    je .fin
    ret
.sec:
    cmp dword [secretexit], 0
    je .r
.fin:
    call F_StartFinale
.r: ret

FUNC G_DoWorldDone
    mov dword [gamestate], GS_LEVEL
    mov eax, [wminfo + wbstartstruct_t.next]
    inc eax
    mov [gamemap], eax
    call G_DoLoadLevel
    mov dword [gameaction], ga_nothing
    mov dword [viewactive], 1
    ret

; ---------------------------------------------------------------------------
; demos (12 §1, §3)
FUNC G_DeferedPlayDemo
    mov eax, [esp+4]
    mov [g_defdemoname], eax
    mov dword [gameaction], ga_playdemo
    ret

FUNC G_DoPlayDemo
    PROLOGUE
    mov dword [gameaction], ga_nothing
    ccall W_GetNumForName, dword [g_defdemoname]
    mov ebx, eax
    ccall W_CacheLumpNum, ebx, PU_STATIC
    mov esi, eax
    mov [demobuffer], eax
    ccall W_LumpLength, ebx
    add eax, esi
    mov [g_demoend], eax
    movzx eax, byte [esi]
    mov ecx, [gameversion]
    movzx ecx, byte [g_demovers + ecx]
    cmp eax, ecx
    je .vok
    push ecx
    push eax
    push g_s_demover
    call I_Error
.vok:
    movzx ebx, byte [esi+1]         ; skill
    movzx edi, byte [esi+2]         ; episode
    movzx eax, byte [esi+4]
    mov [deathmatch], eax
    movzx eax, byte [esi+5]
    mov [respawnparm], eax
    movzx eax, byte [esi+6]
    mov [fastparm], eax
    movzx eax, byte [esi+7]
    mov [nomonsters], eax
    movzx eax, byte [esi+8]
    mov [consoleplayer], eax
    xor ecx, ecx
.pg: movzx eax, byte [esi+9+ecx]
    mov [playeringame + ecx*4], eax
    inc ecx
    cmp ecx, 4
    jb .pg
    cmp dword [playeringame+4], 0
    je .nonet
    mov dword [netgame], 1
    mov dword [netdemo], 1
.nonet:
    movzx eax, byte [esi+3]
    push eax
    ccall I_Printf, g_s_demostart, dword [g_defdemoname], ebx, edi, eax, dword [gametic]
    pop eax
    lea ecx, [esi+13]
    mov [demo_p], ecx
    mov dword [precache], 0
    ccall G_InitNew, ebx, edi, eax
    mov dword [precache], 1
    mov dword [usergame], 0
    mov dword [demoplayback], 1
    EPILOGUE

; G_ReadDemoTiccmd(ticcmd_t *cmd)
FUNC G_ReadDemoTiccmd
    mov edx, [demo_p]
    cmp edx, [g_demoend]
    jae .end
    cmp byte [edx], DEMOMARKER
    je .end
    mov ecx, [esp+4]
    mov al, [edx]
    mov [ecx+ticcmd_t.forwardmove], al
    mov al, [edx+1]
    mov [ecx+ticcmd_t.sidemove], al
    mov byte [ecx+ticcmd_t.angleturn], 0
    mov al, [edx+2]
    mov [ecx+ticcmd_t.angleturn+1], al
    mov al, [edx+3]
    mov [ecx+ticcmd_t.buttons], al
    add edx, 4
    mov [demo_p], edx
    ret
.end:
    call G_CheckDemoStatus
    ret

; G_CheckDemoStatus() - end of a recording (12 §3.3)
FUNC G_CheckDemoStatus
    cmp dword [demoplayback], 0
    jne .pb
    xor eax, eax
    ret
.pb:
    ccall I_Printf, g_s_demoend, dword [g_defdemoname], dword [gametic], dword [gamestate], dword [gamemap]
    mov eax, [players+player_t.mo]
    xor ecx, ecx
    xor edx, edx
    test eax, eax
    jz .nomo
    mov ecx, [eax+mobj_t.x]
    mov edx, [eax+mobj_t.y]
.nomo:
    ccall I_Printf, g_s_demoend2, dword [prndindex], dword [players+player_t.health], ecx, edx, dword [leveltime]
    cmp dword [singledemo], 0
    je .ns
    call I_Quit
.ns:
    xor eax, eax
    mov [demoplayback], eax
    mov [netdemo], eax
    mov [netgame], eax
    mov [deathmatch], eax
    mov [playeringame+4], eax
    mov [playeringame+8], eax
    mov [playeringame+12], eax
    mov [respawnparm], eax
    mov [fastparm], eax
    mov [nomonsters], eax
    mov [consoleplayer], eax
    call D_AdvanceDemo
    mov eax, 1
    ret

; ---------------------------------------------------------------------------
; save / load requests (12 §4, §6)
; G_SaveGame(int slot, char *description)
FUNC G_SaveGame
    mov eax, [esp+4]
    mov [savegameslot], eax
    ccall strncpy, savedescription, dword [esp+12], 23
    mov byte [savedescription+23], 0
    mov dword [sendsave], 1
    ret

; G_LoadGame(int slot)  (also accepts a name like "doomsav3.dsg")
FUNC G_LoadGame
    mov eax, [esp+4]
    cmp eax, 0x1000
    jb .slot
.find:
    movzx ecx, byte [eax]
    test ecx, ecx
    jz .zero
    sub ecx, '0'
    cmp ecx, 9
    jbe .got
    inc eax
    jmp .find
.zero:
    xor ecx, ecx
.got:
    mov eax, ecx
.slot:
    mov [g_loadslot], eax
    mov dword [gameaction], ga_loadgame
    ret

section .data
align 4
g_actiontab:
    dd g_act_nothing, G_DoLoadLevel, G_DoNewGame, G_DoLoadGame, G_DoSaveGame
    dd G_DoPlayDemo, G_DoCompleted, g_act_victory, G_DoWorldDone, g_act_screenshot
GLOBAL_DATA forwardmove
    dd 0x19, 0x32
GLOBAL_DATA sidemove
    dd 0x18, 0x28
GLOBAL_DATA angleturn
    dd 640, 1280, 320
g_secretreturn: dd 3, 5, 6, 2
; par times x 35 (01 §6.5): pars[4][10], then cpars[32], then MAP33's raw value
g_partab:
    times 10 dd 0
    dd 0, 30*35, 75*35, 120*35, 90*35, 165*35, 180*35, 180*35, 30*35, 165*35
    dd 0, 90*35, 90*35, 90*35, 120*35, 90*35, 360*35, 240*35, 30*35, 170*35
    dd 0, 90*35, 45*35, 90*35, 150*35, 90*35, 90*35, 165*35, 30*35, 135*35
    dd 30*35, 90*35, 120*35, 120*35, 90*35, 150*35, 120*35, 120*35, 270*35, 90*35
    dd 210*35, 150*35, 150*35, 150*35, 210*35, 150*35, 420*35, 150*35, 210*35, 150*35
    dd 240*35, 150*35, 180*35, 150*35, 150*35, 300*35, 330*35, 420*35, 300*35, 180*35
    dd 120*35, 30*35
    dd -168538955
G_PARTAB_N equ ($-g_partab)/4
g_player_names: dd g_s_green, g_s_indigo, g_s_brown, g_s_red
g_s_green:  db "Green: ", 0
g_s_indigo: db "Indigo: ", 0
g_s_brown:  db "Brown: ", 0
g_s_red:    db "Red: ", 0
; demo version byte for each gameversion (index = gameversion)
g_demovers: db 109, 109, 109, 106, 107, 108, 109, 109, 109, 109, 109, 109
g_s_sky1: db "SKY1", 0
g_s_sky2: db "SKY2", 0
g_s_sky3: db "SKY3", 0
g_s_sky4: db "SKY4", 0
g_s_skyflat: db "F_SKY1", 0
g_s_map31: db "map31", 0
g_s_consist: db "consistency failure (%i should be %i)", 0
g_s_dmspots: db "Only %i deathmatch spots, 4 required", 0
g_s_demover: db "Demo is from a different game version!", 10, "(read %d, expected %d)", 0
g_s_demostart: db "G_DoPlayDemo: %s started (skill %d, episode %d, map %d) at gametic %d", 10, 0
g_s_demoend2:  db "  rnd %d health %d x %x y %x leveltime %d", 10, 0
g_s_demoend:   db "G_CheckDemoStatus: %s ended at gametic %d (gamestate %d, map %d)", 10, 0
g_s_levstart:  db "G_DoLoadLevel: episode %d map %d skill %d (gametic %d)", 10, 0
g_s_levend:    db "G_DoCompleted: episode %d map %d leveltime %d (gametic %d)", 10, 0
g_s_shot:      db "screen shot", 10, 0
align 4
GLOBAL_DATA key_right
    dd KEY_RIGHTARROW
GLOBAL_DATA key_left
    dd KEY_LEFTARROW
GLOBAL_DATA key_up
    dd KEY_UPARROW
GLOBAL_DATA key_down
    dd KEY_DOWNARROW
GLOBAL_DATA key_strafeleft
    dd ','
GLOBAL_DATA key_straferight
    dd '.'
GLOBAL_DATA key_fire
    dd KEY_RCTRL
GLOBAL_DATA key_use
    dd ' '
GLOBAL_DATA key_strafe
    dd KEY_RALT
GLOBAL_DATA key_speed
    dd KEY_RSHIFT
GLOBAL_DATA key_pause
    dd KEY_PAUSE
GLOBAL_DATA key_spy
    dd KEY_F12
GLOBAL_DATA key_weapon
    dd '1', '2', '3', '4', '5', '6', '7', '8'
GLOBAL_DATA usemouse
    dd 1
GLOBAL_DATA mousebfire
    dd 0
GLOBAL_DATA mousebstrafe
    dd 1
GLOBAL_DATA mousebforward
    dd 2
GLOBAL_DATA usejoystick
    dd 0
GLOBAL_DATA joybfire
    dd 0
GLOBAL_DATA joybstrafe
    dd 1
GLOBAL_DATA joybuse
    dd 3
GLOBAL_DATA joybspeed
    dd 2
GLOBAL_DATA dclick_use
    dd 1
GLOBAL_DATA precache
    dd 1
GLOBAL_DATA viewactive
    dd 1

section .bss
alignb 4
GLOBAL_DATA gameaction
    resd 1
GLOBAL_DATA gameskill
    resd 1
GLOBAL_DATA gameepisode
    resd 1
GLOBAL_DATA gamemap
    resd 1
GLOBAL_DATA gametic
    resd 1
GLOBAL_DATA consoleplayer
    resd 1
GLOBAL_DATA displayplayer
    resd 1
GLOBAL_DATA players
    resb MAXPLAYERS*player_t_size
GLOBAL_DATA playeringame
    resd MAXPLAYERS
GLOBAL_DATA deathmatch
    resd 1
GLOBAL_DATA netgame
    resd 1
GLOBAL_DATA netdemo
    resd 1
GLOBAL_DATA demoplayback
    resd 1
GLOBAL_DATA demorecording
    resd 1
GLOBAL_DATA singledemo
    resd 1
GLOBAL_DATA timingdemo
    resd 1
GLOBAL_DATA usergame
    resd 1
GLOBAL_DATA paused
    resd 1
GLOBAL_DATA respawnmonsters
    resd 1
GLOBAL_DATA respawnparm
    resd 1
GLOBAL_DATA fastparm
    resd 1
GLOBAL_DATA nomonsters
    resd 1
GLOBAL_DATA totalkills
    resd 1
GLOBAL_DATA totalitems
    resd 1
GLOBAL_DATA totalsecret
    resd 1
GLOBAL_DATA wminfo
    resb wbstartstruct_t_size
GLOBAL_DATA bodyque
    resd BODYQUESIZE
GLOBAL_DATA bodyqueslot
    resd 1
GLOBAL_DATA starttime
    resd 1
GLOBAL_DATA levelstarttic
    resd 1
GLOBAL_DATA sendpause
    resd 1
GLOBAL_DATA sendsave
    resd 1
GLOBAL_DATA savegameslot
    resd 1
GLOBAL_DATA savedescription
    resb 32
GLOBAL_DATA secretexit
    resd 1
GLOBAL_DATA gamekeydown
    resd 256
GLOBAL_DATA turbodetected
    resd MAXPLAYERS
GLOBAL_DATA consistancy
    resw MAXPLAYERS*128
GLOBAL_DATA demobuffer
    resd 1
GLOBAL_DATA demo_p
    resd 1
g_demoend:      resd 1
g_defdemoname:  resd 1
g_d_skill:      resd 1
g_d_episode:    resd 1
g_d_map:        resd 1
g_loadslot:     resd 1
g_turnheld:     resd 1
g_dclicks:      resd 1
g_carry:        resw 2
g_turbomessage: resb 80
section .text
