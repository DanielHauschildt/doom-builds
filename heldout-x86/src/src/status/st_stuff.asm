; ===========================================================================
; st_stuff.asm - status bar (st_stuff.c without the cheats). Spec 10 §1.
; ===========================================================================

%define ST_FACESTRIDE   8
%define ST_NUMFACES     40
%define ST_TURNOFFSET   3
%define ST_OUCHOFFSET   5
%define ST_EVILGRINOFFSET 6
%define ST_RAMPAGEOFFSET 7
%define ST_GODFACE      40
%define ST_DEADFACE     41
%define ST_MUCHPAIN     20
%define ST_EVILGRINCOUNT (2*TICRATE)
%define ST_STRAIGHTFACECOUNT (TICRATE/2)
%define ST_TURNCOUNT    (1*TICRATE)
%define ST_RAMPAGEDELAY (2*TICRATE)

%define AM_MSGHEADER  0x616d0000
%define AM_MSGENTERED 0x616d6500
%define AM_MSGEXITED  0x616d7800

section .text

; stu_cachef(fmt, a, b): sprintf name, return W_CacheLumpName(name)
stu_cachef:
    push dword [esp+12]
    push dword [esp+12]
    push dword [esp+12]
    push stu_namebuf
    call M_Sprintf
    add esp, 16
    ccall W_CacheLumpName, stu_namebuf, PU_STATIC
    ret

; ST_loadGraphics + ST_loadData
FUNC ST_Init
    PROLOGUE 8
    ccall W_GetNumForName, stu_s_playpal
    mov [stu_lu_palette], eax
    xor ebx, ebx
.nums:
    ccall stu_cachef, stu_f_tallnum, ebx, 0
    mov [stu_tallnum + ebx*4], eax
    ccall stu_cachef, stu_f_shortnum, ebx, 0
    mov [stu_shortnum + ebx*4], eax
    inc ebx
    cmp ebx, 10
    jb .nums
    ccall W_CacheLumpName, stu_s_prcnt, PU_STATIC
    mov [stu_tallpercent], eax
    xor ebx, ebx
.stu_keys:
    ccall stu_cachef, stu_f_keys, ebx, 0
    mov [stu_keys + ebx*4], eax
    inc ebx
    cmp ebx, NUMCARDS
    jb .stu_keys
    ccall W_CacheLumpName, stu_s_armsbg, PU_STATIC
    mov [stu_armsbg], eax
    xor ebx, ebx
.stu_arms:
    lea eax, [ebx+2]
    ccall stu_cachef, stu_f_gnum, eax, 0
    mov [stu_arms + ebx*8], eax
    mov eax, [stu_shortnum + ebx*4 + 8]
    mov [stu_arms + ebx*8 + 4], eax
    inc ebx
    cmp ebx, 6
    jb .stu_arms
    ccall stu_cachef, stu_f_fb, dword [consoleplayer], 0
    mov [stu_faceback], eax
    ; empty bar: stbar, or stmbarl + stmbarr (spec 10 §1.2)
    mov dword [stu_sbar], 0
    ccall W_CheckNumForName, stu_s_stbar
    test eax, eax
    js .nobar
    ccall W_CacheLumpNum, eax, PU_STATIC
    mov [stu_sbar], eax
    jmp .stu_faces
.nobar:
    ccall W_CacheLumpName, stu_s_mbarl, PU_STATIC
    mov [stu_sbarl], eax
    ccall W_CacheLumpName, stu_s_mbarr, PU_STATIC
    mov [stu_sbarr], eax
.stu_faces:
    xor ebx, ebx                    ; pain level
    mov edi, stu_faces
.fl:
    xor esi, esi
.fs:
    ccall stu_cachef, stu_f_fst, ebx, esi
    stosd
    inc esi
    cmp esi, 3
    jb .fs
    ccall stu_cachef, stu_f_ftr, ebx, 0
    stosd
    ccall stu_cachef, stu_f_ftl, ebx, 0
    stosd
    ccall stu_cachef, stu_f_ouch, ebx, 0
    stosd
    ccall stu_cachef, stu_f_evl, ebx, 0
    stosd
    ccall stu_cachef, stu_f_kill, ebx, 0
    stosd
    inc ebx
    cmp ebx, 5
    jb .fl
    ccall W_CacheLumpName, stu_s_god, PU_STATIC
    stosd
    ccall W_CacheLumpName, stu_s_dead, PU_STATIC
    stosd
    EPILOGUE

; ST_Stop: palette 0
FUNC ST_Stop
    cmp dword [st_stopped], 0
    jne .r
    ccall W_CacheLumpNum, dword [stu_lu_palette], PU_CACHE
    ccall I_SetPalette, eax
    mov dword [st_stopped], 1
.r: ret

; ST_Start: called when the local player's body is created
FUNC ST_Start
    PROLOGUE 0
    cmp dword [st_stopped], 0
    jne .s
    call ST_Stop
.s:
    ; ST_initData
    mov dword [st_firsttime], 1
    mov esi, [consoleplayer]
    imul esi, player_t_size
    add esi, players
    mov [stu_plyr], esi
    mov dword [st_clock], 0
    mov dword [st_statusbaron], 1
    mov dword [st_faceindex], 0
    mov dword [st_palette], -1
    mov dword [st_oldhealth], -1
    xor ecx, ecx
.w: mov eax, [esi + player_t.weaponowned + ecx*4]
    mov [stu_oldweaponsowned + ecx*4], eax
    inc ecx
    cmp ecx, NUMWEAPONS
    jb .w
    mov dword [stu_keyboxes], -1
    mov dword [stu_keyboxes+4], -1
    mov dword [stu_keyboxes+8], -1
    call STlib_init
    ; ST_createWidgets
    lea eax, [esi + player_t.ammo]
    ccall STlib_initNum, w_ready, 44, 171, stu_tallnum, eax, st_statusbaron, 3
    ccall STlib_initNum, w_frags, 138, 171, stu_tallnum, st_fragscount, st_fragson, 2
    lea eax, [esi + player_t.health]
    ccall STlib_initPercent, w_health, 90, 171, stu_tallnum, eax, st_statusbaron, dword [stu_tallpercent]
    ccall STlib_initBinIcon, w_armsbg, 104, 168, dword [stu_armsbg], st_notdeathmatch, st_statusbaron
    xor ebx, ebx
.stu_arms:
    mov eax, ebx
    xor edx, edx
    mov ecx, 3
    div ecx                         ; eax = i/3, edx = i%3
    imul eax, 10
    add eax, 172
    imul edx, 12
    add edx, 111
    lea ecx, [esi + player_t.weaponowned + 4 + ebx*4]
    lea edi, [stu_arms + ebx*8]
    imul ebx, st_multicon_t_size
    add ebx, w_arms
    ccall STlib_initMultIcon, ebx, edx, eax, edi, ecx, st_armson
    sub ebx, w_arms
    mov eax, ebx
    xor edx, edx
    mov ecx, st_multicon_t_size
    div ecx
    mov ebx, eax
    inc ebx
    cmp ebx, 6
    jb .stu_arms
    ccall STlib_initMultIcon, w_faces, 143, 168, stu_faces, st_faceindex, st_statusbaron
    lea eax, [esi + player_t.armorpoints]
    ccall STlib_initPercent, w_armor, 221, 171, stu_tallnum, eax, st_statusbaron, dword [stu_tallpercent]
    ccall STlib_initMultIcon, w_keyboxes, 239, 171, stu_keys, stu_keyboxes, st_statusbaron
    ccall STlib_initMultIcon, w_keyboxes + st_multicon_t_size, 239, 181, stu_keys, stu_keyboxes+4, st_statusbaron
    ccall STlib_initMultIcon, w_keyboxes + 2*st_multicon_t_size, 239, 191, stu_keys, stu_keyboxes+8, st_statusbaron
    xor ebx, ebx
.ammo:
    mov edi, [stu_ammoy + ebx*4]
    lea eax, [esi + player_t.ammo + ebx*4]
    mov ecx, ebx
    imul ecx, st_number_t_size
    add ecx, w_ammo
    ccall STlib_initNum, ecx, 288, edi, stu_shortnum, eax, st_statusbaron, 3
    lea eax, [esi + player_t.maxammo + ebx*4]
    mov ecx, ebx
    imul ecx, st_number_t_size
    add ecx, w_maxammo
    ccall STlib_initNum, ecx, 314, edi, stu_shortnum, eax, st_statusbaron, 3
    inc ebx
    cmp ebx, 4
    jb .ammo
    mov dword [st_stopped], 0
    EPILOGUE

; ST_Responder(event_t*): only the automap notices (spec 10 §1.2); cheats are the game module's
FUNC ST_Responder
    mov ecx, [esp+4]
    cmp dword [ecx + event_t.type], ev_keyup
    jne .r
    mov eax, [ecx + event_t.data1]
    cmp eax, AM_MSGENTERED
    jne .r
    mov dword [st_firsttime], 1
.r: xor eax, eax
    ret

; ST_calcPainOffset -> eax
stu_calcPainOffset:
    mov eax, [stu_plyr]
    mov eax, [eax + player_t.health]
    cmp eax, 100
    jle .h
    mov eax, 100
.h: mov ecx, 100
    sub ecx, eax
    imul ecx, ecx, 5
    mov eax, ecx
    cdq
    mov ecx, 101
    idiv ecx
    shl eax, 3
    ret

; ST_updateFaceWidget - spec 10 §1.4
stu_updateFaceWidget:
    PROLOGUE 0
    mov esi, [stu_plyr]
    ; 1. dead
    cmp dword [stu_priority], 10
    jge .s2
    cmp dword [esi + player_t.health], 0
    jne .s2
    mov dword [stu_priority], 9
    mov dword [st_faceindex], ST_DEADFACE
    mov dword [st_facecount], 1
.s2:
    cmp dword [stu_priority], 9
    jge .s3
    cmp dword [esi + player_t.bonuscount], 0
    je .s3
    xor edi, edi                    ; doevilgrin
    xor ecx, ecx
.wl:
    mov eax, [esi + player_t.weaponowned + ecx*4]
    cmp eax, [stu_oldweaponsowned + ecx*4]
    je .wn
    mov edi, 1
    mov [stu_oldweaponsowned + ecx*4], eax
.wn:
    inc ecx
    cmp ecx, NUMWEAPONS
    jb .wl
    test edi, edi
    jz .s3
    mov dword [stu_priority], 8
    mov dword [st_facecount], ST_EVILGRINCOUNT
    call stu_calcPainOffset
    add eax, ST_EVILGRINOFFSET
    mov [st_faceindex], eax
.s3:
    cmp dword [stu_priority], 8
    jge .s4
    cmp dword [esi + player_t.damagecount], 0
    je .s4
    mov ebx, [esi + player_t.attacker]
    test ebx, ebx
    jz .s4
    cmp ebx, [esi + player_t.mo]
    je .s4
    mov dword [stu_priority], 7
    mov dword [st_facecount], ST_TURNCOUNT
    mov eax, [esi + player_t.health]
    sub eax, [st_oldhealth]
    cmp eax, ST_MUCHPAIN
    jle .dir
    call stu_calcPainOffset
    add eax, ST_OUCHOFFSET
    mov [st_faceindex], eax
    jmp .s4
.dir:
    mov edi, [esi + player_t.mo]
    ccall R_PointToAngle2, dword [edi + mobj_t.x], dword [edi + mobj_t.y], dword [ebx + mobj_t.x], dword [ebx + mobj_t.y]
    mov ecx, [edi + mobj_t.angle]
    cmp eax, ecx
    jbe .notlarger
    sub eax, ecx                    ; diffang
    xor edx, edx
    cmp eax, ANG180
    seta dl
    jmp .dd
.notlarger:
    sub ecx, eax
    mov eax, ecx
    xor edx, edx
    cmp eax, ANG180
    setbe dl
.dd:
    mov edi, eax
    push edx                        ; calcPainOffset clobbers edx (cdq/idiv)
    call stu_calcPainOffset
    pop edx
    cmp edi, ANG45
    jae .t
    add eax, ST_RAMPAGEOFFSET
    jmp .setf
.t: add eax, ST_TURNOFFSET
    test edx, edx
    jnz .setf
    inc eax
.setf:
    mov [st_faceindex], eax
.s4:
    cmp dword [stu_priority], 7
    jge .s5
    cmp dword [esi + player_t.damagecount], 0
    je .s5
    mov dword [st_facecount], ST_TURNCOUNT
    mov eax, [esi + player_t.health]
    sub eax, [st_oldhealth]
    cmp eax, ST_MUCHPAIN
    jle .rage
    mov dword [stu_priority], 7
    call stu_calcPainOffset
    add eax, ST_OUCHOFFSET
    mov [st_faceindex], eax
    jmp .s5
.rage:
    mov dword [stu_priority], 6
    call stu_calcPainOffset
    add eax, ST_RAMPAGEOFFSET
    mov [st_faceindex], eax
.s5:
    cmp dword [stu_priority], 6
    jge .s6
    cmp dword [esi + player_t.attackdown], 0
    je .noatk
    cmp dword [stu_lastattackdown], -1
    jne .dec
    mov dword [stu_lastattackdown], ST_RAMPAGEDELAY
    jmp .s6
.dec:
    dec dword [stu_lastattackdown]
    jnz .s6
    mov dword [stu_priority], 5
    call stu_calcPainOffset
    add eax, ST_RAMPAGEOFFSET
    mov [st_faceindex], eax
    mov dword [st_facecount], 1
    mov dword [stu_lastattackdown], 1
    jmp .s6
.noatk:
    mov dword [stu_lastattackdown], -1
.s6:
    cmp dword [stu_priority], 5
    jge .s7
    test dword [esi + player_t.cheats], CF_GODMODE
    jnz .god
    cmp dword [esi + player_t.powers + pw_invulnerability*4], 0
    je .s7
.god:
    mov dword [stu_priority], 4
    mov dword [st_faceindex], ST_GODFACE
    mov dword [st_facecount], 1
.s7:
    cmp dword [st_facecount], 0
    jne .s8
    call stu_calcPainOffset
    mov ebx, eax
    mov eax, [st_randomnumber]
    xor edx, edx
    mov ecx, 3
    div ecx
    add ebx, edx
    mov [st_faceindex], ebx
    mov dword [st_facecount], ST_STRAIGHTFACECOUNT
    mov dword [stu_priority], 0
.s8:
    dec dword [st_facecount]
    EPILOGUE

; ST_Ticker - spec 10 §1.4 (once per tic of a level)
FUNC ST_Ticker
    cmp dword [stu_plyr], 0          ; not started yet
    je .none
    PROLOGUE 0
    inc dword [st_clock]
    call M_Random
    mov [st_randomnumber], eax
    ; ST_updateWidgets
    mov esi, [stu_plyr]
    mov eax, [esi + player_t.readyweapon]
    imul eax, weaponinfo_t_size
    mov eax, [weaponinfo + eax + weaponinfo_t.ammo]
    cmp eax, am_noammo
    jne .am
    mov dword [w_ready + st_number_t.num], stu_largeammo
    jmp .stu_keys
.am:
    lea eax, [esi + player_t.ammo + eax*4]
    mov [w_ready + st_number_t.num], eax
.stu_keys:
    xor ecx, ecx
.kl:
    mov eax, -1
    cmp dword [esi + player_t.cards + ecx*4], 0
    je .k1
    mov eax, ecx
.k1:
    cmp dword [esi + player_t.cards + ecx*4 + 12], 0
    je .k2
    lea eax, [ecx+3]
.k2:
    mov [stu_keyboxes + ecx*4], eax
    inc ecx
    cmp ecx, 3
    jb .kl
    call stu_updateFaceWidget
    xor eax, eax
    cmp dword [deathmatch], 0
    sete al
    mov [st_notdeathmatch], eax
    call stu_setons
    ; frags
    xor eax, eax
    xor ecx, ecx
.fr:
    mov edx, [esi + player_t.frags + ecx*4]
    cmp ecx, [consoleplayer]
    jne .fadd
    sub eax, edx
    jmp .fn
.fadd:
    add eax, edx
.fn:
    inc ecx
    cmp ecx, MAXPLAYERS
    jb .fr
    mov [st_fragscount], eax
    mov eax, [esi + player_t.health]
    mov [st_oldhealth], eax
    EPILOGUE
.none:
    ret

stu_setons:
    xor eax, eax
    cmp dword [deathmatch], 0
    jne .dm
    mov eax, [st_statusbaron]
.dm:
    mov [st_armson], eax
    xor eax, eax
    cmp dword [deathmatch], 0
    je .nd
    mov eax, [st_statusbaron]
.nd:
    mov [st_fragson], eax
    ret

; ST_doPaletteStuff - spec 10 §1.5
FUNC ST_doPaletteStuff
    mov ecx, [stu_plyr]
    mov eax, [ecx + player_t.damagecount]
    mov edx, [ecx + player_t.powers + pw_strength*4]
    test edx, edx
    jz .nob
    sar edx, 6
    neg edx
    add edx, 12
    cmp edx, eax
    jle .nob
    mov eax, edx
.nob:
    test eax, eax
    jz .bonus
    add eax, 7
    sar eax, 3
    cmp eax, 8
    jl .r1
    mov eax, 7
.r1:
    inc eax
    jmp .set
.bonus:
    mov eax, [ecx + player_t.bonuscount]
    test eax, eax
    jz .rad
    add eax, 7
    sar eax, 3
    cmp eax, 4
    jl .b1
    mov eax, 3
.b1:
    add eax, 9
    jmp .set
.rad:
    mov edx, [ecx + player_t.powers + pw_ironfeet*4]
    cmp edx, 4*32
    jg .green
    test edx, 8
    jz .set                         ; eax = 0
.green:
    mov eax, 13
.set:
    cmp eax, [st_palette]
    je .r
    mov [st_palette], eax
    push eax
    ccall W_CacheLumpNum, dword [stu_lu_palette], PU_CACHE
    pop ecx
    imul ecx, ecx, 768
    add eax, ecx
    ccall I_SetPalette, eax
.r: ret

; ST_drawWidgets(refresh)
stu_drawWidgets:
    PROLOGUE 0
    mov edi, [ebp+8]
    call stu_setons
    ccall STlib_updateNum, w_ready, edi
    xor ebx, ebx
.a: mov eax, ebx
    imul eax, st_number_t_size
    lea esi, [w_ammo + eax]
    ccall STlib_updateNum, esi, edi
    add esi, w_maxammo - w_ammo
    ccall STlib_updateNum, esi, edi
    inc ebx
    cmp ebx, 4
    jb .a
    ccall STlib_updatePercent, w_health, edi
    ccall STlib_updatePercent, w_armor, edi
    ccall STlib_updateBinIcon, w_armsbg, edi
    mov esi, w_arms
    xor ebx, ebx
.w: ccall STlib_updateMultIcon, esi, edi
    add esi, st_multicon_t_size
    inc ebx
    cmp ebx, 6
    jb .w
    ccall STlib_updateMultIcon, w_faces, edi
    mov esi, w_keyboxes
    xor ebx, ebx
.k: ccall STlib_updateMultIcon, esi, edi
    add esi, st_multicon_t_size
    inc ebx
    cmp ebx, 3
    jb .k
    ccall STlib_updateNum, w_frags, edi
    EPILOGUE

; ST_refreshBackground: empty bar into screens[4] rows 0..31, then copy to the screen
stu_refreshBackground:
    cmp dword [st_statusbaron], 0
    je .r
    mov eax, [stu_sbar]
    test eax, eax
    jz .two
    ccall V_DrawPatch, 0, 0, ST_BG, eax
    jmp .fb
.two:
    ccall V_DrawPatch, 0, 0, ST_BG, dword [stu_sbarl]
    ccall V_DrawPatch, 104, 0, ST_BG, dword [stu_sbarr]
.fb:
    cmp dword [netgame], 0
    je .cp
    ccall V_DrawPatch, 143, 0, ST_BG, dword [stu_faceback]
.cp:
    ccall V_CopyRect, 0, 0, ST_BG, SCREENWIDTH, SBARHEIGHT, 0, ST_Y, ST_FG
.r: ret

; ST_Drawer(fullscreen, refresh)
FUNC ST_Drawer
    cmp dword [stu_plyr], 0
    je .ret
    xor eax, eax
    cmp dword [esp+4], 0
    je .on
    mov eax, [automapactive]
    test eax, eax
    setnz al
    movzx eax, al
    jmp .s
.on:
    mov eax, 1
.s: mov [st_statusbaron], eax
    mov eax, [esp+8]
    or [st_firsttime], eax
    call ST_doPaletteStuff
    cmp dword [st_firsttime], 0
    je .diff
    mov dword [st_firsttime], 0
    call stu_refreshBackground
    ccall stu_drawWidgets, 1
    ret
.diff:
    cmp dword [st_statusbaron], 0   ; C: else if (st_statusbaron) ST_diffDraw()
    je .ret
    ccall stu_drawWidgets, 0
.ret:
    ret

section .data
align 4
st_stopped:      dd 1
stu_lastattackdown: dd -1
stu_largeammo:   dd 1994
stu_ammoy:       dd 173, 179, 191, 185
stu_s_playpal: db "PLAYPAL", 0
stu_f_tallnum: db "STTNUM%d", 0
stu_f_shortnum: db "STYSNUM%d", 0
stu_s_prcnt:   db "STTPRCNT", 0
stu_f_keys:    db "STKEYS%d", 0
stu_s_armsbg:  db "STARMS", 0
stu_f_gnum:    db "STGNUM%d", 0
stu_f_fb:      db "STFB%d", 0
stu_s_stbar:   db "STBAR", 0
stu_s_mbarl:   db "STMBARL", 0
stu_s_mbarr:   db "STMBARR", 0
stu_f_fst:     db "STFST%d%d", 0
stu_f_ftr:     db "STFTR%d0", 0
stu_f_ftl:     db "STFTL%d0", 0
stu_f_ouch:    db "STFOUCH%d", 0
stu_f_evl:     db "STFEVL%d", 0
stu_f_kill:    db "STFKILL%d", 0
stu_s_god:     db "STFGOD0", 0
stu_s_dead:    db "STFDEAD0", 0

section .bss
alignb 4
stu_namebuf:   resb 16
stu_lu_palette: resd 1
stu_sbar:      resd 1
stu_sbarl:     resd 1
stu_sbarr:     resd 1
stu_tallnum:       resd 10
stu_shortnum:      resd 10
stu_tallpercent:   resd 1
stu_keys:          resd NUMCARDS
stu_armsbg:        resd 1
stu_arms:          resd 12
stu_faceback:      resd 1
stu_faces:         resd 42
stu_plyr:          resd 1
st_clock:      resd 1
st_randomnumber: resd 1
st_firsttime:  resd 1
GLOBAL_DATA st_statusbaron
               resd 1
st_notdeathmatch: resd 1
st_armson:     resd 1
st_fragson:    resd 1
st_fragscount: resd 1
st_faceindex:  resd 1
st_facecount:  resd 1
stu_priority:  resd 1
st_palette:    resd 1
st_oldhealth:  resd 1
stu_oldweaponsowned: resd NUMWEAPONS
stu_keyboxes:      resd 3
w_ready:       resb st_number_t_size
w_frags:       resb st_number_t_size
w_health:      resb st_percent_t_size
w_armor:       resb st_percent_t_size
w_armsbg:      resb st_binicon_t_size
w_arms:        resb 6*st_multicon_t_size
w_faces:       resb st_multicon_t_size
w_keyboxes:    resb 3*st_multicon_t_size
w_ammo:        resb 4*st_number_t_size
w_maxammo:     resb 4*st_number_t_size
section .text
