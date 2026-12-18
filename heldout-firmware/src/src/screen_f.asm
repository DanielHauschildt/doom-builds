; =====================================================================
; screen_f.asm -- finale (linuxdoom f_finale.c), module u2_
; Spec: chapter 10 §6, chapter 15 §4 (BGFLAT*/BGCASTCALL names).
; =====================================================================

%ifndef U2_HALF_DEFINED
%define U2_HALF_DEFINED
; C division by 2 (toward zero) of a 32-bit register
%macro U2_HALF 1
        bt      %1, 31
        adc     %1, 0
        sar     %1, 1
%endmacro
%endif

%define U2_MUS_BUNNY  30
%define U2_MUS_VICTOR 31
%define U2_MUS_EVIL   63
%define U2_MUS_READ_M 65
%define U2_TEXTSPEED  3
%define U2_TEXTWAIT   250
%define U2_S_PLAY_ATK1 154
%define U2_SPRITEFRAME_SIZE 68      ; rotate dd, lump dd[8], flip dd[8]

section .data
align 4
; ---- patchable background names (chapter 15): dword slots holding the
; ---- address of a zero-terminated lump name
u2_bgflat_e1:   dd u2_s_floor4_8
u2_bgflat_e2:   dd u2_s_sflr6_1
u2_bgflat_e3:   dd u2_s_mflr8_4
u2_bgflat_e4:   dd u2_s_mflr8_3
u2_bgflat_06:   dd u2_s_slime16
u2_bgflat_11:   dd u2_s_rrock14
u2_bgflat_20:   dd u2_s_rrock07
u2_bgflat_30:   dd u2_s_rrock17
u2_bgflat_15:   dd u2_s_rrock13
u2_bgflat_31:   dd u2_s_rrock19
u2_bgcastcall:  dd u2_s_bossback

u2_s_floor4_8: db 'FLOOR4_8', 0
u2_s_sflr6_1:  db 'SFLR6_1', 0
u2_s_mflr8_4:  db 'MFLR8_4', 0
u2_s_mflr8_3:  db 'MFLR8_3', 0
u2_s_slime16:  db 'SLIME16', 0
u2_s_rrock14:  db 'RROCK14', 0
u2_s_rrock07:  db 'RROCK07', 0
u2_s_rrock17:  db 'RROCK17', 0
u2_s_rrock13:  db 'RROCK13', 0
u2_s_rrock19:  db 'RROCK19', 0
u2_s_bossback: db 'BOSSBACK', 0
u2_s_credit:   db 'CREDIT', 0
u2_s_help2:    db 'HELP2', 0
u2_s_victory2: db 'VICTORY2', 0
u2_s_endpic:   db 'ENDPIC', 0
u2_s_pfub1:    db 'PFUB1', 0
u2_s_pfub2:    db 'PFUB2', 0
u2_s_end:      db 'END', 0
u2_s_stcfn:    db 'STCFN', 0
u2_s_empty:    db 0

align 4
; Doom 1: flat slot, text slot per episode 1..4
u2_f_d1tab:
  dd u2_bgflat_e1, txt_finale_e1
  dd u2_bgflat_e2, txt_finale_e2
  dd u2_bgflat_e3, txt_finale_e3
  dd u2_bgflat_e4, txt_finale_e4
; Doom II: maps in table order, flat slots
u2_f_d2maps:  dd 6, 11, 20, 30, 15, 31
u2_f_d2flats: dd u2_bgflat_06, u2_bgflat_11, u2_bgflat_20, u2_bgflat_30, u2_bgflat_15, u2_bgflat_31
u2_f_d2text:  dd txt_finale_map06, txt_finale_map11, txt_finale_map20, txt_finale_map30, txt_finale_map15, txt_finale_map31
u2_f_tnttext: dd txt_finale_tnt_map06, txt_finale_tnt_map11, txt_finale_tnt_map20, txt_finale_tnt_map30, txt_finale_tnt_map15, txt_finale_tnt_map31
u2_f_plutext: dd txt_finale_plutonia_map06, txt_finale_plutonia_map11, txt_finale_plutonia_map20, txt_finale_plutonia_map30, txt_finale_plutonia_map15, txt_finale_plutonia_map31

; cast: name slot, mobj type
u2_f_castorder:
  dd txt_cast_zombieman, 1
  dd txt_cast_shotgun_guy, 2
  dd txt_cast_chaingunner, 10
  dd txt_cast_imp, 11
  dd txt_cast_demon, 12
  dd txt_cast_lost_soul, 18
  dd txt_cast_cacodemon, 14
  dd txt_cast_hell_knight, 17
  dd txt_cast_baron, 15
  dd txt_cast_arachnotron, 20
  dd txt_cast_pain_elemental, 22
  dd txt_cast_revenant, 5
  dd txt_cast_mancubus, 8
  dd txt_cast_arch_vile, 3
  dd txt_cast_spider_mastermind, 19
  dd txt_cast_cyberdemon, 21
  dd txt_cast_player, 0
U2_NUMCAST equ 17

; state -> sound when entered in step 3 of the cast
u2_f_castsounds:
  dd 154, 4,   185, 1,   218, 2,   256, 54,  336, 56,  338, 53,  340, 107
  dd 377, 15,  380, 15,  383, 15,  417, 2,   418, 2,   419, 2,   454, 55
  dd 486, 52,  505, 15,  538, 15,  567, 15,  590, 51,  616, 2,   617, 2
  dd 648, 8,   685, 13,  687, 13,  689, 13,  710, 51
  dd -1, 0

u2_f_text: dd u2_s_empty
u2_f_flat: dd u2_s_floor4_8

section .bss
alignb 4
u2_f_finalestage: resd 1
u2_f_finalecount: resd 1
u2_f_castnum:     resd 1
u2_f_caststate:   resd 1     ; state number
u2_f_casttics:    resd 1
u2_f_castframes:  resd 1
u2_f_castonmelee: resd 1
u2_f_castattacking: resd 1
u2_f_castdeath:   resd 1
u2_f_laststage:   resd 1
u2_f_fontloaded:  resd 1
u2_f_font:        resd 63

section .text

u2_f_loadfont:
        cmp     dword [u2_f_fontloaded], 0
        jne     .r
        push    rbx
        xor     ebx, ebx
.l:     mov     edi, u2_s_stcfn
        lea     esi, [rbx+33]
        mov     edx, 3
        call    u2_cachenum
        mov     [u2_f_font+rbx*4], eax
        inc     ebx
        cmp     ebx, 63
        jl      .l
        mov     dword [u2_f_fontloaded], 1
        pop     rbx
.r:     ret

; u2_f_fontindex(edi=char byte) -> eax index 0..62, or -1 (no glyph)
u2_f_fontindex:
        movzx   eax, dil
        cmp     eax, 'a'
        jb      .u
        cmp     eax, 'z'
        ja      .u
        sub     eax, 32
.u:     sub     eax, 33
        jb      .no
        cmp     eax, 63
        jae     .no
        ret
.no:    mov     eax, -1
        ret

; ---------------------------------------------------------------------
F_StartFinale:
        push    rbx
        mov     dword [gameaction], ga_nothing
        mov     dword [gamestate], GS_FINALE
        mov     dword [viewactive], 0
        mov     dword [automapactive], 0
        call    u2_f_loadfont
        cmp     dword [gamemode], commercial
        je      .d2
        mov     edi, U2_MUS_VICTOR
        mov     esi, 1
        call    S_ChangeMusic
        mov     eax, [gameepisode]
        dec     eax
        cmp     eax, 3
        ja      .set
        mov     ecx, [u2_f_d1tab+rax*8]
        mov     ecx, [rcx]
        mov     [u2_f_flat], ecx
        mov     ecx, [u2_f_d1tab+rax*8+4]
        mov     ecx, [rcx]
        mov     [u2_f_text], ecx
        jmp     .set
.d2:    mov     edi, U2_MUS_READ_M
        mov     esi, 1
        call    S_ChangeMusic
        mov     eax, [gamemap]
        xor     ecx, ecx
.ml:    cmp     eax, [u2_f_d2maps+rcx*4]
        je      .mf
        inc     ecx
        cmp     ecx, 6
        jl      .ml
        jmp     .set
.mf:    mov     edx, [u2_f_d2flats+rcx*4]
        mov     edx, [rdx]
        mov     [u2_f_flat], edx
        mov     edx, [u2_f_d2text+rcx*4]
        cmp     dword [gamemission], pack_tnt
        jne     .np
        mov     edx, [u2_f_tnttext+rcx*4]
.np:    cmp     dword [gamemission], pack_plut
        jne     .nt
        mov     edx, [u2_f_plutext+rcx*4]
.nt:    mov     edx, [rdx]
        mov     [u2_f_text], edx
.set:   mov     dword [u2_f_finalestage], 0
        mov     dword [u2_f_finalecount], 0
        pop     rbx
        ret

; F_Responder(rdi=event) -> eax eaten
F_Responder:
        cmp     dword [u2_f_finalestage], 2
        je      F_CastResponder
        xor     eax, eax
        ret

F_CastResponder:
        xor     eax, eax
        cmp     dword [rdi+event.type], ev_keydown
        jne     .r
        mov     eax, 1
        cmp     dword [u2_f_castdeath], 0
        jne     .r
        push    rbx
        mov     dword [u2_f_castdeath], 1
        call    u2_f_castinfo
        mov     rbx, rax
        mov     eax, [rbx+mobjinfo_t.deathstate]
        call    u2_f_setstate
        mov     eax, [u2_f_caststate]
        shl     eax, 5
        mov     eax, [states+rax+state_t.tics]
        mov     [u2_f_casttics], eax
        mov     dword [u2_f_castframes], 0
        mov     dword [u2_f_castattacking], 0
        mov     esi, [rbx+mobjinfo_t.deathsound]
        test    esi, esi
        jz      .nd
        xor     edi, edi
        call    S_StartSound
.nd:    pop     rbx
        mov     eax, 1
.r:     ret

; -> rax = mobjinfo entry of the current cast member
u2_f_castinfo:
        mov     eax, [u2_f_castnum]
        mov     eax, [u2_f_castorder+rax*8+4]
        imul    eax, eax, mobjinfo_t_size
        add     eax, mobjinfo
        ret

u2_f_setstate:                  ; eax = state number
        mov     [u2_f_caststate], eax
        ret

F_StartCast:
        mov     dword [wipegamestate], -1
        mov     dword [u2_f_castnum], 0
        call    u2_f_castinfo
        mov     ecx, [rax+mobjinfo_t.seestate]
        mov     [u2_f_caststate], ecx
        shl     ecx, 5
        mov     ecx, [states+rcx+state_t.tics]
        mov     [u2_f_casttics], ecx
        mov     dword [u2_f_castdeath], 0
        mov     dword [u2_f_finalestage], 2
        mov     dword [u2_f_castframes], 0
        mov     dword [u2_f_castonmelee], 0
        mov     dword [u2_f_castattacking], 0
        mov     edi, U2_MUS_EVIL
        mov     esi, 1
        jmp     S_ChangeMusic

F_CastTicker:
        push    rbx
        dec     dword [u2_f_casttics]
        jg      .ret
        mov     eax, [u2_f_caststate]
        shl     eax, 5
        cmp     dword [states+rax+state_t.tics], -1
        je      .next
        cmp     dword [states+rax+state_t.nextstate], 0
        jne     .adv
.next:  ; next cast member
        mov     eax, [u2_f_castnum]
        inc     eax
        cmp     eax, U2_NUMCAST
        jl      .n1
        xor     eax, eax
.n1:    mov     [u2_f_castnum], eax
        mov     dword [u2_f_castdeath], 0
        call    u2_f_castinfo
        mov     rbx, rax
        mov     esi, [rbx+mobjinfo_t.seesound]
        test    esi, esi
        jz      .n2
        xor     edi, edi
        call    S_StartSound
.n2:    mov     eax, [rbx+mobjinfo_t.seestate]
        mov     [u2_f_caststate], eax
        mov     dword [u2_f_castframes], 0
        jmp     .atk
.adv:   cmp     dword [u2_f_caststate], U2_S_PLAY_ATK1
        je      .stopattack
        mov     eax, [states+rax+state_t.nextstate]
        mov     [u2_f_caststate], eax
        inc     dword [u2_f_castframes]
        mov     ecx, u2_f_castsounds
.sl:    mov     edx, [rcx]
        cmp     edx, -1
        je      .atk
        cmp     edx, eax
        je      .sf
        add     ecx, 8
        jmp     .sl
.sf:    mov     esi, [rcx+4]
        xor     edi, edi
        call    S_StartSound
.atk:   cmp     dword [u2_f_castframes], 12
        jne     .att
        mov     dword [u2_f_castattacking], 1
        call    u2_f_castinfo
        mov     rbx, rax
        mov     ecx, [rbx+mobjinfo_t.missilestate]
        cmp     dword [u2_f_castonmelee], 0
        je      .a1
        mov     ecx, [rbx+mobjinfo_t.meleestate]
.a1:    mov     [u2_f_caststate], ecx
        xor     dword [u2_f_castonmelee], 1
        test    ecx, ecx
        jnz     .att
        mov     ecx, [rbx+mobjinfo_t.missilestate]
        cmp     dword [u2_f_castonmelee], 0
        je      .a2
        mov     ecx, [rbx+mobjinfo_t.meleestate]
.a2:    mov     [u2_f_caststate], ecx
.att:   cmp     dword [u2_f_castattacking], 0
        je      .tics
        cmp     dword [u2_f_castframes], 24
        je      .stopattack
        call    u2_f_castinfo
        mov     ecx, [rax+mobjinfo_t.seestate]
        cmp     ecx, [u2_f_caststate]
        jne     .tics
.stopattack:
        mov     dword [u2_f_castattacking], 0
        mov     dword [u2_f_castframes], 0
        call    u2_f_castinfo
        mov     ecx, [rax+mobjinfo_t.seestate]
        mov     [u2_f_caststate], ecx
.tics:  mov     eax, [u2_f_caststate]
        shl     eax, 5
        mov     eax, [states+rax+state_t.tics]
        cmp     eax, -1
        jne     .t1
        mov     eax, 15
.t1:    mov     [u2_f_casttics], eax
.ret:   pop     rbx
        ret

F_Ticker:
        cmp     dword [gamemode], commercial
        jne     .cnt
        cmp     dword [u2_f_finalecount], 50
        jle     .cnt
        xor     ecx, ecx
        mov     edx, players
.bl:    cmp     byte [rdx+player.cmd+ticcmd.buttons], 0
        jne     .pressed
        add     edx, player_size
        inc     ecx
        cmp     ecx, MAXPLAYERS
        jl      .bl
        jmp     .cnt
.pressed:
        cmp     dword [gamemap], 30
        jne     .wd
        call    F_StartCast
        jmp     .cnt
.wd:    mov     dword [gameaction], ga_worlddone
.cnt:   inc     dword [u2_f_finalecount]
        cmp     dword [u2_f_finalestage], 2
        je      F_CastTicker
        cmp     dword [gamemode], commercial
        je      .ret
        cmp     dword [u2_f_finalestage], 0
        jne     .ret
        ; strlen(text)*3 + 250
        mov     esi, [u2_f_text]
        xor     eax, eax
.sl:    cmp     byte [rsi+rax], 0
        je      .se
        inc     eax
        jmp     .sl
.se:    imul    eax, eax, U2_TEXTSPEED
        add     eax, U2_TEXTWAIT
        cmp     [u2_f_finalecount], eax
        jle     .ret
        mov     dword [u2_f_finalecount], 0
        mov     dword [u2_f_finalestage], 1
        mov     dword [wipegamestate], -1
        cmp     dword [gameepisode], 3
        jne     .ret
        mov     edi, U2_MUS_BUNNY
        jmp     S_StartMusic
.ret:   ret

; ---------------------------------------------------------------------
; drawing
; ---------------------------------------------------------------------
F_TextWrite:
        push    rbx
        push    r12
        push    r13
        push    r14
        push    r15
        mov     edi, [u2_f_flat]
        call    W_CacheLumpName
        mov     rsi, rax
        mov     edi, [screens]
        xor     edx, edx                ; y
.ty:    mov     ecx, edx
        and     ecx, 63
        shl     ecx, 6
        lea     r8, [rsi+rcx]
        mov     r9d, 5
.tx:    mov     rax, r8
        mov     ecx, 8
.tq:    mov     r10, [rax]
        mov     [rdi], r10
        add     rax, 8
        add     rdi, 8
        dec     ecx
        jnz     .tq
        dec     r9d
        jnz     .tx
        inc     edx
        cmp     edx, SCREENHEIGHT
        jl      .ty
        ; text
        mov     r12d, 10                ; cx
        mov     r13d, 10                ; cy
        mov     ebx, [u2_f_text]
        mov     eax, [u2_f_finalecount]
        sub     eax, 10
        cdq
        mov     ecx, U2_TEXTSPEED
        idiv    ecx
        test    eax, eax
        jns     .c0
        xor     eax, eax
.c0:    mov     r14d, eax               ; count
.cl:    test    r14d, r14d
        jz      .done
        dec     r14d
        movzx   edi, byte [rbx]
        inc     rbx
        test    edi, edi
        jz      .done
        cmp     edi, 10
        jne     .ch
        mov     r12d, 10
        add     r13d, 11
        jmp     .cl
.ch:    call    u2_f_fontindex
        test    eax, eax
        jns     .gl
        add     r12d, 4
        jmp     .cl
.gl:    mov     ecx, [u2_f_font+rax*4]
        movsx   r15d, word [rcx+patch_t.width]
        lea     eax, [r12+r15]
        cmp     eax, SCREENWIDTH
        jg      .done
        mov     edi, r12d
        mov     esi, r13d
        xor     edx, edx
        call    V_DrawPatch
        add     r12d, r15d
        jmp     .cl
.done:  pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; u2_f_castprint(rdi = text): centered at y 180
u2_f_castprint:
        push    rbx
        push    r12
        push    r13
        mov     rbx, rdi
        xor     r12d, r12d              ; width
        mov     r13, rdi
.wl:    movzx   edi, byte [r13]
        test    edi, edi
        jz      .we
        inc     r13
        call    u2_f_fontindex
        test    eax, eax
        jns     .wg
        add     r12d, 4
        jmp     .wl
.wg:    mov     ecx, [u2_f_font+rax*4]
        movsx   eax, word [rcx+patch_t.width]
        add     r12d, eax
        jmp     .wl
.we:    U2_HALF r12d
        mov     eax, 160
        sub     eax, r12d
        mov     r12d, eax               ; cx
.dl:    movzx   edi, byte [rbx]
        test    edi, edi
        jz      .done
        inc     rbx
        call    u2_f_fontindex
        test    eax, eax
        jns     .dg
        add     r12d, 4
        jmp     .dl
.dg:    mov     ecx, [u2_f_font+rax*4]
        movsx   r13d, word [rcx+patch_t.width]
        mov     edi, r12d
        mov     esi, 180
        xor     edx, edx
        call    V_DrawPatch
        add     r12d, r13d
        jmp     .dl
.done:  pop     r13
        pop     r12
        pop     rbx
        ret

; u2_f_castsprite -> eax = sprite lump number, edx = flip flag.
; Only place that reads the renderer's sprite tables (linuxdoom layout,
; all dwords: spritedef {numframes, spriteframes ptr},
; spriteframe {rotate, lump[8], flip[8]}, lump relative to firstspritelump).
u2_f_castsprite:
        mov     eax, [u2_f_caststate]
        shl     eax, 5
        mov     ecx, [states+rax+state_t.sprite]
        mov     edx, [states+rax+state_t.frame]
        and     edx, FF_FRAMEMASK
        mov     eax, [sprites]
        mov     eax, [rax+rcx*8+4]              ; spriteframes
        imul    edx, edx, U2_SPRITEFRAME_SIZE
        add     eax, edx
        mov     edx, [rax+4+8*4]                ; flip[0]
        mov     eax, [rax+4]                    ; lump[0]
        add     eax, [firstspritelump]
        ret

F_CastDrawer:
        push    rbx
        mov     edi, [u2_bgcastcall]
        call    W_CacheLumpName
        xor     edi, edi
        xor     esi, esi
        xor     edx, edx
        mov     rcx, rax
        call    V_DrawPatch
        mov     eax, [u2_f_castnum]
        mov     eax, [u2_f_castorder+rax*8]
        mov     edi, [rax]
        call    u2_f_castprint
        call    u2_f_castsprite
        mov     ebx, edx
        mov     edi, eax
        call    W_CacheLumpNum
        mov     rcx, rax
        mov     edi, 160
        mov     esi, 170
        xor     edx, edx
        test    ebx, ebx
        jnz     .fl
        call    V_DrawPatch
        pop     rbx
        ret
.fl:    call    V_DrawPatchFlipped
        pop     rbx
        ret

; u2_f_drawpatchcol(edi=x, rsi=patch, edx=col)
u2_f_drawpatchcol:
        mov     eax, [rsi+patch_t.columnofs+rdx*4]
        add     rsi, rax                ; column
        mov     r8d, [screens]
        add     r8d, edi                ; desttop
.post:  movzx   eax, byte [rsi]
        cmp     eax, 0xff
        je      .r
        movzx   ecx, byte [rsi+1]       ; length
        imul    eax, eax, SCREENWIDTH
        lea     r9, [r8+rax]
        lea     r10, [rsi+3]
        mov     edx, ecx
.px:    test    edx, edx
        jz      .pe
        mov     al, [r10]
        mov     [r9], al
        inc     r10
        add     r9, SCREENWIDTH
        dec     edx
        jmp     .px
.pe:    lea     rsi, [rsi+rcx+4]
        jmp     .post
.r:     ret

F_BunnyScroll:
        push    rbx
        push    r12
        push    r13
        push    r14
        mov     edi, u2_s_pfub2
        call    W_CacheLumpName
        mov     r12, rax                ; p1 (left)
        mov     edi, u2_s_pfub1
        call    W_CacheLumpName
        mov     r13, rax                ; p2
        mov     eax, [u2_f_finalecount]
        sub     eax, 230
        U2_HALF eax
        mov     r14d, 320
        sub     r14d, eax               ; scrolled
        cmp     r14d, 320
        jle     .s1
        mov     r14d, 320
.s1:    test    r14d, r14d
        jns     .s2
        xor     r14d, r14d
.s2:    xor     ebx, ebx
.xl:    lea     edx, [rbx+r14]
        mov     edi, ebx
        mov     rsi, r12
        cmp     edx, 320
        jl      .c
        sub     edx, 320
        mov     rsi, r13
.c:     call    u2_f_drawpatchcol
        inc     ebx
        cmp     ebx, SCREENWIDTH
        jl      .xl
        mov     eax, [u2_f_finalecount]
        cmp     eax, 1130
        jl      .done
        cmp     eax, 1180
        jge     .stage
        mov     dword [u2_f_laststage], 0
        xor     esi, esi
        jmp     .draw
.stage: sub     eax, 1180
        cdq
        mov     ecx, 5
        idiv    ecx
        cmp     eax, 6
        jle     .s3
        mov     eax, 6
.s3:    mov     ebx, eax
        cmp     eax, [u2_f_laststage]
        jle     .s4
        xor     edi, edi
        mov     esi, 1                  ; sfx_pistol
        call    S_StartSound
        mov     [u2_f_laststage], ebx
.s4:    mov     esi, ebx
.draw:  mov     edi, u2_s_end
        mov     edx, 1
        call    u2_cachenum
        mov     rcx, rax
        mov     edi, 108
        mov     esi, 68
        xor     edx, edx
        call    V_DrawPatch
.done:  pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; u2_f_drawpic(rdi = lump name) at (0,0)
u2_f_drawpic:
        call    W_CacheLumpName
        mov     rcx, rax
        xor     edi, edi
        xor     esi, esi
        xor     edx, edx
        jmp     V_DrawPatch

F_Drawer:
        mov     eax, [u2_f_finalestage]
        cmp     eax, 2
        je      F_CastDrawer
        test    eax, eax
        jz      F_TextWrite
        mov     eax, [gameepisode]
        cmp     eax, 1
        jne     .e2
        mov     edi, u2_s_credit
        cmp     dword [gameversion], exe_ultimate
        jge     u2_f_drawpic
        mov     edi, u2_s_help2
        jmp     u2_f_drawpic
.e2:    cmp     eax, 2
        jne     .e3
        mov     edi, u2_s_victory2
        jmp     u2_f_drawpic
.e3:    cmp     eax, 3
        je      F_BunnyScroll
        cmp     eax, 4
        jne     .r
        mov     edi, u2_s_endpic
        jmp     u2_f_drawpic
.r:     ret
