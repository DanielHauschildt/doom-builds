; ===========================================================================
; p_tick.asm - thinkers, P_Ticker, leveltime (p_tick.c), m_bbox.c, validcount
;   spec 04 §1.1, §1.2, 01 §3.1 "the level"
; ===========================================================================
section .text

; P_InitThinkers()
FUNC P_InitThinkers
    mov dword [thinkercap + thinker_t.prev], thinkercap
    mov dword [thinkercap + thinker_t.next], thinkercap
    ret

; P_AddThinker(thinker_t*) - append at the end of the list
FUNC P_AddThinker
    mov eax, [esp+4]
    mov edx, [thinkercap + thinker_t.prev]
    mov [edx + thinker_t.next], eax
    mov dword [eax + thinker_t.next], thinkercap
    mov [eax + thinker_t.prev], edx
    mov [thinkercap + thinker_t.prev], eax
    ret

; P_RemoveThinker(thinker_t*) - mark removed; P_RunThinkers unlinks it
FUNC P_RemoveThinker
    mov eax, [esp+4]
    mov dword [eax + thinker_t.function], -1
    ret

; P_RunThinkers() - every thinker in creation order (04 §1.2)
; Removed thinkers are unlinked here. Removed mobjs are not freed at once
; (04 §1.3: references keep seeing their values); see pt_deferfree.
FUNC P_RunThinkers
    push ebx
    push esi
    mov ebx, [thinkercap + thinker_t.next]
.loop:
    cmp ebx, thinkercap
    je .done
    mov eax, [ebx + thinker_t.function]
    cmp eax, -1
    jne .run
    mov esi, [ebx + thinker_t.next]
    mov edx, [ebx + thinker_t.prev]
    mov [esi + thinker_t.prev], edx
    mov [edx + thinker_t.next], esi
    cmp dword [ebx + mobj_t.pad2], PT_MOBJMAGIC
    jne .free
    push ebx
    call pt_deferfree
    add esp, 4
    jmp .cont
.free:
    push ebx
    call Z_Free
    add esp, 4
.cont:
    mov ebx, esi
    jmp .loop
.run:
    test eax, eax
    jz .next
    push ebx
    call eax
    add esp, 4
.next:
    mov ebx, [ebx + thinker_t.next]
    jmp .loop
.done:
    pop esi
    pop ebx
    ret

PT_MOBJMAGIC equ 0x424F4D52          ; 'RMOB' put in mobj.pad2 by P_RemoveMobj
PT_DEFER equ 4096

; pt_deferfree(mobj) - keep the last PT_DEFER removed mobjs allocated
pt_deferfree:
    mov ecx, [pt_defer_idx]
    mov eax, [pt_defer + ecx*4]
    mov edx, [esp+4]
    mov [pt_defer + ecx*4], edx
    inc ecx
    and ecx, PT_DEFER-1
    mov [pt_defer_idx], ecx
    test eax, eax
    jz .r
    push eax
    call Z_Free
    add esp, 4
.r: ret

; called by P_SetupLevel before the level memory is released
pt_cleardefer:
    push edi
    mov edi, pt_defer
    mov ecx, PT_DEFER
    xor eax, eax
    rep stosd
    mov [pt_defer_idx], eax
    pop edi
    ret

; P_Ticker() - 01 §3.1 "the level", 04 §1.1
FUNC P_Ticker
    push ebx
    cmp dword [paused], 0
    jne .out
    cmp dword [netgame], 0
    jne .run
    cmp dword [menuactive], 0
    je .run
    cmp dword [demoplayback], 0
    jne .run
    imul eax, [consoleplayer], player_t_size
    cmp dword [players + eax + player_t.viewz], 1
    jne .out
.run:
    xor ebx, ebx
.pl:
    cmp dword [playeringame + ebx*4], 0
    je .npl
    imul eax, ebx, player_t_size
    add eax, players
    push eax
    call P_PlayerThink
    add esp, 4
.npl:
    inc ebx
    cmp ebx, MAXPLAYERS
    jb .pl
    call P_RunThinkers
    call P_UpdateSpecials
    call P_RespawnSpecials
    inc dword [leveltime]
.out:
    pop ebx
    ret

; ---------------------------------------------------------------- m_bbox
; M_ClearBox(fixed_t *box)
FUNC M_ClearBox
    mov eax, [esp+4]
    mov dword [eax + BOXTOP*4], MININT
    mov dword [eax + BOXRIGHT*4], MININT
    mov dword [eax + BOXBOTTOM*4], MAXINT
    mov dword [eax + BOXLEFT*4], MAXINT
    ret

; M_AddToBox(box, x, y) - "else if" kept (03 §2.8)
FUNC M_AddToBox
    mov eax, [esp+4]
    mov ecx, [esp+8]
    cmp ecx, [eax + BOXLEFT*4]
    jge .x2
    mov [eax + BOXLEFT*4], ecx
    jmp .y
.x2:
    cmp ecx, [eax + BOXRIGHT*4]
    jle .y
    mov [eax + BOXRIGHT*4], ecx
.y:
    mov ecx, [esp+12]
    cmp ecx, [eax + BOXBOTTOM*4]
    jge .y2
    mov [eax + BOXBOTTOM*4], ecx
    ret
.y2:
    cmp ecx, [eax + BOXTOP*4]
    jle .r
    mov [eax + BOXTOP*4], ecx
.r: ret

section .data
align 4
GLOBAL_DATA leveltime
    dd 0
GLOBAL_DATA validcount
    dd 1

section .bss
alignb 4
GLOBAL_DATA thinkercap
    resb thinker_t_size
pt_defer: resd PT_DEFER
pt_defer_idx: resd 1

section .text
