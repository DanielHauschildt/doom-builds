; ===========================================================================
; am_map.asm - automap (am_map.c). Spec 10 §3.
; Private names use the prefix amp_ (am_* are ammo constants).
; ===========================================================================

%define AMP_FW 320
%define AMP_FH 168
%define AMP_LEFT   1
%define AMP_RIGHT  2
%define AMP_BOTTOM 4
%define AMP_TOP    8
%define AMP_ZOOMIN  66846
%define AMP_ZOOMOUT 64250

section .text

; eax = map distance -> eax = pixels (MTOF)
amp_mtof:
    imul dword [amp_scale_mtof]
    shrd eax, edx, 16
    sar eax, 16
    ret

; eax = pixels -> eax = map units (FTOM)
amp_ftom:
    shl eax, 16
    imul dword [amp_scale_ftom]
    shrd eax, edx, 16
    ret

; scale_ftom = FixedDiv(FRACUNIT, scale_mtof)
amp_setftom:
    ccall FixedDiv, FRACUNIT, dword [amp_scale_mtof]
    mov [amp_scale_ftom], eax
    ret

; AM_activateNewScale (rescale around the center)
amp_activateNewScale:
    mov eax, [amp_m_w]
    cdq
    sub eax, edx
    sar eax, 1
    add [amp_m_x], eax
    mov eax, [amp_m_h]
    cdq
    sub eax, edx
    sar eax, 1
    add [amp_m_y], eax
    mov eax, AMP_FW
    call amp_ftom
    mov [amp_m_w], eax
    mov eax, AMP_FH
    call amp_ftom
    mov [amp_m_h], eax
    mov eax, [amp_m_w]
    cdq
    sub eax, edx
    sar eax, 1
    sub [amp_m_x], eax
    mov eax, [amp_m_h]
    cdq
    sub eax, edx
    sar eax, 1
    sub [amp_m_y], eax
amp_setx2y2:
    mov eax, [amp_m_x]
    add eax, [amp_m_w]
    mov [amp_m_x2], eax
    mov eax, [amp_m_y]
    add eax, [amp_m_h]
    mov [amp_m_y2], eax
    ret

amp_minOutWindowScale:
    mov eax, [amp_min_scale]
    jmp amp_outscale
amp_maxOutWindowScale:
    mov eax, [amp_max_scale]
amp_outscale:
    mov [amp_scale_mtof], eax
    call amp_setftom
    jmp amp_activateNewScale

; AM_changeWindowLoc - spec 10 §3.4 step 3
amp_changeWindowLoc:
    mov eax, [amp_paninc_x]
    or eax, [amp_paninc_y]
    jz .n
    mov dword [amp_follow], 0
    mov dword [amp_oldloc_x], MAXINT
.n: mov eax, [amp_paninc_x]
    add [amp_m_x], eax
    mov eax, [amp_paninc_y]
    add [amp_m_y], eax
    ; x
    mov eax, [amp_m_w]
    cdq
    sub eax, edx
    sar eax, 1
    mov ecx, [amp_m_x]
    add ecx, eax
    cmp ecx, [amp_max_x]
    jle .x1
    mov ecx, [amp_max_x]
    sub ecx, eax
    mov [amp_m_x], ecx
    jmp .y
.x1:
    cmp ecx, [amp_min_x]
    jge .y
    mov ecx, [amp_min_x]
    sub ecx, eax
    mov [amp_m_x], ecx
.y: mov eax, [amp_m_h]
    cdq
    sub eax, edx
    sar eax, 1
    mov ecx, [amp_m_y]
    add ecx, eax
    cmp ecx, [amp_max_y]
    jle .y1
    mov ecx, [amp_max_y]
    sub ecx, eax
    mov [amp_m_y], ecx
    jmp amp_setx2y2
.y1:
    cmp ecx, [amp_min_y]
    jge amp_setx2y2
    mov ecx, [amp_min_y]
    sub ecx, eax
    mov [amp_m_y], ecx
    jmp amp_setx2y2

; AM_findMinMaxBoundaries - spec 10 §3.1
amp_findMinMax:
    push esi
    mov dword [amp_min_x], MAXINT
    mov dword [amp_min_y], MAXINT
    mov dword [amp_max_x], -MAXINT
    mov dword [amp_max_y], -MAXINT
    mov esi, [vertexes]
    mov ecx, [numvertexes]
.l: test ecx, ecx
    jle .d
    mov eax, [esi + vertex_t.x]
    cmp eax, [amp_min_x]
    jge .x2
    mov [amp_min_x], eax
    jmp .y
.x2:
    cmp eax, [amp_max_x]
    jle .y
    mov [amp_max_x], eax
.y: mov eax, [esi + vertex_t.y]
    cmp eax, [amp_min_y]
    jge .y2
    mov [amp_min_y], eax
    jmp .n
.y2:
    cmp eax, [amp_max_y]
    jle .n
    mov [amp_max_y], eax
.n: add esi, vertex_t_size
    dec ecx
    jmp .l
.d: mov eax, [amp_max_x]
    sub eax, [amp_min_x]
    ccall FixedDiv, AMP_FW<<16, eax
    mov esi, eax
    mov eax, [amp_max_y]
    sub eax, [amp_min_y]
    ccall FixedDiv, AMP_FH<<16, eax
    cmp esi, eax
    jge .b
    mov eax, esi
.b: mov [amp_min_scale], eax
    mov dword [amp_max_scale], 344064
    pop esi
    ret

amp_clearMarks:
    mov ecx, 9
.l: mov dword [amp_mark_x + ecx*4], -1
    dec ecx
    jns .l
    mov dword [amp_markpointnum], 0
    ret

; AM_Start - spec 10 §3.2
FUNC AM_Start
    PROLOGUE 0
    cmp dword [amp_stopped], 0
    jne .s
    call AM_Stop
.s: mov dword [amp_stopped], 0
    mov eax, [gamemap]
    cmp eax, [amp_lastlevel]
    jne .init
    mov eax, [gameepisode]
    cmp eax, [amp_lastepisode]
    je .vars
.init:
    ; AM_LevelInit
    call amp_clearMarks
    call amp_findMinMax
    ccall FixedDiv, dword [amp_min_scale], 45875
    cmp eax, [amp_max_scale]
    jle .sc
    mov eax, [amp_min_scale]
.sc:
    mov [amp_scale_mtof], eax
    call amp_setftom
    mov eax, [gamemap]
    mov [amp_lastlevel], eax
    mov eax, [gameepisode]
    mov [amp_lastepisode], eax
.vars:
    ; AM_initVariables
    mov dword [automapactive], 1
    mov dword [amp_oldloc_x], MAXINT
    mov dword [amp_paninc_x], 0
    mov dword [amp_paninc_y], 0
    mov dword [amp_ftom_zoommul], FRACUNIT
    mov dword [amp_mtof_zoommul], FRACUNIT
    mov eax, AMP_FW
    call amp_ftom
    mov [amp_m_w], eax
    mov eax, AMP_FH
    call amp_ftom
    mov [amp_m_h], eax
    mov eax, [consoleplayer]
    cmp dword [playeringame + eax*4], 0
    jne .pf
    xor eax, eax
.pl:
    cmp dword [playeringame + eax*4], 0
    jne .pf
    inc eax
    cmp eax, MAXPLAYERS
    jb .pl
.pf:
    imul eax, player_t_size
    add eax, players
    mov [amp_plr], eax
    mov esi, [eax + player_t.mo]
    mov eax, [amp_m_w]
    cdq
    idiv dword [amp_two]
    mov ecx, [esi + mobj_t.x]
    sub ecx, eax
    mov [amp_m_x], ecx
    mov eax, [amp_m_h]
    cdq
    idiv dword [amp_two]
    mov ecx, [esi + mobj_t.y]
    sub ecx, eax
    mov [amp_m_y], ecx
    call amp_changeWindowLoc
    mov eax, [amp_m_x]
    mov [amp_old_m_x], eax
    mov eax, [amp_m_y]
    mov [amp_old_m_y], eax
    mov eax, [amp_m_w]
    mov [amp_old_m_w], eax
    mov eax, [amp_m_h]
    mov [amp_old_m_h], eax
    mov dword [amp_notify + event_t.data1], 0x616d6500   ; AM_MSGENTERED
    ccall ST_Responder, amp_notify
    ; AM_loadPics
    xor ebx, ebx
.mk:
    ccall M_Sprintf, amp_namebuf, amp_f_mark, ebx
    ccall W_CacheLumpName, amp_namebuf, PU_STATIC
    mov [amp_marknums + ebx*4], eax
    inc ebx
    cmp ebx, 10
    jb .mk
    EPILOGUE

; AM_Stop - also feeds the cheats a key 0 (spec 10 §3.2)
FUNC AM_Stop
    mov dword [automapactive], 0
    mov dword [amp_notify + event_t.data1], 0x616d7800   ; AM_MSGEXITED
    ccall ST_Responder, amp_notify
    mov dword [amp_cheatkey + event_t.type], ev_keydown
    mov dword [amp_cheatkey + event_t.data1], 0
    ccall M_CheatResponder, amp_cheatkey
    mov dword [amp_stopped], 1
    ret

; AM_CycleCheat: called by the game module when iddt is complete (0 -> 1 -> 2 -> 0)
FUNC AM_CycleCheat
    mov eax, [amp_cheating]
    inc eax
    cmp eax, 3
    jb .s
    xor eax, eax
.s: mov [amp_cheating], eax
    ret

; AM_Responder(event_t*) - spec 10 §3.3
FUNC AM_Responder
    PROLOGUE 0
    mov esi, [ebp+8]
    mov ecx, [esi + event_t.type]
    mov edx, [esi + event_t.data1]
    xor ebx, ebx                    ; rc
    cmp dword [automapactive], 0
    jne .active
    cmp ecx, ev_keydown
    jne .ret
    cmp edx, KEY_TAB
    jne .ret
    call AM_Start
    mov dword [viewactive], 0
    mov ebx, 1
    jmp .ret
.active:
    cmp ecx, ev_keyup
    je .up
    cmp ecx, ev_keydown
    jne .ret
    mov ebx, 1
    cmp edx, KEY_RIGHTARROW
    je .pr
    cmp edx, KEY_LEFTARROW
    je .pl
    cmp edx, KEY_UPARROW
    je .pu
    cmp edx, KEY_DOWNARROW
    je .pd
    cmp edx, '-'
    je .zo
    cmp edx, '='
    je .zi
    cmp edx, KEY_TAB
    je .end
    cmp edx, '0'
    je .big
    cmp edx, 'f'
    je .follow
    cmp edx, 'g'
    je .grid
    cmp edx, 'm'
    je .mark
    cmp edx, 'c'
    je .clear
    xor ebx, ebx
    jmp .ret
.pr: mov ecx, 4
     mov edi, amp_paninc_x
     jmp .pan
.pl: mov ecx, -4
     mov edi, amp_paninc_x
     jmp .pan
.pu: mov ecx, 4
     mov edi, amp_paninc_y
     jmp .pan
.pd: mov ecx, -4
     mov edi, amp_paninc_y
.pan:
    cmp dword [amp_follow], 0
    jne .pass
    mov eax, ecx
    call amp_ftom
    mov [edi], eax
    jmp .ret
.pass:
    xor ebx, ebx
    jmp .ret
.zo:
    mov dword [amp_mtof_zoommul], AMP_ZOOMOUT
    mov dword [amp_ftom_zoommul], AMP_ZOOMIN
    jmp .ret
.zi:
    mov dword [amp_mtof_zoommul], AMP_ZOOMIN
    mov dword [amp_ftom_zoommul], AMP_ZOOMOUT
    jmp .ret
.end:
    mov dword [amp_bigstate], 0
    mov dword [viewactive], 1
    call AM_Stop
    jmp .ret
.big:
    xor dword [amp_bigstate], 1
    jz .restore
    ; save scale and location
    mov eax, [amp_m_x]
    mov [amp_old_m_x], eax
    mov eax, [amp_m_y]
    mov [amp_old_m_y], eax
    mov eax, [amp_m_w]
    mov [amp_old_m_w], eax
    mov eax, [amp_m_h]
    mov [amp_old_m_h], eax
    call amp_minOutWindowScale
    jmp .ret
.restore:
    mov eax, [amp_old_m_w]
    mov [amp_m_w], eax
    mov eax, [amp_old_m_h]
    mov [amp_m_h], eax
    cmp dword [amp_follow], 0
    jne .rf
    mov eax, [amp_old_m_x]
    mov [amp_m_x], eax
    mov eax, [amp_old_m_y]
    mov [amp_m_y], eax
    jmp .rs
.rf:
    mov edi, [amp_plr]
    mov edi, [edi + player_t.mo]
    mov eax, [amp_m_w]
    cdq
    idiv dword [amp_two]
    mov ecx, [edi + mobj_t.x]
    sub ecx, eax
    mov [amp_m_x], ecx
    mov eax, [amp_m_h]
    cdq
    idiv dword [amp_two]
    mov ecx, [edi + mobj_t.y]
    sub ecx, eax
    mov [amp_m_y], ecx
.rs:
    call amp_setx2y2
    ccall FixedDiv, AMP_FW<<16, dword [amp_m_w]
    mov [amp_scale_mtof], eax
    call amp_setftom
    jmp .ret
.follow:
    xor dword [amp_follow], 1
    mov dword [amp_oldloc_x], MAXINT
    mov eax, txt_FOLLOW_MODE_ON
    cmp dword [amp_follow], 0
    jne .msg
    mov eax, txt_FOLLOW_MODE_OFF
    jmp .msg
.grid:
    xor dword [amp_grid], 1
    mov eax, txt_GRID_ON
    cmp dword [amp_grid], 0
    jne .msg
    mov eax, txt_GRID_OFF
    jmp .msg
.mark:
    ccall M_Sprintf, amp_buffer, amp_f_marked, txt_MARKED_SPOT, dword [amp_markpointnum]
    ; AM_addMark
    mov ecx, [amp_markpointnum]
    mov eax, [amp_m_w]
    cdq
    idiv dword [amp_two]
    add eax, [amp_m_x]
    mov [amp_mark_x + ecx*4], eax
    mov eax, [amp_m_h]
    cdq
    idiv dword [amp_two]
    add eax, [amp_m_y]
    mov [amp_mark_y + ecx*4], eax
    inc ecx
    cmp ecx, 10
    jb .mk2
    xor ecx, ecx
.mk2:
    mov [amp_markpointnum], ecx
    mov eax, amp_buffer
    jmp .msg
.clear:
    call amp_clearMarks
    mov eax, txt_MARKS_CLEARED
.msg:
    mov ecx, [amp_plr]
    mov [ecx + player_t.message], eax
    jmp .ret
.up:
    cmp edx, KEY_RIGHTARROW
    je .ux
    cmp edx, KEY_LEFTARROW
    je .ux
    cmp edx, KEY_UPARROW
    je .uy
    cmp edx, KEY_DOWNARROW
    je .uy
    cmp edx, '-'
    je .uz
    cmp edx, '='
    jne .ret
.uz:
    mov dword [amp_mtof_zoommul], FRACUNIT
    mov dword [amp_ftom_zoommul], FRACUNIT
    jmp .ret
.ux:
    cmp dword [amp_follow], 0
    jne .ret
    mov dword [amp_paninc_x], 0
    jmp .ret
.uy:
    cmp dword [amp_follow], 0
    jne .ret
    mov dword [amp_paninc_y], 0
.ret:
    mov eax, ebx
    EPILOGUE

; AM_Ticker - spec 10 §3.4
FUNC AM_Ticker
    cmp dword [automapactive], 0
    je .r
    cmp dword [amp_follow], 0
    je .z
    ; AM_doFollowPlayer
    push esi
    mov esi, [amp_plr]
    mov esi, [esi + player_t.mo]
    mov eax, [esi + mobj_t.x]
    cmp eax, [amp_oldloc_x]
    jne .f
    mov eax, [esi + mobj_t.y]
    cmp eax, [amp_oldloc_y]
    je .fd
.f: mov eax, [esi + mobj_t.x]
    call amp_mtof
    call amp_ftom
    mov ecx, eax
    mov eax, [amp_m_w]
    cdq
    idiv dword [amp_two]
    sub ecx, eax
    mov [amp_m_x], ecx
    mov eax, [esi + mobj_t.y]
    call amp_mtof
    call amp_ftom
    mov ecx, eax
    mov eax, [amp_m_h]
    cdq
    idiv dword [amp_two]
    sub ecx, eax
    mov [amp_m_y], ecx
    call amp_setx2y2
    mov eax, [esi + mobj_t.x]
    mov [amp_oldloc_x], eax
    mov eax, [esi + mobj_t.y]
    mov [amp_oldloc_y], eax
.fd:
    pop esi
.z: cmp dword [amp_ftom_zoommul], FRACUNIT
    je .p
    ; AM_changeWindowScale
    mov eax, [amp_scale_mtof]
    imul dword [amp_mtof_zoommul]
    shrd eax, edx, 16
    mov [amp_scale_mtof], eax
    call amp_setftom
    mov eax, [amp_scale_mtof]
    cmp eax, [amp_min_scale]
    jge .z1
    call amp_minOutWindowScale
    jmp .p
.z1:
    cmp eax, [amp_max_scale]
    jle .z2
    call amp_maxOutWindowScale
    jmp .p
.z2:
    call amp_activateNewScale
.p: mov eax, [amp_paninc_x]
    or eax, [amp_paninc_y]
    jz .r
    call amp_changeWindowLoc
.r: ret

section .data
align 4
GLOBAL_DATA automapactive
    dd 0
amp_stopped:   dd 1
amp_follow:    dd 1
amp_lastlevel: dd -1
amp_lastepisode: dd -1
amp_two:       dd 2
amp_scale_mtof: dd 13107
amp_scale_ftom: dd 0x50000
amp_mtof_zoommul: dd FRACUNIT
amp_ftom_zoommul: dd FRACUNIT
amp_notify:    dd ev_keyup, 0, 0, 0
amp_cheatkey:  dd ev_keydown, 0, 0, 0
amp_f_mark:    db "AMMNUM%d", 0
amp_f_marked:  db "%s %d", 0

section .bss
alignb 4
amp_cheating:  resd 1
amp_grid:      resd 1
amp_bigstate:  resd 1
amp_plr:       resd 1
amp_m_x:       resd 1
amp_m_y:       resd 1
amp_m_w:       resd 1
amp_m_h:       resd 1
amp_m_x2:      resd 1
amp_m_y2:      resd 1
amp_old_m_x:   resd 1
amp_old_m_y:   resd 1
amp_old_m_w:   resd 1
amp_old_m_h:   resd 1
amp_min_x:     resd 1
amp_min_y:     resd 1
amp_max_x:     resd 1
amp_max_y:     resd 1
amp_min_scale: resd 1
amp_max_scale: resd 1
amp_oldloc_x:  resd 1
amp_oldloc_y:  resd 1
amp_paninc_x:  resd 1
amp_paninc_y:  resd 1
amp_markpointnum: resd 1
amp_mark_x:    resd 10
amp_mark_y:    resd 10
amp_marknums:  resd 10
amp_namebuf:   resb 16
amp_buffer:    resb 64
section .text
