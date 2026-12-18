; ===========================================================================
; d_main.asm - program start, main loop, timing (d_main.c + d_net.c)
;   spec 01 §1, §3.5, §7; 10 §0.4; 09 §14; 16 §16.2
; ===========================================================================
section .text

; ---------------------------------------------------------------------------
; D_PostEvent(event_t *ev) - put an event into the 64-entry ring (01 §2.1)
FUNC D_PostEvent
    mov edx, [esp+4]
    mov ecx, [eventhead]
    shl ecx, 4
    mov eax, [edx]
    mov [d_events+ecx], eax
    mov eax, [edx+4]
    mov [d_events+ecx+4], eax
    mov eax, [edx+8]
    mov [d_events+ecx+8], eax
    mov eax, [edx+12]
    mov [d_events+ecx+12], eax
    mov eax, [eventhead]
    inc eax
    and eax, 63
    mov [eventhead], eax
    ret

; D_ProcessEvents() - menu first, then G_Responder (01 §2.2)
FUNC D_ProcessEvents
    push ebx
    cmp byte [d_noinput], 0
    jne .done
.loop:
    mov ebx, [eventtail]
    cmp ebx, [eventhead]
    je .done
    shl ebx, 4
    add ebx, d_events
    push ebx
    call M_Responder
    add esp, 4
    test eax, eax
    jnz .next
    push ebx
    call G_Responder
    add esp, 4
.next:
    mov eax, [eventtail]
    inc eax
    and eax, 63
    mov [eventtail], eax
    jmp .loop
.done:
    pop ebx
    ret

; ---------------------------------------------------------------------------
; NetUpdate() - make commands for new time steps (01 §3.5)
FUNC NetUpdate
    push ebx
    push esi
    call I_GetTime
    mov esi, eax
    sub esi, [d_gametime]           ; newtics
    mov [d_gametime], eax
    test esi, esi
    jle .out
.loop:
    call I_StartTic
    call D_ProcessEvents
    call M_Ticker
    mov eax, [maketic]
    sub eax, [gametic]
    cmp eax, 3                      ; at most 3 commands wait
    jge .out
    mov eax, [consoleplayer]
    shl eax, 4                      ; 16 cmds per player
    mov ecx, [maketic]
    and ecx, 15
    add eax, ecx
    lea eax, [netcmds + eax*8]
    push eax
    call G_BuildTiccmd
    add esp, 4
    inc dword [maketic]
    dec esi
    jnz .loop
.out:
    pop esi
    pop ebx
    ret

; TryRunTics() - wait for a command, run one tic per waiting command
FUNC TryRunTics
    push ebx
    call NetUpdate
.wait:
    mov eax, [maketic]
    cmp eax, [gametic]
    jg .run
    call I_Sleep
    call NetUpdate
    jmp .wait
.run:
    mov ebx, [maketic]
    sub ebx, [gametic]
.tic:
    cmp dword [advancedemo], 0
    je .na
    call D_DoAdvanceDemo
.na:
    call G_Ticker
    inc dword [gametic]
    dec ebx
    jnz .tic
    pop ebx
    ret

; D_DoomLoop() - never returns
FUNC D_DoomLoop
    call TryRunTics                 ; first group, nothing drawn after it
.loop:
    call TryRunTics
    mov eax, [consoleplayer]
    imul eax, player_t_size
    push dword [players + eax + player_t.mo]
    call S_UpdateSounds
    add esp, 4
    call D_Display
    jmp .loop

; ---------------------------------------------------------------------------
; D_Display() - draw the picture (10 §0.4, 09 §14)
FUNC D_Display
    PROLOGUE 16
    cmp dword [nodrawers], 0
    jne .ret
    mov dword [d_redrawsbar], 0
    cmp dword [setsizeneeded], 0
    je .nosize
    call R_ExecuteSetViewSize
    mov dword [d_oldgamestate], -1
    mov dword [d_borderdrawcount], 3
.nosize:
    mov dword [d_wipe], 0
    mov eax, [gamestate]
    cmp eax, [wipegamestate]
    je .nowipe
    mov dword [d_wipe], 1
    ccall wipe_StartScreen, 0, 0, SCREENWIDTH, SCREENHEIGHT
.nowipe:
    cmp dword [gamestate], GS_LEVEL
    jne .nohe
    cmp dword [gametic], 0
    je .nohe
    call HU_Erase
.nohe:
    mov eax, [gamestate]
    cmp eax, GS_LEVEL
    je .lev
    cmp eax, GS_INTERMISSION
    je .int
    cmp eax, GS_FINALE
    je .fin
    cmp eax, GS_DEMOSCREEN
    jne .sw_done
    call D_PageDrawer
    jmp .sw_done
.int:
    call WI_Drawer
    jmp .sw_done
.fin:
    call F_Drawer
    jmp .sw_done
.lev:
    cmp dword [gametic], 0
    je .sw_done
    cmp dword [automapactive], 0
    je .noam
    call AM_Drawer
.noam:
    cmp dword [d_wipe], 0
    jne .rsb
    cmp dword [viewheight], 200
    je .c2
    cmp dword [d_fullscreen], 0
    jne .rsb
.c2:
    cmp dword [d_inhelpscreensstate], 0
    je .c3
    cmp dword [inhelpscreens], 0
    jne .c3
.rsb:
    mov dword [d_redrawsbar], 1
.c3:
    xor eax, eax
    cmp dword [viewheight], 200
    sete al
    mov [d_fullscreen], eax
    push dword [d_redrawsbar]
    push eax
    call ST_Drawer
    add esp, 8
.sw_done:
    call I_UpdateNoBlit
    ; 3D view
    cmp dword [gamestate], GS_LEVEL
    jne .nov
    cmp dword [gametic], 0
    je .nov
    cmp dword [automapactive], 0
    jne .nohu
    mov eax, [displayplayer]
    imul eax, player_t_size
    add eax, players
    push eax
    call R_RenderPlayerView
    add esp, 4
.nohu:
    call HU_Drawer
.nov:
    ; palette when the kind of screen changed to a non-level one
    mov eax, [gamestate]
    cmp eax, [d_oldgamestate]
    je .nopal
    cmp eax, GS_LEVEL
    je .nopal
    ccall W_CacheLumpName, d_s_playpal, PU_CACHE
    push eax
    call I_SetPalette
    add esp, 4
.nopal:
    ; border
    cmp dword [gamestate], GS_LEVEL
    jne .nob
    cmp dword [d_oldgamestate], GS_LEVEL
    je .nofill
    mov dword [d_viewactivestate], 0
    call R_FillBackScreen
.nofill:
    cmp dword [automapactive], 0
    jne .nob
    cmp dword [scaledviewwidth], 320
    je .nob
    cmp dword [menuactive], 0
    jne .b3
    cmp dword [d_menuactivestate], 0
    jne .b3
    cmp dword [d_viewactivestate], 0
    jne .b4
.b3:
    mov dword [d_borderdrawcount], 3
.b4:
    cmp dword [d_borderdrawcount], 0
    je .nob
    call R_DrawViewBorder
    dec dword [d_borderdrawcount]
.nob:
    mov eax, [menuactive]
    mov [d_menuactivestate], eax
    mov eax, [viewactive]
    mov [d_viewactivestate], eax
    mov eax, [inhelpscreens]
    mov [d_inhelpscreensstate], eax
    mov eax, [gamestate]
    mov [d_oldgamestate], eax
    mov [wipegamestate], eax
    ; pause graphic
    cmp dword [paused], 0
    je .nopause
    mov ecx, 4
    cmp dword [automapactive], 0
    jne .py
    mov ecx, [viewwindowy]
    add ecx, 4
.py:
    push ecx
    ccall W_CacheLumpName, d_s_mpause, PU_CACHE
    pop ecx
    mov edx, [scaledviewwidth]
    sub edx, 68
    sar edx, 1
    add edx, [viewwindowx]
    ccall V_DrawPatchDirect, edx, ecx, 0, eax
.nopause:
    call M_Drawer
    call NetUpdate
    cmp dword [d_wipe], 0
    jne .melt
    call I_FinishUpdate
    jmp .ret
.melt:
    ccall wipe_EndScreen, 0, 0, SCREENWIDTH, SCREENHEIGHT
    call I_GetTime
    dec eax
    mov [ebp-4], eax                ; wipestart
.mloop:
    call I_GetTime
    mov ebx, eax
    sub ebx, [ebp-4]
    jnz .gotit
    call I_Sleep
    jmp .mloop
.gotit:
    mov [ebp-4], eax
    ccall wipe_ScreenWipe, 1, 0, 0, SCREENWIDTH, SCREENHEIGHT, ebx
    mov [ebp-8], eax
    call I_UpdateNoBlit
    call M_Drawer
    call I_FinishUpdate
    cmp dword [ebp-8], 0
    je .mloop
.ret:
    EPILOGUE

; ---------------------------------------------------------------------------
; title loop (01 §7)
FUNC D_PageTicker
    dec dword [pagetic]
    jns .r
    call D_AdvanceDemo
.r: ret

FUNC D_PageDrawer
    ccall W_CacheLumpName, dword [pagename], PU_CACHE
    ccall V_DrawPatch, 0, 0, 0, eax
    ret

FUNC D_AdvanceDemo
    mov dword [advancedemo], 1
    ret

FUNC D_StartTitle
    mov dword [gameaction], ga_nothing
    mov dword [demosequence], -1
    call D_AdvanceDemo
    ret

FUNC D_DoAdvanceDemo
    mov eax, [consoleplayer]
    imul eax, player_t_size
    mov dword [players + eax + player_t.playerstate], PST_LIVE
    mov dword [advancedemo], 0
    mov dword [usergame], 0
    mov dword [paused], 0
    mov dword [gameaction], ga_nothing
    mov ecx, 6
    cmp dword [gameversion], exe_ultimate
    je .u7
    cmp dword [gameversion], exe_final
    jne .u6
.u7: mov ecx, 7
.u6:
    mov eax, [demosequence]
    inc eax
    xor edx, edx
    div ecx
    mov [demosequence], edx
    cmp edx, 0
    je .s0
    cmp edx, 1
    je .s1
    cmp edx, 2
    je .s2
    cmp edx, 3
    je .s3
    cmp edx, 4
    je .s4
    cmp edx, 5
    je .s5
    ccall G_DeferedPlayDemo, d_s_demo4
    ret
.s0:
    mov dword [gamestate], GS_DEMOSCREEN
    mov dword [pagename], d_s_titlepic
    cmp dword [gamemode], commercial
    jne .s0d1
    mov dword [pagetic], 35*11
    ccall S_StartMusic, mus_dm2ttl
    ret
.s0d1:
    mov dword [pagetic], 170
    ccall S_StartMusic, mus_intro
    ret
.s1: ccall G_DeferedPlayDemo, d_s_demo1
    ret
.s2: mov dword [pagetic], 200
    mov dword [gamestate], GS_DEMOSCREEN
    mov dword [pagename], d_s_credit
    ret
.s3: ccall G_DeferedPlayDemo, d_s_demo2
    ret
.s4: mov dword [gamestate], GS_DEMOSCREEN
    cmp dword [gamemode], commercial
    jne .s4d1
    mov dword [pagetic], 35*11
    mov dword [pagename], d_s_titlepic
    ccall S_StartMusic, mus_dm2ttl
    ret
.s4d1:
    mov dword [pagetic], 200
    mov dword [pagename], d_s_credit
    cmp dword [gameversion], exe_ultimate
    jge .s4r
    mov dword [pagename], d_s_help2
.s4r: ret
.s5: ccall G_DeferedPlayDemo, d_s_demo3
    ret

; ---------------------------------------------------------------------------
; D_IdentifyVersion - edition and version from the lumps (16 §16.2)
d_lumpidx:                          ; eax = name -> eax = index or -1; the very first lump doesn't count
    push eax
    call W_CheckNumForName
    add esp, 4
    test eax, eax
    jnz .r
    mov eax, -1
.r: ret

FUNC D_IdentifyVersion
    PROLOGUE
    ; game: first lump called MAP01 or E1M1
    mov esi, [lumpinfo]
    mov ecx, [numlumps]
    mov ebx, -1
.find:
    test ecx, ecx
    jz .found
    cmp dword [esi], 'MAP0'
    jne .n1
    cmp dword [esi+4], '1'
    jne .n1
    mov ebx, 1
    jmp .found
.n1:
    cmp dword [esi], 'E1M1'
    jne .n2
    cmp dword [esi+4], 0
    jne .n2
    mov ebx, 0
    jmp .found
.n2:
    add esi, 16
    dec ecx
    jmp .find
.found:
    cmp ebx, -1
    jne .known
    push d_s_badiwad
    call I_Error
.known:
    cmp ebx, 1
    jne .doom1
    mov dword [gamemode], commercial
    jmp .byDemos
.doom1:
    mov eax, d_s_e4m1
    call d_lumpidx
    cmp eax, -1
    je .notret
    mov dword [gamemode], retail
    mov dword [gameversion], exe_ultimate
    jmp .after
.notret:
    mov dword [gamemode], registered
    mov eax, d_s_e3m1
    call d_lumpidx
    cmp eax, -1
    jne .byDemos
    mov dword [gamemode], shareware
.byDemos:
    mov dword [gameversion], exe_doom_1_9
    mov edi, d_demonames
.dl:
    mov eax, [edi]
    test eax, eax
    jz .after
    add edi, 4
    call d_lumpidx
    cmp eax, -1
    je .dl
    push eax
    call W_CacheLumpNum
    add esp, 4
    movzx eax, byte [eax]
    cmp eax, 4
    ja .d1
    mov dword [gameversion], exe_doom_1_2
    jmp .after
.d1: cmp eax, 106
    jb .dl
    cmp eax, 109
    ja .dl
    sub eax, 106-exe_doom_1_666
    mov [gameversion], eax
.after:
    ; before Ultimate the retail edition becomes registered
    cmp dword [gameversion], exe_ultimate
    jge .ok
    cmp dword [gamemode], retail
    jne .ok
    mov dword [gamemode], registered
.ok:
    ; a Doom II file without MAP01 ignores all input (01 §2.1)
    cmp dword [gamemode], commercial
    jne .x
    ccall W_CheckNumForName, d_s_map01
    cmp eax, 0
    jge .x
    mov byte [d_noinput], 1
.x:
    EPILOGUE

; ---------------------------------------------------------------------------
; D_DoomMain() - start of the program (01 §1)
FUNC D_DoomMain
    PROLOGUE
    ccall I_Print, d_m_z
    call Z_Init
    ccall I_Print, d_m_w
    call W_Init
    call D_IdentifyVersion
    mov eax, [gamemode]
    ccall I_Printf, d_m_banner, dword [d_banners + eax*4]
    ccall I_Printf, d_m_ver, dword [gamemode], dword [gameversion]
    ccall I_Print, d_m_v
    call V_Init
    ccall I_Print, d_m_def
    call M_LoadDefaults
    ccall I_Print, d_m_m
    call M_Init
    ccall I_Print, d_m_r
    call R_Init
    ccall I_Print, d_m_nl
    ccall I_Print, d_m_p
    call P_Init
    ccall I_Print, d_m_i
    ccall I_Print, d_m_net
    mov dword [playeringame], 1
    mov dword [consoleplayer], 0
    mov dword [displayplayer], 0
    ccall I_Print, d_m_s
    mov eax, [snd_MusicVolume]
    shl eax, 3
    mov ecx, [snd_SfxVolume]
    shl ecx, 3
    ccall S_Init, ecx, eax
    ccall I_Print, d_m_hu
    call HU_Init
    ccall I_Print, d_m_st
    call ST_Init
    call D_StartTitle
    call D_DoomLoop
    EPILOGUE

section .data
d_s_playpal:  db "PLAYPAL", 0
d_s_mpause:   db "M_PAUSE", 0
d_s_titlepic: db "TITLEPIC", 0
d_s_credit:   db "CREDIT", 0
d_s_help2:    db "HELP2", 0
d_s_demo1:    db "demo1", 0
d_s_demo2:    db "demo2", 0
d_s_demo3:    db "demo3", 0
d_s_demo4:    db "demo4", 0
d_s_e4m1:     db "E4M1", 0
d_s_e3m1:     db "E3M1", 0
d_s_map01:    db "MAP01", 0
d_s_badiwad:  db "Unknown or invalid IWAD file.", 0
align 4
d_demonames:  dd d_s_demo1, d_s_demo2, d_s_demo3, 0
d_banners:    dd d_b0, d_b1, d_b2, d_b3, d_b2
d_b0: db "DOOM Shareware Startup v1.9", 0
d_b1: db "DOOM System Startup v1.9", 0
d_b2: db "DOOM 2: Hell on Earth v1.9", 0
d_b3: db "The Ultimate DOOM Startup v1.9", 0
d_m_banner: db "                         %s", 10, 0
d_m_ver:  db "(edition %d, version %d)", 10, 0
d_m_z:    db "Z_Init: Init zone memory allocation daemon.", 10, 0
d_m_w:    db "W_Init: Init WADfiles.", 10, 0
d_m_v:    db "V_Init: allocate screens.", 10, 0
d_m_def:  db "M_LoadDefaults: Load system defaults.", 10, 0
d_m_m:    db "M_Init: Init miscellaneous info.", 10, 0
d_m_r:    db "R_Init: Init DOOM refresh daemon - ", 0
d_m_nl:   db 10, 0
d_m_p:    db "P_Init: Init Playloop state.", 10, 0
d_m_i:    db "I_Init: Setting up machine state.", 10, 0
d_m_net:  db "D_CheckNetGame: Checking network game status.", 10, 0
d_m_s:    db "S_Init: Setting up sound.", 10, 0
d_m_hu:   db "HU_Init: Setting up heads up display.", 10, 0
d_m_st:   db "ST_Init: Init status bar.", 10, 0

align 4
GLOBAL_DATA wipegamestate
    dd GS_DEMOSCREEN
d_oldgamestate: dd -1
GLOBAL_DATA gamestate
    dd GS_DEMOSCREEN
GLOBAL_DATA gameversion
    dd exe_doom_1_9
GLOBAL_DATA gamemode
    dd indetermined
GLOBAL_DATA ticdup
    dd 1

section .bss
alignb 4
d_events:   resb 64*event_t_size
GLOBAL_DATA eventhead
    resd 1
GLOBAL_DATA eventtail
    resd 1
d_gametime: resd 1
GLOBAL_DATA maketic
    resd 1
GLOBAL_DATA netcmds
    resb MAXPLAYERS*16*ticcmd_t_size
GLOBAL_DATA advancedemo
    resd 1
GLOBAL_DATA demosequence
    resd 1
GLOBAL_DATA pagetic
    resd 1
GLOBAL_DATA pagename
    resd 1
GLOBAL_DATA nodrawers
    resd 1
GLOBAL_DATA noblit
    resd 1
GLOBAL_DATA singletics
    resd 1
GLOBAL_DATA devparm
    resd 1
GLOBAL_DATA modifiedgame
    resd 1
d_redrawsbar:         resd 1
d_wipe:               resd 1
d_fullscreen:         resd 1
d_viewactivestate:    resd 1
d_menuactivestate:    resd 1
d_inhelpscreensstate: resd 1
d_borderdrawcount:    resd 1
d_noinput:            resd 1
section .text
