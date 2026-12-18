; =====================================================================
; game_play.asm -- g_ module, part 2 (g_game.c): G_Ticker, commands,
; G_Responder, new games, levels, reborn, completion, recordings.
; =====================================================================

%define g_DEMOMARKER 0x80
%define g_SLOWTURNTICS 6
%define g_TURBOTHRESHOLD 0x32
%define g_BODYQUESIZE 32

section .data
align 4
; par times (01 §6.5)
g_pars:         dd 30,75,120,90,165,180,180,30,165        ; E1
                dd 90,90,90,120,90,360,240,30,170         ; E2
                dd 90,45,90,150,90,90,165,30,135          ; E3
g_cpars:        dd 30,90,120,120,90,150,120,120,270,90
                dd 210,150,150,150,210,150,420,150,210,150
                dd 240,150,180,150,150,300,330,420,300,180
                dd 120,30
g_chexpars:     dd 120,360,480,200,360
g_plrnames:     dd txt_chat_player_0, txt_chat_player_1, txt_chat_player_2, txt_chat_player_3
g_actiontab:    dq 0, G_DoLoadLevel, G_DoNewGame, G_DoLoadGame, G_DoSaveGame
                dq G_DoPlayDemo, G_DoCompleted, g_DoVictory, G_DoWorldDone, g_DoScreenShot
g_d_skill:      dd 0
g_d_episode:    dd 0
g_d_map:        dd 0
g_carry:        dd 0
dclicktime:     dd 0
dclickstate:    dd 0
dclicks:        dd 0
dclicktime2:    dd 0
dclickstate2:   dd 0
dclicks2:       dd 0
demobuffer:     dd 0
demo_p:         dd 0
demoend:        dd 0
defdemoname:    dd 0
g_s_sky1:       db 'SKY1',0
g_s_sky2:       db 'SKY2',0
g_s_sky3:       db 'SKY3',0
g_s_sky4:       db 'SKY4',0
g_s_fsky1:      db 'F_SKY1',0
g_s_map31:      db 'map31',0
g_s_consist:    db 'consistency failure (%i should be %i)',0
g_s_dmspots:    db 'Only %i deathmatch spots, 4 required',0
g_s_demover:    db 'Demo is from a different game version! (read %i, should be %i)',0
g_s_timed:      db 'timed %i gametics in %i realtics',10,0
g_s_demorec:    db 'Demo %s recorded (%i bytes kept in memory; files are not written)',10,0
g_s_lmp:        db '.lmp',0

section .bss
alignb 4
g_turbomsg:     resb 80
g_errbuf:       resb 160
g_demoname:     resb 80
g_demolump:     resb 16

section .text

; ---------------------------------------------------------------------
; G_Responder(rdi=event) -> eax eaten
; ---------------------------------------------------------------------
G_Responder:
        push    rbx
        mov     rbx, rdi
        ; spy mode
        cmp     dword [gamestate], GS_LEVEL
        jne     .nospy
        cmp     dword [rbx+event.type], ev_keydown
        jne     .nospy
        mov     eax, [rbx+event.data1]
        cmp     eax, [key_spy]
        jne     .nospy
        cmp     dword [singledemo], 0
        jne     .spy
        cmp     dword [deathmatch], 0
        jne     .nospy
.spy:   mov     eax, [displayplayer]
.spyl:  inc     eax
        cmp     eax, MAXPLAYERS
        jne     .spy1
        xor     eax, eax
.spy1:  cmp     dword [playeringame+rax*4], 0
        jne     .spyd
        cmp     eax, [consoleplayer]
        jne     .spyl
.spyd:  mov     [displayplayer], eax
        jmp     .yes
.nospy: ; any other key pops up the menu in demos
        cmp     dword [gameaction], ga_nothing
        jne     .nodemo
        cmp     dword [singledemo], 0
        jne     .nodemo
        cmp     dword [demoplayback], 0
        jne     .indemo
        cmp     dword [gamestate], GS_DEMOSCREEN
        jne     .nodemo
.indemo:
        mov     eax, [rbx+event.type]
        cmp     eax, ev_keydown
        je      .menu
        cmp     eax, ev_mouse
        je      .btn
        cmp     eax, ev_joystick
        jne     .no
.btn:   cmp     dword [rbx+event.data1], 0
        je      .no
.menu:  call    M_StartControlPanel
        jmp     .yes
.nodemo:
        cmp     dword [gamestate], GS_LEVEL
        jne     .nolvl
        mov     rdi, rbx
        call    HU_Responder
        test    eax, eax
        jnz     .yes
        mov     rdi, rbx
        call    ST_Responder
        test    eax, eax
        jnz     .yes
        mov     rdi, rbx
        call    AM_Responder
        test    eax, eax
        jnz     .yes
.nolvl: cmp     dword [gamestate], GS_FINALE
        jne     .nofin
        mov     rdi, rbx
        call    F_Responder
        test    eax, eax
        jnz     .yes
.nofin: mov     eax, [rbx+event.type]
        cmp     eax, ev_keydown
        je      .kd
        cmp     eax, ev_keyup
        je      .ku
        cmp     eax, ev_mouse
        je      .mouse
        cmp     eax, ev_joystick
        je      .joy
        jmp     .no
.kd:    mov     eax, [rbx+event.data1]
        cmp     eax, [key_pause]
        jne     .kd1
        mov     dword [sendpause], 1
        jmp     .yes
.kd1:   cmp     eax, g_NUMKEYS
        jae     .yes
        mov     dword [gamekeydown+rax*4], 1
        jmp     .yes
.ku:    mov     eax, [rbx+event.data1]
        cmp     eax, g_NUMKEYS
        jae     .no
        mov     dword [gamekeydown+rax*4], 0
        jmp     .no
.mouse: mov     eax, [rbx+event.data1]
        mov     ecx, eax
        and     ecx, 1
        mov     [mousebuttons], ecx
        mov     ecx, eax
        shr     ecx, 1
        and     ecx, 1
        mov     [mousebuttons+4], ecx
        shr     eax, 2
        and     eax, 1
        mov     [mousebuttons+8], eax
        mov     ecx, [mouseSensitivity]
        add     ecx, 5
        mov     eax, [rbx+event.data2]
        imul    eax, ecx
        cdq
        mov     r8d, 10
        idiv    r8d
        mov     [mousex], eax
        mov     eax, [rbx+event.data3]
        imul    eax, ecx
        cdq
        idiv    r8d
        mov     [mousey], eax
        jmp     .yes
.joy:   mov     eax, [rbx+event.data1]
        xor     ecx, ecx
.jl:    mov     edx, eax
        shr     edx, cl
        and     edx, 1
        mov     [joybuttons+rcx*4], edx
        inc     ecx
        cmp     ecx, 4
        jb      .jl
        mov     eax, [rbx+event.data2]
        mov     [joyxmove], eax
        mov     eax, [rbx+event.data3]
        mov     [joyymove], eax
.yes:   mov     eax, 1
        pop     rbx
        ret
.no:    xor     eax, eax
        pop     rbx
        ret

; helpers for G_BuildTiccmd: eax = binding -> eax = held (0/1)
g_keyheld:
        cmp     eax, g_NUMKEYS
        jae     .no
        mov     eax, [gamekeydown+rax*4]
        ret
.no:    xor     eax, eax
        ret
g_mbheld:
        cmp     eax, 3
        jae     .no
        mov     eax, [mousebuttons+rax*4]
        ret
.no:    xor     eax, eax
        ret
g_jbheld:
        cmp     eax, 4
        jae     .no
        mov     eax, [joybuttons+rax*4]
        ret
.no:    xor     eax, eax
        ret

; ---------------------------------------------------------------------
; G_BuildTiccmd(rdi=cmd)  (01 §2.5)
; ---------------------------------------------------------------------
G_BuildTiccmd:
        push    rbx
        push    rbp
        push    r12
        push    r13
        push    r14
        push    r15
        mov     rbx, rdi
        mov     qword [rbx], 0
        mov     eax, [maketic]
        and     eax, g_BACKUPTICS-1
        mov     ecx, [consoleplayer]
        shl     ecx, 7
        add     eax, ecx
        mov     eax, [consistancy+rax*4]
        mov     [rbx+ticcmd.consistancy], ax
        ; strafe -> r12d
        mov     eax, [key_strafe]
        call    g_keyheld
        mov     r12d, eax
        mov     eax, [mousebstrafe]
        call    g_mbheld
        or      r12d, eax
        mov     eax, [joybstrafe]
        call    g_jbheld
        or      r12d, eax
        ; speed -> r13d
        mov     eax, [key_speed]
        call    g_keyheld
        mov     r13d, eax
        mov     eax, [joybspeed]
        cmp     eax, 20
        jl      .js
        mov     r13d, 1
        jmp     .jsd
.js:    call    g_jbheld
        or      r13d, eax
.jsd:   xor     r14d, r14d          ; forward
        xor     r15d, r15d          ; side
        ; turnheld
        cmp     dword [joyxmove], 0
        jne     .th
        mov     eax, [key_right]
        call    g_keyheld
        test    eax, eax
        jnz     .th
        mov     eax, [key_left]
        call    g_keyheld
        test    eax, eax
        jnz     .th
        mov     dword [turnheld], 0
        jmp     .th1
.th:    mov     eax, [ticdup]
        add     [turnheld], eax
.th1:   mov     ebp, 2              ; tspeed
        cmp     dword [turnheld], g_SLOWTURNTICS
        jl      .ts
        mov     ebp, r13d
.ts:    test    r12d, r12d
        jz      .turn
        mov     ecx, [sidemove+r13*4]
        mov     eax, [key_right]
        call    g_keyheld
        test    eax, eax
        jz      .s1
        add     r15d, ecx
.s1:    mov     eax, [key_left]
        call    g_keyheld
        test    eax, eax
        jz      .s2
        sub     r15d, ecx
.s2:    cmp     dword [joyxmove], 0
        jle     .s3
        add     r15d, ecx
.s3:    cmp     dword [joyxmove], 0
        jge     .tdone
        sub     r15d, ecx
        jmp     .tdone
.turn:  mov     ecx, [angleturn+rbp*4]
        movsx   edx, word [rbx+ticcmd.angleturn]
        mov     eax, [key_right]
        call    g_keyheld
        test    eax, eax
        jz      .t1
        sub     edx, ecx
.t1:    mov     eax, [key_left]
        call    g_keyheld
        test    eax, eax
        jz      .t2
        add     edx, ecx
.t2:    cmp     dword [joyxmove], 0
        jle     .t3
        sub     edx, ecx
.t3:    cmp     dword [joyxmove], 0
        jge     .t4
        add     edx, ecx
.t4:    mov     [rbx+ticcmd.angleturn], dx
.tdone: mov     ecx, [forwardmove+r13*4]
        mov     eax, [key_up]
        call    g_keyheld
        test    eax, eax
        jz      .f1
        add     r14d, ecx
.f1:    mov     eax, [key_down]
        call    g_keyheld
        test    eax, eax
        jz      .f2
        sub     r14d, ecx
.f2:    cmp     dword [joyymove], 0
        jge     .f3
        add     r14d, ecx
.f3:    cmp     dword [joyymove], 0
        jle     .f4
        sub     r14d, ecx
.f4:    mov     ecx, [sidemove+r13*4]
        mov     eax, [key_straferight]
        call    g_keyheld
        test    eax, eax
        jz      .f5
        add     r15d, ecx
.f5:    mov     eax, [key_strafeleft]
        call    g_keyheld
        test    eax, eax
        jz      .f6
        sub     r15d, ecx
.f6:    call    HU_dequeueChatChar
        mov     [rbx+ticcmd.chatchar], al
        ; fire
        mov     eax, [key_fire]
        call    g_keyheld
        mov     ecx, eax
        mov     eax, [mousebfire]
        call    g_mbheld
        or      ecx, eax
        mov     eax, [joybfire]
        call    g_jbheld
        or      ecx, eax
        jz      .nofire
        or      byte [rbx+ticcmd.buttons], BT_ATTACK
.nofire:
        mov     eax, [key_use]
        call    g_keyheld
        mov     ecx, eax
        mov     eax, [joybuse]
        call    g_jbheld
        or      ecx, eax
        jz      .nouse
        or      byte [rbx+ticcmd.buttons], BT_USE
        mov     dword [dclicks], 0
.nouse: ; weapon keys 1..8
        xor     ecx, ecx
.wk:    cmp     dword [gamekeydown+('1'*4)+rcx*4], 0
        jne     .wfound
        inc     ecx
        cmp     ecx, NUMWEAPONS-1
        jb      .wk
        jmp     .wdone
.wfound:
        shl     ecx, BT_WEAPONSHIFT
        or      ecx, BT_CHANGE
        or      [rbx+ticcmd.buttons], cl
.wdone: ; mouse forward
        mov     eax, [mousebforward]
        call    g_mbheld
        mov     ecx, eax
        test    ecx, ecx
        jz      .mf
        add     r14d, [forwardmove+r13*4]
.mf:    cmp     dword [dclick_use], 0
        je      .dcdone
        ; forward double click (ecx = button state)
        cmp     ecx, [dclickstate]
        je      .dc1e
        cmp     dword [dclicktime], 1
        jle     .dc1e
        mov     [dclickstate], ecx
        test    ecx, ecx
        jz      .dc1a
        inc     dword [dclicks]
.dc1a:  cmp     dword [dclicks], 2
        jne     .dc1b
        or      byte [rbx+ticcmd.buttons], BT_USE
        mov     dword [dclicks], 0
        jmp     .dc2
.dc1b:  mov     dword [dclicktime], 0
        jmp     .dc2
.dc1e:  mov     eax, [ticdup]
        add     [dclicktime], eax
        cmp     dword [dclicktime], 20
        jle     .dc2
        mov     dword [dclicks], 0
        mov     dword [dclickstate], 0
.dc2:   ; strafe double click
        mov     eax, [mousebstrafe]
        call    g_mbheld
        mov     ecx, eax
        mov     eax, [joybstrafe]
        call    g_jbheld
        or      ecx, eax
        cmp     ecx, [dclickstate2]
        je      .dc2e
        cmp     dword [dclicktime2], 1
        jle     .dc2e
        mov     [dclickstate2], ecx
        test    ecx, ecx
        jz      .dc2a
        inc     dword [dclicks2]
.dc2a:  cmp     dword [dclicks2], 2
        jne     .dc2b
        or      byte [rbx+ticcmd.buttons], BT_USE
        mov     dword [dclicks2], 0
        jmp     .dcdone
.dc2b:  mov     dword [dclicktime2], 0
        jmp     .dcdone
.dc2e:  mov     eax, [ticdup]
        add     [dclicktime2], eax
        cmp     dword [dclicktime2], 20
        jle     .dcdone
        mov     dword [dclicks2], 0
        mov     dword [dclickstate2], 0
.dcdone:
        add     r14d, [mousey]
        mov     eax, [mousex]
        test    r12d, r12d
        jz      .mt
        add     eax, eax
        add     r15d, eax
        jmp     .mdone
.mt:    shl     eax, 3
        sub     [rbx+ticcmd.angleturn], ax
.mdone: mov     dword [mousex], 0
        mov     dword [mousey], 0
        ; clamp to MAXPLMOVE = forwardmove[1]
        mov     eax, [forwardmove+4]
        mov     ecx, eax
        neg     ecx
        cmp     r14d, eax
        jle     .c1
        mov     r14d, eax
        jmp     .c2
.c1:    cmp     r14d, ecx
        jge     .c2
        mov     r14d, ecx
.c2:    cmp     r15d, eax
        jle     .c3
        mov     r15d, eax
        jmp     .c4
.c3:    cmp     r15d, ecx
        jge     .c4
        mov     r15d, ecx
.c4:    add     [rbx+ticcmd.forwardmove], r14b
        add     [rbx+ticcmd.sidemove], r15b
        ; special buttons
        cmp     dword [sendpause], 0
        je      .nsp
        mov     dword [sendpause], 0
        mov     byte [rbx+ticcmd.buttons], BT_SPECIAL|BTS_PAUSE
.nsp:   cmp     dword [sendsave], 0
        je      .nss
        mov     dword [sendsave], 0
        mov     eax, [savegameslot]
        shl     eax, BTS_SAVESHIFT
        or      eax, BT_SPECIAL|BTS_SAVEGAME
        mov     [rbx+ticcmd.buttons], al
.nss:   ; coarse turning while recording (01 §2.5 step 14)
        cmp     dword [demorecording], 0
        je      .ret
        movzx   eax, word [rbx+ticcmd.angleturn]
        add     eax, [g_carry]
        and     eax, 0xffff         ; desired (16 bits)
        lea     ecx, [rax+128]
        and     ecx, 0xff00
        mov     [rbx+ticcmd.angleturn], cx
        sub     eax, ecx
        movsx   eax, ax
        mov     [g_carry], eax
.ret:   pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbp
        pop     rbx
        ret

; ---------------------------------------------------------------------
; G_Ticker  (01 §3.1)
; ---------------------------------------------------------------------
G_Ticker:
        push    rbx
        push    r12
        push    r13
        ; reborns
        xor     ebx, ebx
.rb:    cmp     dword [playeringame+rbx*4], 0
        je      .rbn
        mov     edi, ebx
        call    g_playerptr
        cmp     dword [rax+player.playerstate], PST_REBORN
        jne     .rbn
        mov     edi, ebx
        call    G_DoReborn
.rbn:   inc     ebx
        cmp     ebx, MAXPLAYERS
        jb      .rb
        ; pending changes
.act:   mov     eax, [gameaction]
        test    eax, eax
        jz      .cmds
        cmp     eax, ga_screenshot
        jbe     .act1
        mov     dword [gameaction], ga_nothing
        jmp     .cmds
.act1:  call    [g_actiontab+rax*8]
        jmp     .act
.cmds:  call    g_gameticdiv
        and     eax, g_BACKUPTICS-1
        mov     r12d, eax           ; buf
        xor     ebx, ebx
.cl:    cmp     dword [playeringame+rbx*4], 0
        je      .cn
        mov     edi, ebx
        call    g_playerptr
        mov     r13, rax
        mov     eax, ebx
        shl     eax, 7
        add     eax, r12d
        mov     rax, [netcmds+rax*8]
        mov     [r13+player.cmd], rax
        cmp     dword [demoplayback], 0
        je      .nrd
        lea     rdi, [r13+player.cmd]
        call    G_ReadDemoTiccmd
.nrd:   cmp     dword [demorecording], 0
        je      .nwr
        lea     rdi, [r13+player.cmd]
        call    G_WriteDemoTiccmd
.nwr:   ; turbo warning
        movsx   eax, byte [r13+player.cmd+ticcmd.forwardmove]
        cmp     eax, g_TURBOTHRESHOLD
        jle     .tb1
        mov     dword [turbodetected+rbx*4], 1
.tb1:   mov     eax, [gametic]
        test    eax, 31
        jnz     .tb2
        shr     eax, 5
        and     eax, 3
        cmp     eax, ebx
        jne     .tb2
        cmp     dword [turbodetected+rbx*4], 0
        je      .tb2
        mov     eax, [g_plrnames+rbx*4]
        mov     edx, [rax]
        mov     esi, [txt_turbo]
        mov     rdi, g_turbomsg
        call    g_format
        mov     edi, [consoleplayer]
        call    g_playerptr
        mov     dword [rax+player.message], g_turbomsg
        mov     dword [turbodetected+rbx*4], 0
.tb2:   ; consistency
        cmp     dword [netgame], 0
        je      .cn
        cmp     dword [demoplayback], 0
        jne     .cn
        mov     eax, [gametic]
        cdq
        idiv    dword [ticdup]
        test    edx, edx
        jnz     .cn
        mov     eax, ebx
        shl     eax, 7
        add     eax, r12d
        lea     r8, [consistancy+rax*4]
        cmp     dword [gametic], g_BACKUPTICS
        jle     .cs
        movzx   edx, byte [r13+player.cmd+ticcmd.consistancy]
        mov     ecx, [r8]
        cmp     edx, ecx
        je      .cs
        mov     rdi, g_errbuf
        mov     rsi, g_s_consist
        call    g_format
        mov     rdi, rax
        call    I_Error
.cs:    mov     eax, [r13+player.mo]
        test    eax, eax
        jz      .csr
        mov     eax, [rax+mobj.x]
        jmp     .css
.csr:   mov     eax, [rndindex]
.css:   and     eax, 0xff
        mov     [r8], eax
.cn:    inc     ebx
        cmp     ebx, MAXPLAYERS
        jb      .cl
        ; pause and save buttons
        xor     ebx, ebx
.sl:    cmp     dword [playeringame+rbx*4], 0
        je      .sn
        mov     edi, ebx
        call    g_playerptr
        movzx   ecx, byte [rax+player.cmd+ticcmd.buttons]
        test    ecx, BT_SPECIAL
        jz      .sn
        mov     eax, ecx
        and     eax, BT_SPECIALMASK
        cmp     eax, BTS_PAUSE
        jne     .sv
        xor     dword [paused], 1
        jz      .unp
        call    S_PauseSound
        jmp     .sn
.unp:   call    S_ResumeSound
        jmp     .sn
.sv:    cmp     eax, BTS_SAVEGAME
        jne     .sn
        cmp     byte [savedescription], 0
        jne     .sv1
        mov     esi, [txt_save_name_in_network_game]
        mov     rdi, savedescription
        mov     edx, 24
        call    g_strncpy
        mov     edi, ebx
        call    g_playerptr
        movzx   ecx, byte [rax+player.cmd+ticcmd.buttons]
.sv1:   and     ecx, BTS_SAVEMASK
        shr     ecx, BTS_SAVESHIFT
        mov     [savegameslot], ecx
        mov     dword [gameaction], ga_savegame
.sn:    inc     ebx
        cmp     ebx, MAXPLAYERS
        jb      .sl
        ; main actions
        mov     eax, [gamestate]
        cmp     eax, GS_LEVEL
        je      .lvl
        cmp     eax, GS_INTERMISSION
        je      .wi
        cmp     eax, GS_FINALE
        je      .fi
        cmp     eax, GS_DEMOSCREEN
        jne     .ret
        call    D_PageTicker
        jmp     .ret
.wi:    call    WI_Ticker
        jmp     .ret
.fi:    call    F_Ticker
        jmp     .ret
.lvl:   call    P_Ticker
        call    dbg_trace
        call    ST_Ticker
        call    AM_Ticker
        call    HU_Ticker
.ret:   pop     r13
        pop     r12
        pop     rbx
        ret

; g_strncpy(rdi=dest, rsi=src, edx=max incl. zero): copies, zero-terminates
g_strncpy:
        test    rsi, rsi
        jz      .z
.l:     cmp     edx, 1
        jle     .z
        mov     al, [rsi]
        test    al, al
        jz      .z
        mov     [rdi], al
        inc     rdi
        inc     rsi
        dec     edx
        jmp     .l
.z:     mov     byte [rdi], 0
        ret

g_DoVictory:
        mov     dword [gameaction], ga_nothing
        jmp     F_StartFinale

g_DoScreenShot:
        call    M_ScreenShot
        mov     dword [gameaction], ga_nothing
        ret

G_ScreenShot:
        mov     dword [gameaction], ga_screenshot
        ret

; ---------------------------------------------------------------------
; players
; ---------------------------------------------------------------------
; G_PlayerFinishLevel(edi=player)
G_PlayerFinishLevel:
        call    g_playerptr
        lea     rdi, [rax+player.powers]
        mov     ecx, NUMPOWERS+NUMCARDS     ; powers and cards are adjacent
        xor     edx, edx
.z:     mov     [rdi], edx
        add     rdi, 4
        dec     ecx
        jnz     .z
        mov     ecx, [rax+player.mo]
        test    ecx, ecx
        jz      .nm
        and     dword [rcx+mobj.flags], ~MF_SHADOW
.nm:    mov     [rax+player.extralight], edx
        mov     [rax+player.fixedcolormap], edx
        mov     [rax+player.damagecount], edx
        mov     [rax+player.bonuscount], edx
        ret

; G_PlayerReborn(edi=player)  (04 §7.4)
G_PlayerReborn:
        push    rbx
        sub     rsp, 32
        call    g_playerptr
        mov     rbx, rax
        mov     rax, [rbx+player.frags]
        mov     [rsp], rax
        mov     rax, [rbx+player.frags+8]
        mov     [rsp+8], rax
        mov     eax, [rbx+player.killcount]
        mov     [rsp+16], eax
        mov     eax, [rbx+player.itemcount]
        mov     [rsp+20], eax
        mov     eax, [rbx+player.secretcount]
        mov     [rsp+24], eax
        mov     rdi, rbx
        mov     ecx, player_size
        xor     eax, eax
        rep     stosb
        mov     rax, [rsp]
        mov     [rbx+player.frags], rax
        mov     rax, [rsp+8]
        mov     [rbx+player.frags+8], rax
        mov     eax, [rsp+16]
        mov     [rbx+player.killcount], eax
        mov     eax, [rsp+20]
        mov     [rbx+player.itemcount], eax
        mov     eax, [rsp+24]
        mov     [rbx+player.secretcount], eax
        mov     dword [rbx+player.usedown], 1
        mov     dword [rbx+player.attackdown], 1
        mov     dword [rbx+player.playerstate], PST_LIVE
        mov     dword [rbx+player.health], 100
        mov     dword [rbx+player.readyweapon], wp_pistol
        mov     dword [rbx+player.pendingweapon], wp_pistol
        mov     dword [rbx+player.weaponowned+wp_fist*4], 1
        mov     dword [rbx+player.weaponowned+wp_pistol*4], 1
        mov     dword [rbx+player.ammo+am_clip*4], 50
        xor     ecx, ecx
.ma:    mov     eax, [maxammo+rcx*4]
        mov     [rbx+player.maxammo+rcx*4], eax
        inc     ecx
        cmp     ecx, NUMAMMO
        jb      .ma
        add     rsp, 32
        pop     rbx
        ret

; G_CheckSpot(edi=playernum, rsi=mapthing) -> eax  (04 §7.2, §7.3)
G_CheckSpot:
        push    rbx
        push    r12
        push    r13
        push    r14
        push    r15
        mov     ebx, edi
        mov     r12, rsi
        call    g_playerptr
        mov     r13d, [rax+player.mo]
        test    r13d, r13d
        jnz     .normal
        ; first spawn of the level
        mov     r14d, [r12+mapthing.x]
        shl     r14d, FRACBITS
        mov     r15d, [r12+mapthing.y]
        shl     r15d, FRACBITS
        xor     ecx, ecx
.fl:    cmp     ecx, ebx
        jge     .yes
        cmp     dword [playeringame+rcx*4], 0
        je      .fn
        imul    eax, ecx, player_size
        mov     eax, [players+rax+player.mo]
        test    eax, eax
        jz      .fn
        cmp     [rax+mobj.x], r14d
        jne     .fn
        cmp     [rax+mobj.y], r15d
        je      .no
.fn:    inc     ecx
        jmp     .fl
.normal:
        mov     r14d, [r12+mapthing.x]
        shl     r14d, FRACBITS
        mov     r15d, [r12+mapthing.y]
        shl     r15d, FRACBITS
        mov     edi, r13d
        mov     esi, r14d
        mov     edx, r15d
        call    P_CheckPosition
        test    eax, eax
        jz      .no
        ; body queue
        mov     eax, [bodyqueslot]
        cmp     eax, g_BODYQUESIZE
        jl      .nf
        and     eax, g_BODYQUESIZE-1
        mov     edi, [bodyque+rax*4]
        call    P_RemoveMobj
.nf:    mov     eax, [bodyqueslot]
        and     eax, g_BODYQUESIZE-1
        mov     [bodyque+rax*4], r13d
        inc     dword [bodyqueslot]
        ; teleport fog
        mov     edi, r14d
        mov     esi, r15d
        call    R_PointInSubsector
        mov     eax, [rax+subsector.sector]
        mov     r13d, [rax+sector.floorheight]
        mov     eax, [r12+mapthing.angle]
        xor     edx, edx
        mov     ecx, 45
        div     ecx
        imul    eax, eax, ANG45
        sar     eax, ANGLETOFINESHIFT
        movsxd  rax, eax
        mov     edx, [finesine+2048*4+rax*4]    ; finecosine[an] (signed index, DOS behaviour)
        mov     eax, [finesine+rax*4]
        imul    edx, edx, 20
        add     edx, r14d
        imul    eax, eax, 20
        add     eax, r15d
        mov     edi, edx
        mov     esi, eax
        mov     edx, r13d
        mov     ecx, g_MT_TFOG
        call    P_SpawnMobj
        mov     r13, rax
        mov     edi, [consoleplayer]
        call    g_playerptr
        cmp     dword [rax+player.viewz], 1
        je      .yes
        mov     rdi, r13
        mov     esi, g_sfx_telept
        call    S_StartSound
.yes:   mov     eax, 1
        jmp     .ret
.no:    xor     eax, eax
.ret:   pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; G_DeathMatchSpawnPlayer(edi=playernum)
G_DeathMatchSpawnPlayer:
        push    rbx
        push    r12
        push    r13
        push    r14
        mov     ebx, edi
        mov     eax, [deathmatch_p]
        sub     eax, deathmatchstarts
        xor     edx, edx
        mov     ecx, mapthing_size
        div     ecx
        mov     r12d, eax           ; selections
        cmp     r12d, 4
        jge     .ok
        mov     edx, r12d
        mov     rdi, g_errbuf
        mov     rsi, g_s_dmspots
        call    g_format
        mov     rdi, rax
        call    I_Error
.ok:    xor     r13d, r13d
.l:     call    P_Random
        xor     edx, edx
        div     r12d
        imul    r14d, edx, mapthing_size
        add     r14, deathmatchstarts
        mov     edi, ebx
        mov     rsi, r14
        call    G_CheckSpot
        test    eax, eax
        jz      .n
        lea     eax, [rbx+1]
        mov     [r14+mapthing.type], eax
        mov     rdi, r14
        call    P_SpawnPlayer
        jmp     .ret
.n:     inc     r13d
        cmp     r13d, 20
        jl      .l
        imul    eax, ebx, mapthing_size
        lea     rdi, [playerstarts+rax]
        call    P_SpawnPlayer
.ret:   pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; G_DoReborn(edi=playernum)  (01 §5.1, 04 §7.2)
G_DoReborn:
        cmp     dword [netgame], 0
        jne     .net
        mov     dword [gameaction], ga_loadlevel
        ret
.net:   push    rbx
        push    r12
        mov     ebx, edi
        call    g_playerptr
        mov     ecx, [rax+player.mo]
        test    ecx, ecx
        jz      .nm
        mov     dword [rcx+mobj.player], 0
.nm:    cmp     dword [deathmatch], 0
        je      .coop
        mov     edi, ebx
        call    G_DeathMatchSpawnPlayer
        jmp     .ret
.coop:  imul    eax, ebx, mapthing_size
        lea     rsi, [playerstarts+rax]
        mov     edi, ebx
        call    G_CheckSpot
        test    eax, eax
        jz      .others
        imul    eax, ebx, mapthing_size
        lea     rdi, [playerstarts+rax]
        call    P_SpawnPlayer
        jmp     .ret
.others:
        xor     r12d, r12d
.ol:    imul    eax, r12d, mapthing_size
        lea     rsi, [playerstarts+rax]
        mov     edi, ebx
        call    G_CheckSpot
        test    eax, eax
        jz      .on
        imul    eax, r12d, mapthing_size
        lea     rdi, [playerstarts+rax]
        lea     ecx, [rbx+1]
        mov     [rdi+mapthing.type], ecx
        call    P_SpawnPlayer
        imul    eax, r12d, mapthing_size
        lea     ecx, [r12+1]
        mov     [playerstarts+rax+mapthing.type], ecx
        jmp     .ret
.on:    inc     r12d
        cmp     r12d, MAXPLAYERS
        jb      .ol
        imul    eax, ebx, mapthing_size
        lea     rdi, [playerstarts+rax]
        call    P_SpawnPlayer
.ret:   pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; new games and levels
; ---------------------------------------------------------------------
; g_SetSky: skytexture by mode, episode and map (01 §4.1 step 10)
g_SetSky:
        mov     rdi, g_s_sky1
        cmp     dword [gamemode], commercial
        jne     .d1
        mov     eax, [gamemap]
        cmp     eax, 12
        jl      .set
        mov     rdi, g_s_sky2
        cmp     eax, 21
        jl      .set
        mov     rdi, g_s_sky3
        jmp     .set
.d1:    mov     eax, [gameepisode]
        cmp     eax, 2
        jne     .e3
        mov     rdi, g_s_sky2
.e3:    cmp     eax, 3
        jne     .e4
        mov     rdi, g_s_sky3
.e4:    cmp     eax, 4
        jne     .set
        mov     rdi, g_s_sky4
.set:   call    R_TextureNumForName
        mov     [skytexture], eax
        ret

; G_DeferedInitNew(edi=skill, esi=episode, edx=map)
G_DeferedInitNew:
        mov     [g_d_skill], edi
        mov     [g_d_episode], esi
        mov     [g_d_map], edx
        mov     dword [gameaction], ga_newgame
        ret

G_DoNewGame:
        xor     eax, eax
        mov     [demoplayback], eax
        mov     [netdemo], eax
        mov     [netgame], eax
        mov     [deathmatch], eax
        mov     [playeringame+4], eax
        mov     [playeringame+8], eax
        mov     [playeringame+12], eax
        mov     [respawnparm], eax
        mov     [fastparm], eax
        mov     [nomonsters], eax
        mov     [consoleplayer], eax
        mov     edi, [g_d_skill]
        mov     esi, [g_d_episode]
        mov     edx, [g_d_map]
        call    G_InitNew
        mov     dword [gameaction], ga_nothing
        ret

; G_InitNew(edi=skill, esi=episode, edx=map)  (01 §4.1)
G_InitNew:
        push    rbx
        push    r12
        push    r13
        mov     ebx, edi
        mov     r12d, esi
        mov     r13d, edx
        cmp     dword [paused], 0
        je      .np
        mov     dword [paused], 0
        call    S_ResumeSound
.np:    cmp     ebx, sk_nightmare
        jle     .sk
        mov     ebx, sk_nightmare
.sk:    cmp     dword [gameversion], exe_ultimate
        jl      .old
        test    r12d, r12d
        jnz     .ep
        mov     r12d, 4
        jmp     .ep
.old:   cmp     r12d, 1
        jge     .o1
        mov     r12d, 1
.o1:    cmp     r12d, 3
        jle     .ep
        mov     r12d, 3
.ep:    cmp     dword [gamemode], shareware
        jne     .ep2
        cmp     r12d, 1
        jle     .ep2
        mov     r12d, 1
.ep2:   cmp     r13d, 1
        jge     .m1
        mov     r13d, 1
.m1:    cmp     dword [gamemode], commercial
        je      .m2
        cmp     r13d, 9
        jle     .m2
        mov     r13d, 9
.m2:    call    M_ClearRandom
        xor     eax, eax
        cmp     ebx, sk_nightmare
        je      .rs
        cmp     dword [respawnparm], 0
        je      .rs0
.rs:    mov     eax, 1
.rs0:   mov     [respawnmonsters], eax
        ; fast monsters (01 §4.4)
        cmp     dword [fastparm], 0
        jne     .fast
        cmp     ebx, sk_nightmare
        jne     .slowq
        cmp     dword [gameskill], sk_nightmare
        jne     .fast
        jmp     .fdone
.slowq: cmp     dword [gameskill], sk_nightmare
        jne     .fdone
        mov     ecx, 477
.sl:    imul    eax, ecx, state_t_size
        shl     dword [states+rax+state_t.tics], 1
        inc     ecx
        cmp     ecx, 489
        jle     .sl
        mov     dword [mobjinfo+16*mobjinfo_t_size+mobjinfo_t.speed], 15*FRACUNIT
        mov     dword [mobjinfo+32*mobjinfo_t_size+mobjinfo_t.speed], 10*FRACUNIT
        mov     dword [mobjinfo+31*mobjinfo_t_size+mobjinfo_t.speed], 10*FRACUNIT
        jmp     .fdone
.fast:  mov     ecx, 477
.fl:    imul    eax, ecx, state_t_size
        sar     dword [states+rax+state_t.tics], 1
        inc     ecx
        cmp     ecx, 489
        jle     .fl
        mov     dword [mobjinfo+16*mobjinfo_t_size+mobjinfo_t.speed], 20*FRACUNIT
        mov     dword [mobjinfo+32*mobjinfo_t_size+mobjinfo_t.speed], 20*FRACUNIT
        mov     dword [mobjinfo+31*mobjinfo_t_size+mobjinfo_t.speed], 20*FRACUNIT
.fdone: xor     ecx, ecx
.rb:    imul    eax, ecx, player_size
        mov     dword [players+rax+player.playerstate], PST_REBORN
        inc     ecx
        cmp     ecx, MAXPLAYERS
        jb      .rb
        mov     dword [usergame], 1
        mov     dword [paused], 0
        mov     dword [demoplayback], 0
        mov     dword [automapactive], 0
        mov     dword [viewactive], 1
        mov     [gameepisode], r12d
        mov     [gamemap], r13d
        mov     [gameskill], ebx
        call    g_SetSky
        pop     r13
        pop     r12
        pop     rbx
        jmp     G_DoLoadLevel

; G_DoLoadLevel  (01 §4.2)
G_DoLoadLevel:
        mov     rdi, g_s_fsky1
        call    R_FlatNumForName
        mov     [skyflatnum], eax
        mov     eax, [gameversion]
        cmp     eax, exe_final2
        je      .sky
        cmp     eax, exe_chex
        jne     .nsky
.sky:   call    g_SetSky
.nsky:  mov     eax, [gametic]
        mov     [levelstarttic], eax
        cmp     dword [wipegamestate], GS_LEVEL
        jne     .nw
        mov     dword [wipegamestate], -1
.nw:    mov     dword [gamestate], GS_LEVEL
        xor     ecx, ecx
.pl:    imul    eax, ecx, player_size
        cmp     dword [playeringame+rcx*4], 0
        je      .pf
        cmp     dword [players+rax+player.playerstate], PST_DEAD
        jne     .pf
        mov     dword [players+rax+player.playerstate], PST_REBORN
.pf:    xor     edx, edx
        mov     [players+rax+player.frags], edx
        mov     [players+rax+player.frags+4], edx
        mov     [players+rax+player.frags+8], edx
        mov     [players+rax+player.frags+12], edx
        mov     [turbodetected+rcx*4], edx
        inc     ecx
        cmp     ecx, MAXPLAYERS
        jb      .pl
        mov     edi, [gameepisode]
        mov     esi, [gamemap]
        xor     edx, edx
        mov     ecx, [gameskill]
        call    P_SetupLevel
        mov     eax, [consoleplayer]
        mov     [displayplayer], eax
        call    I_GetTime
        mov     [starttime], eax
        xor     eax, eax
        mov     [gameaction], eax
        mov     rdi, gamekeydown
        mov     ecx, g_NUMKEYS
        rep     stosd
        mov     [joyxmove], eax
        mov     [joyymove], eax
        mov     [mousex], eax
        mov     [mousey], eax
        mov     [sendpause], eax
        mov     [sendsave], eax
        mov     [paused], eax
        mov     [mousebuttons], eax
        mov     [mousebuttons+4], eax
        mov     [mousebuttons+8], eax
        mov     [joybuttons], eax
        mov     [joybuttons+4], eax
        mov     [joybuttons+8], eax
        mov     [joybuttons+12], eax
        ret

; ---------------------------------------------------------------------
; finishing levels (01 §6)
; ---------------------------------------------------------------------
G_ExitLevel:
        mov     dword [secretexit], 0
        mov     dword [gameaction], ga_completed
        ret

G_SecretExitLevel:
        mov     dword [secretexit], 1
        cmp     dword [gamemode], commercial
        jne     .s
        mov     rdi, g_s_map31
        call    W_CheckNumForName
        test    eax, eax
        jns     .s
        mov     dword [secretexit], 0
.s:     mov     dword [gameaction], ga_completed
        ret

G_DoCompleted:
        push    rbx
        mov     rdi, dbg_s_done
        call    dbg_state
        mov     dword [gameaction], ga_nothing
        xor     ebx, ebx
.fl:    cmp     dword [playeringame+rbx*4], 0
        je      .fn
        mov     edi, ebx
        call    G_PlayerFinishLevel
.fn:    inc     ebx
        cmp     ebx, MAXPLAYERS
        jb      .fl
        cmp     dword [automapactive], 0
        je      .nam
        call    AM_Stop
.nam:   cmp     dword [gamemode], commercial
        je      .info
        mov     eax, [gamemap]
        cmp     dword [gameversion], exe_chex
        jne     .nchex
        cmp     eax, 5
        je      .victory
        jmp     .info
.nchex: cmp     eax, 8
        je      .victory
        cmp     eax, 9
        jne     .info
        xor     ecx, ecx
.ds:    imul    eax, ecx, player_size
        mov     dword [players+rax+player.didsecret], 1
        inc     ecx
        cmp     ecx, MAXPLAYERS
        jb      .ds
.info:  mov     edi, [consoleplayer]
        call    g_playerptr
        mov     eax, [rax+player.didsecret]
        mov     [wminfo+wbstart.didsecret], eax
        mov     eax, [gameepisode]
        dec     eax
        mov     [wminfo+wbstart.epsd], eax
        mov     eax, [gamemap]
        dec     eax
        mov     [wminfo+wbstart.last], eax
        mov     eax, [gamemap]
        cmp     dword [gamemode], commercial
        jne     .nd1
        cmp     dword [secretexit], 0
        je      .cnorm
        cmp     eax, 15
        jne     .cs31
        mov     dword [wminfo+wbstart.next], 30
        jmp     .stats
.cs31:  cmp     eax, 31
        jne     .stats
        mov     dword [wminfo+wbstart.next], 31
        jmp     .stats
.cnorm: cmp     eax, 31
        je      .c15
        cmp     eax, 32
        je      .c15
        mov     [wminfo+wbstart.next], eax
        jmp     .stats
.c15:   mov     dword [wminfo+wbstart.next], 15
        jmp     .stats
.nd1:   cmp     dword [secretexit], 0
        je      .dnorm
        mov     dword [wminfo+wbstart.next], 8
        jmp     .stats
.dnorm: cmp     eax, 9
        jne     .dnext
        mov     ecx, [gameepisode]
        mov     edx, 3
        cmp     ecx, 1
        je      .dset
        mov     edx, 5
        cmp     ecx, 2
        je      .dset
        mov     edx, 6
        cmp     ecx, 3
        je      .dset
        mov     edx, 2
        cmp     ecx, 4
        jne     .stats
.dset:  mov     [wminfo+wbstart.next], edx
        jmp     .stats
.dnext: mov     [wminfo+wbstart.next], eax
.stats: mov     eax, [totalkills]
        mov     [wminfo+wbstart.maxkills], eax
        mov     eax, [totalitems]
        mov     [wminfo+wbstart.maxitems], eax
        mov     eax, [totalsecret]
        mov     [wminfo+wbstart.maxsecret], eax
        mov     dword [wminfo+wbstart.maxfrags], 0
        ; par time
        xor     eax, eax
        mov     ecx, [gamemap]
        cmp     dword [gamemode], commercial
        jne     .pd1
        cmp     ecx, 33
        jne     .pc
        mov     eax, -168538955
        jmp     .pset
.pc:    cmp     ecx, 1
        jl      .pset
        cmp     ecx, 32
        jg      .pset
        mov     eax, [g_cpars+rcx*4-4]
        jmp     .pmul
.pd1:   mov     edx, [gameepisode]
        cmp     dword [gameversion], exe_chex
        jne     .pd2
        cmp     edx, 1
        jne     .pset
        cmp     ecx, 1
        jl      .pset
        cmp     ecx, 5
        jg      .pset
        mov     eax, [g_chexpars+rcx*4-4]
        jmp     .pmul
.pd2:   cmp     ecx, 1
        jl      .pset
        cmp     ecx, 9
        jg      .pset
        cmp     edx, 4
        jne     .pd3
        mov     eax, [g_cpars+rcx*4]
        jmp     .pmul
.pd3:   cmp     edx, 1
        jl      .pset
        cmp     edx, 3
        jg      .pset
        imul    edx, edx, 9
        add     edx, ecx
        mov     eax, [g_pars+rdx*4-40]
.pmul:  imul    eax, eax, TICRATE
.pset:  mov     [wminfo+wbstart.partime], eax
        mov     eax, [consoleplayer]
        mov     [wminfo+wbstart.pnum], eax
        xor     ecx, ecx
.wp:    imul    edx, ecx, wbplayer_size
        lea     rdx, [wminfo+wbstart.plyr+rdx]
        imul    eax, ecx, player_size
        lea     rax, [players+rax]
        mov     r8d, [playeringame+rcx*4]
        mov     [rdx+wbplayer.in], r8d
        mov     r8d, [rax+player.killcount]
        mov     [rdx+wbplayer.skills], r8d
        mov     r8d, [rax+player.itemcount]
        mov     [rdx+wbplayer.sitems], r8d
        mov     r8d, [rax+player.secretcount]
        mov     [rdx+wbplayer.ssecret], r8d
        mov     r8d, [leveltime]
        mov     [rdx+wbplayer.stime], r8d
        mov     r8, [rax+player.frags]
        mov     [rdx+wbplayer.frags], r8
        mov     r8, [rax+player.frags+8]
        mov     [rdx+wbplayer.frags+8], r8
        inc     ecx
        cmp     ecx, MAXPLAYERS
        jb      .wp
        mov     dword [gamestate], GS_INTERMISSION
        mov     dword [viewactive], 0
        mov     dword [automapactive], 0
        mov     rdi, wminfo
        pop     rbx
        jmp     WI_Start
.victory:
        mov     dword [gameaction], ga_victory
        pop     rbx
        ret

; G_WorldDone (01 §6.4)
G_WorldDone:
        mov     dword [gameaction], ga_worlddone
        cmp     dword [secretexit], 0
        je      .ns
        mov     edi, [consoleplayer]
        call    g_playerptr
        mov     dword [rax+player.didsecret], 1
.ns:    cmp     dword [gamemode], commercial
        jne     .r
        mov     eax, [gamemap]
        cmp     eax, 15
        je      .sec
        cmp     eax, 31
        je      .sec
        cmp     eax, 6
        je      .fin
        cmp     eax, 11
        je      .fin
        cmp     eax, 20
        je      .fin
        cmp     eax, 30
        je      .fin
.r:     ret
.sec:   cmp     dword [secretexit], 0
        je      .r
.fin:   mov     dword [gameaction], ga_nothing
        jmp     F_StartFinale

G_DoWorldDone:
        mov     dword [gamestate], GS_LEVEL
        mov     eax, [wminfo+wbstart.next]
        inc     eax
        mov     [gamemap], eax
        call    G_DoLoadLevel
        mov     dword [gameaction], ga_nothing
        mov     dword [viewactive], 1
        ret

; ---------------------------------------------------------------------
; recordings (chapter 12)
; ---------------------------------------------------------------------
; g_VersionCode -> eax: version number written/expected
g_VersionCode:
        mov     eax, [gameversion]
        mov     ecx, 106
        cmp     eax, exe_doom_1_666
        je      .r
        mov     ecx, 107
        cmp     eax, exe_doom_1_7
        je      .r
        mov     ecx, 108
        cmp     eax, exe_doom_1_8
        je      .r
        mov     ecx, 109
.r:     mov     eax, ecx
        ret

; g_DemoLumpName(rdi=name) -> rax = lump name (".lmp" removed, max 8 chars)
g_DemoLumpName:
        push    rbx
        mov     rbx, rdi
        call    g_strlen
        mov     ecx, eax
        cmp     ecx, 4
        jl      .cp
        mov     edx, [rbx+rcx-4]
        or      edx, 0x20202000     ; lower-case "lmp" (keeps '.')
        cmp     edx, '.lmp'
        jne     .cp
        sub     ecx, 4
.cp:    cmp     ecx, 8
        jle     .c1
        mov     ecx, 8
.c1:    xor     edx, edx
.cl:    cmp     edx, ecx
        jge     .z
        mov     al, [rbx+rdx]
        mov     [g_demolump+rdx], al
        inc     edx
        jmp     .cl
.z:     mov     byte [g_demolump+rdx], 0
        mov     rax, g_demolump
        pop     rbx
        ret

; G_DeferedPlayDemo(rdi=name)
G_DeferedPlayDemo:
        mov     [defdemoname], edi
        mov     dword [gameaction], ga_playdemo
        ret

; G_TimeDemo(rdi=name)
G_TimeDemo:
        mov     [defdemoname], edi
        mov     dword [timingdemo], 1
        mov     dword [singletics], 1
        mov     dword [gameaction], ga_playdemo
        ret

; G_DoPlayDemo (12 §3.1)
G_DoPlayDemo:
        push    rbx
        push    r12
        push    r13
        push    r14
        mov     dword [gameaction], ga_nothing
        mov     edi, [defdemoname]
        call    W_GetNumForName
        mov     ebx, eax
        mov     edi, ebx
        call    W_LumpLength
        mov     r12d, eax
        mov     edi, ebx
        call    W_CacheLumpNum
        mov     [demobuffer], eax
        add     r12d, eax
        mov     [demoend], r12d
        mov     rbx, rax
        movzx   eax, byte [rbx]
        cmp     dword [gameversion], exe_doom_1_2
        jne     .normal
        cmp     eax, 4
        ja      .normal
        ; short header (16 §16.5.18)
        movzx   r12d, byte [rbx]
        movzx   r13d, byte [rbx+1]
        movzx   r14d, byte [rbx+2]
        xor     eax, eax
        mov     [deathmatch], eax
        mov     [respawnparm], eax
        mov     [fastparm], eax
        mov     [nomonsters], eax
        mov     [consoleplayer], eax
        add     rbx, 3
        jmp     .pl
.normal:
        mov     r12d, eax
        call    g_VersionCode
        cmp     r12d, eax
        je      .vok
        mov     edx, r12d
        mov     ecx, eax
        mov     rdi, g_errbuf
        mov     rsi, g_s_demover
        call    g_format
        mov     rdi, rax
        call    I_Error
.vok:   movzx   r12d, byte [rbx+1]
        movzx   r13d, byte [rbx+2]
        movzx   r14d, byte [rbx+3]
        movzx   eax, byte [rbx+4]
        mov     [deathmatch], eax
        movzx   eax, byte [rbx+5]
        mov     [respawnparm], eax
        movzx   eax, byte [rbx+6]
        mov     [fastparm], eax
        movzx   eax, byte [rbx+7]
        mov     [nomonsters], eax
        movzx   eax, byte [rbx+8]
        mov     [consoleplayer], eax
        add     rbx, 9
.pl:    xor     ecx, ecx
.pll:   movzx   eax, byte [rbx+rcx]
        mov     [playeringame+rcx*4], eax
        inc     ecx
        cmp     ecx, MAXPLAYERS
        jb      .pll
        add     rbx, 4
        mov     [demo_p], ebx
        cmp     dword [playeringame+4], 0
        jne     .net
        mov     rdi, g_s_solonet
        call    M_CheckParm
        test    eax, eax
        jnz     .net
        mov     rdi, g_s_netdemo
        call    M_CheckParm
        test    eax, eax
        jz      .nonet
.net:   mov     dword [netgame], 1
        mov     dword [netdemo], 1
.nonet: mov     dword [precache], 0
        mov     edi, r12d
        mov     esi, r13d
        mov     edx, r14d
        call    G_InitNew
        mov     dword [precache], 1
        call    I_GetTime
        mov     [starttime], eax
        mov     dword [usergame], 0
        mov     dword [demoplayback], 1
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; G_ReadDemoTiccmd(rdi=cmd)
G_ReadDemoTiccmd:
        mov     eax, [demo_p]
        lea     ecx, [rax+4]
        cmp     ecx, [demoend]
        ja      .end
        cmp     byte [rax], g_DEMOMARKER
        je      .end
        mov     cl, [rax]
        mov     [rdi+ticcmd.forwardmove], cl
        mov     cl, [rax+1]
        mov     [rdi+ticcmd.sidemove], cl
        movzx   ecx, byte [rax+2]
        shl     ecx, 8
        mov     [rdi+ticcmd.angleturn], cx
        mov     cl, [rax+3]
        mov     [rdi+ticcmd.buttons], cl
        add     eax, 4
        mov     [demo_p], eax
        ret
.end:   jmp     G_CheckDemoStatus

; G_WriteDemoTiccmd(rdi=cmd)  (12 §2)
G_WriteDemoTiccmd:
        push    rbx
        mov     rbx, rdi
        mov     eax, [key_demo_quit]
        call    g_keyheld
        test    eax, eax
        jz      .nq
        call    G_CheckDemoStatus
.nq:    mov     eax, [demo_p]
        mov     cl, [rbx+ticcmd.forwardmove]
        mov     [rax], cl
        mov     cl, [rbx+ticcmd.sidemove]
        mov     [rax+1], cl
        movsx   ecx, word [rbx+ticcmd.angleturn]
        add     ecx, 128
        sar     ecx, 8
        mov     [rax+2], cl
        mov     cl, [rbx+ticcmd.buttons]
        mov     [rax+3], cl
        mov     ecx, [demoend]
        sub     ecx, 16
        cmp     eax, ecx
        jbe     .ok
        call    G_CheckDemoStatus
        pop     rbx
        ret
.ok:    mov     rdi, rbx
        pop     rbx
        jmp     G_ReadDemoTiccmd

; G_RecordDemo(rdi=name)
G_RecordDemo:
        push    rbx
        mov     dword [usergame], 0
        mov     rsi, rdi
        mov     rdi, g_demoname
        mov     edx, 70
        call    g_strncpy
        mov     rsi, g_s_lmp
        mov     edx, 5
        call    g_strncpy
        mov     ebx, 0x20000
        mov     rdi, g_s_maxdemo
        call    g_parmval
        test    rax, rax
        jz      .a
        mov     rdi, rax
        call    g_atoi
        shl     eax, 10
        mov     ebx, eax
        cmp     ebx, 64
        jge     .a
        mov     ebx, 64
.a:     mov     edi, ebx
        call    Z_Malloc
        mov     [demobuffer], eax
        add     eax, ebx
        mov     [demoend], eax
        mov     dword [demorecording], 1
        pop     rbx
        ret

; G_BeginRecording: header (12 §1.1)
G_BeginRecording:
        mov     edx, [demobuffer]
        cmp     dword [gameversion], exe_doom_1_2
        je      .short
        call    g_VersionCode
        mov     [rdx], al
        mov     eax, [gameskill]
        mov     [rdx+1], al
        mov     eax, [gameepisode]
        mov     [rdx+2], al
        mov     eax, [gamemap]
        mov     [rdx+3], al
        mov     eax, [deathmatch]
        mov     [rdx+4], al
        mov     eax, [respawnparm]
        mov     [rdx+5], al
        mov     eax, [fastparm]
        mov     [rdx+6], al
        mov     eax, [nomonsters]
        mov     [rdx+7], al
        mov     eax, [consoleplayer]
        mov     [rdx+8], al
        add     edx, 9
        jmp     .pl
.short: mov     eax, [gameskill]
        mov     [rdx], al
        mov     eax, [gameepisode]
        mov     [rdx+1], al
        mov     eax, [gamemap]
        mov     [rdx+2], al
        add     edx, 3
.pl:    xor     ecx, ecx
.l:     mov     eax, [playeringame+rcx*4]
        mov     [rdx+rcx], al
        inc     ecx
        cmp     ecx, MAXPLAYERS
        jb      .l
        add     edx, 4
        mov     [demo_p], edx
        ret

; G_CheckDemoStatus -> eax  (12 §3.3, §2)
G_CheckDemoStatus:
        mov     rdi, dbg_s_dend
        call    dbg_state
        cmp     dword [timingdemo], 0
        je      .ntd
        call    I_GetTime
        sub     eax, [starttime]
        mov     ecx, eax
        mov     edx, [gametic]
        mov     rdi, g_errbuf
        mov     rsi, g_s_timed
        call    g_format
        mov     rdi, rax
        call    I_Print
        call    I_Quit
.ntd:   cmp     dword [demoplayback], 0
        je      .npb
        xor     eax, eax
        mov     [demoplayback], eax
        mov     [netdemo], eax
        mov     [netgame], eax
        mov     [deathmatch], eax
        mov     [playeringame+4], eax
        mov     [playeringame+8], eax
        mov     [playeringame+12], eax
        mov     [respawnparm], eax
        mov     [fastparm], eax
        mov     [nomonsters], eax
        mov     [consoleplayer], eax
        cmp     dword [singledemo], 0
        je      .adv
        call    I_Quit
.adv:   call    D_AdvanceDemo
        mov     eax, 1
        ret
.npb:   cmp     dword [demorecording], 0
        je      .no
        mov     eax, [demo_p]
        mov     byte [rax], g_DEMOMARKER
        inc     eax
        mov     [demo_p], eax
        mov     dword [demorecording], 0
        sub     eax, [demobuffer]
        mov     ecx, eax
        mov     rdx, g_demoname
        mov     rdi, g_errbuf
        mov     rsi, g_s_demorec
        call    g_format
        mov     rdi, rax
        call    I_Print
        call    I_Quit
.no:    xor     eax, eax
        ret
