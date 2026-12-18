; =====================================================================
; ui_st.asm -- status bar (linuxdoom st_stuff.c + st_lib.c), module u1_
; Spec: chapter 10 §1, 13.2 #31.
; =====================================================================

%define u1_ST_Y        168
%define u1_BG          4            ; screens[4]: empty bar (rows 0..31)
%define u1_FG          0
; automap notification events (am_map.c sends them to ST_Responder as ev_keyup)
%define u1_AM_MSGHEADER  (('a'<<24)+('m'<<16))
%define u1_AM_MSGENTERED (u1_AM_MSGHEADER | ('e'<<8))
%define u1_AM_MSGEXITED  (u1_AM_MSGHEADER | ('x'<<8))

; face offsets
%define u1_ST_FACESTRIDE   8
%define u1_ST_TURNOFFSET   3
%define u1_ST_OUCHOFFSET   5
%define u1_ST_EVILGRINOFFSET 6
%define u1_ST_RAMPAGEOFFSET 7
%define u1_ST_GODFACE      40
%define u1_ST_DEADFACE     41

section .data
u1_st_stopped:      dd 1
u1_st_facecount:    dd 0            ; time left (kept over ST_Start)
u1_st_priority:     dd 0            ; rank (kept over ST_Start)
u1_st_lastattackdown: dd -1         ; fire count, -1 = none
u1_st_palette:      dd -1
u1_st_oldhealth:    dd -1

u1_s_playpal:   db 'PLAYPAL',0
u1_s_stbar:     db 'STBAR',0
u1_s_stmbarl:   db 'STMBARL',0
u1_s_stmbarr:   db 'STMBARR',0
u1_s_sttprcnt:  db 'STTPRCNT',0
u1_s_sttminus:  db 'STTMINUS',0
u1_s_starms:    db 'STARMS',0
u1_s_stfgod0:   db 'STFGOD0',0
u1_s_stfdead0:  db 'STFDEAD0',0
u1_n_tnum:      db 'STTNUM0',0      ; digit at +6
u1_n_ysnum:     db 'STYSNUM0',0     ; digit at +7
u1_n_gnum:      db 'STGNUM0',0      ; digit at +6
u1_n_keys:      db 'STKEYS0',0      ; digit at +6
u1_n_fb:        db 'STFB0',0        ; digit at +4
u1_n_fst:       db 'STFST00',0      ; +5 pain, +6 number
u1_n_ftr:       db 'STFTR00',0      ; +5 pain
u1_n_ftl:       db 'STFTL00',0      ; +5 pain
u1_n_fouch:     db 'STFOUCH0',0     ; +7 pain
u1_n_fevl:      db 'STFEVL0',0      ; +6 pain
u1_n_fkill:     db 'STFKILL0',0     ; +7 pain

; ammo list rows by ammo type (clip, shell, cell, misl)
u1_ammo_y:      dd 173, 179, 191, 185
u1_keys_y:      dd 171, 181, 191

section .bss
alignb 4
u1_plyr:            resd 1
u1_lu_palette:      resd 1
u1_st_firsttime:    resd 1
u1_st_statusbaron:  resd 1
u1_st_faceindex:    resd 1
u1_st_randomnumber: resd 1
u1_st_fragscount:   resd 1
u1_oldweaponsowned: resd NUMWEAPONS
u1_keyboxes:        resd 3
u1_arms_old:        resd 6
u1_face_old:        resd 1
u1_keys_old:        resd 3
u1_tallnum:         resd 10
u1_shortnum:        resd 10
u1_tallpercent:     resd 1
u1_sttminus:        resd 1
u1_sbar:            resd 1
u1_sbarl:           resd 1
u1_sbarr:           resd 1
u1_faceback:        resd 1
u1_armsbg:          resd 1
u1_arms:            resd 12         ; [i][0] gray, [i][1] yellow
u1_keys:            resd 6
u1_faces:           resd 42

section .text

; ---------------------------------------------------------------------
; ST_Init: load the graphics
; ---------------------------------------------------------------------
ST_Init:
        push    rbx
        push    r12
        lea     rdi, [u1_s_playpal]
        call    W_GetNumForName
        mov     [u1_lu_palette], eax
        ; numbers
        xor     ebx, ebx
.num:   lea     eax, [rbx+'0']
        mov     [u1_n_tnum+6], al
        mov     [u1_n_ysnum+7], al
        lea     rdi, [u1_n_tnum]
        call    W_CacheLumpName
        mov     [u1_tallnum+rbx*4], eax
        lea     rdi, [u1_n_ysnum]
        call    W_CacheLumpName
        mov     [u1_shortnum+rbx*4], eax
        inc     ebx
        cmp     ebx, 10
        jb      .num
        lea     rdi, [u1_s_sttprcnt]
        call    W_CacheLumpName
        mov     [u1_tallpercent], eax
        mov     dword [u1_sttminus], 0
        lea     rdi, [u1_s_sttminus]
        call    W_CheckNumForName
        test    eax, eax
        js      .nominus
        mov     edi, eax
        call    W_CacheLumpNum
        mov     [u1_sttminus], eax
.nominus:
        ; keys
        xor     ebx, ebx
.key:   lea     eax, [rbx+'0']
        mov     [u1_n_keys+6], al
        lea     rdi, [u1_n_keys]
        call    W_CacheLumpName
        mov     [u1_keys+rbx*4], eax
        inc     ebx
        cmp     ebx, 6
        jb      .key
        lea     rdi, [u1_s_starms]
        call    W_CacheLumpName
        mov     [u1_armsbg], eax
        ; arms 2..7
        xor     ebx, ebx
.arm:   lea     eax, [rbx+'2']
        mov     [u1_n_gnum+6], al
        mov     [u1_n_ysnum+7], al
        lea     rdi, [u1_n_gnum]
        call    W_CacheLumpName
        mov     [u1_arms+rbx*8], eax
        lea     rdi, [u1_n_ysnum]
        call    W_CacheLumpName
        mov     [u1_arms+rbx*8+4], eax
        inc     ebx
        cmp     ebx, 6
        jb      .arm
        ; face background of the player number at program start
        mov     eax, [consoleplayer]
        add     eax, '0'
        mov     [u1_n_fb+4], al
        lea     rdi, [u1_n_fb]
        call    W_CacheLumpName
        mov     [u1_faceback], eax
        ; empty bar
        mov     dword [u1_sbar], 0
        lea     rdi, [u1_s_stbar]
        call    W_CheckNumForName
        test    eax, eax
        js      .nobar
        mov     edi, eax
        call    W_CacheLumpNum
        mov     [u1_sbar], eax
        jmp     .faces
.nobar: lea     rdi, [u1_s_stmbarl]
        call    W_CacheLumpName
        mov     [u1_sbarl], eax
        lea     rdi, [u1_s_stmbarr]
        call    W_CacheLumpName
        mov     [u1_sbarr], eax
.faces: ; faces
        lea     r12, [u1_faces]
        xor     ebx, ebx
.pain:  lea     eax, [rbx+'0']
        mov     [u1_n_fst+5], al
        mov     [u1_n_ftr+5], al
        mov     [u1_n_ftl+5], al
        mov     [u1_n_fouch+7], al
        mov     [u1_n_fevl+6], al
        mov     [u1_n_fkill+7], al
        mov     byte [u1_n_fst+6], '0'
        lea     rdi, [u1_n_fst]
        call    W_CacheLumpName
        mov     [r12], eax
        mov     byte [u1_n_fst+6], '1'
        lea     rdi, [u1_n_fst]
        call    W_CacheLumpName
        mov     [r12+4], eax
        mov     byte [u1_n_fst+6], '2'
        lea     rdi, [u1_n_fst]
        call    W_CacheLumpName
        mov     [r12+8], eax
        lea     rdi, [u1_n_ftr]
        call    W_CacheLumpName
        mov     [r12+12], eax
        lea     rdi, [u1_n_ftl]
        call    W_CacheLumpName
        mov     [r12+16], eax
        lea     rdi, [u1_n_fouch]
        call    W_CacheLumpName
        mov     [r12+20], eax
        lea     rdi, [u1_n_fevl]
        call    W_CacheLumpName
        mov     [r12+24], eax
        lea     rdi, [u1_n_fkill]
        call    W_CacheLumpName
        mov     [r12+28], eax
        add     r12, 32
        inc     ebx
        cmp     ebx, 5
        jb      .pain
        lea     rdi, [u1_s_stfgod0]
        call    W_CacheLumpName
        mov     [r12], eax
        lea     rdi, [u1_s_stfdead0]
        call    W_CacheLumpName
        mov     [r12+4], eax
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; ST_Stop: palette 0, forget the palette number
; ---------------------------------------------------------------------
ST_Stop:
        mov     edi, [u1_lu_palette]
        call    W_CacheLumpNum
        mov     rdi, rax
        call    I_SetPalette
        mov     dword [u1_st_palette], -1
        mov     dword [u1_st_stopped], 1
        ret

; ---------------------------------------------------------------------
; ST_Start: the local player's body was created
; ---------------------------------------------------------------------
ST_Start:
        call    ST_Stop
        mov     dword [u1_st_firsttime], 1
        imul    eax, [consoleplayer], player_size
        add     eax, players
        mov     [u1_plyr], eax
        mov     dword [u1_st_statusbaron], 1
        mov     dword [u1_st_faceindex], 0
        mov     dword [u1_st_palette], -1
        mov     dword [u1_st_oldhealth], -1
        xor     ecx, ecx
.w:     mov     edx, [rax+player.weaponowned+rcx*4]
        mov     [u1_oldweaponsowned+rcx*4], edx
        inc     ecx
        cmp     ecx, NUMWEAPONS
        jb      .w
        mov     eax, -1
        mov     [u1_keyboxes], eax
        mov     [u1_keyboxes+4], eax
        mov     [u1_keyboxes+8], eax
        mov     [u1_keys_old], eax
        mov     [u1_keys_old+4], eax
        mov     [u1_keys_old+8], eax
        mov     [u1_face_old], eax
        xor     ecx, ecx
.a:     mov     [u1_arms_old+rcx*4], eax
        inc     ecx
        cmp     ecx, 6
        jb      .a
        mov     dword [u1_st_stopped], 0
        ret

; ---------------------------------------------------------------------
; ST_Responder(rdi = event) -> eax eaten
; ---------------------------------------------------------------------
ST_Responder:
        mov     eax, [rdi+event.type]
        cmp     eax, ev_keyup
        jne     .kd
        mov     eax, [rdi+event.data1]
        and     eax, 0xffff0000
        cmp     eax, u1_AM_MSGHEADER
        jne     .no
        cmp     dword [rdi+event.data1], u1_AM_MSGENTERED
        jne     .no
        mov     dword [u1_st_firsttime], 1
.no:    xor     eax, eax
        ret
.kd:    cmp     eax, ev_keydown
        jne     .no
        jmp     ST_CheatResponder

; ---------------------------------------------------------------------
; u1_painoffset -> eax (uses [u1_plyr]); clobbers ecx, edx
; ---------------------------------------------------------------------
u1_painoffset:
        mov     ecx, [u1_plyr]
        mov     eax, [rcx+player.health]
        cmp     eax, 100
        jle     .h
        mov     eax, 100
.h:     mov     ecx, 100
        sub     ecx, eax
        imul    eax, ecx, 5
        cdq
        mov     ecx, 101
        idiv    ecx
        shl     eax, 3
        ret

; ---------------------------------------------------------------------
; ST_Ticker: once per tic of a level
; ---------------------------------------------------------------------
ST_Ticker:
        push    rbx
        push    r12
        push    r13
        call    M_Random
        mov     [u1_st_randomnumber], eax
        mov     ebx, [u1_plyr]
        test    ebx, ebx
        jz      .out
        ; key boxes
        xor     ecx, ecx
.kb:    mov     eax, -1
        cmp     dword [rbx+player.cards+rcx*4], 0
        je      .kb1
        mov     eax, ecx
.kb1:   cmp     dword [rbx+player.cards+rcx*4+12], 0
        je      .kb2
        lea     eax, [rcx+3]
.kb2:   mov     [u1_keyboxes+rcx*4], eax
        inc     ecx
        cmp     ecx, 3
        jb      .kb
        ; ---- face ----
        call    u1_painoffset
        mov     r13d, eax                       ; pain offset for this tic
        mov     r12d, [u1_st_priority]
        ; 1. dead
        cmp     r12d, 10
        jge     .s2
        cmp     dword [rbx+player.health], 0
        jne     .s2
        mov     r12d, 9
        mov     dword [u1_st_faceindex], u1_ST_DEADFACE
        mov     dword [u1_st_facecount], 1
.s2:    ; 2. new weapon
        cmp     r12d, 9
        jge     .s3
        cmp     dword [rbx+player.bonuscount], 0
        je      .s3
        xor     edx, edx
        xor     ecx, ecx
.wl:    mov     eax, [rbx+player.weaponowned+rcx*4]
        cmp     eax, [u1_oldweaponsowned+rcx*4]
        je      .wn
        mov     edx, 1
        mov     [u1_oldweaponsowned+rcx*4], eax
.wn:    inc     ecx
        cmp     ecx, NUMWEAPONS
        jb      .wl
        test    edx, edx
        jz      .s3
        mov     r12d, 8
        mov     dword [u1_st_facecount], 70
        lea     eax, [r13+u1_ST_EVILGRINOFFSET]
        mov     [u1_st_faceindex], eax
.s3:    ; 3. attacked
        cmp     r12d, 8
        jge     .s4
        cmp     dword [rbx+player.damagecount], 0
        je      .s4
        mov     eax, [rbx+player.attacker]
        test    eax, eax
        jz      .s4
        cmp     eax, [rbx+player.mo]
        je      .s4
        mov     r12d, 7
        mov     dword [u1_st_facecount], 35
        mov     eax, [rbx+player.health]
        sub     eax, [u1_st_oldhealth]
        cmp     eax, 20
        jle     .dir
        lea     eax, [r13+u1_ST_OUCHOFFSET]
        mov     [u1_st_faceindex], eax
        jmp     .s4
.dir:   mov     eax, [rbx+player.mo]
        mov     ecx, [rbx+player.attacker]
        mov     edi, [rax+mobj.x]
        mov     esi, [rax+mobj.y]
        mov     edx, [rcx+mobj.x]
        mov     ecx, [rcx+mobj.y]
        call    R_PointToAngle2                 ; eax = badguyangle
        mov     ecx, [rbx+player.mo]
        mov     ecx, [rcx+mobj.angle]
        xor     esi, esi
        cmp     eax, ecx
        jbe     .le
        mov     edx, eax
        sub     edx, ecx
        cmp     edx, ANG180
        seta    sil
        jmp     .got
.le:    mov     edx, ecx
        sub     edx, eax
        cmp     edx, ANG180
        setbe   sil
.got:   mov     eax, r13d
        cmp     edx, ANG45
        jae     .t1
        add     eax, u1_ST_RAMPAGEOFFSET
        jmp     .st
.t1:    test    esi, esi
        jz      .t2
        add     eax, u1_ST_TURNOFFSET
        jmp     .st
.t2:    add     eax, u1_ST_TURNOFFSET+1
.st:    mov     [u1_st_faceindex], eax
.s4:    ; 4. other damage
        cmp     r12d, 7
        jge     .s5
        cmp     dword [rbx+player.damagecount], 0
        je      .s5
        mov     dword [u1_st_facecount], 35
        mov     eax, [rbx+player.health]
        sub     eax, [u1_st_oldhealth]
        cmp     eax, 20
        jle     .rage
        mov     r12d, 7
        lea     eax, [r13+u1_ST_OUCHOFFSET]
        mov     [u1_st_faceindex], eax
        jmp     .s5
.rage:  mov     r12d, 6
        lea     eax, [r13+u1_ST_RAMPAGEOFFSET]
        mov     [u1_st_faceindex], eax
.s5:    ; 5. firing
        cmp     r12d, 6
        jge     .s6
        cmp     dword [rbx+player.attackdown], 0
        je      .noatk
        mov     eax, [u1_st_lastattackdown]
        cmp     eax, -1
        jne     .dec
        mov     dword [u1_st_lastattackdown], 70
        jmp     .s6
.dec:   dec     eax
        mov     [u1_st_lastattackdown], eax
        jnz     .s6
        mov     r12d, 5
        lea     eax, [r13+u1_ST_RAMPAGEOFFSET]
        mov     [u1_st_faceindex], eax
        mov     dword [u1_st_facecount], 1
        mov     dword [u1_st_lastattackdown], 1
        jmp     .s6
.noatk: mov     dword [u1_st_lastattackdown], -1
.s6:    ; 6. god
        cmp     r12d, 5
        jge     .s7
        test    dword [rbx+player.cheats], CF_GODMODE
        jnz     .god
        cmp     dword [rbx+player.powers+pw_invulnerability*4], 0
        je      .s7
.god:   mov     r12d, 4
        mov     dword [u1_st_faceindex], u1_ST_GODFACE
        mov     dword [u1_st_facecount], 1
.s7:    ; 7. straight
        cmp     dword [u1_st_facecount], 0
        jne     .s8
        mov     eax, [u1_st_randomnumber]
        xor     edx, edx
        mov     ecx, 3
        div     ecx
        add     edx, r13d
        mov     [u1_st_faceindex], edx
        mov     dword [u1_st_facecount], 17
        xor     r12d, r12d
.s8:    dec     dword [u1_st_facecount]
        mov     [u1_st_priority], r12d
        ; ---- frags ----
        xor     eax, eax
        xor     ecx, ecx
.fl:    mov     edx, [rbx+player.frags+rcx*4]
        cmp     ecx, [consoleplayer]
        je      .fs
        add     eax, edx
        jmp     .fn
.fs:    sub     eax, edx
.fn:    inc     ecx
        cmp     ecx, MAXPLAYERS
        jb      .fl
        mov     [u1_st_fragscount], eax
        mov     eax, [rbx+player.health]
        mov     [u1_st_oldhealth], eax
.out:   pop     r13
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; u1_doPalette: choose the palette of the picture (§1.5)
; ---------------------------------------------------------------------
u1_doPalette:
        mov     ecx, [u1_plyr]
        mov     eax, [rcx+player.damagecount]
        mov     edx, [rcx+player.powers+pw_strength*4]
        test    edx, edx
        jz      .nb
        sar     edx, 6
        neg     edx
        add     edx, 12
        cmp     edx, eax
        jle     .nb
        mov     eax, edx
.nb:    test    eax, eax
        jz      .bon
        add     eax, 7
        sar     eax, 3
        cmp     eax, 8
        jl      .r1
        mov     eax, 7
.r1:    inc     eax
        jmp     .set
.bon:   mov     eax, [rcx+player.bonuscount]
        test    eax, eax
        jz      .rad
        add     eax, 7
        sar     eax, 3
        cmp     eax, 4
        jl      .b1
        mov     eax, 3
.b1:    add     eax, 9
        jmp     .set
.rad:   mov     edx, [rcx+player.powers+pw_ironfeet*4]
        mov     eax, 13
        cmp     edx, 4*32
        jg      .set
        test    edx, 8
        jnz     .set
        xor     eax, eax
.set:   cmp     eax, [u1_st_palette]
        je      .ret
        mov     [u1_st_palette], eax
        imul    eax, eax, 768
        push    rax
        mov     edi, [u1_lu_palette]
        call    W_CacheLumpNum
        pop     rcx
        add     rax, rcx
        mov     rdi, rax
        call    I_SetPalette
.ret:   ret

; ---------------------------------------------------------------------
; u1_copyBG(edi = x, esi = y on screen, edx = w, ecx = h): restore from bar
; ---------------------------------------------------------------------
u1_copyBG:
        push    rbx
        mov     ebx, esi
        mov     r8d, ecx
        mov     ecx, edx
        mov     r9d, edi
        lea     esi, [rbx-u1_ST_Y]
        mov     edx, u1_BG
        push    qword u1_FG             ; destscrn
        push    rbx                     ; desty
        call    V_CopyRect
        add     rsp, 16
        pop     rbx
        ret

; ---------------------------------------------------------------------
; u1_drawNum(edi = x, esi = y, edx = digits, ecx = num, r8 = digit patches)
; ---------------------------------------------------------------------
u1_drawNum:
        push    rbx
        push    rbp
        push    r12
        push    r13
        push    r14
        push    r15
        sub     rsp, 8
        mov     r12d, edi
        mov     r13d, esi
        mov     r14d, edx
        mov     ebx, ecx
        mov     r15, r8
        mov     eax, [r15]
        movzx   ebp, word [rax+patch_t.width]
        movzx   ecx, word [rax+patch_t.height]
        mov     byte [rsp], 0                   ; neg
        test    ebx, ebx
        jns     .pos
        mov     byte [rsp], 1
        cmp     r14d, 2
        jne     .n3
        cmp     ebx, -9
        jge     .ng
        mov     ebx, -9
        jmp     .ng
.n3:    cmp     r14d, 3
        jne     .ng
        cmp     ebx, -99
        jge     .ng
        mov     ebx, -99
.ng:    neg     ebx
.pos:   ; clear the field
        mov     eax, ebp
        imul    eax, r14d
        mov     edx, eax                        ; w*digits
        mov     edi, r12d
        sub     edi, eax                        ; x - digits*w
        mov     esi, r13d
        call    u1_copyBG                       ; ecx = h
        cmp     ebx, 1994
        je      .done
        test    ebx, ebx
        jnz     .loop
        mov     edi, r12d
        sub     edi, ebp
        mov     esi, r13d
        mov     edx, u1_FG
        mov     ecx, [r15]
        call    V_DrawPatch
        jmp     .minus
.loop:  test    ebx, ebx
        jz      .minus
        test    r14d, r14d
        jz      .minus
        dec     r14d
        sub     r12d, ebp
        mov     eax, ebx
        xor     edx, edx
        mov     ecx, 10
        div     ecx
        mov     ebx, eax
        mov     ecx, [r15+rdx*4]
        mov     edi, r12d
        mov     esi, r13d
        mov     edx, u1_FG
        call    V_DrawPatch
        jmp     .loop
.minus: cmp     byte [rsp], 0
        je      .done
        mov     ecx, [u1_sttminus]
        test    ecx, ecx
        jz      .done
        lea     edi, [r12-8]
        mov     esi, r13d
        mov     edx, u1_FG
        call    V_DrawPatch
.done:  add     rsp, 8
        pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbp
        pop     rbx
        ret

; ---------------------------------------------------------------------
; u1_multIcon(edi = x, esi = y, rdx = &oldinum, ecx = inum, r8 = patches,
;             r9d = refresh)
; ---------------------------------------------------------------------
u1_multIcon:
        cmp     ecx, -1
        je      .ret
        cmp     ecx, [rdx]
        jne     .go
        test    r9d, r9d
        jz      .ret
.go:    push    rbx
        push    rbp
        push    r12
        push    r13
        push    r14
        mov     r12d, edi
        mov     r13d, esi
        mov     rbx, rdx
        mov     ebp, ecx
        mov     r14, r8
        mov     eax, [rbx]
        cmp     eax, -1
        je      .draw
        mov     eax, [r14+rax*4]
        movsx   edx, word [rax+patch_t.leftoffset]
        mov     edi, r12d
        sub     edi, edx
        movsx   edx, word [rax+patch_t.topoffset]
        mov     esi, r13d
        sub     esi, edx
        movzx   edx, word [rax+patch_t.width]
        movzx   ecx, word [rax+patch_t.height]
        call    u1_copyBG
.draw:  mov     edi, r12d
        mov     esi, r13d
        mov     edx, u1_FG
        mov     ecx, [r14+rbp*4]
        call    V_DrawPatch
        mov     [rbx], ebp
        pop     r14
        pop     r13
        pop     r12
        pop     rbp
        pop     rbx
.ret:   ret

; ---------------------------------------------------------------------
; u1_drawWidgets(edi = refresh)
; ---------------------------------------------------------------------
u1_drawWidgets:
        cmp     dword [u1_st_statusbaron], 0
        je      .ret0
        push    rbx
        push    r12
        push    r13
        mov     r12d, edi
        mov     ebx, [u1_plyr]
        ; ready weapon ammo
        mov     eax, [rbx+player.readyweapon]
        imul    eax, eax, weaponinfo_t_size
        mov     eax, [weaponinfo+rax+weaponinfo_t.ammo]
        mov     ecx, 1994
        cmp     eax, am_noammo
        je      .r1
        mov     ecx, [rbx+player.ammo+rax*4]
.r1:    mov     edi, 44
        mov     esi, 171
        mov     edx, 3
        lea     r8, [u1_tallnum]
        call    u1_drawNum
        ; ammo and maximums
        xor     r13d, r13d
.am:    mov     edi, 288
        mov     esi, [u1_ammo_y+r13*4]
        mov     edx, 3
        mov     ecx, [rbx+player.ammo+r13*4]
        lea     r8, [u1_shortnum]
        call    u1_drawNum
        mov     edi, 314
        mov     esi, [u1_ammo_y+r13*4]
        mov     edx, 3
        mov     ecx, [rbx+player.maxammo+r13*4]
        lea     r8, [u1_shortnum]
        call    u1_drawNum
        inc     r13d
        cmp     r13d, 4
        jb      .am
        ; health
        test    r12d, r12d
        jz      .h1
        mov     edi, 90
        mov     esi, 171
        mov     edx, u1_FG
        mov     ecx, [u1_tallpercent]
        call    V_DrawPatch
.h1:    mov     edi, 90
        mov     esi, 171
        mov     edx, 3
        mov     ecx, [rbx+player.health]
        lea     r8, [u1_tallnum]
        call    u1_drawNum
        ; armor
        test    r12d, r12d
        jz      .a1
        mov     edi, 221
        mov     esi, 171
        mov     edx, u1_FG
        mov     ecx, [u1_tallpercent]
        call    V_DrawPatch
.a1:    mov     edi, 221
        mov     esi, 171
        mov     edx, 3
        mov     ecx, [rbx+player.armorpoints]
        lea     r8, [u1_tallnum]
        call    u1_drawNum
        ; arms panel and weapon numbers (not in deathmatch)
        cmp     dword [deathmatch], 0
        jne     .face
        test    r12d, r12d
        jz      .arms
        mov     edi, 104
        mov     esi, 168
        mov     edx, u1_FG
        mov     ecx, [u1_armsbg]
        call    V_DrawPatch
.arms:  xor     r13d, r13d
.al:    mov     eax, r13d
        xor     edx, edx
        mov     ecx, 3
        div     ecx                             ; eax = row, edx = column
        imul    edi, edx, 12
        add     edi, 111
        imul    esi, eax, 10
        add     esi, 172
        lea     rdx, [u1_arms_old+r13*4]
        mov     ecx, [rbx+player.weaponowned+r13*4+4]
        lea     r8, [u1_arms+r13*8]
        mov     r9d, r12d
        call    u1_multIcon
        inc     r13d
        cmp     r13d, 6
        jb      .al
.face:  mov     edi, 143
        mov     esi, 168
        lea     rdx, [u1_face_old]
        mov     ecx, [u1_st_faceindex]
        lea     r8, [u1_faces]
        mov     r9d, r12d
        call    u1_multIcon
        ; keys
        xor     r13d, r13d
.kl:    mov     edi, 239
        mov     esi, [u1_keys_y+r13*4]
        lea     rdx, [u1_keys_old+r13*4]
        mov     ecx, [u1_keyboxes+r13*4]
        lea     r8, [u1_keys]
        mov     r9d, r12d
        call    u1_multIcon
        inc     r13d
        cmp     r13d, 3
        jb      .kl
        ; frags
        cmp     dword [deathmatch], 0
        je      .out
        mov     edi, 138
        mov     esi, 171
        mov     edx, 2
        mov     ecx, [u1_st_fragscount]
        lea     r8, [u1_tallnum]
        call    u1_drawNum
.out:   pop     r13
        pop     r12
        pop     rbx
.ret0:  ret

; ---------------------------------------------------------------------
; ST_Drawer(edi = fullscreen, esi = refresh)
; ---------------------------------------------------------------------
ST_Drawer:
        cmp     dword [u1_plyr], 0
        je      .ret
        push    rbx
        xor     eax, eax
        test    edi, edi
        jz      .on
        cmp     dword [automapactive], 0
        je      .off
.on:    mov     eax, 1
.off:   mov     [u1_st_statusbaron], eax
        test    esi, esi
        jz      .r
        mov     dword [u1_st_firsttime], 1
.r:     call    u1_doPalette
        cmp     dword [u1_st_firsttime], 0
        je      .diff
        mov     dword [u1_st_firsttime], 0
        cmp     dword [u1_st_statusbaron], 0
        je      .wid
        ; empty bar into screens[4], then to the screen
        mov     ecx, [u1_sbar]
        test    ecx, ecx
        jz      .two
        xor     edi, edi
        xor     esi, esi
        mov     edx, u1_BG
        call    V_DrawPatch
        jmp     .fb
.two:   xor     edi, edi
        xor     esi, esi
        mov     edx, u1_BG
        mov     ecx, [u1_sbarl]
        call    V_DrawPatch
        mov     edi, 104
        xor     esi, esi
        mov     edx, u1_BG
        mov     ecx, [u1_sbarr]
        call    V_DrawPatch
.fb:    cmp     dword [netgame], 0
        je      .cp
        mov     edi, 143
        xor     esi, esi
        mov     edx, u1_BG
        mov     ecx, [u1_faceback]
        call    V_DrawPatch
.cp:    xor     edi, edi
        mov     esi, u1_ST_Y
        mov     edx, SCREENWIDTH
        mov     ecx, 32
        call    u1_copyBG
.wid:   mov     edi, 1
        call    u1_drawWidgets
        pop     rbx
        ret
.diff:  xor     edi, edi
        call    u1_drawWidgets
        pop     rbx
.ret:   ret
