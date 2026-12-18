; ===========================================================================
; am_draw.asm - automap drawing (am_map.c AM_Drawer and helpers). Spec 10 §3.5-3.7.
; ===========================================================================

section .text

; amp_outcode: eax = column, edx = row -> ecx = outcode (frame)
amp_outcode:
    xor ecx, ecx
    test edx, edx
    jns .b
    or ecx, AMP_TOP
    jmp .x
.b: cmp edx, AMP_FH
    jl .x
    or ecx, AMP_BOTTOM
.x: test eax, eax
    jns .r
    or ecx, AMP_LEFT
    ret
.r: cmp eax, AMP_FW
    jl .d
    or ecx, AMP_RIGHT
.d: ret

; amp_drawMline(ax, ay, bx, by, color) - clip (§3.7) and draw
amp_drawMline:
    PROLOGUE 8
    ; trivial reject in map coordinates (points on an edge are inside)
    xor esi, esi
    xor edi, edi
    mov eax, [ebp+12]
    cmp eax, [amp_m_y2]
    jle .a1
    mov esi, AMP_TOP
    jmp .a2
.a1: cmp eax, [amp_m_y]
    jge .a2
    mov esi, AMP_BOTTOM
.a2: mov eax, [ebp+20]
    cmp eax, [amp_m_y2]
    jle .a3
    mov edi, AMP_TOP
    jmp .a4
.a3: cmp eax, [amp_m_y]
    jge .a4
    mov edi, AMP_BOTTOM
.a4: test esi, edi
    jnz .out
    mov eax, [ebp+8]
    cmp eax, [amp_m_x]
    jge .a5
    or esi, AMP_LEFT
    jmp .a6
.a5: cmp eax, [amp_m_x2]
    jle .a6
    or esi, AMP_RIGHT
.a6: mov eax, [ebp+16]
    cmp eax, [amp_m_x]
    jge .a7
    or edi, AMP_LEFT
    jmp .a8
.a7: cmp eax, [amp_m_x2]
    jle .a8
    or edi, AMP_RIGHT
.a8: test esi, edi
    jnz .out
    ; to frame coordinates
    mov eax, [ebp+8]
    sub eax, [amp_m_x]
    call amp_mtof
    mov [ebp+8], eax
    mov eax, [ebp+16]
    sub eax, [amp_m_x]
    call amp_mtof
    mov [ebp+16], eax
    mov eax, [ebp+12]
    sub eax, [amp_m_y]
    call amp_mtof
    neg eax
    add eax, AMP_FH
    mov [ebp+12], eax
    mov eax, [ebp+20]
    sub eax, [amp_m_y]
    call amp_mtof
    neg eax
    add eax, AMP_FH
    mov [ebp+20], eax
    mov eax, [ebp+8]
    mov edx, [ebp+12]
    call amp_outcode
    mov esi, ecx
    mov eax, [ebp+16]
    mov edx, [ebp+20]
    call amp_outcode
    mov edi, ecx
    test esi, edi
    jnz .out
.loop:
    mov eax, esi
    or eax, edi
    jz .draw
    mov ebx, esi
    test ebx, ebx
    jnz .h
    mov ebx, edi
.h: test ebx, AMP_TOP
    jz .nt
    mov ecx, [ebp+12]               ; ay
    xor edx, edx                    ; new row 0
    jmp .tb
.nt: test ebx, AMP_BOTTOM
    jz .nb
    mov ecx, [ebp+12]
    sub ecx, AMP_FH
    mov edx, AMP_FH-1
.tb: ; tx = ax + (dx*ecx)/dy, dy = ay - by, dx = bx - ax
    mov [ebp-8], edx                ; ty
    mov eax, [ebp+16]
    sub eax, [ebp+8]
    imul eax, ecx
    mov ecx, [ebp+12]
    sub ecx, [ebp+20]
    cdq
    idiv ecx
    add eax, [ebp+8]
    mov [ebp-4], eax                ; tx
    jmp .mv
.nb: test ebx, AMP_RIGHT
    jz .nr
    mov ecx, AMP_FW-1
    sub ecx, [ebp+8]
    mov edx, AMP_FW-1
    jmp .rl
.nr: mov ecx, [ebp+8]
    neg ecx
    xor edx, edx
.rl: ; ty = ay + (dy*ecx)/dx, dy = by - ay, dx = bx - ax
    mov [ebp-4], edx                ; tx
    mov eax, [ebp+20]
    sub eax, [ebp+12]
    imul eax, ecx
    mov ecx, [ebp+16]
    sub ecx, [ebp+8]
    cdq
    idiv ecx
    add eax, [ebp+12]
    mov [ebp-8], eax                ; ty
.mv:
    mov eax, [ebp-4]
    mov edx, [ebp-8]
    test esi, esi
    jz .mb
    mov [ebp+8], eax
    mov [ebp+12], edx
    call amp_outcode
    mov esi, ecx
    jmp .chk
.mb: mov [ebp+16], eax
    mov [ebp+20], edx
    call amp_outcode
    mov edi, ecx
.chk:
    test esi, edi
    jnz .out
    jmp .loop
.draw:
    ; AM_drawFline (Bresenham, §3.7 step 4)
    mov eax, [ebp+16]
    sub eax, [ebp+8]                ; dx
    mov ecx, 1
    test eax, eax
    jns .x1
    neg eax
    neg ecx
.x1: add eax, eax
    mov [ebp-4], eax                ; ax
    mov [amp_sx], ecx
    mov eax, [ebp+20]
    sub eax, [ebp+12]
    mov ecx, 1
    test eax, eax
    jns .y1
    neg eax
    neg ecx
.y1: add eax, eax
    mov [ebp-8], eax                ; ay
    mov [amp_sy], ecx
    mov esi, [ebp+8]                ; x
    mov edi, [ebp+12]               ; y
    mov edx, [screens]
    mov cl, [ebp+24]
    mov eax, [ebp-4]
    cmp eax, [ebp-8]
    jle .ymaj
    sar eax, 1
    mov ebx, [ebp-8]
    sub ebx, eax                    ; d = ay - ax/2
.xl: imul eax, edi, SCREENWIDTH
    add eax, esi
    mov [edx+eax], cl
    cmp esi, [ebp+16]
    je .out
    test ebx, ebx
    js .xs
    add edi, [amp_sy]
    sub ebx, [ebp-4]
.xs: add esi, [amp_sx]
    add ebx, [ebp-8]
    jmp .xl
.ymaj:
    mov eax, [ebp-8]
    sar eax, 1
    mov ebx, [ebp-4]
    sub ebx, eax                    ; d = ax - ay/2
.yl: imul eax, edi, SCREENWIDTH
    add eax, esi
    mov [edx+eax], cl
    cmp edi, [ebp+20]
    je .out
    test ebx, ebx
    js .ys
    add esi, [amp_sx]
    sub ebx, [ebp-8]
.ys: add edi, [amp_sy]
    add ebx, [ebp-4]
    jmp .yl
.out:
    EPILOGUE

; amp_rotate: eax = x, edx = y, ecx = angle -> eax, edx rotated (§3.6)
amp_rotate:
    push ebx
    push esi
    push edi
    shr ecx, ANGLETOFINESHIFT
    mov esi, eax
    mov edi, edx
    mov ebx, [finecosine + ecx*4]
    mov ecx, [finesine + ecx*4]
    push ecx
    mov eax, esi
    imul ebx
    shrd eax, edx, 16
    push eax                        ; x*cos
    mov eax, edi
    imul ecx
    shrd eax, edx, 16
    pop edx
    sub edx, eax                    ; tmpx
    push edx
    mov eax, esi
    imul dword [esp+4]
    shrd eax, edx, 16
    mov esi, eax                    ; x*sin
    mov eax, edi
    imul ebx
    shrd eax, edx, 16
    add esi, eax
    mov edx, esi
    pop eax
    add esp, 4
    pop edi
    pop esi
    pop ebx
    ret

; amp_drawLineCharacter(table, count, angle, color, x, y); table: ax, ay, bx, by per line
amp_drawLineCharacter:
    PROLOGUE 16
    mov esi, [ebp+8]
    mov edi, [ebp+12]
.l: test edi, edi
    jz .d
    mov eax, [esi]
    mov edx, [esi+4]
    mov ecx, [ebp+16]
    test ecx, ecx
    jz .n1
    call amp_rotate
.n1: add eax, [ebp+24]
    add edx, [ebp+28]
    mov [ebp-4], eax
    mov [ebp-8], edx
    mov eax, [esi+8]
    mov edx, [esi+12]
    mov ecx, [ebp+16]
    test ecx, ecx
    jz .n2
    call amp_rotate
.n2: add eax, [ebp+24]
    add edx, [ebp+28]
    ccall amp_drawMline, dword [ebp-4], dword [ebp-8], eax, edx, dword [ebp+20]
    add esi, 16
    dec edi
    jmp .l
.d: EPILOGUE

; AM_drawGrid - spec 10 §3.5 step 2
amp_drawGrid:
    PROLOGUE 0
    mov ecx, 128<<16
    mov ebx, [amp_m_x]
    mov eax, ebx
    sub eax, [bmaporgx]
    cdq
    idiv ecx
    test edx, edx
    jz .vx
    add ebx, ecx
    sub ebx, edx
.vx: mov esi, [amp_m_x]
    add esi, [amp_m_w]              ; end
    mov edi, [amp_m_y]
    add edi, [amp_m_h]
.vl: cmp ebx, esi
    jge .hz
    ccall amp_drawMline, ebx, dword [amp_m_y], ebx, edi, 104
    add ebx, 128<<16
    jmp .vl
.hz: mov ecx, 128<<16
    mov ebx, [amp_m_y]
    mov eax, ebx
    sub eax, [bmaporgy]
    cdq
    idiv ecx
    test edx, edx
    jz .hy
    add ebx, ecx
    sub ebx, edx
.hy: mov esi, [amp_m_y]
    add esi, [amp_m_h]
    mov edi, [amp_m_x]
    add edi, [amp_m_w]
.hl: cmp ebx, esi
    jge .d
    ccall amp_drawMline, dword [amp_m_x], ebx, edi, ebx, 104
    add ebx, 128<<16
    jmp .hl
.d: EPILOGUE

; AM_drawWalls - spec 10 §3.5 step 3
amp_drawWalls:
    PROLOGUE 0
    mov esi, [lines]
    xor edi, edi
.l: cmp edi, [numlines]
    jge .d
    mov ebx, [esi + line_t.flags]
    mov edx, [amp_cheating]
    test edx, edx
    jnz .vis
    test ebx, ML_MAPPED
    jnz .vis
    ; not seen: computer map
    mov eax, [amp_plr]
    cmp dword [eax + player_t.powers + pw_allmap*4], 0
    je .n
    test ebx, ML_DONTDRAW
    jnz .n
    mov eax, 99
    jmp .draw
.vis:
    test edx, edx
    jnz .v2
    test ebx, ML_DONTDRAW
    jnz .n
.v2: mov ecx, [esi + line_t.backsector]
    mov eax, 176
    test ecx, ecx
    jz .draw
    mov eax, 184
    cmp dword [esi + line_t.special], 39
    je .draw
    mov eax, 176
    test ebx, ML_SECRET
    jnz .draw
    mov eax, 64
    mov ebx, [esi + line_t.frontsector]
    mov edx, [ecx + sector_t.floorheight]
    cmp edx, [ebx + sector_t.floorheight]
    jne .draw
    mov eax, 231
    mov edx, [ecx + sector_t.ceilingheight]
    cmp edx, [ebx + sector_t.ceilingheight]
    jne .draw
    mov eax, 96
    cmp dword [amp_cheating], 0
    je .n
.draw:
    mov ecx, [esi + line_t.v1]
    mov edx, [esi + line_t.v2]
    ccall amp_drawMline, dword [ecx + vertex_t.x], dword [ecx + vertex_t.y], dword [edx + vertex_t.x], dword [edx + vertex_t.y], eax
.n: add esi, line_t_size
    inc edi
    jmp .l
.d: EPILOGUE

; AM_drawPlayers - spec 10 §3.5 step 4
amp_drawPlayers:
    PROLOGUE 0
    cmp dword [netgame], 0
    jne .net
    mov esi, [amp_plr]
    mov esi, [esi + player_t.mo]
    mov eax, amp_arrow
    mov ecx, 7
    cmp dword [amp_cheating], 0
    je .s
    mov eax, amp_cheatarrow
    mov ecx, 16
.s: ccall amp_drawLineCharacter, eax, ecx, dword [esi + mobj_t.angle], 209, dword [esi + mobj_t.x], dword [esi + mobj_t.y]
    jmp .d
.net:
    xor ebx, ebx
.l: mov esi, ebx
    imul esi, player_t_size
    add esi, players
    cmp dword [deathmatch], 0
    je .c
    cmp dword [singledemo], 0
    jne .c
    cmp esi, [amp_plr]
    jne .n
.c: cmp dword [playeringame + ebx*4], 0
    je .n
    mov eax, [amp_colors + ebx*4]
    cmp dword [esi + player_t.powers + pw_invisibility*4], 0
    je .col
    mov eax, 246
.col:
    mov esi, [esi + player_t.mo]
    ccall amp_drawLineCharacter, amp_arrow, 7, dword [esi + mobj_t.angle], eax, dword [esi + mobj_t.x], dword [esi + mobj_t.y]
.n: inc ebx
    cmp ebx, MAXPLAYERS
    jb .l
.d: EPILOGUE

; AM_drawThings - spec 10 §3.5 step 5
amp_drawThings:
    PROLOGUE 0
    mov ebx, [sectors]
    xor edi, edi
.l: cmp edi, [numsectors]
    jge .d
    mov esi, [ebx + sector_t.thinglist]
.t: test esi, esi
    jz .n
    ccall amp_drawLineCharacter, amp_thing, 3, dword [esi + mobj_t.angle], 112, dword [esi + mobj_t.x], dword [esi + mobj_t.y]
    mov esi, [esi + mobj_t.snext]
    jmp .t
.n: add ebx, sector_t_size
    inc edi
    jmp .l
.d: EPILOGUE

; AM_drawMarks - spec 10 §3.5 step 7
amp_drawMarks:
    PROLOGUE 0
    xor ebx, ebx
.l: mov eax, [amp_mark_x + ebx*4]
    cmp eax, -1
    je .n
    sub eax, [amp_m_x]
    call amp_mtof
    mov esi, eax
    mov eax, [amp_mark_y + ebx*4]
    sub eax, [amp_m_y]
    call amp_mtof
    mov edi, AMP_FH
    sub edi, eax
    test esi, esi
    js .n
    cmp esi, AMP_FW-5
    jg .n
    test edi, edi
    js .n
    cmp edi, AMP_FH-6
    jg .n
    ccall V_DrawPatch, esi, edi, 0, dword [amp_marknums + ebx*4]
.n: inc ebx
    cmp ebx, 10
    jb .l
    EPILOGUE

; AM_Drawer
FUNC AM_Drawer
    cmp dword [automapactive], 0
    je .r
    ccall memset, dword [screens], 0, AMP_FW*AMP_FH
    cmp dword [amp_grid], 0
    je .g
    call amp_drawGrid
.g: call amp_drawWalls
    call amp_drawPlayers
    cmp dword [amp_cheating], 2
    jne .t
    call amp_drawThings
.t: mov eax, [screens]
    mov byte [eax + 84*SCREENWIDTH + 160], 96
    call amp_drawMarks
    ccall V_MarkRect, 0, 0, AMP_FW, AMP_FH
.r: ret

section .data
align 4
amp_colors: dd 112, 96, 64, 176
amp_arrow:
    dd -1048576, 0, 1198372, 0
    dd 1198372, 0, 599186, 299593
    dd 1198372, 0, 599186, -299593
    dd -1048576, 0, -1348168, 299593
    dd -1048576, 0, -1348168, -299593
    dd -748983, 0, -1048576, 299593
    dd -748983, 0, -1048576, -299593
amp_cheatarrow:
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
amp_thing:
    dd -524288, -734000, 1048576, 0
    dd 1048576, 0, -524288, 734000
    dd -524288, 734000, -524288, -734000
section .bss
alignb 4
amp_sx: resd 1
amp_sy: resd 1
section .text
