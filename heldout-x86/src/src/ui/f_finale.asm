; ===========================================================================
; f_finale.asm - text screens, Doom 1 end pictures, Doom II cast (10 §6)
; ===========================================================================

%define TEXTSPEED 3
%define TEXTWAIT  250

section .data
align 4
; cast order (10 §6.3): name text, mobj type
ff_castorder:
    dd txt_CAST_ZOMBIEMAN, MT_ZOMBIEMAN
    dd txt_CAST_SHOTGUN_GUY, MT_SHOTGUN_GUY
    dd txt_CAST_CHAINGUNNER, MT_CHAINGUNNER
    dd txt_CAST_IMP, MT_IMP
    dd txt_CAST_DEMON, MT_DEMON
    dd txt_CAST_LOST_SOUL, MT_LOST_SOUL
    dd txt_CAST_CACODEMON, MT_CACODEMON
    dd txt_CAST_HELL_KNIGHT, MT_HELL_KNIGHT
    dd txt_CAST_BARON, MT_BARON
    dd txt_CAST_ARACHNOTRON, MT_ARACHNOTRON
    dd txt_CAST_PAIN_ELEMENTAL, MT_PAIN_ELEMENTAL
    dd txt_CAST_REVENANT, MT_REVENANT
    dd txt_CAST_MANCUBUS, MT_MANCUBUS
    dd txt_CAST_ARCH_VILE, MT_ARCH_VILE
    dd txt_CAST_SPIDER_MASTERMIND, MT_SPIDER_MASTERMIND
    dd txt_CAST_CYBERDEMON, MT_CYBERDEMON
    dd txt_CAST_PLAYER, MT_PLAYER
    dd 0, 0
; sounds of states entered in a cast step (10 §6.3): state, sfx
ff_castsounds:
    dd 154, sfx_dshtgn,  185, sfx_pistol,  218, sfx_shotgn,  256, sfx_vilatk
    dd 336, sfx_skeswg,  338, sfx_skepch,  340, sfx_skeatk
    dd 377, sfx_firsht,  380, sfx_firsht,  383, sfx_firsht
    dd 417, sfx_shotgn,  418, sfx_shotgn,  419, sfx_shotgn,  454, sfx_claw
    dd 486, sfx_sgtatk,  505, sfx_firsht,  538, sfx_firsht,  567, sfx_firsht
    dd 590, sfx_sklatk,  616, sfx_shotgn,  617, sfx_shotgn,  648, sfx_plasma
    dd 685, sfx_rlaunc,  687, sfx_rlaunc,  689, sfx_rlaunc,  710, sfx_sklatk
    dd -1, 0
; Doom 1 text/flat per episode, Doom II per map
ff_d1text: dd txt_FINALE_E1, txt_FINALE_E2, txt_FINALE_E3, txt_FINALE_E4
ff_d1flat: dd name_BGFLATE1, name_BGFLATE2, name_BGFLATE3, name_BGFLATE4
ff_d2maps: dd 6, txt_FINALE_MAP06, name_BGFLAT06
           dd 11, txt_FINALE_MAP11, name_BGFLAT11
           dd 20, txt_FINALE_MAP20, name_BGFLAT20
           dd 30, txt_FINALE_MAP30, name_BGFLAT30
           dd 15, txt_FINALE_MAP15, name_BGFLAT15
           dd 31, txt_FINALE_MAP31, name_BGFLAT31
           dd 0
ff_finaletext: dd ff_s_empty
ff_finaleflat: dd name_BGFLATE1
ff_s_empty:    db 0
ff_s_pfub1:    db "PFUB1", 0
ff_s_pfub2:    db "PFUB2", 0
ff_s_end0:     db "END0", 0
ff_s_endfmt:   db "END%i", 0
ff_s_credit:   db "CREDIT", 0
ff_s_help2:    db "HELP2", 0
ff_s_victory2: db "VICTORY2", 0
ff_s_endpic:   db "ENDPIC", 0
ff_s_sstart:   db "S_START", 0
ff_s_send:     db "S_END", 0

section .bss
alignb 4
GLOBAL_DATA finalestage
    resd 1
GLOBAL_DATA finalecount
    resd 1
ff_castnum:      resd 1
ff_casttics:     resd 1
ff_caststate:    resd 1
ff_castdeath:    resd 1
ff_castframes:   resd 1
ff_castonmelee:  resd 1
ff_castattacking: resd 1
ff_laststage:    resd 1
ff_namebuf:      resb 12

section .text

; F_StartFinale() - 10 §6.1
FUNC F_StartFinale
    mov dword [gameaction], ga_nothing
    mov dword [gamestate], GS_FINALE
    mov dword [viewactive], 0
    mov dword [automapactive], 0
    cmp dword [gamemode], commercial
    je .d2
    ccall S_ChangeMusic, mus_victor, 1
    mov eax, [gameepisode]
    dec eax
    cmp eax, 4
    jae .start
    mov edx, [ff_d1text + eax*4]
    mov [ff_finaletext], edx
    mov edx, [ff_d1flat + eax*4]
    mov [ff_finaleflat], edx
    jmp .start
.d2:
    ccall S_ChangeMusic, mus_read_m, 1
    mov eax, [gamemap]
    mov edx, ff_d2maps
.l: mov ecx, [edx]
    test ecx, ecx
    jz .start
    cmp ecx, eax
    je .f
    add edx, 12
    jmp .l
.f: mov ecx, [edx+4]
    mov [ff_finaletext], ecx
    mov ecx, [edx+8]
    mov [ff_finaleflat], ecx
.start:
    mov dword [finalestage], 0
    mov dword [finalecount], 0
    ret

; F_Responder(event_t*) - keys kill the cast member (10 §6.3)
FUNC F_Responder
    cmp dword [finalestage], 2
    jne .no
    mov eax, [esp+4]
    cmp dword [eax+event_t.type], ev_keydown
    jne .no
    cmp dword [ff_castdeath], 0
    jne .yes
    mov dword [ff_castdeath], 1
    call ff_info
    mov edx, [eax+mobjinfo_t.deathstate]
    push eax
    call ff_setstate
    mov edx, [ff_caststate]
    mov edx, [edx+state_t.tics]
    mov [ff_casttics], edx
    mov dword [ff_castframes], 0
    mov dword [ff_castattacking], 0
    pop eax
    mov eax, [eax+mobjinfo_t.deathsound]
    test eax, eax
    jz .yes
    ccall S_StartSound, 0, eax
.yes:
    mov eax, 1
    ret
.no:
    xor eax, eax
    ret

; ff_info -> eax = mobjinfo of the current cast member
ff_info:
    mov eax, [ff_castnum]
    mov eax, [ff_castorder + eax*8 + 4]
    imul eax, eax, mobjinfo_t_size
    add eax, mobjinfo
    ret

; ff_setstate: edx = state number -> ff_caststate
ff_setstate:
    imul edx, edx, state_t_size
    add edx, states
    mov [ff_caststate], edx
    ret

; F_StartCast() - 10 §6.3
FUNC F_StartCast
    mov dword [wipegamestate], -1
    mov dword [ff_castnum], 0
    call ff_info
    mov edx, [eax+mobjinfo_t.seestate]
    call ff_setstate
    mov eax, [edx+state_t.tics]
    mov [ff_casttics], eax
    mov dword [ff_castdeath], 0
    mov dword [finalestage], 2
    mov dword [ff_castframes], 0
    mov dword [ff_castonmelee], 0
    mov dword [ff_castattacking], 0
    ccall S_ChangeMusic, mus_evil, 1
    ret

; F_CastTicker() - 10 §6.3 each tic
FUNC F_CastTicker
    PROLOGUE
    dec dword [ff_casttics]
    jg .done
    mov esi, [ff_caststate]
    cmp dword [esi+state_t.tics], -1
    je .next
    cmp dword [esi+state_t.nextstate], 0
    jne .step
.next:
    ; 1. next character
    inc dword [ff_castnum]
    mov dword [ff_castdeath], 0
    mov eax, [ff_castnum]
    cmp dword [ff_castorder + eax*8], 0
    jne .n1
    mov dword [ff_castnum], 0
.n1:
    call ff_info
    mov ebx, eax
    mov eax, [ebx+mobjinfo_t.seesound]
    test eax, eax
    jz .n2
    ccall S_StartSound, 0, eax
.n2:
    mov edx, [ebx+mobjinfo_t.seestate]
    call ff_setstate
    mov dword [ff_castframes], 0
    jmp .attack
.step:
    ; 2. player attack 1 ends the attack
    mov eax, esi
    sub eax, states
    cmp eax, 154*state_t_size
    je .stopattack
    ; 3. following state with its sound
    mov edx, [esi+state_t.nextstate]
    mov ebx, edx
    call ff_setstate
    inc dword [ff_castframes]
    mov ecx, ff_castsounds
.sl:
    mov eax, [ecx]
    cmp eax, -1
    je .attack
    cmp eax, ebx
    je .sf
    add ecx, 8
    jmp .sl
.sf:
    ccall S_StartSound, 0, dword [ecx+4]
.attack:
    ; 4. attack after 12 steps
    cmp dword [ff_castframes], 12
    jne .chkatk
    mov dword [ff_castattacking], 1
    call ff_info
    mov ebx, eax
    mov edx, [ebx+mobjinfo_t.missilestate]
    cmp dword [ff_castonmelee], 0
    je .a1
    mov edx, [ebx+mobjinfo_t.meleestate]
.a1:
    xor dword [ff_castonmelee], 1
    test edx, edx
    jnz .a3
    mov edx, [ebx+mobjinfo_t.missilestate]
    cmp dword [ff_castonmelee], 0
    je .a3
    mov edx, [ebx+mobjinfo_t.meleestate]
.a3:
    call ff_setstate
.chkatk:
    ; 5. end of the attack
    cmp dword [ff_castattacking], 0
    je .tics
    cmp dword [ff_castframes], 24
    je .stopattack
    call ff_info
    mov edx, [eax+mobjinfo_t.seestate]
    imul edx, edx, state_t_size
    add edx, states
    cmp edx, [ff_caststate]
    jne .tics
.stopattack:
    mov dword [ff_castattacking], 0
    mov dword [ff_castframes], 0
    call ff_info
    mov edx, [eax+mobjinfo_t.seestate]
    call ff_setstate
.tics:
    ; 6. duration
    mov eax, [ff_caststate]
    mov eax, [eax+state_t.tics]
    cmp eax, -1
    jne .t1
    mov eax, 15
.t1:
    mov [ff_casttics], eax
.done:
    EPILOGUE

; F_Ticker() - 10 §6.1 each tic
FUNC F_Ticker
    PROLOGUE
    cmp dword [gamemode], commercial
    jne .count
    cmp dword [finalecount], 50
    jle .count
    xor ecx, ecx
.b: mov eax, ecx
    imul eax, eax, player_t_size
    cmp byte [players + eax + player_t.cmd + ticcmd_t.buttons], 0
    jne .pressed
    inc ecx
    cmp ecx, MAXPLAYERS
    jb .b
    jmp .count
.pressed:
    cmp dword [gamemap], 30
    jne .wd
    call F_StartCast
    jmp .count
.wd:
    mov dword [gameaction], ga_worlddone
.count:
    inc dword [finalecount]
    cmp dword [finalestage], 2
    jne .nc
    call F_CastTicker
    jmp .done
.nc:
    cmp dword [gamemode], commercial
    je .done
    cmp dword [finalestage], 0
    jne .done
    ccall strlen, dword [ff_finaletext]
    imul eax, eax, TEXTSPEED
    add eax, TEXTWAIT
    cmp [finalecount], eax
    jle .done
    mov dword [finalecount], 0
    mov dword [finalestage], 1
    mov dword [wipegamestate], -1
    cmp dword [gameepisode], 3
    jne .done
    ccall S_StartMusic, mus_bunny
.done:
    EPILOGUE

%include "ui/f_draw.asm"

section .text
