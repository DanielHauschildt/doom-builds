; =====================================================================
; game_deh.asm -- g_ module, part 4: DEHACKED patcher (chapter 15) and
; cheats (m_cheat.c + cheat part of st_stuff.c, chapter 01 §9).
; =====================================================================

; cheat record (48 bytes)
%define g_ch_seq     0      ; 16 bytes, zero padded
%define g_ch_orig    16     ; original length
%define g_ch_nparm   20
%define g_ch_read    24
%define g_ch_pread   28
%define g_ch_p0      32
%define g_ch_p1      36
%define g_CHSIZE     48

%macro g_CHEAT 4 ; label, sequence, length, parameters
align 4
%1:     db %2
        times 16-%3 db 0
        dd %3, %4, 0, 0, 0, 0, 0, 0
%endmacro

section .data
g_CHEAT g_cht_mus,       'idmus', 5, 2
g_CHEAT g_cht_choppers,  'idchoppers', 10, 0
g_CHEAT g_cht_god,       'iddqd', 5, 0
g_CHEAT g_cht_ammo,      'idkfa', 5, 0
g_CHEAT g_cht_ammonokey, 'idfa', 4, 0
g_CHEAT g_cht_noclip,    'idspispopd', 10, 0
g_CHEAT g_cht_cnoclip,   'idclip', 6, 0
g_CHEAT g_cht_pw0,       'idbeholdv', 9, 0
g_CHEAT g_cht_pw1,       'idbeholds', 9, 0
g_CHEAT g_cht_pw2,       'idbeholdi', 9, 0
g_CHEAT g_cht_pw3,       'idbeholdr', 9, 0
g_CHEAT g_cht_pw4,       'idbeholda', 9, 0
g_CHEAT g_cht_pw5,       'idbeholdl', 9, 0
g_CHEAT g_cht_behold,    'idbehold', 8, 0
g_CHEAT g_cht_clev,      'idclev', 6, 2
g_CHEAT g_cht_mypos,     'idmypos', 7, 0

align 4
g_cht_powers:   dd g_cht_pw0, g_cht_pw1, g_cht_pw2, g_cht_pw3, g_cht_pw4, g_cht_pw5

; patch names of cheats (chapter 15 §5); 0 = the automap cheat (u2)
g_cn_mus:   db 'Change music',0
g_cn_chain: db 'Chainsaw',0
g_cn_god:   db 'God mode',0
g_cn_ak:    db 'Ammo & Keys',0
g_cn_ammo:  db 'Ammo',0
g_cn_nc1:   db 'No Clipping 1',0
g_cn_nc2:   db 'No Clipping 2',0
g_cn_inv:   db 'Invincibility',0
g_cn_ber:   db 'Berserk',0
g_cn_invis: db 'Invisibility',0
g_cn_rad:   db 'Radiation Suit',0
g_cn_map:   db 'Auto-map',0
g_cn_lite:  db 'Lite-Amp Goggles',0
g_cn_beh:   db 'BEHOLD menu',0
g_cn_warp:  db 'Level Warp',0
g_cn_pos:   db 'Player Position',0
g_cn_dt:    db 'Map cheat',0
align 4
g_cheatnames:
        dd g_cn_mus, g_cht_mus, g_cn_chain, g_cht_choppers, g_cn_god, g_cht_god
        dd g_cn_ak, g_cht_ammo, g_cn_ammo, g_cht_ammonokey, g_cn_nc1, g_cht_noclip
        dd g_cn_nc2, g_cht_cnoclip, g_cn_inv, g_cht_pw0, g_cn_ber, g_cht_pw1
        dd g_cn_invis, g_cht_pw2, g_cn_rad, g_cht_pw3, g_cn_map, g_cht_pw4
        dd g_cn_lite, g_cht_pw5, g_cn_beh, g_cht_behold, g_cn_warp, g_cht_clev
        dd g_cn_pos, g_cht_mypos, g_cn_dt, 0, 0, 0

; finale background names (chapter 15 §4)
g_bn_e1:    db 'BGFLATE1',0
g_bn_e2:    db 'BGFLATE2',0
g_bn_e3:    db 'BGFLATE3',0
g_bn_e4:    db 'BGFLATE4',0
g_bn_06:    db 'BGFLAT06',0
g_bn_11:    db 'BGFLAT11',0
g_bn_20:    db 'BGFLAT20',0
g_bn_30:    db 'BGFLAT30',0
g_bn_15:    db 'BGFLAT15',0
g_bn_31:    db 'BGFLAT31',0
g_bn_cast:  db 'BGCASTCALL',0
align 4
g_bgnames:
        dd g_bn_e1, u2_bgflat_e1, g_bn_e2, u2_bgflat_e2, g_bn_e3, u2_bgflat_e3, g_bn_e4, u2_bgflat_e4
        dd g_bn_06, u2_bgflat_06, g_bn_11, u2_bgflat_11, g_bn_20, u2_bgflat_20, g_bn_30, u2_bgflat_30
        dd g_bn_15, u2_bgflat_15, g_bn_31, u2_bgflat_31, g_bn_cast, u2_bgcastcall, 0, 0

; block headings
g_hw_frame:   db 'Frame',0
g_hw_strings: db '[STRINGS]',0
g_hw_cheat:   db 'Cheat',0
g_hw_thing:   db 'Thing',0
g_hw_weapon:  db 'Weapon',0
g_hw_ammo:    db 'Ammo',0
g_hw_misc:    db 'Misc',0
g_hw_sound:   db 'Sound',0
g_hw_text:    db 'Text',0
g_hw_pointer: db 'Pointer',0
g_hw_ext:     db '*allow-extended-strings*',0
; frame fields
g_fw_sprnum:  db 'Sprite number',0
g_fw_sprsub:  db 'Sprite subnumber',0
g_fw_dur:     db 'Duration',0
g_fw_next:    db 'Next frame',0
g_fw_unk1:    db 'Unknown 1',0
g_fw_unk2:    db 'Unknown 2',0
g_fw_codep:   db 'Codep frame',0
align 4
g_framefields:
        dd g_fw_sprnum, state_t.sprite, g_fw_sprsub, state_t.frame, g_fw_dur, state_t.tics
        dd g_fw_next, state_t.nextstate, g_fw_unk1, state_t.misc1, g_fw_unk2, state_t.misc2, 0, 0
g_fistfields:
        dd g_fw_dur, weaponinfo_t.ammo, g_fw_codep, weaponinfo_t.upstate, g_fw_next, weaponinfo_t.downstate
        dd g_fw_unk1, weaponinfo_t.readystate, g_fw_unk2, weaponinfo_t.atkstate, 0, 0
g_sig1:     db 'Patch File for DeHackEd v3.0',0
g_sig2:     db 'Patch File for DeHackEd v2.3',0
g_s_badsig: db 'DEHACKED: wrong first line, patch ignored',10,0
g_s_deherr: db 'DEHACKED: error in state 966, rest of patch ignored',10,0
g_s_badmus: db 'Bad music number',0

align 4
g_dp:       dq 0
g_dend:     dq 0
g_nocheats: dd 0

section .bss
g_dline:    resb 4096
g_posbuf:   resb 80

section .text

; ---------------------------------------------------------------------
; small string helpers
; ---------------------------------------------------------------------
; g_isspace(al) -> ZF set if white space
g_isspace:
        cmp     al, ' '
        je      .r
        cmp     al, 9
        jb      .no
        cmp     al, 13
        ja      .no
        cmp     al, al
.r:     ret
.no:    test    rsp, rsp            ; ZF clear
        ret

; g_wordeq(rdi=start, ecx=length, rsi=word) -> eax 1 if equal ignoring case
g_wordeq:
        xor     edx, edx
.l:     cmp     edx, ecx
        je      .end
        movzx   eax, byte [rsi+rdx]
        test    eax, eax
        jz      .no
        movzx   r8d, byte [rdi+rdx]
        or      eax, 0x20
        or      r8d, 0x20
        cmp     eax, r8d
        jne     .no
        inc     edx
        jmp     .l
.end:   cmp     byte [rsi+rdx], 0
        jne     .no
        mov     eax, 1
        ret
.no:    xor     eax, eax
        ret

; g_dupstr(rsi=string) -> rax = permanent copy
g_dupstr:
        push    rbx
        mov     rbx, rsi
        mov     rdi, rsi
        call    g_strlen
        lea     edi, [rax+1]
        call    Z_Malloc
        xor     ecx, ecx
.l:     mov     dl, [rbx+rcx]
        mov     [rax+rcx], dl
        inc     ecx
        test    dl, dl
        jnz     .l
        pop     rbx
        ret

; ---------------------------------------------------------------------
; g_DehGetLine(edx=process backslashes) -> eax 1 if a line was read
; ---------------------------------------------------------------------
g_DehGetLine:
        mov     rsi, [g_dp]
        mov     r8, [g_dend]
        cmp     rsi, r8
        jae     .eof
        mov     rdi, g_dline
        lea     r9, [g_dline+4095]
.l:     cmp     rsi, r8
        jae     .eol
        mov     al, [rsi]
        inc     rsi
        test    al, al
        jz      .l
        cmp     al, 10
        je      .eol
        test    edx, edx
        jz      .st
        cmp     al, '\'
        jne     .st
        cmp     rsi, r8
        jae     .l
        mov     al, [rsi]
        cmp     al, 'n'
        jne     .e1
        inc     rsi
        mov     al, 10
        jmp     .st
.e1:    cmp     al, 10
        je      .j1
        cmp     al, 13
        jne     .e2
        lea     rcx, [rsi+1]
        cmp     rcx, r8
        jae     .e2
        cmp     byte [rcx], 10
        jne     .e2
        inc     rsi
.j1:    inc     rsi
.jw:    cmp     rsi, r8
        jae     .l
        mov     al, [rsi]
        cmp     al, ' '
        je      .jn
        cmp     al, 9
        jne     .l
.jn:    inc     rsi
        jmp     .jw
.e2:    inc     rsi
.st:    cmp     rdi, r9
        jae     .l
        mov     [rdi], al
        inc     rdi
        jmp     .l
.eol:   cmp     rdi, g_dline
        je      .z
        cmp     byte [rdi-1], 13
        jne     .z
        dec     rdi
.z:     mov     byte [rdi], 0
        mov     [g_dp], rsi
        mov     eax, 1
        ret
.eof:   xor     eax, eax
        ret

; g_trim: rdi=start, rsi=end (exclusive) -> rax=start, rdx=end after trimming; writes 0 at end
g_trim:
.a:     cmp     rdi, rsi
        jae     .b
        mov     al, [rdi]
        call    g_isspace
        jne     .b
        inc     rdi
        jmp     .a
.b:     cmp     rsi, rdi
        jbe     .c
        mov     al, [rsi-1]
        call    g_isspace
        jne     .c
        dec     rsi
        jmp     .b
.c:     mov     byte [rsi], 0
        mov     rax, rdi
        mov     rdx, rsi
        ret

; ---------------------------------------------------------------------
; g_DehApply(edi=lump)
; ---------------------------------------------------------------------
g_DehApply:
        push    rbx
        push    rbp
        push    r12
        push    r13
        push    r14
        push    r15
        mov     ebx, edi
        mov     rdi, g_s_nocheats
        call    M_CheckParm
        mov     [g_nocheats], eax
        mov     edi, ebx
        call    W_LumpLength
        mov     r12d, eax
        mov     edi, ebx
        call    W_CacheLumpNum
        mov     [g_dp], rax
        add     rax, r12
        mov     [g_dend], rax
        xor     edx, edx
        call    g_DehGetLine
        test    eax, eax
        jz      .ret
        mov     rdi, g_dline
        mov     rsi, g_sig1
        call    g_strcmp
        test    eax, eax
        jz      .sigok
        mov     rdi, g_dline
        mov     rsi, g_sig2
        call    g_strcmp
        test    eax, eax
        jz      .sigok
        mov     rdi, g_s_badsig
        call    I_Print
        jmp     .ret
.sigok: xor     r12d, r12d          ; block: 0 none 1 frame 2 strings 3 cheat 4 skip
        mov     r13d, -1            ; frame number
        xor     r14d, r14d          ; extended strings allowed
.line:  xor     edx, edx
        cmp     r12d, 2
        sete    dl
        call    g_DehGetLine
        test    eax, eax
        jz      .ret
        mov     rbx, g_dline
.ws:    mov     al, [rbx]
        test    al, al
        jz      .empty
        call    g_isspace
        jne     .nws
        inc     rbx
        jmp     .ws
.empty: xor     r12d, r12d
        jmp     .line
.nws:   cmp     al, '#'
        jne     .notc
        ; comment: look for *allow-extended-strings*
        mov     rdi, rbx
.cs:    cmp     byte [rdi], 0
        je      .line
        push    rdi
        mov     rsi, g_hw_ext
        mov     ecx, 24
        call    g_wordeq_prefix
        pop     rdi
        test    eax, eax
        jnz     .ext
        inc     rdi
        jmp     .cs
.ext:   mov     r14d, 1
        jmp     .line
.notc:  test    r12d, r12d
        jz      .heading
        cmp     r12d, 4
        je      .line
        ; a line in a block: split at the first '='
        mov     rdi, rbx
.eq:    mov     al, [rdi]
        test    al, al
        jz      .line
        cmp     al, '='
        je      .split
        inc     rdi
        jmp     .eq
.split: mov     r15, rdi            ; '=' position
        lea     rdi, [r15+1]
        mov     rsi, rdi
.ve:    cmp     byte [rsi], 0
        je      .ve2
        inc     rsi
        jmp     .ve
.ve2:   call    g_trim
        mov     rbp, rax            ; value
        mov     rdi, rbx
        mov     rsi, r15
        call    g_trim
        mov     rbx, rax            ; name
        cmp     r12d, 1
        je      .frame
        cmp     r12d, 2
        je      .strings
        ; cheat
        cmp     dword [g_nocheats], 0
        jne     .line
        mov     rdi, rbx
        mov     rsi, rbp
        call    g_DehCheat
        jmp     .line
.strings:
        mov     rdi, rbx
        mov     rsi, rbp
        call    g_DehString
        jmp     .line
.frame: test    r13d, r13d
        js      .line
        mov     rdi, rbp
        call    g_atoi
        mov     r15d, eax           ; value
        mov     rdi, rbx
        call    g_strlen
        mov     ecx, eax
        cmp     r13d, 966
        je      .fist
        mov     r8d, g_framefields
.ff:    mov     esi, [r8]
        test    esi, esi
        jz      .line
        mov     rdi, rbx
        push    rcx
        push    r8
        call    g_wordeq
        pop     r8
        pop     rcx
        test    eax, eax
        jnz     .ffset
        add     r8, 8
        jmp     .ff
.ffset: mov     eax, [r8+4]
        imul    edx, r13d, state_t_size
        add     edx, eax
        mov     [states+rdx], r15d
        jmp     .line
.fist:  mov     r8d, g_fistfields
.fi:    mov     esi, [r8]
        test    esi, esi
        jz      .fisterr
        mov     rdi, rbx
        push    rcx
        push    r8
        call    g_wordeq
        pop     r8
        pop     rcx
        test    eax, eax
        jnz     .fiset
        add     r8, 8
        jmp     .fi
.fiset: mov     eax, [r8+4]
        mov     [weaponinfo+rax], r15d
        jmp     .line
.fisterr:
        mov     rdi, g_s_deherr
        call    I_Print
        jmp     .ret
.heading:
        ; first word: rbx .. r15
        mov     r15, rbx
.hw:    mov     al, [r15]
        test    al, al
        jz      .hwe
        call    g_isspace
        je      .hwe
        inc     r15
        jmp     .hw
.hwe:   mov     ebp, r15d
        sub     ebp, ebx            ; word length
        mov     rdi, rbx
        mov     ecx, ebp
        mov     rsi, g_hw_frame
        call    g_wordeq
        test    eax, eax
        jnz     .hframe
        mov     rdi, rbx
        mov     ecx, ebp
        mov     rsi, g_hw_strings
        call    g_wordeq
        test    eax, eax
        jz      .hnc
        test    r14d, r14d
        jz      .line
        mov     r12d, 2
        jmp     .line
.hnc:   mov     rdi, rbx
        mov     ecx, ebp
        mov     rsi, g_hw_cheat
        call    g_wordeq
        test    eax, eax
        jz      .hskip
        mov     r12d, 3
        jmp     .line
.hskip: mov     r8d, g_skipwords
.hs:    mov     esi, [r8]
        test    esi, esi
        jz      .line
        mov     rdi, rbx
        mov     ecx, ebp
        push    r8
        call    g_wordeq
        pop     r8
        test    eax, eax
        jnz     .hs4
        add     r8, 4
        jmp     .hs
.hs4:   mov     r12d, 4
        jmp     .line
.hframe:
        mov     r12d, 1
        mov     r13d, -1
        ; exactly "Frame"?
        cmp     ebp, 5
        jne     .line
        mov     eax, [rbx]
        cmp     eax, 'Fram'
        jne     .line
        cmp     byte [rbx+4], 'e'
        jne     .line
        ; number
        mov     rdi, r15
.fn:    mov     al, [rdi]
        test    al, al
        jz      .line
        call    g_isspace
        jne     .fn2
        inc     rdi
        jmp     .fn
.fn2:   movzx   eax, byte [rdi]
        mov     ecx, eax
        cmp     ecx, '-'
        je      .fn3
        cmp     ecx, '+'
        jne     .fn4
.fn3:   movzx   ecx, byte [rdi+1]
.fn4:   sub     ecx, '0'
        cmp     ecx, 9
        ja      .line
        call    g_atoi
        cmp     eax, 0
        jl      .line
        cmp     eax, NUMSTATES-1
        jg      .line
        mov     r13d, eax
        jmp     .line
.ret:   pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbp
        pop     rbx
        ret

section .data
align 4
g_skipwords:    dd g_hw_thing, g_hw_weapon, g_hw_ammo, g_hw_misc, g_hw_sound, g_hw_text, g_hw_pointer, 0
section .text

; g_wordeq_prefix(rdi=text, rsi=word, ecx=length) -> eax 1 if text starts with word (exact case)
g_wordeq_prefix:
        xor     edx, edx
.l:     cmp     edx, ecx
        je      .y
        mov     al, [rdi+rdx]
        cmp     al, [rsi+rdx]
        jne     .n
        inc     edx
        jmp     .l
.y:     mov     eax, 1
        ret
.n:     xor     eax, eax
        ret

; g_DehCheat(rdi=name, rsi=value)
g_DehCheat:
        push    rbx
        push    r12
        push    r13
        mov     r12, rdi
        mov     r13, rsi
        mov     rdi, r12
        call    g_strlen
        mov     ecx, eax
        mov     ebx, g_cheatnames
.l:     mov     esi, [rbx]
        test    esi, esi
        jz      .ret
        mov     rdi, r12
        push    rcx
        call    g_wordeq
        pop     rcx
        test    eax, eax
        jnz     .found
        add     rbx, 8
        jmp     .l
.found: mov     eax, [rbx+4]
        test    eax, eax
        jz      .amap
        ; new sequence, cut to the original length, ends before 0xff
        mov     r8d, [rax+g_ch_orig]
        xor     ecx, ecx
.c:     cmp     ecx, r8d
        jge     .cz
        mov     dl, [r13+rcx]
        test    dl, dl
        jz      .cz
        cmp     dl, 0xff
        je      .cz
        mov     [rax+rcx], dl
        inc     ecx
        jmp     .c
.cz:    cmp     ecx, 16
        jge     .cr
        mov     byte [rax+rcx], 0
        inc     ecx
        jmp     .cz
.cr:    mov     dword [rax+g_ch_read], 0
        mov     dword [rax+g_ch_pread], 0
        jmp     .ret
.amap:  ; the automap's sequence (u2): at most 4 characters, then 0xff
        xor     ecx, ecx
.a:     cmp     ecx, 4
        jge     .az
        mov     dl, [r13+rcx]
        test    dl, dl
        jz      .az
        cmp     dl, 0xff
        je      .az
        mov     [u2_am_cheatseq+rcx], dl
        inc     ecx
        jmp     .a
.az:    mov     byte [u2_am_cheatseq+rcx], 0xff
        mov     dword [u2_am_cheatpos], 0
.ret:   pop     r13
        pop     r12
        pop     rbx
        ret

; g_validprompt(rdi=text) -> eax 1 if at most one %s and no other marker
g_validprompt:
        xor     ecx, ecx
.l:     mov     al, [rdi]
        test    al, al
        jz      .end
        inc     rdi
        cmp     al, '%'
        jne     .l
        mov     al, [rdi]
        inc     rdi
        cmp     al, '%'
        je      .l
        cmp     al, 's'
        jne     .no
        inc     ecx
        jmp     .l
.end:   cmp     ecx, 1
        ja      .no
        mov     eax, 1
        ret
.no:    xor     eax, eax
        ret

; g_DehString(rdi=name, rsi=value)
g_DehString:
        push    rbx
        push    r12
        push    r13
        push    r14
        push    r15
        mov     r12, rdi
        mov     r13, rsi
        ; finale backgrounds
        mov     ebx, g_bgnames
.bg:    mov     esi, [rbx]
        test    esi, esi
        jz      .texts
        mov     rdi, r12
        call    g_strcmp
        test    eax, eax
        jz      .bgset
        add     rbx, 8
        jmp     .bg
.bgset: mov     rsi, r13
        call    g_dupstr
        mov     ecx, [rbx+4]
        mov     [rcx], eax
        jmp     .ret
.texts: xor     r15d, r15d          ; copy of the value
        mov     ebx, texts_table
        mov     r14d, NUMTEXTS
.tl:    mov     esi, [rbx+4]
        test    esi, esi
        jz      .tn
        mov     rdi, r12
        call    g_strcmp
        test    eax, eax
        jnz     .tn
        mov     eax, [rbx]
        cmp     eax, txt_startup_cd_rom
        je      .tn
        cmp     eax, txt_ask_quicksave
        je      .qs
        cmp     eax, txt_ask_quickload
        jne     .okv
.qs:    mov     rdi, r13
        call    g_validprompt
        test    eax, eax
        jz      .tn
.okv:   test    r15, r15
        jnz     .have
        mov     rsi, r13
        call    g_dupstr
        mov     r15, rax
.have:  ; every text with the same original wording
        mov     r8d, [rbx+8]
        mov     r9d, texts_table
        mov     r10d, NUMTEXTS
.al:    mov     eax, [r9]
        cmp     eax, txt_startup_cd_rom
        je      .an
        push    r8
        push    r9
        push    r10
        mov     edi, [r9+8]
        mov     rsi, r8
        call    g_strcmp
        pop     r10
        pop     r9
        pop     r8
        test    eax, eax
        jnz     .an
        mov     eax, [r9]
        mov     [rax], r15d
.an:    add     r9, 12
        dec     r10d
        jnz     .al
.tn:    add     rbx, 12
        dec     r14d
        jnz     .tl
.ret:   pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; cheats
; ---------------------------------------------------------------------
; g_cht_Check(rdi=cheat, esi=key) -> eax 1 when the cheat completes
g_cht_Check:
        and     esi, 0xff
        ; sequence length
        xor     ecx, ecx
.len:   cmp     ecx, 16
        jge     .lend
        cmp     byte [rdi+rcx], 0
        je      .lend
        inc     ecx
        jmp     .len
.lend:  cmp     dword [rdi+g_ch_nparm], 0
        je      .go
        cmp     ecx, [rdi+g_ch_orig]
        jl      .no
.go:    mov     eax, [rdi+g_ch_read]
        cmp     eax, ecx
        jge     .parm
        movzx   edx, byte [rdi+rax]
        cmp     edx, esi
        jne     .reset
        inc     eax
        mov     [rdi+g_ch_read], eax
        jmp     .pz
.reset: mov     dword [rdi+g_ch_read], 0
.pz:    mov     dword [rdi+g_ch_pread], 0
        jmp     .test
.parm:  mov     eax, [rdi+g_ch_pread]
        cmp     eax, [rdi+g_ch_nparm]
        jge     .test
        mov     [rdi+g_ch_p0+rax*4], esi
        inc     eax
        mov     [rdi+g_ch_pread], eax
.test:  cmp     [rdi+g_ch_read], ecx
        jl      .no
        mov     eax, [rdi+g_ch_pread]
        cmp     eax, [rdi+g_ch_nparm]
        jl      .no
        mov     dword [rdi+g_ch_read], 0
        mov     dword [rdi+g_ch_pread], 0
        mov     eax, 1
        ret
.no:    xor     eax, eax
        ret

%macro g_CHECK 1
        mov     rdi, %1
        mov     esi, r12d
        call    g_cht_Check
        test    eax, eax
%endmacro
%macro g_MSG 1
        mov     eax, [%1]
        mov     [rbx+player.message], eax
%endmacro

; ST_CheatResponder(rdi=event) -> eax 0 (cheats never keep a key)
ST_CheatResponder:
        push    rbx
        push    r12
        push    r13
        cmp     dword [rdi+event.type], ev_keydown
        jne     .ret
        mov     r12d, [rdi+event.data1]
        mov     edi, [consoleplayer]
        call    g_playerptr
        mov     rbx, rax
        cmp     dword [netgame], 0
        jne     .ret
        cmp     dword [gameskill], sk_nightmare
        je      .clev
        g_CHECK g_cht_god
        jnz     .god
        g_CHECK g_cht_ammonokey
        jnz     .fa
        g_CHECK g_cht_ammo
        jnz     .kfa
        g_CHECK g_cht_mus
        jnz     .mus
        mov     eax, [gamemission]
        cmp     eax, doom
        je      .nc1
        cmp     eax, pack_chex
        je      .nc1
        g_CHECK g_cht_cnoclip
        jnz     .noclip
        jmp     .beh
.nc1:   g_CHECK g_cht_noclip
        jnz     .noclip
.beh:   xor     r13d, r13d
.bl:    mov     edi, [g_cht_powers+r13*4]
        mov     esi, r12d
        call    g_cht_Check
        test    eax, eax
        jz      .bn
        cmp     dword [rbx+player.powers+r13*4], 0
        jne     .bhave
        mov     rdi, rbx
        mov     esi, r13d
        call    P_GivePower
        jmp     .bmsg
.bhave: xor     eax, eax
        cmp     r13d, pw_strength
        je      .bset
        mov     eax, 1
.bset:  mov     [rbx+player.powers+r13*4], eax
.bmsg:  g_MSG   txt_cheat_power_up_toggled
.bn:    inc     r13d
        cmp     r13d, 6
        jb      .bl
        g_CHECK g_cht_behold
        jz      .ch
        g_MSG   txt_cheat_power_up_list
        jmp     .clev
.ch:    g_CHECK g_cht_choppers
        jz      .mp
        mov     dword [rbx+player.weaponowned+wp_chainsaw*4], 1
        mov     dword [rbx+player.powers+pw_invulnerability*4], 1
        g_MSG   txt_cheat_chainsaw
        jmp     .clev
.mp:    g_CHECK g_cht_mypos
        jz      .clev
        mov     eax, [rbx+player.mo]
        xor     edx, edx
        xor     ecx, ecx
        xor     r8d, r8d
        test    eax, eax
        jz      .mp1
        mov     edx, [rax+mobj.angle]
        mov     ecx, [rax+mobj.x]
        mov     r8d, [rax+mobj.y]
.mp1:   mov     esi, [txt_cheat_position]
        mov     rdi, g_posbuf
        call    g_format
        mov     dword [rbx+player.message], g_posbuf
        jmp     .clev
.god:   xor     dword [rbx+player.cheats], CF_GODMODE
        test    dword [rbx+player.cheats], CF_GODMODE
        jz      .godoff
        mov     eax, [rbx+player.mo]
        test    eax, eax
        jz      .g1
        mov     dword [rax+mobj.health], 100
.g1:    mov     dword [rbx+player.health], 100
        g_MSG   txt_cheat_god_mode_on
        jmp     .beh
.godoff:
        g_MSG   txt_cheat_god_mode_off
        jmp     .beh
.kfa:   xor     ecx, ecx
.kl:    mov     dword [rbx+player.cards+rcx*4], 1
        inc     ecx
        cmp     ecx, NUMCARDS
        jb      .kl
        call    .arsenal
        g_MSG   txt_cheat_weapons_and_keys
        jmp     .beh
.fa:    call    .arsenal
        g_MSG   txt_cheat_weapons
        jmp     .beh
.noclip:
        xor     dword [rbx+player.cheats], CF_NOCLIP
        test    dword [rbx+player.cheats], CF_NOCLIP
        jz      .ncoff
        g_MSG   txt_cheat_no_clipping_on
        jmp     .beh
.ncoff: g_MSG   txt_cheat_no_clipping_off
        jmp     .beh
.mus:   g_MSG   txt_cheat_music
        mov     eax, [g_cht_mus+g_ch_p0]
        mov     ecx, [g_cht_mus+g_ch_p1]
        cmp     dword [gamemode], commercial
        je      .m2
        cmp     dword [gameversion], exe_ultimate
        jl      .m2
        ; Doom 1 from Ultimate Doom on
        sub     eax, '1'
        imul    eax, eax, 9
        sub     ecx, '1'
        add     eax, ecx
        cmp     eax, 31
        jg      .nomus
        lea     edi, [rax+g_mus_e1m1]
        jmp     .play
.m2:    sub     eax, '0'
        imul    eax, eax, 10
        sub     ecx, '0'
        add     eax, ecx
        cmp     eax, 35
        jle     .m3
        cmp     dword [gameversion], exe_doom_1_8
        jge     .nomus
.m3:    lea     edi, [rax+g_mus_runnin-1]
.play:  cmp     edi, 0
        jle     .badmus
        cmp     edi, 67
        jg      .badmus
        mov     esi, 1
        call    S_ChangeMusic
        jmp     .beh
.badmus:
        mov     rdi, g_s_badmus
        call    I_Error
.nomus: g_MSG   txt_cheat_no_such_music
        jmp     .beh
.clev:  cmp     dword [netgame], 0
        jne     .ret
        g_CHECK g_cht_clev
        jz      .ret
        mov     eax, [g_cht_clev+g_ch_p0]
        mov     ecx, [g_cht_clev+g_ch_p1]
        sub     eax, '0'
        sub     ecx, '0'
        cmp     dword [gamemode], commercial
        jne     .cl1
        imul    edx, eax, 10
        add     edx, ecx
        xor     esi, esi
        cmp     edx, 1
        jl      .ret
        cmp     edx, 40
        jg      .ret
        jmp     .cgo
.cl1:   mov     esi, eax
        mov     edx, ecx
        cmp     dword [gameversion], exe_chex
        jne     .cl2
        cmp     esi, 1
        jle     .cx1
        mov     esi, 1
.cx1:   cmp     edx, 5
        jle     .cl2
        mov     edx, 5
.cl2:   cmp     esi, 1
        jl      .ret
        mov     eax, 3
        cmp     dword [gameversion], exe_ultimate
        jl      .cl3
        mov     eax, 4
.cl3:   cmp     esi, eax
        jg      .ret
        cmp     edx, 1
        jl      .ret
        cmp     edx, 9
        jg      .ret
.cgo:   g_MSG   txt_cheat_changing_level
        mov     edi, [gameskill]
        call    G_DeferedInitNew
.ret:   xor     eax, eax
        pop     r13
        pop     r12
        pop     rbx
        ret
.arsenal:
        mov     dword [rbx+player.armorpoints], 200
        mov     dword [rbx+player.armortype], 2
        xor     ecx, ecx
.al:    mov     dword [rbx+player.weaponowned+rcx*4], 1
        inc     ecx
        cmp     ecx, NUMWEAPONS
        jb      .al
        xor     ecx, ecx
.am:    mov     eax, [rbx+player.maxammo+rcx*4]
        mov     [rbx+player.ammo+rcx*4], eax
        inc     ecx
        cmp     ecx, NUMAMMO
        jb      .am
        ret
