; =====================================================================
; game.asm -- g_ module, part 1: globals (doomstat.c, d_main.c, d_net.c,
; g_game.c, m_misc.c), D_DoomMain, version choice (chapter 16), main
; loop (chapter 01 §3.5), events (§2.1), D_Display, title loop (§7).
; =====================================================================

%define g_BACKUPTICS 128
%define g_MAXEVENTS  64
%define g_NUMKEYS    256
%define g_MT_TFOG    39
%define g_sfx_telept 35
%define g_mus_e1m1   1
%define g_mus_intro  29
%define g_mus_runnin 33
%define g_mus_dm2ttl 66
%define g_wipe_Melt  1

; ---------------------------------------------------------------------
section .data
align 4
; doomstat.c / g_game.c / d_main.c / d_net.c globals (all dwords)
gamestate:      dd GS_LEVEL
gameaction:     dd ga_nothing
gameskill:      dd 0
gameepisode:    dd 0
gamemap:        dd 0
gamemode:       dd indetermined
gamemission:    dd doom
gameversion:    dd exe_doom_1_9
respawnmonsters: dd 0
netgame:        dd 0
netdemo:        dd 0
deathmatch:     dd 0
playeringame:   dd 0, 0, 0, 0
consoleplayer:  dd 0
displayplayer:  dd 0
gametic:        dd 0
levelstarttic:  dd 0
starttime:      dd 0
totalkills:     dd 0
totalitems:     dd 0
totalsecret:    dd 0
paused:         dd 0
usergame:       dd 0
demoplayback:   dd 0
demorecording:  dd 0
singledemo:     dd 0
timingdemo:     dd 0
nodrawers:      dd 0
noblit:         dd 0
nomonsters:     dd 0
respawnparm:    dd 0
fastparm:       dd 0
devparm:        dd 0
modifiedgame:   dd 0
startskill:     dd sk_medium
startepisode:   dd 1
startmap:       dd 1
autostart:      dd 0
viewactive:     dd 1
automapactive:  dd 0
wipegamestate:  dd GS_DEMOSCREEN
precache:       dd 1
sendpause:      dd 0
sendsave:       dd 0
savegameslot:   dd 0
secretexit:     dd 0
bodyqueslot:    dd 0
advancedemo:    dd 0
demosequence:   dd 0
pagetic:        dd 0
pagename:       dd 0
singletics:     dd 0
ticdup:         dd 1
maketic:        dd 0
turbodetected:  dd 0, 0, 0, 0
; key bindings (vanilla defaults, DOOM key codes)
key_right:      dd KEY_RIGHTARROW
key_left:       dd KEY_LEFTARROW
key_up:         dd KEY_UPARROW
key_down:       dd KEY_DOWNARROW
key_strafeleft: dd ','
key_straferight: dd '.'
key_fire:       dd KEY_RCTRL
key_use:        dd ' '
key_strafe:     dd KEY_RALT
key_speed:      dd KEY_RSHIFT
key_pause:      dd KEY_PAUSE
key_spy:        dd KEY_F12
key_demo_quit:  dd 'q'
mousebfire:     dd 0
mousebstrafe:   dd 1
mousebforward:  dd 2
joybfire:       dd 0
joybstrafe:     dd 1
joybuse:        dd 3
joybspeed:      dd 2
dclick_use:     dd 1
usemouse:       dd 1
usejoystick:    dd 0
forwardmove:    dd 0x19, 0x32
sidemove:       dd 0x18, 0x28
angleturn:      dd 640, 1280, 320

; display state (D_Display statics)
g_oldgamestate:     dd -1
g_viewactivestate:  dd 0
g_menuactivestate:  dd 0
g_inhelpstate:      dd 0
g_fullscreen:       dd 0
g_borderdrawcount:  dd 0
g_lasttime:         dd 0

; strings
g_s_nomonsters: db '-nomonsters',0
g_s_respawn:    db '-respawn',0
g_s_fast:       db '-fast',0
g_s_devparm:    db '-devparm',0
g_s_nodraw:     db '-nodraw',0
g_s_deathmatch: db '-deathmatch',0
g_s_altdeath:   db '-altdeath',0
g_s_turbo:      db '-turbo',0
g_s_skill:      db '-skill',0
g_s_episode:    db '-episode',0
g_s_warp:       db '-warp',0
g_s_record:     db '-record',0
g_s_playdemo:   db '-playdemo',0
g_s_timedemo:   db '-timedemo',0
g_s_loadgame:   db '-loadgame',0
g_s_solonet:    db '-solo-net',0
g_s_netdemo:    db '-netdemo',0
g_s_dup:        db '-dup',0
g_s_nodeh:      db '-nodeh',0
g_s_nocheats:   db '-nocheats',0
g_s_pack:       db '-pack',0
g_s_gameversion: db '-gameversion',0
g_s_maxdemo:    db '-maxdemo',0
g_s_map01:      db 'MAP01',0
g_s_e1m1:       db 'E1M1',0
g_s_e3m1:       db 'E3M1',0
g_s_e4m1:       db 'E4M1',0
g_s_demo1:      db 'demo1',0
g_s_demo2:      db 'demo2',0
g_s_demo3:      db 'demo3',0
g_s_demo4:      db 'demo4',0
g_s_freedoom:   db 'FREEDOOM',0
g_s_dehacked:   db 'DEHACKED',0
g_s_titlepic:   db 'TITLEPIC',0
g_s_credit:     db 'CREDIT',0
g_s_help2:      db 'HELP2',0
g_s_playpal:    db 'PLAYPAL',0
g_s_mpause:     db 'M_PAUSE',0
g_s_doom2:      db 'doom2',0
g_s_tnt:        db 'tnt',0
g_s_plutonia:   db 'plutonia',0
g_s_badiwad:    db 'Unknown or invalid IWAD file.',0
g_s_badpack:    db 'Unknown -pack value',0
g_s_badver:     db 'Unknown game version',0
g_s_baddup:     db 'Invalid value for -dup',0
g_s_nochexdeh:  db 'chex.deh is needed for Chex Quest and cannot be loaded',0
g_s_no12deh:    db 'doom12.deh is needed for version 1.2 and cannot be loaded',0
g_s_banner:     db 'D_DoomMain: DOOM firmware engine',10,0
g_s_mode:       db 'Game mode: ',0
g_s_mission:    db ', mission: ',0
g_s_version:    db ', version: ',0
g_s_nl:         db 10,0
g_s_turboscale: db 'turbo scale: ',0
g_s_pct:        db '%',10,0
g_s_deh:        db 'Applying DEHACKED patch',10,0
g_s_init:       db 'Init: M_Init R_Init P_Init S_Init HU_Init ST_Init',10,0
g_s_lowtic:     db 'TryRunTics: lowtic < gametic',0

; game file names -> mission (chapter 16 §16.2.1)
g_n_doom2:      db 'doom2.wad',0
g_n_doom2f:     db 'doom2f.wad',0
g_n_fd2:        db 'freedoom2.wad',0
g_n_freedm:     db 'freedm.wad',0
g_n_plut:       db 'plutonia.wad',0
g_n_tnt:        db 'tnt.wad',0
g_n_doom:       db 'doom.wad',0
g_n_doom1:      db 'doom1.wad',0
g_n_fd1:        db 'freedoom1.wad',0
g_n_chex:       db 'chex.wad',0
g_n_hacx:       db 'hacx.wad',0
align 4
g_iwadtab:
        dd g_n_doom2, doom2, g_n_doom2f, doom2, g_n_fd2, doom2, g_n_freedm, doom2
        dd g_n_plut, pack_plut, g_n_tnt, pack_tnt
        dd g_n_doom, doom, g_n_doom1, doom, g_n_fd1, doom
        dd g_n_chex, pack_chex, g_n_hacx, pack_hacx
        dd 0, 0
; -gameversion names
g_v_12:  db '1.2',0
g_v_15:  db '1.5',0
g_v_1666: db '1.666',0
g_v_17:  db '1.7',0
g_v_18:  db '1.8',0
g_v_19:  db '1.9',0
g_v_hacx: db 'hacx',0
g_v_ult: db 'ultimate',0
g_v_fin: db 'final',0
g_v_fin2: db 'final2',0
g_v_chex: db 'chex',0
align 4
g_vertab:
        dd g_v_12, exe_doom_1_2, g_v_15, exe_doom_1_5, g_v_1666, exe_doom_1_666
        dd g_v_17, exe_doom_1_7, g_v_18, exe_doom_1_8, g_v_19, exe_doom_1_9
        dd g_v_hacx, exe_hacx, g_v_ult, exe_ultimate, g_v_fin, exe_final
        dd g_v_fin2, exe_final2, g_v_chex, exe_chex, 0, 0

; ---------------------------------------------------------------------
section .bss
alignb 16
players:        resb player_size*MAXPLAYERS
wminfo:         resb wbstart_size
gamekeydown:    resd g_NUMKEYS
mousebuttons:   resd 3
joybuttons:     resd 4
mousex:         resd 1
mousey:         resd 1
joyxmove:       resd 1
joyymove:       resd 1
turnheld:       resd 1
bodyque:        resd 32
consistancy:    resd MAXPLAYERS*g_BACKUPTICS
netcmds:        resb ticcmd_size*MAXPLAYERS*g_BACKUPTICS
savedescription: resb 32
g_events:       resb event_size*g_MAXEVENTS
g_eventhead:    resd 1
g_eventtail:    resd 1
g_fmtbuf:       resb 64

; ---------------------------------------------------------------------
section .text

; g_flagparm(rdi=option) -> eax 0/1
g_flagparm:
        call    M_CheckParm
        test    eax, eax
        setnz   al
        movzx   eax, al
        ret

; g_parmval(rdi=option) -> rax = pointer to the word after it, or 0
g_parmval:
        call    M_CheckParm
        test    eax, eax
        jz      .no
        lea     ecx, [rax+1]
        cmp     ecx, [myargc]
        jge     .no
        mov     eax, [myargv+rcx*4]
        ret
.no:    xor     eax, eax
        ret

; g_atoi(rdi=string) -> eax (C atoi: spaces, sign, digits)
g_atoi:
        xor     eax, eax
        xor     ecx, ecx            ; negative flag
        test    rdi, rdi
        jz      .r
.sp:    movzx   edx, byte [rdi]
        cmp     edx, ' '
        je      .skip
        cmp     edx, 9
        jb      .sign
        cmp     edx, 13
        ja      .sign
.skip:  inc     rdi
        jmp     .sp
.sign:  cmp     edx, '-'
        jne     .plus
        mov     ecx, 1
        inc     rdi
        jmp     .dig
.plus:  cmp     edx, '+'
        jne     .dig
        inc     rdi
.dig:   movzx   edx, byte [rdi]
        sub     edx, '0'
        cmp     edx, 9
        ja      .end
        imul    eax, eax, 10
        add     eax, edx
        inc     rdi
        jmp     .dig
.end:   test    ecx, ecx
        jz      .r
        neg     eax
.r:     ret

; g_strcmp(rdi, rsi) -> eax 0 if equal (case-sensitive)
g_strcmp:
.l:     mov     al, [rdi]
        cmp     al, [rsi]
        jne     .ne
        test    al, al
        jz      .eq
        inc     rdi
        inc     rsi
        jmp     .l
.eq:    xor     eax, eax
        ret
.ne:    mov     eax, 1
        ret

; g_strlen(rdi) -> eax
g_strlen:
        xor     eax, eax
.l:     cmp     byte [rdi+rax], 0
        je      .r
        inc     eax
        jmp     .l
.r:     ret

; g_format(rdi=dest, rsi=fmt, rdx=a0, rcx=a1, r8=a2) -> rax=dest
; handles %s %d %i %x %%
g_format:
        push    rbx
        push    r12
        push    r13
        push    r14
        push    r15
        sub     rsp, 48
        mov     [rsp], rdx
        mov     [rsp+8], rcx
        mov     [rsp+16], r8
        mov     r12, rdi
        mov     r15, rdi
        mov     r13, rsi
        xor     r14d, r14d
.loop:  mov     al, [r13]
        inc     r13
        test    al, al
        jz      .end
        cmp     al, '%'
        jne     .put
        mov     al, [r13]
        test    al, al
        jz      .pct
        inc     r13
        cmp     al, 's'
        je      .str
        cmp     al, 'd'
        je      .dec
        cmp     al, 'i'
        je      .dec
        cmp     al, 'x'
        je      .hex
        cmp     al, '%'
        je      .put
        mov     byte [r12], '%'
        inc     r12
        jmp     .put
.pct:   mov     al, '%'
.put:   mov     [r12], al
        inc     r12
        jmp     .loop
.str:   mov     rsi, [rsp+r14*8]
        inc     r14d
        test    rsi, rsi
        jz      .loop
.sl:    mov     al, [rsi]
        test    al, al
        jz      .loop
        mov     [r12], al
        inc     r12
        inc     rsi
        jmp     .sl
.dec:   mov     eax, [rsp+r14*8]
        inc     r14d
        test    eax, eax
        jns     .dpos
        mov     byte [r12], '-'
        inc     r12
        neg     eax
.dpos:  mov     ecx, 10
        lea     rbx, [rsp+47]
        xor     r8d, r8d
.dl:    xor     edx, edx
        div     ecx
        add     dl, '0'
        mov     [rbx], dl
        dec     rbx
        inc     r8d
        test    eax, eax
        jnz     .dl
        jmp     .cp
.hex:   mov     eax, [rsp+r14*8]
        inc     r14d
        lea     rbx, [rsp+47]
        xor     r8d, r8d
.hl:    mov     edx, eax
        and     edx, 15
        add     dl, '0'
        cmp     dl, '9'
        jbe     .hd
        add     dl, 'a'-'9'-1
.hd:    mov     [rbx], dl
        dec     rbx
        inc     r8d
        shr     eax, 4
        jnz     .hl
.cp:    inc     rbx
.cpl:   mov     al, [rbx]
        mov     [r12], al
        inc     r12
        inc     rbx
        dec     r8d
        jnz     .cpl
        jmp     .loop
.end:   mov     byte [r12], 0
        mov     rax, r15
        add     rsp, 48
        pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; g_playerptr(edi=number) -> rax = &players[n]
g_playerptr:
        imul    eax, edi, player_size
        add     rax, players
        ret

; ---------------------------------------------------------------------
; M_LoadDefaults: there is no settings file; set the defaults (01 §8.2)
; ---------------------------------------------------------------------
M_LoadDefaults:
        mov     dword [mouseSensitivity], 5
        mov     dword [snd_SfxVolume], 8
        mov     dword [snd_MusicVolume], 8
        mov     dword [showMessages], 1
        mov     dword [screenblocks], 9
        mov     dword [detailLevel], 0
        mov     dword [usegamma], 0
        ret

M_SaveDefaults:
        ret

; M_ScreenShot: the picture is not written (free); the message is shown
M_ScreenShot:
        mov     edi, [consoleplayer]
        call    g_playerptr
        mov     ecx, [txt_screenshot]
        mov     [rax+player.message], ecx
        mov     rdi, g_s_shotnote
        jmp     I_Print

section .data
g_s_shotnote:   db 'screen shot (not written to a file)',10,0
section .text

; ---------------------------------------------------------------------
; D_PostEvent(rdi=event)
; ---------------------------------------------------------------------
D_PostEvent:
        mov     eax, [g_eventhead]
        mov     ecx, eax
        shl     ecx, 4
        mov     rdx, [rdi]
        mov     [g_events+rcx], rdx
        mov     rdx, [rdi+8]
        mov     [g_events+rcx+8], rdx
        inc     eax
        and     eax, g_MAXEVENTS-1
        mov     [g_eventhead], eax
        ret

; ---------------------------------------------------------------------
; D_ProcessEvents
; ---------------------------------------------------------------------
D_ProcessEvents:
        push    rbx
        cmp     dword [gamemode], commercial
        jne     .go
        mov     rdi, g_s_map01
        call    W_CheckNumForName
        test    eax, eax
        js      .done
.go:    mov     eax, [g_eventtail]
        cmp     eax, [g_eventhead]
        je      .done
        mov     ebx, eax
        shl     ebx, 4
        add     rbx, g_events
        mov     rdi, rbx
        call    M_Responder
        test    eax, eax
        jnz     .next
        mov     rdi, rbx
        call    G_Responder
.next:  mov     eax, [g_eventtail]
        inc     eax
        and     eax, g_MAXEVENTS-1
        mov     [g_eventtail], eax
        jmp     .go
.done:  pop     rbx
        ret

; ---------------------------------------------------------------------
; g_BuildNewTic -> eax 1 if a command was made
; ---------------------------------------------------------------------
g_BuildNewTic:
        call    I_StartTic
        call    D_ProcessEvents
        call    M_Ticker
        mov     eax, [gametic]
        cdq
        idiv    dword [ticdup]
        mov     ecx, [maketic]
        sub     ecx, eax
        cmp     ecx, 2
        jg      .no
        mov     eax, [maketic]
        and     eax, g_BACKUPTICS-1
        mov     ecx, [consoleplayer]
        shl     ecx, 7
        add     eax, ecx
        lea     rdi, [netcmds+rax*8]
        call    G_BuildTiccmd
        inc     dword [maketic]
        mov     eax, 1
        ret
.no:    xor     eax, eax
        ret

; ---------------------------------------------------------------------
; NetUpdate: one command per new time step (01 §3.5)
; ---------------------------------------------------------------------
NetUpdate:
        push    rbx
        call    I_GetTime
        cdq
        idiv    dword [ticdup]
        mov     ebx, eax
        sub     ebx, [g_lasttime]
        mov     [g_lasttime], eax
.l:     test    ebx, ebx
        jle     .r
        call    g_BuildNewTic
        test    eax, eax
        jz      .r
        dec     ebx
        jmp     .l
.r:     pop     rbx
        ret

; g_gameticdiv -> eax = gametic / ticdup
g_gameticdiv:
        mov     eax, [gametic]
        cdq
        idiv    dword [ticdup]
        ret

; ---------------------------------------------------------------------
; TryRunTics
; ---------------------------------------------------------------------
TryRunTics:
        push    rbx
        push    r12
        push    r13
        push    r14
        cmp     dword [singletics], 0
        je      .normal
        call    g_BuildNewTic
        mov     r12d, 1
        jmp     .run
.normal:
        call    I_GetTime
        cdq
        idiv    dword [ticdup]
        mov     r13d, eax           ; entertic
        call    NetUpdate
        call    g_gameticdiv
        mov     r12d, [maketic]
        sub     r12d, eax           ; available
        cmp     r12d, 1
        jge     .wait
        mov     r12d, 1
.wait:  call    g_gameticdiv
        add     eax, r12d
        cmp     [maketic], eax
        jge     .run
        call    NetUpdate
        call    g_gameticdiv
        add     eax, r12d
        cmp     [maketic], eax
        jge     .run
        call    I_GetTime
        cdq
        idiv    dword [ticdup]
        sub     eax, r13d
        cmp     eax, 5
        jge     .ret
        pause
        jmp     .wait
.run:   test    r12d, r12d
        jle     .ret
        dec     r12d
        xor     r14d, r14d
.tic:   call    g_gameticdiv
        cmp     eax, [maketic]
        jle     .ok
        mov     rdi, g_s_lowtic
        call    I_Error
.ok:    mov     ebx, eax            ; command index
        cmp     dword [advancedemo], 0
        je      .noadv
        call    D_DoAdvanceDemo
.noadv: call    G_Ticker
        inc     dword [gametic]
        ; modify the command for duplicated tics
        cmp     dword [ticdup], 1
        je      .nosq
        and     ebx, g_BACKUPTICS-1
        xor     ecx, ecx
.sq:    mov     eax, ecx
        shl     eax, 7
        add     eax, ebx
        lea     rdx, [netcmds+rax*8]
        mov     byte [rdx+ticcmd.chatchar], 0
        test    byte [rdx+ticcmd.buttons], BT_SPECIAL
        jz      .sqn
        mov     byte [rdx+ticcmd.buttons], 0
.sqn:   inc     ecx
        cmp     ecx, MAXPLAYERS
        jb      .sq
.nosq:  inc     r14d
        cmp     r14d, [ticdup]
        jl      .tic
        call    NetUpdate
        jmp     .run
.ret:   pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; D_DoomLoop (never returns)
; ---------------------------------------------------------------------
D_DoomLoop:
        cmp     dword [demorecording], 0
        je      .nr
        call    G_BeginRecording
.nr:    call    TryRunTics
        call    I_GetTime
        cdq
        idiv    dword [ticdup]
        mov     [g_lasttime], eax
.loop:  call    TryRunTics
        mov     edi, [consoleplayer]
        call    g_playerptr
        mov     edi, [rax+player.mo]
        call    S_UpdateSounds
        call    D_Display
        jmp     .loop

; ---------------------------------------------------------------------
; D_Display
; ---------------------------------------------------------------------
D_Display:
        cmp     dword [nodrawers], 0
        jne     .ret0
        push    rbx
        push    r12
        push    r13
        xor     r12d, r12d          ; redrawsbar
        cmp     dword [setsizeneeded], 0
        je      .nss
        call    R_ExecuteSetViewSize
        mov     dword [g_oldgamestate], -1
        mov     dword [g_borderdrawcount], 3
.nss:   xor     ebx, ebx            ; wipe
        mov     eax, [gamestate]
        cmp     eax, [wipegamestate]
        je      .nw
        mov     ebx, 1
        xor     edi, edi
        xor     esi, esi
        mov     edx, SCREENWIDTH
        mov     ecx, SCREENHEIGHT
        call    wipe_StartScreen
.nw:    cmp     dword [gamestate], GS_LEVEL
        jne     .nhe
        cmp     dword [gametic], 0
        je      .nhe
        call    HU_Erase
.nhe:   mov     eax, [gamestate]
        cmp     eax, GS_LEVEL
        je      .lvl
        cmp     eax, GS_INTERMISSION
        je      .wi
        cmp     eax, GS_FINALE
        je      .fi
        cmp     eax, GS_DEMOSCREEN
        jne     .sw_end
        call    D_PageDrawer
        jmp     .sw_end
.wi:    call    WI_Drawer
        jmp     .sw_end
.fi:    call    F_Drawer
        jmp     .sw_end
.lvl:   cmp     dword [gametic], 0
        je      .sw_end
        cmp     dword [automapactive], 0
        je      .noam
        call    AM_Drawer
.noam:  test    ebx, ebx
        jnz     .rsb
        cmp     dword [viewheight], SCREENHEIGHT
        je      .h1
        cmp     dword [g_fullscreen], 0
        jne     .rsb
.h1:    cmp     dword [g_inhelpstate], 0
        je      .h2
        cmp     dword [inhelpscreens], 0
        jne     .h2
.rsb:   mov     r12d, 1
.h2:    xor     edi, edi
        cmp     dword [viewheight], SCREENHEIGHT
        sete    dil
        mov     esi, r12d
        mov     r13d, edi
        call    ST_Drawer
        mov     [g_fullscreen], r13d
.sw_end:
        cmp     dword [gamestate], GS_LEVEL
        jne     .nrv
        cmp     dword [gametic], 0
        je      .nrv
        cmp     dword [automapactive], 0
        jne     .nrv0
        mov     edi, [displayplayer]
        call    g_playerptr
        mov     rdi, rax
        call    R_RenderPlayerView
.nrv0:  call    HU_Drawer
.nrv:   mov     eax, [gamestate]
        cmp     eax, [g_oldgamestate]
        je      .npal
        cmp     eax, GS_LEVEL
        je      .npal
        mov     rdi, g_s_playpal
        call    W_CacheLumpName
        mov     rdi, rax
        call    I_SetPalette
.npal:  cmp     dword [gamestate], GS_LEVEL
        jne     .nbord
        cmp     dword [g_oldgamestate], GS_LEVEL
        je      .nfill
        mov     dword [g_viewactivestate], 0
        call    R_FillBackScreen
.nfill: cmp     dword [automapactive], 0
        jne     .nbord
        cmp     dword [scaledviewwidth], SCREENWIDTH
        je      .nbord
        cmp     dword [menuactive], 0
        jne     .b3
        cmp     dword [g_menuactivestate], 0
        jne     .b3
        cmp     dword [g_viewactivestate], 0
        jne     .b4
.b3:    mov     dword [g_borderdrawcount], 3
.b4:    cmp     dword [g_borderdrawcount], 0
        je      .nbord
        call    R_DrawViewBorder
        dec     dword [g_borderdrawcount]
.nbord: mov     eax, [menuactive]
        mov     [g_menuactivestate], eax
        mov     eax, [viewactive]
        mov     [g_viewactivestate], eax
        mov     eax, [inhelpscreens]
        mov     [g_inhelpstate], eax
        mov     eax, [gamestate]
        mov     [g_oldgamestate], eax
        mov     [wipegamestate], eax
        cmp     dword [paused], 0
        je      .np
        mov     esi, 4
        cmp     dword [automapactive], 0
        jne     .py
        mov     esi, [viewwindowy]
        add     esi, 4
.py:    mov     edi, [scaledviewwidth]
        sub     edi, 68
        mov     eax, edi
        cdq
        mov     ecx, 2
        idiv    ecx
        add     eax, [viewwindowx]
        mov     r13d, eax
        mov     r12d, esi
        mov     rdi, g_s_mpause
        call    W_CacheLumpName
        mov     edi, r13d
        mov     esi, r12d
        xor     edx, edx
        mov     rcx, rax
        call    V_DrawPatchDirect
.np:    call    M_Drawer
        call    NetUpdate
        test    ebx, ebx
        jnz     .wipe
        call    I_FinishUpdate
        jmp     .ret
.wipe:  xor     edi, edi
        xor     esi, esi
        mov     edx, SCREENWIDTH
        mov     ecx, SCREENHEIGHT
        call    wipe_EndScreen
        call    I_GetTime
        lea     r12d, [rax-1]       ; wipestart
.wl:    call    I_GetTime
        mov     r13d, eax
        sub     eax, r12d
        jnz     .wt
        pause
        jmp     .wl
.wt:    mov     r12d, r13d
        mov     r9d, eax
        mov     edi, g_wipe_Melt
        xor     esi, esi
        xor     edx, edx
        mov     ecx, SCREENWIDTH
        mov     r8d, SCREENHEIGHT
        call    wipe_ScreenWipe
        mov     ebx, eax
        call    M_Drawer
        call    I_FinishUpdate
        test    ebx, ebx
        jz      .wl
.ret:   pop     r13
        pop     r12
        pop     rbx
.ret0:  ret

; ---------------------------------------------------------------------
; title loop (01 §7, 16 §16.5.19)
; ---------------------------------------------------------------------
D_PageTicker:
        dec     dword [pagetic]
        jns     .r
        jmp     D_AdvanceDemo
.r:     ret

D_PageDrawer:
        mov     edi, [pagename]
        test    edi, edi
        jz      .r
        call    W_CacheLumpName
        xor     edi, edi
        xor     esi, esi
        xor     edx, edx
        mov     rcx, rax
        jmp     V_DrawPatch
.r:     ret

D_AdvanceDemo:
        mov     dword [advancedemo], 1
        ret

D_StartTitle:
        mov     dword [gameaction], ga_nothing
        mov     dword [demosequence], -1
        jmp     D_AdvanceDemo

D_DoAdvanceDemo:
        mov     edi, [consoleplayer]
        call    g_playerptr
        mov     dword [rax+player.playerstate], PST_LIVE
        xor     eax, eax
        mov     [advancedemo], eax
        mov     [usergame], eax
        mov     [paused], eax
        mov     [gameaction], eax
        mov     ecx, 6
        mov     eax, [gameversion]
        cmp     eax, exe_ultimate
        je      .seven
        cmp     eax, exe_final
        jne     .mod
.seven: mov     ecx, 7
.mod:   mov     eax, [demosequence]
        inc     eax
        cdq
        idiv    ecx
        mov     [demosequence], edx
        cmp     edx, 0
        je      .s0
        cmp     edx, 1
        je      .s1
        cmp     edx, 2
        je      .s2
        cmp     edx, 3
        je      .s3
        cmp     edx, 4
        je      .s4
        cmp     edx, 5
        je      .s5
        mov     rdi, g_s_demo4
        jmp     G_DeferedPlayDemo
.s1:    mov     rdi, g_s_demo1
        jmp     G_DeferedPlayDemo
.s3:    mov     rdi, g_s_demo2
        jmp     G_DeferedPlayDemo
.s5:    mov     rdi, g_s_demo3
        jmp     G_DeferedPlayDemo
.s0:    mov     dword [gamestate], GS_DEMOSCREEN
        mov     dword [pagename], g_s_titlepic
        cmp     dword [gamemode], commercial
        je      .s0c
        mov     dword [pagetic], 170
        mov     edi, g_mus_intro
        jmp     S_StartMusic
.s0c:   mov     dword [pagetic], TICRATE*11
        mov     edi, g_mus_dm2ttl
        jmp     S_StartMusic
.s2:    mov     dword [pagetic], 200
        mov     dword [gamestate], GS_DEMOSCREEN
        mov     dword [pagename], g_s_credit
        ret
.s4:    mov     dword [gamestate], GS_DEMOSCREEN
        cmp     dword [gamemode], commercial
        je      .s0c4
        mov     dword [pagetic], 200
        mov     dword [pagename], g_s_credit
        cmp     dword [gameversion], exe_ultimate
        jge     .r
        mov     dword [pagename], g_s_help2
.r:     ret
.s0c4:  mov     dword [pagetic], TICRATE*11
        mov     dword [pagename], g_s_titlepic
        mov     edi, g_mus_dm2ttl
        jmp     S_StartMusic

; ---------------------------------------------------------------------
; D_CheckNetGame: one computer; -solo-net makes a network game
; ---------------------------------------------------------------------
D_CheckNetGame:
        mov     dword [consoleplayer], 0
        mov     dword [displayplayer], 0
        mov     dword [playeringame], 1
        mov     rdi, g_s_solonet
        call    g_flagparm
        test    eax, eax
        jz      .dup
        mov     dword [netgame], 1
.dup:   mov     rdi, g_s_dup
        call    g_parmval
        test    rax, rax
        jz      .r
        mov     rdi, rax
        call    g_atoi
        cmp     eax, 1
        jl      .bad
        mov     [ticdup], eax
.r:     ret
.bad:   mov     rdi, g_s_baddup
        call    I_Error

; ---------------------------------------------------------------------
; g_IdentifyVersion (chapter 16 §16.2)
; ---------------------------------------------------------------------
g_IdentifyVersion:
        push    rbx
        push    r12
        push    r13
        ; base name of the game file
        mov     esi, iwadname
        mov     rbx, rsi
.bn:    mov     al, [rsi]
        test    al, al
        jz      .bne
        inc     rsi
        cmp     al, '/'
        je      .bns
        cmp     al, '\'
        je      .bns
        cmp     al, ':'
        jne     .bn
.bns:   mov     rbx, rsi
        jmp     .bn
.bne:   mov     r12d, g_iwadtab
.tl:    mov     esi, [r12]
        test    esi, esi
        jz      .bylumps
        mov     rdi, rbx
        call    M_StrCaseCmp
        test    eax, eax
        jz      .tf
        add     r12, 8
        jmp     .tl
.tf:    mov     eax, [r12+4]
        mov     [gamemission], eax
        jmp     .edition
.bylumps:
        mov     rdi, g_s_map01
        call    W_CheckNumForName
        mov     r12d, eax
        mov     rdi, g_s_e1m1
        call    W_CheckNumForName
        mov     r13d, eax
        test    r12d, r12d
        jns     .hm
        test    r13d, r13d
        jns     .isd
        mov     rdi, g_s_badiwad
        call    I_Error
.hm:    test    r13d, r13d
        js      .isd2
        cmp     r12d, r13d
        jg      .isd
.isd2:  mov     dword [gamemission], doom2
        jmp     .edition
.isd:   mov     dword [gamemission], doom
.edition:
        mov     eax, [gamemission]
        cmp     eax, doom
        je      .d1
        cmp     eax, pack_chex
        je      .d1
        mov     dword [gamemode], commercial
        mov     rdi, g_s_pack
        call    g_parmval
        test    rax, rax
        jz      .version
        mov     rbx, rax
        mov     rdi, rbx
        mov     rsi, g_s_doom2
        call    M_StrCaseCmp
        mov     ecx, doom2
        test    eax, eax
        jz      .setp
        mov     rdi, rbx
        mov     rsi, g_s_tnt
        call    M_StrCaseCmp
        mov     ecx, pack_tnt
        test    eax, eax
        jz      .setp
        mov     rdi, rbx
        mov     rsi, g_s_plutonia
        call    M_StrCaseCmp
        mov     ecx, pack_plut
        test    eax, eax
        jz      .setp
        mov     rdi, g_s_badpack
        call    I_Error
.setp:  mov     [gamemission], ecx
        jmp     .version
.d1:    mov     dword [gamemode], shareware
        mov     rdi, g_s_e4m1
        call    W_CheckNumForName
        cmp     eax, 0
        jle     .n4
        mov     dword [gamemode], retail
        jmp     .version
.n4:    mov     rdi, g_s_e3m1
        call    W_CheckNumForName
        cmp     eax, 0
        jle     .version
        mov     dword [gamemode], registered
.version:
        mov     rdi, g_s_gameversion
        call    g_parmval
        test    rax, rax
        jz      .auto
        mov     rbx, rax
        mov     r12d, g_vertab
.vl:    mov     esi, [r12]
        test    esi, esi
        jz      .vbad
        mov     rdi, rbx
        call    g_strcmp
        test    eax, eax
        jz      .vf
        add     r12, 8
        jmp     .vl
.vbad:  mov     rdi, g_s_badver
        call    I_Error
.vf:    mov     eax, [r12+4]
        mov     [gameversion], eax
        jmp     .after
.auto:  mov     eax, [gamemission]
        mov     ecx, exe_chex
        cmp     eax, pack_chex
        je      .setv
        mov     ecx, exe_hacx
        cmp     eax, pack_hacx
        je      .setv
        mov     ecx, exe_final
        cmp     eax, pack_tnt
        je      .setv
        cmp     eax, pack_plut
        je      .setv
        mov     ecx, exe_ultimate
        cmp     eax, doom
        jne     .bydemo
        cmp     dword [gamemode], retail
        je      .setv
.bydemo:
        mov     r12d, g_s_demo1
        call    .try
        jnc     .after
        mov     r12d, g_s_demo2
        call    .try
        jnc     .after
        mov     r12d, g_s_demo3
        call    .try
        jnc     .after
        mov     ecx, exe_doom_1_9
.setv:  mov     [gameversion], ecx
.after: mov     eax, [gameversion]
        cmp     eax, exe_ultimate
        jge     .a2
        cmp     dword [gamemode], retail
        jne     .a2
        mov     dword [gamemode], registered
.a2:    cmp     eax, exe_final
        jge     .done
        mov     ecx, [gamemission]
        cmp     ecx, pack_tnt
        je      .a3
        cmp     ecx, pack_plut
        jne     .done
.a3:    mov     dword [gamemission], doom2
.done:  pop     r13
        pop     r12
        pop     rbx
        ret
; .try: r12 = lump name; CF clear and gameversion set if it decides
.try:   mov     rdi, r12
        call    W_CheckNumForName
        cmp     eax, 0
        jle     .tno
        mov     r13d, eax
        mov     edi, eax
        call    W_LumpLength
        test    eax, eax
        jle     .tno
        mov     edi, r13d
        call    W_CacheLumpNum
        movzx   eax, byte [rax]
        mov     ecx, exe_doom_1_2
        cmp     eax, 4
        jbe     .tyes
        mov     ecx, exe_doom_1_666
        cmp     eax, 106
        je      .tyes
        mov     ecx, exe_doom_1_7
        cmp     eax, 107
        je      .tyes
        mov     ecx, exe_doom_1_8
        cmp     eax, 108
        je      .tyes
        mov     ecx, exe_doom_1_9
        cmp     eax, 109
        je      .tyes
.tno:   stc
        ret
.tyes:  mov     [gameversion], ecx
        clc
        ret

; g_ApplyPatches (chapter 16 §16.2.4)
g_ApplyPatches:
        push    rbx
        mov     rdi, g_s_nodeh
        call    M_CheckParm
        test    eax, eax
        jnz     .r
        mov     rdi, g_s_freedoom
        call    W_CheckNumForName
        test    eax, eax
        js      .nf
        call    .apply
.nf:    cmp     dword [gameversion], exe_hacx
        jne     .nh
        call    .apply
.nh:    cmp     dword [gameversion], exe_chex
        jne     .nc
        mov     rdi, g_s_nochexdeh
        call    I_Error
.nc:    cmp     dword [gameversion], exe_doom_1_2
        jne     .r
        mov     rdi, g_s_no12deh
        call    I_Error
.r:     pop     rbx
        ret
.apply: mov     rdi, g_s_dehacked
        call    W_CheckNumForName
        test    eax, eax
        js      .ar
        mov     ebx, eax
        mov     rdi, g_s_deh
        call    I_Print
        mov     edi, ebx
        call    g_DehApply
.ar:    ret

; ---------------------------------------------------------------------
; D_DoomMain (entered from the platform; never returns)
; ---------------------------------------------------------------------
D_DoomMain:
        mov     rdi, g_s_banner
        call    I_Print
        call    V_Init
        call    M_LoadDefaults
        mov     rdi, g_s_nomonsters
        call    g_flagparm
        mov     [nomonsters], eax
        mov     rdi, g_s_respawn
        call    g_flagparm
        mov     [respawnparm], eax
        mov     rdi, g_s_fast
        call    g_flagparm
        mov     [fastparm], eax
        mov     rdi, g_s_devparm
        call    g_flagparm
        mov     [devparm], eax
        mov     rdi, g_s_nodraw
        call    g_flagparm
        mov     [nodrawers], eax
        mov     rdi, g_s_deathmatch
        call    g_flagparm
        test    eax, eax
        jz      .nodm
        mov     dword [deathmatch], 1
.nodm:  mov     rdi, g_s_altdeath
        call    g_flagparm
        test    eax, eax
        jz      .noad
        mov     dword [deathmatch], 2
.noad:  call    g_IdentifyVersion
        cmp     dword [gameversion], exe_doom_1_2
        jne     .v12
        cmp     dword [deathmatch], 2
        jne     .v12
        mov     dword [deathmatch], 1
.v12:   ; report
        mov     rdi, g_s_mode
        call    I_Print
        mov     edi, [gamemode]
        call    I_PrintDec
        mov     rdi, g_s_mission
        call    I_Print
        mov     edi, [gamemission]
        call    I_PrintDec
        mov     rdi, g_s_version
        call    I_Print
        mov     edi, [gameversion]
        call    I_PrintDec
        mov     rdi, g_s_nl
        call    I_Print
        call    g_ApplyPatches
        ; -turbo
        mov     rdi, g_s_turbo
        call    M_CheckParm
        test    eax, eax
        jz      .noturbo
        mov     ebx, 200
        lea     ecx, [rax+1]
        cmp     ecx, [myargc]
        jge     .tclamp
        mov     edi, [myargv+rcx*4]
        call    g_atoi
        mov     ebx, eax
.tclamp:
        cmp     ebx, 10
        jge     .tc1
        mov     ebx, 10
.tc1:   cmp     ebx, 400
        jle     .tc2
        mov     ebx, 400
.tc2:   mov     rdi, g_s_turboscale
        call    I_Print
        mov     edi, ebx
        call    I_PrintDec
        mov     rdi, g_s_pct
        call    I_Print
        mov     ecx, 100
        mov     eax, [forwardmove]
        imul    eax, ebx
        cdq
        idiv    ecx
        mov     [forwardmove], eax
        mov     eax, [forwardmove+4]
        imul    eax, ebx
        cdq
        idiv    ecx
        mov     [forwardmove+4], eax
        mov     eax, [sidemove]
        imul    eax, ebx
        cdq
        idiv    ecx
        mov     [sidemove], eax
        mov     eax, [sidemove+4]
        imul    eax, ebx
        cdq
        idiv    ecx
        mov     [sidemove+4], eax
.noturbo:
        ; -skill
        mov     rdi, g_s_skill
        call    g_parmval
        test    rax, rax
        jz      .nosk
        movzx   ecx, byte [rax]
        sub     ecx, '1'
        mov     [startskill], ecx
        mov     dword [autostart], 1
.nosk:  mov     rdi, g_s_episode
        call    g_parmval
        test    rax, rax
        jz      .noep
        movzx   ecx, byte [rax]
        sub     ecx, '0'
        mov     [startepisode], ecx
        mov     dword [startmap], 1
        mov     dword [autostart], 1
.noep:  mov     rdi, g_s_warp
        call    M_CheckParm
        test    eax, eax
        jz      .nowarp
        mov     ebx, eax
        lea     ecx, [rbx+1]
        cmp     ecx, [myargc]
        jge     .nowarp
        mov     edi, [myargv+rcx*4]
        mov     dword [autostart], 1
        cmp     dword [gamemode], commercial
        jne     .w1
        call    g_atoi
        mov     [startmap], eax
        jmp     .nowarp
.w1:    movzx   eax, byte [rdi]
        sub     eax, '0'
        mov     [startepisode], eax
        mov     dword [startmap], 1
        lea     ecx, [rbx+2]
        cmp     ecx, [myargc]
        jge     .nowarp
        mov     eax, [myargv+rcx*4]
        movzx   eax, byte [rax]
        sub     eax, '0'
        mov     [startmap], eax
.nowarp:
        cmp     dword [devparm], 0
        je      .nodev
        mov     edi, [txt_startup_developer_mode]
        call    I_Print
.nodev: mov     rdi, g_s_init
        call    I_Print
        call    M_Init
        call    R_Init
        call    P_Init
        call    D_CheckNetGame
        mov     edi, [snd_SfxVolume]
        shl     edi, 3
        mov     esi, [snd_MusicVolume]
        shl     esi, 3
        call    S_Init
        call    HU_Init
        call    ST_Init
        ; a network game begins at once
        cmp     dword [netgame], 0
        je      .rec
        mov     dword [autostart], 1
.rec:   mov     rdi, g_s_record
        call    g_parmval
        test    rax, rax
        jz      .norec
        mov     rdi, rax
        call    G_RecordDemo
        mov     dword [autostart], 1
.norec: mov     rdi, g_s_playdemo
        call    g_parmval
        test    rax, rax
        jz      .nopd
        mov     dword [singledemo], 1
        mov     rdi, rax
        call    g_DemoLumpName
        mov     rdi, rax
        call    G_DeferedPlayDemo
        jmp     D_DoomLoop
.nopd:  mov     rdi, g_s_timedemo
        call    g_parmval
        test    rax, rax
        jz      .notd
        mov     rdi, rax
        call    g_DemoLumpName
        mov     rdi, rax
        call    G_TimeDemo
        jmp     D_DoomLoop
.notd:  mov     rdi, g_s_loadgame
        call    g_parmval
        test    rax, rax
        jz      .nolg
        movzx   edi, byte [rax]
        sub     edi, '0'
        call    G_LoadGame
.nolg:  cmp     dword [gameaction], ga_loadgame
        je      .loop
        cmp     dword [autostart], 0
        jne     .start
        cmp     dword [netgame], 0
        jne     .start
        call    D_StartTitle
        jmp     .loop
.start: mov     edi, [startskill]
        mov     esi, [startepisode]
        mov     edx, [startmap]
        call    G_InitNew
.loop:  jmp     D_DoomLoop
