; =====================================================================
; screen_am.asm -- automap (linuxdoom am_map.c), module u2_
; Spec: chapter 10 §3.
; Also holds small helpers shared by the u2_ files (u2_cachenum).
; =====================================================================

%define U2_FW 320
%define U2_FH 168
%define U2_AM_MSGHEADER  (('a'<<24)+('m'<<16))
%define U2_AM_MSGENTERED (U2_AM_MSGHEADER | ('e'<<8))
%define U2_AM_MSGEXITED  (U2_AM_MSGHEADER | ('x'<<8))

%ifndef U2_HALF_DEFINED
%define U2_HALF_DEFINED
; C division by 2 (toward zero) of a 32-bit register
%macro U2_HALF 1
        bt      %1, 31
        adc     %1, 0
        sar     %1, 1
%endmacro
%endif

; outcode: %1 = dest reg, %2 = x reg, %3 = y reg
%macro U2_OUTCODE 3
        xor     %1, %1
        cmp     %3, 0
        jge     %%a
        or      %1, 8
        jmp     %%b
%%a:    cmp     %3, U2_FH
        jl      %%b
        or      %1, 4
%%b:    cmp     %2, 0
        jge     %%c
        or      %1, 1
        jmp     %%d
%%c:    cmp     %2, U2_FW
        jl      %%d
        or      %1, 2
%%d:
%endmacro

section .data
align 4
u2_am_cheating:     dd 0          ; 0 normal, 1 all lines, 2 lines and things
u2_am_grid:         dd 0
u2_am_followplayer: dd 1
u2_am_stopped:      dd 1
u2_am_lastlevel:    dd -1
u2_am_lastepisode:  dd -1
u2_am_scale_mtof:   dd 13107      ; INITSCALEMTOF (0.2)
u2_am_scale_ftom:   dd 0
u2_am_mtof_zoommul: dd FRACUNIT
u2_am_ftom_zoommul: dd FRACUNIT
u2_am_bigstate:     dd 0
u2_am_cheatpos:     dd 0
; key sequence of the map cheat; patchable (terminated by 0xff or 0, max 7 chars)
u2_am_cheatseq:     db 'iddt', 0xff, 0, 0, 0

u2_am_notify_enter: dd ev_keyup, U2_AM_MSGENTERED, 0, 0
; spec 10 §3.2: closing feeds the cheats a key with the code 0
u2_am_notify_exit:  dd ev_keydown, 0, U2_AM_MSGEXITED, 0

u2_s_ammnum: db 'AMMNUM', 0

; shapes (raw, already scaled), each line: ax, ay, bx, by
u2_am_player_arrow:
        dd -1048576, 0, 1198372, 0
        dd 1198372, 0, 599186, 299593
        dd 1198372, 0, 599186, -299593
        dd -1048576, 0, -1348168, 299593
        dd -1048576, 0, -1348168, -299593
        dd -748983, 0, -1048576, 299593
        dd -748983, 0, -1048576, -299593
U2_NUMPLYRLINES equ 7
u2_am_cheat_arrow:
        dd -1048576, 0, 1198372, 0
        dd 1198372, 0, 599186, 199728
        dd 1198372, 0, 599186, -199728
        dd -1048576, 0, -1348168, 199728
        dd -1048576, 0, -1348168, -199728
        dd -748983, 0, -1048576, 199728
        dd -748983, 0, -1048576, -199728
        dd -599186, 0, -599186, -199728
        dd -599186, -199728, -399458, -199728
        dd -399458, -199728, -399458, 299593
        dd -199728, 0, -199728, -199728
        dd -199728, -199728, 0, -199728
        dd 0, -199728, 0, 299593
        dd 199728, 299593, 199728, -171196
        dd 199728, -171196, 237177, -208645
        dd 237177, -208645, 319565, -171196
U2_NUMCHEATPLYRLINES equ 16
u2_am_thintriangle:
        dd -524288, -734000, 1048576, 0
        dd 1048576, 0, -524288, 734000
        dd -524288, 734000, -524288, -734000
u2_am_their_colors: dd 112, 96, 64, 176

section .bss
alignb 4
u2_am_m_x:   resd 1
u2_am_m_y:   resd 1
u2_am_m_x2:  resd 1
u2_am_m_y2:  resd 1
u2_am_m_w:   resd 1
u2_am_m_h:   resd 1
u2_am_min_x: resd 1
u2_am_min_y: resd 1
u2_am_max_x: resd 1
u2_am_max_y: resd 1
u2_am_min_scale: resd 1
u2_am_max_scale: resd 1
u2_am_old_m_x: resd 1
u2_am_old_m_y: resd 1
u2_am_old_m_w: resd 1
u2_am_old_m_h: resd 1
u2_am_oldloc_x: resd 1
u2_am_oldloc_y: resd 1
u2_am_paninc_x: resd 1
u2_am_paninc_y: resd 1
u2_am_plr:     resd 1
u2_am_amclock: resd 1
u2_am_markpoints: resd 20        ; x,y pairs; x = -1 means unused
u2_am_markpointnum: resd 1
u2_am_marknums: resd 10
u2_am_ml:      resd 4            ; map line: ax, ay, bx, by
u2_am_msgbuf:  resb 80
u2_namebuf:    resb 16

section .text

; ---------------------------------------------------------------------
; u2_cachenum(rdi=prefix zstring, esi=number >= 0, edx=digits) -> rax patch
; builds prefix + zero-padded decimal number and caches the lump.
; ---------------------------------------------------------------------
u2_cachenum:
        call    u2_buildname
        mov     edi, u2_namebuf
        jmp     W_CacheLumpName

; u2_buildname: same arguments, result name in u2_namebuf
u2_buildname:
        push    rbx
        mov     ebx, u2_namebuf
.cp:    mov     al, [rdi]
        test    al, al
        jz      .num
        mov     [rbx], al
        inc     rdi
        inc     rbx
        jmp     .cp
.num:   mov     ecx, edx
        mov     eax, esi
        lea     rdi, [rbx+rcx]
        mov     byte [rdi], 0
        mov     r8d, 10
.dg:    test    ecx, ecx
        jz      .done
        xor     edx, edx
        div     r8d
        add     dl, '0'
        dec     rdi
        mov     [rdi], dl
        dec     ecx
        jmp     .dg
.done:  pop     rbx
        ret

; FTOM of eax (pixels) -> eax units (clobbers edx)
u2_am_ftom:
        shl     eax, 16
        imul    dword [u2_am_scale_ftom]
        shrd    eax, edx, 16
        ret

; MTOF of eax (units) -> eax pixels (clobbers edx)
u2_am_mtof:
        imul    dword [u2_am_scale_mtof]
        shrd    eax, edx, 16
        sar     eax, 16
        ret

u2_am_setx2y2:
        mov     eax, [u2_am_m_x]
        add     eax, [u2_am_m_w]
        mov     [u2_am_m_x2], eax
        mov     eax, [u2_am_m_y]
        add     eax, [u2_am_m_h]
        mov     [u2_am_m_y2], eax
        ret

; ---------------------------------------------------------------------
u2_am_activatenewscale:
        mov     eax, [u2_am_m_w]
        U2_HALF eax
        add     [u2_am_m_x], eax
        mov     eax, [u2_am_m_h]
        U2_HALF eax
        add     [u2_am_m_y], eax
        mov     eax, U2_FW
        call    u2_am_ftom
        mov     [u2_am_m_w], eax
        mov     eax, U2_FH
        call    u2_am_ftom
        mov     [u2_am_m_h], eax
        mov     eax, [u2_am_m_w]
        U2_HALF eax
        sub     [u2_am_m_x], eax
        mov     eax, [u2_am_m_h]
        U2_HALF eax
        sub     [u2_am_m_y], eax
        jmp     u2_am_setx2y2

u2_am_savescaleandloc:
        mov     eax, [u2_am_m_x]
        mov     [u2_am_old_m_x], eax
        mov     eax, [u2_am_m_y]
        mov     [u2_am_old_m_y], eax
        mov     eax, [u2_am_m_w]
        mov     [u2_am_old_m_w], eax
        mov     eax, [u2_am_m_h]
        mov     [u2_am_old_m_h], eax
        ret

u2_am_restorescaleandloc:
        mov     eax, [u2_am_old_m_w]
        mov     [u2_am_m_w], eax
        mov     eax, [u2_am_old_m_h]
        mov     [u2_am_m_h], eax
        cmp     dword [u2_am_followplayer], 0
        jne     .follow
        mov     eax, [u2_am_old_m_x]
        mov     [u2_am_m_x], eax
        mov     eax, [u2_am_old_m_y]
        mov     [u2_am_m_y], eax
        jmp     .set
.follow:
        mov     ecx, [u2_am_plr]
        mov     ecx, [rcx+player.mo]
        mov     eax, [u2_am_m_w]
        U2_HALF eax
        mov     edx, [rcx+mobj.x]
        sub     edx, eax
        mov     [u2_am_m_x], edx
        mov     eax, [u2_am_m_h]
        U2_HALF eax
        mov     edx, [rcx+mobj.y]
        sub     edx, eax
        mov     [u2_am_m_y], edx
.set:   call    u2_am_setx2y2
        mov     edi, U2_FW << 16
        mov     esi, [u2_am_m_w]
        call    FixedDiv
        mov     [u2_am_scale_mtof], eax
        mov     edi, FRACUNIT
        mov     esi, eax
        call    FixedDiv
        mov     [u2_am_scale_ftom], eax
        ret

u2_am_addmark:
        mov     ecx, [u2_am_markpointnum]
        mov     eax, [u2_am_m_w]
        U2_HALF eax
        add     eax, [u2_am_m_x]
        mov     [u2_am_markpoints+rcx*8], eax
        mov     eax, [u2_am_m_h]
        U2_HALF eax
        add     eax, [u2_am_m_y]
        mov     [u2_am_markpoints+rcx*8+4], eax
        inc     ecx
        cmp     ecx, 10
        jl      .ok
        xor     ecx, ecx
.ok:    mov     [u2_am_markpointnum], ecx
        ret

u2_am_clearmarks:
        xor     ecx, ecx
.l:     mov     dword [u2_am_markpoints+rcx*8], -1
        inc     ecx
        cmp     ecx, 10
        jl      .l
        mov     dword [u2_am_markpointnum], 0
        ret

u2_am_findminmax:
        mov     eax, MAXINT
        mov     [u2_am_min_x], eax
        mov     [u2_am_min_y], eax
        neg     eax
        mov     [u2_am_max_x], eax
        mov     [u2_am_max_y], eax
        mov     ecx, [numvertexes]
        mov     esi, [vertexes]
.l:     test    ecx, ecx
        jle     .done
        mov     eax, [rsi+vertex.x]
        cmp     eax, [u2_am_min_x]
        jge     .x1
        mov     [u2_am_min_x], eax
        jmp     .y
.x1:    cmp     eax, [u2_am_max_x]
        jle     .y
        mov     [u2_am_max_x], eax
.y:     mov     eax, [rsi+vertex.y]
        cmp     eax, [u2_am_min_y]
        jge     .y1
        mov     [u2_am_min_y], eax
        jmp     .n
.y1:    cmp     eax, [u2_am_max_y]
        jle     .n
        mov     [u2_am_max_y], eax
.n:     add     rsi, vertex_size
        dec     ecx
        jmp     .l
.done:  push    rbx
        mov     esi, [u2_am_max_x]
        sub     esi, [u2_am_min_x]
        mov     edi, U2_FW << 16
        call    FixedDiv
        mov     ebx, eax
        mov     esi, [u2_am_max_y]
        sub     esi, [u2_am_min_y]
        mov     edi, U2_FH << 16
        call    FixedDiv
        cmp     ebx, eax
        jl      .a
        mov     ebx, eax
.a:     mov     [u2_am_min_scale], ebx
        mov     dword [u2_am_max_scale], 344064
        pop     rbx
        ret

u2_am_changewindowloc:
        mov     eax, [u2_am_paninc_x]
        or      eax, [u2_am_paninc_y]
        jz      .1
        mov     dword [u2_am_followplayer], 0
        mov     dword [u2_am_oldloc_x], MAXINT
.1:     mov     eax, [u2_am_paninc_x]
        add     [u2_am_m_x], eax
        mov     eax, [u2_am_paninc_y]
        add     [u2_am_m_y], eax
        mov     ecx, [u2_am_m_w]
        U2_HALF ecx
        mov     eax, [u2_am_m_x]
        add     eax, ecx
        cmp     eax, [u2_am_max_x]
        jle     .2
        mov     eax, [u2_am_max_x]
        sub     eax, ecx
        mov     [u2_am_m_x], eax
        jmp     .3
.2:     cmp     eax, [u2_am_min_x]
        jge     .3
        mov     eax, [u2_am_min_x]
        sub     eax, ecx
        mov     [u2_am_m_x], eax
.3:     mov     ecx, [u2_am_m_h]
        U2_HALF ecx
        mov     eax, [u2_am_m_y]
        add     eax, ecx
        cmp     eax, [u2_am_max_y]
        jle     .4
        mov     eax, [u2_am_max_y]
        sub     eax, ecx
        mov     [u2_am_m_y], eax
        jmp     .5
.4:     cmp     eax, [u2_am_min_y]
        jge     .5
        mov     eax, [u2_am_min_y]
        sub     eax, ecx
        mov     [u2_am_m_y], eax
.5:     jmp     u2_am_setx2y2

u2_am_initvariables:
        mov     dword [automapactive], 1
        mov     dword [u2_am_oldloc_x], MAXINT
        mov     dword [u2_am_amclock], 0
        mov     dword [u2_am_paninc_x], 0
        mov     dword [u2_am_paninc_y], 0
        mov     dword [u2_am_ftom_zoommul], FRACUNIT
        mov     dword [u2_am_mtof_zoommul], FRACUNIT
        mov     eax, U2_FW
        call    u2_am_ftom
        mov     [u2_am_m_w], eax
        mov     eax, U2_FH
        call    u2_am_ftom
        mov     [u2_am_m_h], eax
        mov     eax, [consoleplayer]
        cmp     dword [playeringame+rax*4], 0
        jne     .found
        xor     eax, eax
.l:     cmp     dword [playeringame+rax*4], 0
        jne     .found
        inc     eax
        cmp     eax, MAXPLAYERS
        jl      .l
        mov     eax, [consoleplayer]
.found: imul    eax, eax, player_size
        add     eax, players
        mov     [u2_am_plr], eax
        mov     ecx, [rax+player.mo]
        mov     eax, [u2_am_m_w]
        U2_HALF eax
        mov     edx, [rcx+mobj.x]
        sub     edx, eax
        mov     [u2_am_m_x], edx
        mov     eax, [u2_am_m_h]
        U2_HALF eax
        mov     edx, [rcx+mobj.y]
        sub     edx, eax
        mov     [u2_am_m_y], edx
        call    u2_am_changewindowloc
        call    u2_am_savescaleandloc
        mov     edi, u2_am_notify_enter
        jmp     ST_Responder

u2_am_loadpics:
        push    rbx
        xor     ebx, ebx
.l:     mov     edi, u2_s_ammnum
        mov     esi, ebx
        mov     edx, 1
        call    u2_cachenum
        mov     [u2_am_marknums+rbx*4], eax
        inc     ebx
        cmp     ebx, 10
        jl      .l
        pop     rbx
        ret

u2_am_levelinit:
        call    u2_am_clearmarks
        call    u2_am_findminmax
        mov     edi, [u2_am_min_scale]
        mov     esi, 45875
        call    FixedDiv
        cmp     eax, [u2_am_max_scale]
        jle     .ok
        mov     eax, [u2_am_min_scale]
.ok:    mov     [u2_am_scale_mtof], eax
        mov     edi, FRACUNIT
        mov     esi, eax
        call    FixedDiv
        mov     [u2_am_scale_ftom], eax
        ret

; ---------------------------------------------------------------------
AM_Stop:
        mov     dword [automapactive], 0
        mov     edi, u2_am_notify_exit
        call    ST_Responder
        mov     dword [u2_am_stopped], 1
        ret

AM_Start:
        cmp     dword [u2_am_stopped], 0
        jne     .s
        call    AM_Stop
.s:     mov     dword [u2_am_stopped], 0
        mov     eax, [gamemap]
        cmp     eax, [u2_am_lastlevel]
        jne     .init
        mov     eax, [gameepisode]
        cmp     eax, [u2_am_lastepisode]
        je      .skip
.init:  call    u2_am_levelinit
        mov     eax, [gamemap]
        mov     [u2_am_lastlevel], eax
        mov     eax, [gameepisode]
        mov     [u2_am_lastepisode], eax
.skip:  call    u2_am_initvariables
        jmp     u2_am_loadpics

u2_am_setscale_common:          ; eax = scale_mtof
        mov     [u2_am_scale_mtof], eax
        mov     edi, FRACUNIT
        mov     esi, eax
        call    FixedDiv
        mov     [u2_am_scale_ftom], eax
        jmp     u2_am_activatenewscale

u2_am_minoutwindowscale:
        mov     eax, [u2_am_min_scale]
        jmp     u2_am_setscale_common

u2_am_maxoutwindowscale:
        mov     eax, [u2_am_max_scale]
        jmp     u2_am_setscale_common

u2_am_changewindowscale:
        mov     eax, [u2_am_scale_mtof]
        imul    dword [u2_am_mtof_zoommul]
        shrd    eax, edx, 16
        mov     [u2_am_scale_mtof], eax
        mov     edi, FRACUNIT
        mov     esi, eax
        call    FixedDiv
        mov     [u2_am_scale_ftom], eax
        mov     eax, [u2_am_scale_mtof]
        cmp     eax, [u2_am_min_scale]
        jl      u2_am_minoutwindowscale
        cmp     eax, [u2_am_max_scale]
        jg      u2_am_maxoutwindowscale
        jmp     u2_am_activatenewscale

u2_am_dofollowplayer:
        push    rbx
        mov     ebx, [u2_am_plr]
        mov     ebx, [rbx+player.mo]
        mov     eax, [rbx+mobj.x]
        cmp     eax, [u2_am_oldloc_x]
        jne     .do
        mov     eax, [rbx+mobj.y]
        cmp     eax, [u2_am_oldloc_y]
        je      .ret
.do:    mov     eax, [rbx+mobj.x]
        call    u2_am_mtof
        call    u2_am_ftom
        mov     ecx, [u2_am_m_w]
        U2_HALF ecx
        sub     eax, ecx
        mov     [u2_am_m_x], eax
        mov     eax, [rbx+mobj.y]
        call    u2_am_mtof
        call    u2_am_ftom
        mov     ecx, [u2_am_m_h]
        U2_HALF ecx
        sub     eax, ecx
        mov     [u2_am_m_y], eax
        call    u2_am_setx2y2
        mov     eax, [rbx+mobj.x]
        mov     [u2_am_oldloc_x], eax
        mov     eax, [rbx+mobj.y]
        mov     [u2_am_oldloc_y], eax
.ret:   pop     rbx
        ret

AM_Ticker:
        cmp     dword [automapactive], 0
        je      .ret
        inc     dword [u2_am_amclock]
        cmp     dword [u2_am_followplayer], 0
        je      .1
        call    u2_am_dofollowplayer
.1:     cmp     dword [u2_am_ftom_zoommul], FRACUNIT
        je      .2
        call    u2_am_changewindowscale
.2:     mov     eax, [u2_am_paninc_x]
        or      eax, [u2_am_paninc_y]
        jz      .ret
        call    u2_am_changewindowloc
.ret:   ret

; u2_am_checkcheat(edi=key) -> eax 1 when the map cheat completes
u2_am_checkcheat:
        movzx   edi, dil
        mov     ecx, [u2_am_cheatpos]
        movzx   eax, byte [u2_am_cheatseq+rcx]
        cmp     eax, edi
        jne     .reset
        inc     ecx
        jmp     .chk
.reset: xor     ecx, ecx
.chk:   movzx   eax, byte [u2_am_cheatseq+rcx]
        cmp     al, 0xff
        je      .fire
        test    al, al
        je      .fire
        mov     [u2_am_cheatpos], ecx
        xor     eax, eax
        ret
.fire:  mov     dword [u2_am_cheatpos], 0
        mov     eax, 1
        ret

; u2_am_setmsg(rax = text slot address)
u2_am_setmsg:
        mov     eax, [rax]
        mov     ecx, [u2_am_plr]
        mov     [rcx+player.message], eax
        ret

; AM_Responder(rdi=event) -> eax eaten
AM_Responder:
        push    rbx
        push    r12
        mov     rbx, rdi
        xor     r12d, r12d
        cmp     dword [automapactive], 0
        jne     .active
        cmp     dword [rbx+event.type], ev_keydown
        jne     .done
        cmp     dword [rbx+event.data1], KEY_TAB
        jne     .done
        call    AM_Start
        mov     dword [viewactive], 0
        mov     r12d, 1
        jmp     .done
.active:
        mov     eax, [rbx+event.type]
        cmp     eax, ev_keydown
        je      .down
        cmp     eax, ev_keyup
        jne     .done
        ; ---- key up ----
        mov     eax, [rbx+event.data1]
        cmp     eax, KEY_RIGHTARROW
        je      .upx
        cmp     eax, KEY_LEFTARROW
        je      .upx
        cmp     eax, KEY_UPARROW
        je      .upy
        cmp     eax, KEY_DOWNARROW
        je      .upy
        cmp     eax, '-'
        je      .upz
        cmp     eax, '='
        jne     .done
.upz:   mov     dword [u2_am_mtof_zoommul], FRACUNIT
        mov     dword [u2_am_ftom_zoommul], FRACUNIT
        jmp     .done
.upx:   cmp     dword [u2_am_followplayer], 0
        jne     .done
        mov     dword [u2_am_paninc_x], 0
        jmp     .done
.upy:   cmp     dword [u2_am_followplayer], 0
        jne     .done
        mov     dword [u2_am_paninc_y], 0
        jmp     .done
        ; ---- key down ----
.down:  mov     r12d, 1
        mov     eax, [rbx+event.data1]
        cmp     eax, KEY_RIGHTARROW
        je      .right
        cmp     eax, KEY_LEFTARROW
        je      .left
        cmp     eax, KEY_UPARROW
        je      .up
        cmp     eax, KEY_DOWNARROW
        je      .dn
        cmp     eax, '-'
        je      .zout
        cmp     eax, '='
        je      .zin
        cmp     eax, KEY_TAB
        je      .end
        cmp     eax, '0'
        je      .big
        cmp     eax, 'f'
        je      .follow
        cmp     eax, 'g'
        je      .grid
        cmp     eax, 'm'
        je      .mark
        cmp     eax, 'c'
        je      .clear
        xor     r12d, r12d
        jmp     .cheat
.right: cmp     dword [u2_am_followplayer], 0
        jne     .pass
        mov     eax, 4
        call    u2_am_ftom
        mov     [u2_am_paninc_x], eax
        jmp     .cheat
.left:  cmp     dword [u2_am_followplayer], 0
        jne     .pass
        mov     eax, 4
        call    u2_am_ftom
        neg     eax
        mov     [u2_am_paninc_x], eax
        jmp     .cheat
.up:    cmp     dword [u2_am_followplayer], 0
        jne     .pass
        mov     eax, 4
        call    u2_am_ftom
        mov     [u2_am_paninc_y], eax
        jmp     .cheat
.dn:    cmp     dword [u2_am_followplayer], 0
        jne     .pass
        mov     eax, 4
        call    u2_am_ftom
        neg     eax
        mov     [u2_am_paninc_y], eax
        jmp     .cheat
.pass:  xor     r12d, r12d
        jmp     .cheat
.zout:  mov     dword [u2_am_mtof_zoommul], 64250
        mov     dword [u2_am_ftom_zoommul], 66846
        jmp     .cheat
.zin:   mov     dword [u2_am_mtof_zoommul], 66846
        mov     dword [u2_am_ftom_zoommul], 64250
        jmp     .cheat
.end:   mov     dword [u2_am_bigstate], 0
        mov     dword [viewactive], 1
        call    AM_Stop
        jmp     .cheat
.big:   xor     dword [u2_am_bigstate], 1
        jz      .bigoff
        call    u2_am_savescaleandloc
        call    u2_am_minoutwindowscale
        jmp     .cheat
.bigoff:
        call    u2_am_restorescaleandloc
        jmp     .cheat
.follow:
        xor     dword [u2_am_followplayer], 1
        mov     dword [u2_am_oldloc_x], MAXINT
        mov     eax, txt_follow_mode_on
        cmp     dword [u2_am_followplayer], 0
        jne     .fm
        mov     eax, txt_follow_mode_off
.fm:    call    u2_am_setmsg
        jmp     .cheat
.grid:  xor     dword [u2_am_grid], 1
        mov     eax, txt_grid_on
        cmp     dword [u2_am_grid], 0
        jne     .gm
        mov     eax, txt_grid_off
.gm:    call    u2_am_setmsg
        jmp     .cheat
.mark:  ; "%s %d" -> buffer
        mov     esi, [txt_marked_spot]
        mov     edi, u2_am_msgbuf
        mov     ecx, 70
.mc:    mov     al, [rsi]
        test    al, al
        jz      .me
        mov     [rdi], al
        inc     rsi
        inc     rdi
        dec     ecx
        jnz     .mc
.me:    mov     byte [rdi], ' '
        inc     rdi
        mov     eax, [u2_am_markpointnum]
        cmp     eax, 10
        jl      .m1
        mov     byte [rdi], '1'
        inc     rdi
        sub     eax, 10
.m1:    add     al, '0'
        mov     [rdi], al
        mov     byte [rdi+1], 0
        mov     ecx, [u2_am_plr]
        mov     dword [rcx+player.message], u2_am_msgbuf
        call    u2_am_addmark
        jmp     .cheat
.clear: call    u2_am_clearmarks
        mov     eax, txt_marks_cleared
        call    u2_am_setmsg
.cheat: cmp     dword [deathmatch], 0
        je      .ck
        cmp     dword [gameversion], exe_doom_1_8
        jg      .done
.ck:    mov     edi, [rbx+event.data1]
        call    u2_am_checkcheat
        test    eax, eax
        jz      .done
        xor     r12d, r12d
        mov     eax, [u2_am_cheating]
        inc     eax
        cmp     eax, 3
        jl      .cs
        xor     eax, eax
.cs:    mov     [u2_am_cheating], eax
.done:  mov     eax, r12d
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; Drawing
; ---------------------------------------------------------------------

; u2_am_drawmline(edi=color): clips and draws the map line u2_am_ml
u2_am_drawmline:
        push    rbx
        push    r12
        push    r13
        push    r14
        push    r15
        xor     ebx, ebx
        xor     r12d, r12d
        mov     eax, [u2_am_ml+4]
        cmp     eax, [u2_am_m_y2]
        jle     .a1
        mov     ebx, 8
        jmp     .a2
.a1:    cmp     eax, [u2_am_m_y]
        jge     .a2
        mov     ebx, 4
.a2:    mov     eax, [u2_am_ml+12]
        cmp     eax, [u2_am_m_y2]
        jle     .b1
        mov     r12d, 8
        jmp     .b2
.b1:    cmp     eax, [u2_am_m_y]
        jge     .b2
        mov     r12d, 4
.b2:    test    ebx, r12d
        jnz     .reject
        mov     eax, [u2_am_ml]
        cmp     eax, [u2_am_m_x]
        jge     .c1
        or      ebx, 1
        jmp     .c2
.c1:    cmp     eax, [u2_am_m_x2]
        jle     .c2
        or      ebx, 2
.c2:    mov     eax, [u2_am_ml+8]
        cmp     eax, [u2_am_m_x]
        jge     .d1
        or      r12d, 1
        jmp     .d2
.d1:    cmp     eax, [u2_am_m_x2]
        jle     .d2
        or      r12d, 2
.d2:    test    ebx, r12d
        jnz     .reject
        ; to frame coordinates
        mov     eax, [u2_am_ml]
        sub     eax, [u2_am_m_x]
        call    u2_am_mtof
        mov     r8d, eax
        mov     eax, [u2_am_ml+4]
        sub     eax, [u2_am_m_y]
        call    u2_am_mtof
        mov     r9d, U2_FH
        sub     r9d, eax
        mov     eax, [u2_am_ml+8]
        sub     eax, [u2_am_m_x]
        call    u2_am_mtof
        mov     r10d, eax
        mov     eax, [u2_am_ml+12]
        sub     eax, [u2_am_m_y]
        call    u2_am_mtof
        mov     r11d, U2_FH
        sub     r11d, eax
        U2_OUTCODE ebx, r8d, r9d
        U2_OUTCODE r12d, r10d, r11d
        test    ebx, r12d
        jnz     .reject
.cloop: mov     eax, ebx
        or      eax, r12d
        jz      .accept
        mov     r13d, ebx
        test    ebx, ebx
        jnz     .h
        mov     r13d, r12d
.h:     test    r13d, 8
        jz      .nt
        ; top
        mov     ecx, r9d
        sub     ecx, r11d          ; dy
        mov     eax, r10d
        sub     eax, r8d           ; dx
        imul    eax, r9d
        call    .div
        add     eax, r8d
        mov     r14d, eax
        xor     r15d, r15d
        jmp     .mv
.nt:    test    r13d, 4
        jz      .nb
        mov     ecx, r9d
        sub     ecx, r11d
        mov     eax, r10d
        sub     eax, r8d
        mov     edx, r9d
        sub     edx, U2_FH
        imul    eax, edx
        call    .div
        add     eax, r8d
        mov     r14d, eax
        mov     r15d, U2_FH-1
        jmp     .mv
.nb:    test    r13d, 2
        jz      .nr
        mov     ecx, r10d
        sub     ecx, r8d           ; dx
        mov     eax, r11d
        sub     eax, r9d           ; dy
        mov     edx, U2_FW-1
        sub     edx, r8d
        imul    eax, edx
        call    .div
        add     eax, r9d
        mov     r15d, eax
        mov     r14d, U2_FW-1
        jmp     .mv
.nr:    mov     ecx, r10d
        sub     ecx, r8d
        mov     eax, r11d
        sub     eax, r9d
        mov     edx, r8d
        neg     edx
        imul    eax, edx
        call    .div
        add     eax, r9d
        mov     r15d, eax
        xor     r14d, r14d
.mv:    cmp     r13d, ebx
        jne     .mvb
        mov     r8d, r14d
        mov     r9d, r15d
        U2_OUTCODE ebx, r8d, r9d
        jmp     .mchk
.mvb:   mov     r10d, r14d
        mov     r11d, r15d
        U2_OUTCODE r12d, r10d, r11d
.mchk:  test    ebx, r12d
        jnz     .reject
        jmp     .cloop

        ; eax / ecx, C semantics, done in 64 bits (no overflow trap)
.div:   test    ecx, ecx
        jz      .dz
        movsxd  rax, eax
        movsxd  rcx, ecx
        cqo
        idiv    rcx
        ret
.dz:    xor     eax, eax
        ret

.accept:
        ; safety check (vanilla refuses such lines)
        cmp     r8d, U2_FW
        jae     .reject
        cmp     r10d, U2_FW
        jae     .reject
        cmp     r9d, U2_FH
        jae     .reject
        cmp     r11d, U2_FH
        jae     .reject
        mov     esi, [screens]
        ; dx, ax, sx
        mov     eax, r10d
        sub     eax, r8d
        mov     ebx, 1
        test    eax, eax
        jns     .p1
        neg     eax
        mov     ebx, -1
.p1:    lea     r13d, [rax+rax]    ; ax
        mov     eax, r11d
        sub     eax, r9d
        mov     r12d, 1
        test    eax, eax
        jns     .p2
        neg     eax
        mov     r12d, -1
.p2:    lea     r14d, [rax+rax]    ; ay
        cmp     r13d, r14d
        jle     .ymaj
        mov     r15d, r13d
        shr     r15d, 1
        neg     r15d
        add     r15d, r14d         ; d = ay - ax/2
.xl:    imul    eax, r9d, U2_FW
        add     eax, r8d
        mov     [rsi+rax], dil
        cmp     r8d, r10d
        je      .reject
        test    r15d, r15d
        js      .xn
        add     r9d, r12d
        sub     r15d, r13d
.xn:    add     r8d, ebx
        add     r15d, r14d
        jmp     .xl
.ymaj:  mov     r15d, r14d
        shr     r15d, 1
        neg     r15d
        add     r15d, r13d         ; d = ax - ay/2
.yl:    imul    eax, r9d, U2_FW
        add     eax, r8d
        mov     [rsi+rax], dil
        cmp     r9d, r11d
        je      .reject
        test    r15d, r15d
        js      .yn
        add     r8d, ebx
        sub     r15d, r14d
.yn:    add     r9d, r12d
        add     r15d, r13d
        jmp     .yl
.reject:
        pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

u2_am_drawgrid:
        push    rbx
        push    r12
        ; vertical lines
        mov     ebx, [u2_am_m_x]
        mov     eax, ebx
        sub     eax, [bmaporgx]
        cdq
        mov     ecx, 128 << 16
        idiv    ecx
        test    edx, edx
        jz      .v0
        add     ebx, 128 << 16
        sub     ebx, edx
.v0:    mov     r12d, [u2_am_m_x]
        add     r12d, [u2_am_m_w]
        mov     eax, [u2_am_m_y]
        mov     [u2_am_ml+4], eax
        add     eax, [u2_am_m_h]
        mov     [u2_am_ml+12], eax
.vl:    cmp     ebx, r12d
        jge     .h
        mov     [u2_am_ml], ebx
        mov     [u2_am_ml+8], ebx
        mov     edi, 104
        call    u2_am_drawmline
        add     ebx, 128 << 16
        jmp     .vl
.h:     mov     ebx, [u2_am_m_y]
        mov     eax, ebx
        sub     eax, [bmaporgy]
        cdq
        mov     ecx, 128 << 16
        idiv    ecx
        test    edx, edx
        jz      .h0
        add     ebx, 128 << 16
        sub     ebx, edx
.h0:    mov     r12d, [u2_am_m_y]
        add     r12d, [u2_am_m_h]
        mov     eax, [u2_am_m_x]
        mov     [u2_am_ml], eax
        add     eax, [u2_am_m_w]
        mov     [u2_am_ml+8], eax
.hl:    cmp     ebx, r12d
        jge     .done
        mov     [u2_am_ml+4], ebx
        mov     [u2_am_ml+12], ebx
        mov     edi, 104
        call    u2_am_drawmline
        add     ebx, 128 << 16
        jmp     .hl
.done:  pop     r12
        pop     rbx
        ret

u2_am_drawwalls:
        push    rbx
        push    r12
        mov     r12d, [numlines]
        mov     ebx, [lines]
.l:     test    r12d, r12d
        jle     .done
        mov     eax, [rbx+line.v1]
        mov     ecx, [rax+vertex.x]
        mov     [u2_am_ml], ecx
        mov     ecx, [rax+vertex.y]
        mov     [u2_am_ml+4], ecx
        mov     eax, [rbx+line.v2]
        mov     ecx, [rax+vertex.x]
        mov     [u2_am_ml+8], ecx
        mov     ecx, [rax+vertex.y]
        mov     [u2_am_ml+12], ecx
        mov     ecx, [rbx+line.flags]
        cmp     dword [u2_am_cheating], 0
        jne     .mapped
        test    ecx, ML_MAPPED
        jnz     .mapped
        mov     eax, [u2_am_plr]
        cmp     dword [rax+player.powers+pw_allmap*4], 0
        je      .next
        test    ecx, ML_DONTDRAW
        jnz     .next
        mov     edi, 99
        jmp     .draw
.mapped:
        test    ecx, ML_DONTDRAW
        jz      .ok
        cmp     dword [u2_am_cheating], 0
        je      .next
.ok:    mov     eax, [rbx+line.backsector]
        mov     edi, 176
        test    eax, eax
        jz      .draw
        mov     edi, 184
        cmp     dword [rbx+line.special], 39
        je      .draw
        mov     edi, 176
        test    ecx, ML_SECRET
        jnz     .draw
        mov     edx, [rbx+line.frontsector]
        mov     esi, [rax+sector.floorheight]
        mov     edi, 64
        cmp     esi, [rdx+sector.floorheight]
        jne     .draw
        mov     esi, [rax+sector.ceilingheight]
        mov     edi, 231
        cmp     esi, [rdx+sector.ceilingheight]
        jne     .draw
        mov     edi, 96
        cmp     dword [u2_am_cheating], 0
        je      .next
.draw:  call    u2_am_drawmline
.next:  add     rbx, line_size
        dec     r12d
        jmp     .l
.done:  pop     r12
        pop     rbx
        ret

; u2_am_drawlinechar(rdi=shape, esi=numlines, edx=angle, ecx=color, r8d=x, r9d=y)
u2_am_drawlinechar:
        push    rbx
        push    rbp
        push    r12
        push    r13
        push    r14
        push    r15
        mov     rbx, rdi
        mov     ebp, esi
        mov     r12d, ecx
        mov     r13d, r8d
        mov     r14d, r9d
        mov     r15d, edx
        sub     rsp, 8
        mov     dword [rsp], 0         ; angle == 0 flag handled below
.l:     test    ebp, ebp
        jz      .done
        mov     edi, [rbx]
        mov     esi, [rbx+4]
        call    .rot
        add     edi, r13d
        add     esi, r14d
        mov     [u2_am_ml], edi
        mov     [u2_am_ml+4], esi
        mov     edi, [rbx+8]
        mov     esi, [rbx+12]
        call    .rot
        add     edi, r13d
        add     esi, r14d
        mov     [u2_am_ml+8], edi
        mov     [u2_am_ml+12], esi
        mov     edi, r12d
        call    u2_am_drawmline
        add     rbx, 16
        dec     ebp
        jmp     .l
.done:  add     rsp, 8
        pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbp
        pop     rbx
        ret
        ; rotate (edi, esi) by angle r15d -> (edi, esi)
.rot:   test    r15d, r15d
        jz      .rr
        mov     r8d, r15d
        shr     r8d, ANGLETOFINESHIFT
        mov     r9d, [finecosine+r8*4]   ; cos
        mov     r10d, [finesine+r8*4]    ; sin
        mov     eax, edi
        imul    r9d
        shrd    eax, edx, 16
        mov     r11d, eax                ; x*cos
        mov     eax, esi
        imul    r10d
        shrd    eax, edx, 16
        sub     r11d, eax                ; - y*sin
        mov     eax, edi
        imul    r10d
        shrd    eax, edx, 16
        mov     ecx, eax                 ; x*sin
        mov     eax, esi
        imul    r9d
        shrd    eax, edx, 16
        add     eax, ecx
        mov     esi, eax
        mov     edi, r11d
.rr:    ret

u2_am_drawplayers:
        push    rbx
        push    r12
        cmp     dword [netgame], 0
        jne     .net
        mov     eax, [u2_am_plr]
        mov     eax, [rax+player.mo]
        mov     edx, [rax+mobj.angle]
        mov     r8d, [rax+mobj.x]
        mov     r9d, [rax+mobj.y]
        mov     ecx, 209
        mov     edi, u2_am_player_arrow
        mov     esi, U2_NUMPLYRLINES
        cmp     dword [u2_am_cheating], 0
        je      .one
        mov     edi, u2_am_cheat_arrow
        mov     esi, U2_NUMCHEATPLYRLINES
.one:   call    u2_am_drawlinechar
        jmp     .done
.net:   xor     r12d, r12d
.l:     imul    ebx, r12d, player_size
        add     ebx, players
        cmp     dword [deathmatch], 0
        je      .ok
        cmp     dword [singledemo], 0
        jne     .ok
        cmp     ebx, [u2_am_plr]
        jne     .next
.ok:    cmp     dword [playeringame+r12*4], 0
        je      .next
        mov     ecx, [u2_am_their_colors+r12*4]
        cmp     dword [rbx+player.powers+pw_invisibility*4], 0
        je      .c
        mov     ecx, 246
.c:     mov     eax, [rbx+player.mo]
        mov     edx, [rax+mobj.angle]
        mov     r8d, [rax+mobj.x]
        mov     r9d, [rax+mobj.y]
        mov     edi, u2_am_player_arrow
        mov     esi, U2_NUMPLYRLINES
        call    u2_am_drawlinechar
.next:  inc     r12d
        cmp     r12d, MAXPLAYERS
        jl      .l
.done:  pop     r12
        pop     rbx
        ret

u2_am_drawthings:
        push    rbx
        push    r12
        push    r13
        mov     r12d, [numsectors]
        mov     r13d, [sectors]
.s:     test    r12d, r12d
        jle     .done
        mov     ebx, [r13+sector.thinglist]
.t:     test    ebx, ebx
        jz      .ns
        mov     edi, u2_am_thintriangle
        mov     esi, 3
        mov     edx, [rbx+mobj.angle]
        mov     ecx, 112
        mov     r8d, [rbx+mobj.x]
        mov     r9d, [rbx+mobj.y]
        call    u2_am_drawlinechar
        mov     ebx, [rbx+mobj.snext]
        jmp     .t
.ns:    add     r13, sector_size
        dec     r12d
        jmp     .s
.done:  pop     r13
        pop     r12
        pop     rbx
        ret

u2_am_drawmarks:
        push    rbx
        push    r12
        push    r13
        xor     ebx, ebx
.l:     mov     eax, [u2_am_markpoints+rbx*8]
        cmp     eax, -1
        je      .n
        sub     eax, [u2_am_m_x]
        call    u2_am_mtof
        mov     r12d, eax
        mov     eax, [u2_am_markpoints+rbx*8+4]
        sub     eax, [u2_am_m_y]
        call    u2_am_mtof
        mov     r13d, U2_FH
        sub     r13d, eax
        cmp     r12d, 0
        jl      .n
        cmp     r12d, U2_FW-5
        jg      .n
        cmp     r13d, 0
        jl      .n
        cmp     r13d, U2_FH-6
        jg      .n
        mov     edi, r12d
        mov     esi, r13d
        xor     edx, edx
        mov     ecx, [u2_am_marknums+rbx*4]
        call    V_DrawPatch
.n:     inc     ebx
        cmp     ebx, 10
        jl      .l
        pop     r13
        pop     r12
        pop     rbx
        ret

AM_Drawer:
        cmp     dword [automapactive], 0
        je      .ret
        mov     edi, [screens]
        mov     ecx, U2_FW*U2_FH
        xor     eax, eax
        rep     stosb
        cmp     dword [u2_am_grid], 0
        je      .1
        call    u2_am_drawgrid
.1:     call    u2_am_drawwalls
        call    u2_am_drawplayers
        cmp     dword [u2_am_cheating], 2
        jne     .2
        call    u2_am_drawthings
.2:     mov     eax, [screens]
        mov     byte [rax+(U2_FW*(U2_FH+1))/2], 96
        call    u2_am_drawmarks
.ret:   ret
