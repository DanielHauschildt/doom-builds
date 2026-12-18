; ===========================================================================
; wi_stuff2.asm - intermission counting (single, coop, deathmatch). Spec 10 §5.4-5.6.
; ===========================================================================

section .text

; wi_goal: ebx = player, ecx = kind (0 kills, 1 items, 2 secrets) -> eax = percentage goal
wi_goal:
    push esi
    mov esi, ebx
    imul esi, wbplayerstruct_t_size
    add esi, [wi_plrs]
    mov edx, [wi_fieldoff + ecx*4]
    mov eax, [esi + edx]
    imul eax, eax, 100
    mov edx, [wi_maxoff + ecx*4]
    mov esi, [wi_wbs]
    mov esi, [esi + edx]
    cdq
    idiv esi
    pop esi
    ret

; wi_fragSum: eax = player -> eax = frags on others in game minus frags on self
wi_fragSum:
    push esi
    push ebx
    mov esi, eax
    imul esi, wbplayerstruct_t_size
    add esi, [wi_plrs]
    mov ebx, eax
    xor eax, eax
    xor ecx, ecx
.l: cmp ecx, ebx
    je .n
    cmp dword [playeringame + ecx*4], 0
    je .n
    add eax, [esi + wbplayerstruct_t.frags + ecx*4]
.n: inc ecx
    cmp ecx, MAXPLAYERS
    jb .l
    sub eax, [esi + wbplayerstruct_t.frags + ebx*4]
    pop ebx
    pop esi
    ret

; ---------------------------------------------------------------- single player
wi_initStats:
    mov dword [wi_state], WI_STATCOUNT
    mov dword [wi_acc], 0
    mov dword [wi_sp_state], 1
    mov dword [wi_cnt_kills], -1
    mov dword [wi_cnt_items], -1
    mov dword [wi_cnt_secret], -1
    mov dword [wi_cnt_time], -1
    mov dword [wi_cnt_par], -1
    mov dword [wi_cnt_pause], TICRATE
    jmp wi_initAnimatedBack

; wi_timegoal -> eax = plrs[me].stime / TICRATE
wi_timegoal:
    mov eax, [wi_me]
    imul eax, wbplayerstruct_t_size
    add eax, [wi_plrs]
    mov eax, [eax + wbplayerstruct_t.stime]
    jmp wi_div35
wi_pargoal:
    mov eax, [wi_wbs]
    mov eax, [eax + wbstartstruct_t.partime]
wi_div35:
    cdq
    mov ecx, TICRATE
    idiv ecx
    ret

wi_updateStats:
    PROLOGUE 0
    call wi_updateAnimatedBack
    mov ebx, [wi_me]
    cmp dword [wi_acc], 0
    je .s
    cmp dword [wi_sp_state], 10
    je .s
    mov dword [wi_acc], 0
    xor ecx, ecx
    call wi_goal
    mov [wi_cnt_kills], eax
    mov ecx, 1
    call wi_goal
    mov [wi_cnt_items], eax
    mov ecx, 2
    call wi_goal
    mov [wi_cnt_secret], eax
    call wi_timegoal
    mov [wi_cnt_time], eax
    mov eax, [wi_wbs]
    cmp dword [eax + wbstartstruct_t.epsd], 3
    jge .np
    call wi_pargoal
    mov [wi_cnt_par], eax
.np: ccall wi_snd, sfx_barexp
    mov dword [wi_sp_state], 10
.s: mov eax, [wi_sp_state]
    cmp eax, 2
    je .pct
    cmp eax, 4
    je .pct
    cmp eax, 6
    je .pct
    cmp eax, 8
    je .times
    cmp eax, 10
    je .wait
    test eax, 1
    jz .r
    dec dword [wi_cnt_pause]
    jnz .r
    inc dword [wi_sp_state]
    mov dword [wi_cnt_pause], TICRATE
    jmp .r
.pct:
    lea ecx, [eax-2]
    shr ecx, 1                      ; kind
    mov edi, [wi_cntarr + ecx*4]
    add dword [edi], 2
    push ecx
    call wi_pistol
    pop ecx
    call wi_goal
    cmp [edi], eax
    jl .r
    mov [edi], eax
    ccall wi_snd, sfx_barexp
    inc dword [wi_sp_state]
    jmp .r
.times:
    call wi_pistol
    add dword [wi_cnt_time], 3
    call wi_timegoal
    cmp [wi_cnt_time], eax
    jl .t1
    mov [wi_cnt_time], eax
.t1: add dword [wi_cnt_par], 3
    call wi_pargoal
    cmp [wi_cnt_par], eax
    jl .r
    mov [wi_cnt_par], eax
    call wi_timegoal
    cmp [wi_cnt_time], eax
    jl .r
    ccall wi_snd, sfx_barexp
    inc dword [wi_sp_state]
    jmp .r
.wait:
    cmp dword [wi_acc], 0
    je .r
    ccall wi_snd, sfx_sgcock
    call wi_nextphase
.r: EPILOGUE

; ---------------------------------------------------------------- cooperative
wi_initNetgameStats:
    push ebx
    mov dword [wi_state], WI_STATCOUNT
    mov dword [wi_acc], 0
    mov dword [wi_sp_state], 1
    mov dword [wi_cnt_pause], TICRATE
    xor ebx, ebx
.l: cmp dword [playeringame + ebx*4], 0
    je .n
    xor eax, eax
    mov [wi_cnt_kills + ebx*4], eax
    mov [wi_cnt_items + ebx*4], eax
    mov [wi_cnt_secret + ebx*4], eax
    mov [wi_cnt_frags + ebx*4], eax
    mov eax, ebx
    call wi_fragSum
    add [wi_dofrags], eax
.n: inc ebx
    cmp ebx, MAXPLAYERS
    jb .l
    xor eax, eax
    cmp dword [wi_dofrags], 0
    setne al
    mov [wi_dofrags], eax
    pop ebx
    jmp wi_initAnimatedBack

wi_updateNetgameStats:
    PROLOGUE 4
    call wi_updateAnimatedBack
    cmp dword [wi_acc], 0
    je .s
    cmp dword [wi_sp_state], 10
    je .s
    mov dword [wi_acc], 0
    xor ebx, ebx
.al: cmp dword [playeringame + ebx*4], 0
    je .an
    xor ecx, ecx
    call wi_goal
    mov [wi_cnt_kills + ebx*4], eax
    mov ecx, 1
    call wi_goal
    mov [wi_cnt_items + ebx*4], eax
    mov ecx, 2
    call wi_goal
    mov [wi_cnt_secret + ebx*4], eax
    cmp dword [wi_dofrags], 0
    je .an
    mov eax, ebx
    call wi_fragSum
    mov [wi_cnt_frags + ebx*4], eax
.an: inc ebx
    cmp ebx, MAXPLAYERS
    jb .al
    ccall wi_snd, sfx_barexp
    mov dword [wi_sp_state], 10
.s: mov eax, [wi_sp_state]
    cmp eax, 2
    je .pct
    cmp eax, 4
    je .pct
    cmp eax, 6
    je .pct
    cmp eax, 8
    je .frags
    cmp eax, 10
    je .wait
    test eax, 1
    jz .r
    dec dword [wi_cnt_pause]
    jnz .r
    inc dword [wi_sp_state]
    mov dword [wi_cnt_pause], TICRATE
    jmp .r
.pct:
    call wi_pistol
    mov ecx, [wi_sp_state]
    sub ecx, 2
    shr ecx, 1
    mov [ebp-4], ecx                ; kind
    mov edi, [wi_cntarr + ecx*4]
    xor esi, esi                    ; stillticking
    xor ebx, ebx
.pl: cmp dword [playeringame + ebx*4], 0
    je .pn
    add dword [edi + ebx*4], 2
    mov ecx, [ebp-4]
    call wi_goal
    cmp [edi + ebx*4], eax
    jl .pt
    mov [edi + ebx*4], eax
    jmp .pn
.pt: mov esi, 1
.pn: inc ebx
    cmp ebx, MAXPLAYERS
    jb .pl
    test esi, esi
    jnz .r
    ccall wi_snd, sfx_barexp
    mov eax, 1
    cmp dword [ebp-4], 2
    jne .inc
    cmp dword [wi_dofrags], 0
    jne .inc
    mov eax, 3
.inc:
    add [wi_sp_state], eax
    jmp .r
.frags:
    call wi_pistol
    xor esi, esi
    xor ebx, ebx
.fl: cmp dword [playeringame + ebx*4], 0
    je .fn
    inc dword [wi_cnt_frags + ebx*4]
    mov eax, ebx
    call wi_fragSum
    cmp [wi_cnt_frags + ebx*4], eax
    jl .ft
    mov [wi_cnt_frags + ebx*4], eax
    jmp .fn
.ft: mov esi, 1
.fn: inc ebx
    cmp ebx, MAXPLAYERS
    jb .fl
    test esi, esi
    jnz .r
    ccall wi_snd, sfx_pldeth
    inc dword [wi_sp_state]
    jmp .r
.wait:
    cmp dword [wi_acc], 0
    je .r
    ccall wi_snd, sfx_sgcock
    call wi_nextphase
.r: EPILOGUE

; ---------------------------------------------------------------- deathmatch
wi_initDeathmatchStats:
    mov dword [wi_state], WI_STATCOUNT
    mov dword [wi_acc], 0
    mov dword [wi_sp_state], 1
    mov dword [wi_cnt_pause], TICRATE
    xor ecx, ecx
.l: cmp dword [playeringame + ecx*4], 0
    je .n
    xor edx, edx
.j: cmp dword [playeringame + edx*4], 0
    je .jn
    lea eax, [ecx*4 + edx]
    mov dword [wi_dm_frags + eax*4], 0
.jn: inc edx
    cmp edx, MAXPLAYERS
    jb .j
    mov dword [wi_dm_totals + ecx*4], 0
.n: inc ecx
    cmp ecx, MAXPLAYERS
    jb .l
    jmp wi_initAnimatedBack

; clamp eax to -99..99
wi_clamp99:
    cmp eax, 99
    jle .a
    mov eax, 99
.a: cmp eax, -99
    jge .b
    mov eax, -99
.b: ret

wi_updateDeathmatchStats:
    PROLOGUE 0
    call wi_updateAnimatedBack
    cmp dword [wi_acc], 0
    je .s
    cmp dword [wi_sp_state], 4
    je .s
    mov dword [wi_acc], 0
    xor ebx, ebx
.al: cmp dword [playeringame + ebx*4], 0
    je .an
    mov esi, ebx
    imul esi, wbplayerstruct_t_size
    add esi, [wi_plrs]
    xor edx, edx
.aj: cmp dword [playeringame + edx*4], 0
    je .ajn
    mov eax, [esi + wbplayerstruct_t.frags + edx*4]
    lea ecx, [ebx*4 + edx]
    mov [wi_dm_frags + ecx*4], eax
.ajn: inc edx
    cmp edx, MAXPLAYERS
    jb .aj
    mov eax, ebx
    call wi_fragSum
    mov [wi_dm_totals + ebx*4], eax
.an: inc ebx
    cmp ebx, MAXPLAYERS
    jb .al
    ccall wi_snd, sfx_barexp
    mov dword [wi_sp_state], 4
.s: mov eax, [wi_sp_state]
    cmp eax, 2
    je .frags
    cmp eax, 4
    je .wait
    test eax, 1
    jz .r
    dec dword [wi_cnt_pause]
    jnz .r
    inc dword [wi_sp_state]
    mov dword [wi_cnt_pause], TICRATE
    jmp .r
.frags:
    call wi_pistol
    xor edi, edi                    ; stillticking
    xor ebx, ebx
.fl: cmp dword [playeringame + ebx*4], 0
    je .fn
    mov esi, ebx
    imul esi, wbplayerstruct_t_size
    add esi, [wi_plrs]
    xor edx, edx
.fj: cmp dword [playeringame + edx*4], 0
    je .fjn
    lea ecx, [ebx*4 + edx]
    lea ecx, [wi_dm_frags + ecx*4]
    mov eax, [ecx]
    cmp eax, [esi + wbplayerstruct_t.frags + edx*4]
    je .fjn
    cmp dword [esi + wbplayerstruct_t.frags + edx*4], 0
    jl .dn
    inc eax
    jmp .cl
.dn: dec eax
.cl: call wi_clamp99
    mov [ecx], eax
    mov edi, 1
.fjn: inc edx
    cmp edx, MAXPLAYERS
    jb .fj
    mov eax, ebx
    call wi_fragSum
    call wi_clamp99
    mov [wi_dm_totals + ebx*4], eax
.fn: inc ebx
    cmp ebx, MAXPLAYERS
    jb .fl
    test edi, edi
    jnz .r
    ccall wi_snd, sfx_barexp
    inc dword [wi_sp_state]
    jmp .r
.wait:
    cmp dword [wi_acc], 0
    je .r
    ccall wi_snd, sfx_slop
    call wi_nextphase
.r: EPILOGUE

section .data
align 4
wi_cntarr:   dd wi_cnt_kills, wi_cnt_items, wi_cnt_secret
wi_fieldoff: dd wbplayerstruct_t.skills, wbplayerstruct_t.sitems, wbplayerstruct_t.ssecret
wi_maxoff:   dd wbstartstruct_t.maxkills, wbstartstruct_t.maxitems, wbstartstruct_t.maxsecret
section .bss
alignb 4
wi_sp_state:   resd 1
wi_cnt_pause:  resd 1
wi_cnt_time:   resd 1
wi_cnt_par:    resd 1
wi_dofrags:    resd 1
wi_cnt_kills:  resd MAXPLAYERS
wi_cnt_items:  resd MAXPLAYERS
wi_cnt_secret: resd MAXPLAYERS
wi_cnt_frags:  resd MAXPLAYERS
wi_dm_frags:   resd MAXPLAYERS*MAXPLAYERS
wi_dm_totals:  resd MAXPLAYERS
section .text
