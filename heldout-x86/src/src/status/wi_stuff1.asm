; ===========================================================================
; wi_stuff1.asm - intermission (wi_stuff.c): data, start, ticker. Spec 10 §5.
; ===========================================================================

%define WI_STATCOUNT   0
%define WI_SHOWNEXTLOC 1
%define WI_NOSTATE     (-1)
%define WIA_ALWAYS 0
%define WIA_LEVEL  2

struc wi_anim_t
  .type    resd 1
  .period  resd 1
  .nanims  resd 1
  .x       resd 1
  .y       resd 1
  .data1   resd 1
  .p       resd 3
  .nexttic resd 1
  .ctr     resd 1
endstruc

%macro WIANIM 6
    dd %1, %2, %3, %4, %5, %6, 0, 0, 0, 0, 0
%endmacro

section .text

; wi_loadopt(name) -> patch or 0
wi_loadopt:
    ccall W_CheckNumForName, dword [esp+4]
    test eax, eax
    js .no
    ccall W_CacheLumpNum, eax, PU_STATIC
    ret
.no: xor eax, eax
    ret

; wi_lname(map index 0-based) -> patch of the map's name; fatal if missing
wi_lname:
    mov eax, [esp+4]
    cmp dword [gamemode], commercial
    jne .d1
    ccall M_Sprintf, wi_namebuf, wi_f_cwilv, eax
    jmp .l
.d1:
    mov ecx, [wi_wbs]
    ccall M_Sprintf, wi_namebuf, wi_f_wilv, dword [ecx + wbstartstruct_t.epsd], eax
.l: ccall W_CacheLumpName, wi_namebuf, PU_STATIC
    ret

; WI_Start(wbstartstruct_t*)
FUNC WI_Start
    PROLOGUE 0
    ; WI_initVariables
    mov esi, [ebp+8]
    mov [wi_wbs], esi
    mov dword [wi_acc], 0
    mov dword [wi_cnt], 0
    mov dword [wi_bcnt], 0
    mov eax, [esi + wbstartstruct_t.pnum]
    mov [wi_me], eax
    lea eax, [esi + wbstartstruct_t.plyr]
    mov [wi_plrs], eax
    mov eax, 1
    cmp dword [esi + wbstartstruct_t.maxkills], 0
    jne .k
    mov [esi + wbstartstruct_t.maxkills], eax
.k: cmp dword [esi + wbstartstruct_t.maxitems], 0
    jne .i
    mov [esi + wbstartstruct_t.maxitems], eax
.i: cmp dword [esi + wbstartstruct_t.maxsecret], 0
    jne .s
    mov [esi + wbstartstruct_t.maxsecret], eax
.s: cmp dword [gamemode], retail
    je .e
    cmp dword [esi + wbstartstruct_t.epsd], 2
    jle .e
    sub dword [esi + wbstartstruct_t.epsd], 3
.e:
    ; WI_loadData
    mov eax, wi_s_interpic
    cmp dword [gamemode], commercial
    je .bg
    mov ecx, [esi + wbstartstruct_t.epsd]
    cmp ecx, 3
    je .bg
    push ecx
    push wi_f_wimap
    push wi_namebuf2
    call M_Sprintf
    add esp, 12
    mov eax, wi_namebuf2
.bg: ccall W_CacheLumpName, eax, PU_STATIC
    mov [wi_bg], eax
    cmp dword [gamemode], commercial
    je .common
    ccall wi_loadopt, wi_s_urh0
    mov [wi_yah], eax
    ccall wi_loadopt, wi_s_urh1
    mov [wi_yah+4], eax
    ccall wi_loadopt, wi_s_splat
    mov [wi_splat], eax
    mov eax, [esi + wbstartstruct_t.epsd]
    cmp eax, 3
    jae .common
    ; animation pictures
    mov edi, [wi_animtab + eax*4]
    xor ebx, ebx                    ; j
.aj: mov eax, [esi + wbstartstruct_t.epsd]
    cmp ebx, [wi_numanims + eax*4]
    jae .common
    push ebx
    xor ebx, ebx                    ; i
.ai: cmp ebx, [edi + wi_anim_t.nanims]
    jae .an
    cmp dword [esi + wbstartstruct_t.epsd], 1
    jne .ld
    cmp dword [esp], 8
    jne .ld
    mov eax, [wi_ep1anims + 4*wi_anim_t_size + wi_anim_t.p + ebx*4]
    jmp .st
.ld: push ebx
    push dword [esp+4]
    push dword [esi + wbstartstruct_t.epsd]
    push wi_f_wia
    push wi_namebuf
    call M_Sprintf
    add esp, 20
    ccall W_CacheLumpName, wi_namebuf, PU_STATIC
.st: mov [edi + wi_anim_t.p + ebx*4], eax
    inc ebx
    jmp .ai
.an: pop ebx
    inc ebx
    add edi, wi_anim_t_size
    jmp .aj
.common:
    ccall wi_loadopt, wi_s_minus
    mov [wi_minus], eax
    xor ebx, ebx
.nl: ccall M_Sprintf, wi_namebuf, wi_f_num, ebx
    ccall W_CacheLumpName, wi_namebuf, PU_STATIC
    mov [wi_num + ebx*4], eax
    inc ebx
    cmp ebx, 10
    jb .nl
    mov esi, wi_lumplist
    mov edi, wi_patches
.pl: lodsd
    test eax, eax
    jz .pd
    ccall W_CacheLumpName, eax, PU_STATIC
    stosd
    jmp .pl
.pd: ccall wi_loadopt, wi_s_obj
    mov [wi_obj], eax
    xor ebx, ebx
.pb: ccall M_Sprintf, wi_namebuf, wi_f_stpb, ebx
    ccall W_CacheLumpName, wi_namebuf, PU_STATIC
    mov [wi_p + ebx*4], eax
    inc ebx
    cmp ebx, MAXPLAYERS
    jb .pb
    ; initialise the statistics
    cmp dword [deathmatch], 0
    je .nd
    call wi_initDeathmatchStats
    jmp .r
.nd: cmp dword [netgame], 0
    je .sp
    call wi_initNetgameStats
    jmp .r
.sp: call wi_initStats
.r: EPILOGUE

; WI_End
FUNC WI_End
    ret

; WI_initAnimatedBack - spec 10 §5.7 (display draws for episodes 1 and 3)
wi_initAnimatedBack:
    push ebx
    push esi
    cmp dword [gamemode], commercial
    je .r
    mov eax, [wi_wbs]
    mov eax, [eax + wbstartstruct_t.epsd]
    cmp eax, 2
    ja .r
    mov esi, [wi_animtab + eax*4]
    mov ebx, [wi_numanims + eax*4]
.l: mov dword [esi + wi_anim_t.ctr], -1
    mov eax, [wi_bcnt]
    inc eax
    cmp dword [esi + wi_anim_t.type], WIA_ALWAYS
    jne .s
    call M_Random
    xor edx, edx
    div dword [esi + wi_anim_t.period]
    lea eax, [edx + 1]
    add eax, [wi_bcnt]
.s: mov [esi + wi_anim_t.nexttic], eax
    add esi, wi_anim_t_size
    dec ebx
    jnz .l
.r: pop esi
    pop ebx
    ret

; WI_updateAnimatedBack
wi_updateAnimatedBack:
    push ebx
    push esi
    cmp dword [gamemode], commercial
    je .r
    mov eax, [wi_wbs]
    mov eax, [eax + wbstartstruct_t.epsd]
    cmp eax, 2
    ja .r
    mov esi, [wi_animtab + eax*4]
    mov ecx, [wi_numanims + eax*4]
    xor ebx, ebx                    ; i
.l: mov eax, [wi_bcnt]
    cmp eax, [esi + wi_anim_t.nexttic]
    jne .n
    cmp dword [esi + wi_anim_t.type], WIA_ALWAYS
    jne .lev
    mov edx, [esi + wi_anim_t.ctr]
    inc edx
    cmp edx, [esi + wi_anim_t.nanims]
    jl .a1
    xor edx, edx
.a1: mov [esi + wi_anim_t.ctr], edx
    add eax, [esi + wi_anim_t.period]
    mov [esi + wi_anim_t.nexttic], eax
    jmp .n
.lev:
    cmp ebx, 7
    jne .l1
    cmp dword [wi_state], WI_STATCOUNT
    je .n
.l1: mov edx, [wi_wbs]
    mov edx, [edx + wbstartstruct_t.next]
    cmp edx, [esi + wi_anim_t.data1]
    jne .n
    mov edx, [esi + wi_anim_t.ctr]
    inc edx
    cmp edx, [esi + wi_anim_t.nanims]
    jne .l2
    dec edx
.l2: mov [esi + wi_anim_t.ctr], edx
    add eax, [esi + wi_anim_t.period]
    mov [esi + wi_anim_t.nexttic], eax
.n: add esi, wi_anim_t_size
    inc ebx
    cmp ebx, ecx
    jb .l
.r: pop esi
    pop ebx
    ret

; WI_Ticker - spec 10 §5.2
FUNC WI_Ticker
    PROLOGUE 0
    inc dword [wi_bcnt]
    cmp dword [wi_bcnt], 1
    jne .acc
    mov eax, mus_inter
    cmp dword [gamemode], commercial
    jne .m
    mov eax, mus_dm2int
.m: ccall S_ChangeMusic, eax, 1
.acc:
    ; WI_checkForAccelerate
    mov esi, players
    xor ebx, ebx
.pl: cmp dword [playeringame + ebx*4], 0
    je .pn
    test byte [esi + player_t.cmd + ticcmd_t.buttons], BT_ATTACK
    jz .na
    cmp dword [esi + player_t.attackdown], 0
    jne .a1
    mov dword [wi_acc], 1
.a1: mov dword [esi + player_t.attackdown], 1
    jmp .u
.na: mov dword [esi + player_t.attackdown], 0
.u: test byte [esi + player_t.cmd + ticcmd_t.buttons], BT_USE
    jz .nu
    cmp dword [esi + player_t.usedown], 0
    jne .u1
    mov dword [wi_acc], 1
.u1: mov dword [esi + player_t.usedown], 1
    jmp .pn
.nu: mov dword [esi + player_t.usedown], 0
.pn: add esi, player_t_size
    inc ebx
    cmp ebx, MAXPLAYERS
    jb .pl
    mov eax, [wi_state]
    cmp eax, WI_STATCOUNT
    jne .snl
    cmp dword [deathmatch], 0
    je .c1
    call wi_updateDeathmatchStats
    jmp .r
.c1: cmp dword [netgame], 0
    je .c2
    call wi_updateNetgameStats
    jmp .r
.c2: call wi_updateStats
    jmp .r
.snl:
    cmp eax, WI_SHOWNEXTLOC
    jne .nos
    call wi_updateAnimatedBack
    dec dword [wi_cnt]
    jz .tonos
    cmp dword [wi_acc], 0
    jne .tonos
    mov eax, [wi_cnt]
    and eax, 31
    cmp eax, 20
    setb al
    movzx eax, al
    mov [wi_pointeron], eax
    jmp .r
.tonos:
    call wi_initNoState
    jmp .r
.nos:
    call wi_updateAnimatedBack
    dec dword [wi_cnt]
    jnz .r
    call WI_End
    call G_WorldDone
.r: EPILOGUE

wi_initNoState:
    mov dword [wi_state], WI_NOSTATE
    mov dword [wi_acc], 0
    mov dword [wi_cnt], 10
    ret

wi_initShowNextLoc:
    mov dword [wi_state], WI_SHOWNEXTLOC
    mov dword [wi_acc], 0
    mov dword [wi_cnt], 4*TICRATE
    jmp wi_initAnimatedBack

; next phase after the statistics' wait
wi_nextphase:
    cmp dword [gamemode], commercial
    je wi_initNoState
    jmp wi_initShowNextLoc

wi_snd:
    ccall S_StartSound, 0, dword [esp+4]
    ret

; pistol sound every 4th tic of the intermission clock
wi_pistol:
    test dword [wi_bcnt], 3
    jnz .r
    ccall S_StartSound, 0, sfx_pistol
.r: ret

section .data
align 4
wi_ep0anims:
    WIANIM WIA_ALWAYS, 11, 3, 224, 104, 0
    WIANIM WIA_ALWAYS, 11, 3, 184, 160, 0
    WIANIM WIA_ALWAYS, 11, 3, 112, 136, 0
    WIANIM WIA_ALWAYS, 11, 3, 72, 112, 0
    WIANIM WIA_ALWAYS, 11, 3, 88, 96, 0
    WIANIM WIA_ALWAYS, 11, 3, 64, 48, 0
    WIANIM WIA_ALWAYS, 11, 3, 192, 40, 0
    WIANIM WIA_ALWAYS, 11, 3, 136, 16, 0
    WIANIM WIA_ALWAYS, 11, 3, 80, 16, 0
    WIANIM WIA_ALWAYS, 11, 3, 64, 24, 0
wi_ep1anims:
    WIANIM WIA_LEVEL, 11, 1, 128, 136, 1
    WIANIM WIA_LEVEL, 11, 1, 128, 136, 2
    WIANIM WIA_LEVEL, 11, 1, 128, 136, 3
    WIANIM WIA_LEVEL, 11, 1, 128, 136, 4
    WIANIM WIA_LEVEL, 11, 1, 128, 136, 5
    WIANIM WIA_LEVEL, 11, 1, 128, 136, 6
    WIANIM WIA_LEVEL, 11, 1, 128, 136, 7
    WIANIM WIA_LEVEL, 11, 3, 192, 144, 8
    WIANIM WIA_LEVEL, 11, 1, 128, 136, 8
wi_ep2anims:
    WIANIM WIA_ALWAYS, 11, 3, 104, 168, 0
    WIANIM WIA_ALWAYS, 11, 3, 40, 136, 0
    WIANIM WIA_ALWAYS, 11, 3, 160, 96, 0
    WIANIM WIA_ALWAYS, 11, 3, 104, 80, 0
    WIANIM WIA_ALWAYS, 11, 3, 120, 32, 0
    WIANIM WIA_ALWAYS, 8, 3, 40, 0, 0
wi_animtab:  dd wi_ep0anims, wi_ep1anims, wi_ep2anims
wi_numanims: dd 10, 9, 6
wi_lnodes:   ; (x, y) of maps 1..9 for episodes 1..3
    dd 185,164, 148,143, 69,122, 209,102, 116,89, 166,55, 71,56, 135,29, 71,24
    dd 254,25, 97,50, 188,64, 128,78, 214,92, 133,130, 208,136, 148,140, 235,158
    dd 156,168, 48,154, 174,95, 265,75, 130,48, 279,23, 198,48, 140,25, 281,136
wi_lumplist:
    dd wi_s_pcnt, wi_s_f, wi_s_enter, wi_s_ostk, wi_s_osts, wi_s_scrt2, wi_s_osti
    dd wi_s_frgs, wi_s_colon, wi_s_time, wi_s_sucks, wi_s_par, wi_s_kilrs
    dd wi_s_vctms, wi_s_mstt, wi_s_star, wi_s_bstar, 0
wi_s_interpic: db "INTERPIC", 0
wi_f_wimap:  db "WIMAP%d", 0
wi_f_cwilv:  db "CWILV%02d", 0
wi_f_wilv:   db "WILV%d%d", 0
wi_f_wia:    db "WIA%d%02d%02d", 0
wi_f_num:    db "WINUM%d", 0
wi_f_stpb:   db "STPB%d", 0
wi_s_urh0:   db "WIURH0", 0
wi_s_urh1:   db "WIURH1", 0
wi_s_splat:  db "WISPLAT", 0
wi_s_minus:  db "WIMINUS", 0
wi_s_obj:    db "WIOBJ", 0
wi_s_pcnt:   db "WIPCNT", 0
wi_s_f:      db "WIF", 0
wi_s_enter:  db "WIENTER", 0
wi_s_ostk:   db "WIOSTK", 0
wi_s_osts:   db "WIOSTS", 0
wi_s_scrt2:  db "WISCRT2", 0
wi_s_osti:   db "WIOSTI", 0
wi_s_frgs:   db "WIFRGS", 0
wi_s_colon:  db "WICOLON", 0
wi_s_time:   db "WITIME", 0
wi_s_sucks:  db "WISUCKS", 0
wi_s_par:    db "WIPAR", 0
wi_s_kilrs:  db "WIKILRS", 0
wi_s_vctms:  db "WIVCTMS", 0
wi_s_mstt:   db "WIMSTT", 0
wi_s_star:   db "STFST01", 0
wi_s_bstar:  db "STFDEAD0", 0

section .bss
alignb 4
wi_namebuf:  resb 16
wi_namebuf2: resb 16
wi_wbs:      resd 1
wi_me:       resd 1
wi_plrs:     resd 1
wi_acc:      resd 1
wi_state:    resd 1
wi_cnt:      resd 1
wi_bcnt:     resd 1
wi_pointeron: resd 1
wi_bg:       resd 1
wi_yah:      resd 2
wi_splat:    resd 1
wi_minus:    resd 1
wi_obj:      resd 1
wi_num:      resd 10
wi_p:        resd MAXPLAYERS
wi_patches:            ; same order as wi_lumplist
wi_percent:  resd 1
wi_finished: resd 1
wi_entering: resd 1
wi_kills:    resd 1
wi_secret:   resd 1
wi_sp_secret: resd 1
wi_items:    resd 1
wi_frags:    resd 1
wi_colon:    resd 1
wi_time:     resd 1
wi_sucks:    resd 1
wi_par:      resd 1
wi_killers:  resd 1
wi_victims:  resd 1
wi_total:    resd 1
wi_star:     resd 1
wi_bstar:    resd 1
section .text
