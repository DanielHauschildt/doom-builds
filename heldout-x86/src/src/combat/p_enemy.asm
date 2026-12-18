; ===========================================================================
; p_enemy.asm - monster AI and monster actions (spec chapter 06)
; Port of linuxdoom 1.10 p_enemy.c; where the spec differs, the spec wins.
; ===========================================================================

; door / floor kinds passed to EV_DoDoor / EV_DoFloor (C enum values)
%define CB_DOOR_OPEN        3      ; vldoor_e open
%define CB_DOOR_BLAZEOPEN   6      ; vldoor_e blazeOpen
%define CB_FLOOR_LOWERTOLOWEST 1   ; floor_e lowerFloorToLowest
%define CB_FLOOR_RAISETOTEXTURE 5  ; floor_e raiseToTexture

%define DI_NODIR 8
%define FATSPREAD (ANG90/8)
%define TRACEANGLE 0x0c000000
%define SKULLSPEED (20*FRACUNIT)
%define CB_MAXBRAINTARGETS 1024

section .data
align 4
cb_opposite: dd 4, 5, 6, 7, 0, 1, 2, 3, 8
cb_diags:    dd 3, 1, 5, 7
cb_xspeed:   dd FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000
cb_yspeed:   dd 0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000
; pain sound of each type (things.json "pain sound"; mobjinfo_t has no field)
cb_painsound:
    dd sfx_plpain, sfx_popain, sfx_popain, sfx_vipain, 0, sfx_popain, 0, 0, sfx_mnpain, 0
    dd sfx_popain, sfx_popain, sfx_dmpain, sfx_dmpain, sfx_dmpain, sfx_dmpain, 0, sfx_dmpain, sfx_dmpain, sfx_dmpain
    dd sfx_dmpain, sfx_dmpain, sfx_pepain, sfx_popain, sfx_keenpn, sfx_bospn
    times (NUMMOBJTYPES-26) dd 0
; spawn cube monster choice (spec 06 §8)
cb_flytable:
    dd 50, MT_IMP, 90, MT_DEMON, 120, MT_SPECTRE, 130, MT_PAIN_ELEMENTAL
    dd 160, MT_CACODEMON, 162, MT_ARCH_VILE, 172, MT_REVENANT, 192, MT_ARACHNOTRON
    dd 222, MT_MANCUBUS, 246, MT_HELL_KNIGHT, 0x7fffffff, MT_BARON
cb_str_weird:   db "Weird actor->movedir!", 0
cb_str_nochase: db "P_NewChaseDir: called with no target", 0

section .bss
alignb 4
cb_soundtarget: resd 1
cb_easy:        resd 1          ; A_BrainSpit switch, never reset
cb_viletryx:    resd 1
cb_viletryy:    resd 1
cb_corpsehit:   resd 1
cb_vileobj:     resd 1
GLOBAL_DATA braintargets
    resd CB_MAXBRAINTARGETS
GLOBAL_DATA numbraintargets
    resd 1
GLOBAL_DATA braintargeton
    resd 1
cb_junkline:    resb line_t_size
cb_nullmobj:    resb mobj_t_size    ; stand-in for a missing target (x,y,z 0, no flags)

section .text

; ---------------------------------------------------------------------------
; cb_spread: eax = P_Random() - P_Random() (first minus second)
cb_spread:
    push ebx
    call P_Random
    mov ebx, eax
    call P_Random
    sub ebx, eax
    mov eax, ebx
    pop ebx
    ret

; cb_roll(mod, mul): eax = (P_Random() % mod + 1) * mul
cb_roll:
    call P_Random
    xor edx, edx
    div dword [esp+4]
    lea eax, [edx+1]
    imul eax, [esp+8]
    ret

; ---------------------------------------------------------------------------
; P_RecursiveSound(sector_t *sec, int soundblocks) - spec 06 §1
FUNC P_RecursiveSound
    PROLOGUE 4
    mov esi, [ebp+8]
    mov ebx, [ebp+12]
    lea ecx, [ebx+1]
    mov eax, [validcount]
    cmp [esi+sector_t.validcount], eax
    jne .go
    cmp [esi+sector_t.soundtraversed], ecx
    jle .done
.go:
    mov [esi+sector_t.validcount], eax
    mov [esi+sector_t.soundtraversed], ecx
    mov eax, [cb_soundtarget]
    mov [esi+sector_t.soundtarget], eax
    mov dword [ebp-4], 0
.loop:
    mov eax, [ebp-4]
    cmp eax, [esi+sector_t.linecount]
    jge .done
    inc dword [ebp-4]
    mov edx, [esi+sector_t.lines]
    mov edi, [edx+eax*4]
    test dword [edi+line_t.flags], ML_TWOSIDED
    jz .loop
    mov ecx, [edi+line_t.frontsector]
    mov edx, [edi+line_t.backsector]
    test edx, edx
    jz .loop
    ; opening (computed locally: noise doesn't set the global last opening)
    mov eax, [ecx+sector_t.ceilingheight]
    cmp eax, [edx+sector_t.ceilingheight]
    jl .t1
    mov eax, [edx+sector_t.ceilingheight]
.t1:
    mov ebx, [ecx+sector_t.floorheight]
    cmp ebx, [edx+sector_t.floorheight]
    jg .b1
    mov ebx, [edx+sector_t.floorheight]
.b1:
    sub eax, ebx
    test eax, eax
    jle .loop
    mov eax, edx                ; other = back if front == sec
    cmp ecx, esi
    je .o1
    mov eax, ecx
.o1:
    mov ebx, [ebp+12]
    test dword [edi+line_t.flags], ML_SOUNDBLOCK
    jz .noblk
    test ebx, ebx
    jnz .loop
    ccall P_RecursiveSound, eax, 1
    jmp .loop
.noblk:
    ccall P_RecursiveSound, eax, ebx
    jmp .loop
.done:
    EPILOGUE

; P_NoiseAlert(mobj_t *target, mobj_t *emmiter)
FUNC P_NoiseAlert
    mov eax, [esp+4]
    mov [cb_soundtarget], eax
    inc dword [validcount]
    mov eax, [esp+8]
    mov eax, [eax+mobj_t.subsector]
    mov eax, [eax+subsector_t.sector]
    ccall P_RecursiveSound, eax, 0
    ret

; ---------------------------------------------------------------------------
; P_CheckMeleeRange(actor) - spec 06 §3.1
FUNC P_CheckMeleeRange
    PROLOGUE
    mov esi, [ebp+8]
    mov edi, [esi+mobj_t.target]
    xor eax, eax
    test edi, edi
    jz .ret
    mov eax, [edi+mobj_t.x]
    sub eax, [esi+mobj_t.x]
    mov edx, [edi+mobj_t.y]
    sub edx, [esi+mobj_t.y]
    ccall P_AproxDistance, eax, edx
    mov ecx, [edi+mobj_t.info]
    mov edx, [ecx+mobjinfo_t.radius]
    add edx, MELEERANGE-20*FRACUNIT
    cmp dword [gameversion], exe_doom_1_2
    jne .r
    mov edx, MELEERANGE                     ; 16.5.3
.r:
    cmp eax, edx
    jge .no
    ccall P_CheckSight, esi, edi
    test eax, eax
    setnz al
    movzx eax, al
    jmp .ret
.no:
    xor eax, eax
.ret:
    EPILOGUE

; P_CheckMissileRange(actor) - spec 06 §3.2
FUNC P_CheckMissileRange
    PROLOGUE
    mov esi, [ebp+8]
    mov edi, [esi+mobj_t.target]
    ccall P_CheckSight, esi, edi
    test eax, eax
    jz .no
    test dword [esi+mobj_t.flags], MF_JUSTHIT
    jz .a
    and dword [esi+mobj_t.flags], ~MF_JUSTHIT
    mov eax, 1
    jmp .ret
.a:
    cmp dword [esi+mobj_t.reactiontime], 0
    jne .no
    mov eax, [esi+mobj_t.x]
    sub eax, [edi+mobj_t.x]
    mov edx, [esi+mobj_t.y]
    sub edx, [edi+mobj_t.y]
    ccall P_AproxDistance, eax, edx
    sub eax, 64*FRACUNIT
    mov ecx, [esi+mobj_t.info]
    cmp dword [ecx+mobjinfo_t.meleestate], 0
    jne .b
    sub eax, 128*FRACUNIT
.b:
    sar eax, 16
    mov edx, [esi+mobj_t.type]
    cmp edx, MT_ARCH_VILE
    jne .c
    cmp eax, 14*64
    jg .no
.c:
    cmp edx, MT_REVENANT
    jne .d
    cmp eax, 196
    jl .no
    sar eax, 1
.d:
    cmp edx, MT_CYBERDEMON
    je .h
    cmp edx, MT_SPIDER_MASTERMIND
    je .h
    cmp edx, MT_LOST_SOUL
    jne .e
.h:
    sar eax, 1
.e:
    cmp eax, 200
    jle .f
    mov eax, 200
.f:
    cmp edx, MT_CYBERDEMON
    jne .g
    cmp eax, 160
    jle .g
    mov eax, 160
.g:
    mov ebx, eax
    call P_Random
    cmp eax, ebx
    jl .no
    mov eax, 1
    jmp .ret
.no:
    xor eax, eax
.ret:
    EPILOGUE

; ---------------------------------------------------------------------------
; P_Move(actor) - spec 06 §4.1
FUNC P_Move
    PROLOGUE 4
    mov esi, [ebp+8]
    mov ebx, [esi+mobj_t.movedir]
    cmp ebx, DI_NODIR
    je .false
    cmp ebx, 8
    jb .ok
    ccall I_Error, cb_str_weird
.ok:
    mov ecx, [esi+mobj_t.info]
    mov ecx, [ecx+mobjinfo_t.speed]
    mov eax, [cb_xspeed+ebx*4]
    imul eax, ecx
    add eax, [esi+mobj_t.x]
    mov edx, [cb_yspeed+ebx*4]
    imul edx, ecx
    add edx, [esi+mobj_t.y]
    ccall P_TryMove, esi, eax, edx
    test eax, eax
    jnz .moved
    test dword [esi+mobj_t.flags], MF_FLOAT
    jz .nofloat
    cmp dword [floatok], 0
    je .nofloat
    mov eax, [esi+mobj_t.z]
    cmp eax, [tmfloorz]
    jge .down
    add eax, FLOATSPEED
    jmp .setz
.down:
    sub eax, FLOATSPEED
.setz:
    mov [esi+mobj_t.z], eax
    or dword [esi+mobj_t.flags], MF_INFLOAT
    mov eax, 1
    jmp .ret
.nofloat:
    cmp dword [numspechit], 0
    je .false
    mov dword [esi+mobj_t.movedir], DI_NODIR
    mov dword [ebp-4], 0
.uloop:                                 ; while (numspechit--)
    mov eax, [numspechit]
    lea edx, [eax-1]
    mov [numspechit], edx
    test eax, eax
    jle .udone
    mov ecx, [spechit+edx*4]
    ccall P_UseSpecialLine, esi, ecx, 0
    test eax, eax
    jz .uloop
    mov dword [ebp-4], 1
    jmp .uloop
.udone:
    mov eax, [ebp-4]
    jmp .ret
.moved:
    and dword [esi+mobj_t.flags], ~MF_INFLOAT
    test dword [esi+mobj_t.flags], MF_FLOAT
    jnz .t
    mov eax, [esi+mobj_t.floorz]
    mov [esi+mobj_t.z], eax
.t:
    mov eax, 1
    jmp .ret
.false:
    xor eax, eax
.ret:
    EPILOGUE

; P_TryWalk(actor) - spec 06 §4.2
FUNC P_TryWalk
    push esi
    mov esi, [esp+8]
    ccall P_Move, esi
    test eax, eax
    jz .r
    call P_Random
    and eax, 15
    mov [esi+mobj_t.movecount], eax
    mov eax, 1
.r:
    pop esi
    ret

; P_NewChaseDir(actor) - spec 06 §4.3
; locals: d1 -4, d2 -8, olddir -12, turnaround -16, deltax -20, deltay -24
FUNC P_NewChaseDir
    PROLOGUE 24
    mov esi, [ebp+8]
    mov edi, [esi+mobj_t.target]
    test edi, edi
    jnz .ok
    ccall I_Error, cb_str_nochase
.ok:
    mov eax, [esi+mobj_t.movedir]
    mov [ebp-12], eax
    mov eax, [cb_opposite+eax*4]
    mov [ebp-16], eax
    mov eax, [edi+mobj_t.x]
    sub eax, [esi+mobj_t.x]
    mov [ebp-20], eax
    mov edx, [edi+mobj_t.y]
    sub edx, [esi+mobj_t.y]
    mov [ebp-24], edx
    mov ecx, DI_NODIR
    cmp eax, 10*FRACUNIT
    jle .x1
    xor ecx, ecx                ; east
    jmp .x2
.x1:
    cmp eax, -10*FRACUNIT
    jge .x2
    mov ecx, 4                  ; west
.x2:
    mov [ebp-4], ecx
    mov ecx, DI_NODIR
    cmp edx, -10*FRACUNIT
    jge .y1
    mov ecx, 6                  ; south
    jmp .y2
.y1:
    cmp edx, 10*FRACUNIT
    jle .y2
    mov ecx, 2                  ; north
.y2:
    mov [ebp-8], ecx
    ; 1. diagonal
    cmp dword [ebp-4], DI_NODIR
    je .straight
    cmp ecx, DI_NODIR
    je .straight
    xor ecx, ecx
    test edx, edx
    jns .dy
    mov ecx, 2
.dy:
    test eax, eax
    jle .dx
    inc ecx
.dx:
    mov ecx, [cb_diags+ecx*4]
    mov [esi+mobj_t.movedir], ecx
    cmp ecx, [ebp-16]
    je .straight
    ccall P_TryWalk, esi
    test eax, eax
    jnz .done
.straight:
    ; 2. straight: one draw always
    call P_Random
    cmp eax, 200
    jg .swap
    mov eax, [ebp-24]
    cdq
    xor eax, edx
    sub eax, edx
    mov ecx, [ebp-20]
    mov edx, ecx
    sar edx, 31
    xor ecx, edx
    sub ecx, edx
    cmp eax, ecx
    jle .noswap
.swap:
    mov eax, [ebp-4]
    mov ecx, [ebp-8]
    mov [ebp-4], ecx
    mov [ebp-8], eax
.noswap:
    mov eax, [ebp-16]
    cmp [ebp-4], eax
    jne .n1
    mov dword [ebp-4], DI_NODIR
.n1:
    cmp [ebp-8], eax
    jne .n2
    mov dword [ebp-8], DI_NODIR
.n2:
    mov eax, [ebp-4]
    cmp eax, DI_NODIR
    je .n3
    mov [esi+mobj_t.movedir], eax
    ccall P_TryWalk, esi
    test eax, eax
    jnz .done
.n3:
    mov eax, [ebp-8]
    cmp eax, DI_NODIR
    je .n4
    mov [esi+mobj_t.movedir], eax
    ccall P_TryWalk, esi
    test eax, eax
    jnz .done
.n4:
    ; 3. old way
    mov eax, [ebp-12]
    cmp eax, DI_NODIR
    je .n5
    mov [esi+mobj_t.movedir], eax
    ccall P_TryWalk, esi
    test eax, eax
    jnz .done
.n5:
    ; 4. any way
    call P_Random
    test eax, 1
    jz .downdirs
    xor ebx, ebx
.up:
    cmp ebx, [ebp-16]
    je .upn
    mov [esi+mobj_t.movedir], ebx
    ccall P_TryWalk, esi
    test eax, eax
    jnz .done
.upn:
    inc ebx
    cmp ebx, 7
    jle .up
    jmp .back
.downdirs:
    mov ebx, 7
.dn:
    cmp ebx, [ebp-16]
    je .dnn
    mov [esi+mobj_t.movedir], ebx
    ccall P_TryWalk, esi
    test eax, eax
    jnz .done
.dnn:
    dec ebx
    jns .dn
.back:
    ; 5. back
    mov eax, [ebp-16]
    cmp eax, DI_NODIR
    je .none
    mov [esi+mobj_t.movedir], eax
    ccall P_TryWalk, esi
    test eax, eax
    jnz .done
.none:
    mov dword [esi+mobj_t.movedir], DI_NODIR
.done:
    EPILOGUE

; ---------------------------------------------------------------------------
; P_LookForPlayers(actor, allaround) - spec 06 §2.1
FUNC P_LookForPlayers
    PROLOGUE 8
    mov esi, [ebp+8]
    mov dword [ebp-4], 0
    mov eax, [esi+mobj_t.lastlook]
    dec eax
    and eax, 3
    mov [ebp-8], eax
    jmp .body
.next:
    mov eax, [esi+mobj_t.lastlook]
    inc eax
    and eax, 3
    mov [esi+mobj_t.lastlook], eax
.body:
    mov ebx, [esi+mobj_t.lastlook]
    cmp dword [playeringame+ebx*4], 0
    je .next
    mov eax, [ebp-4]
    inc dword [ebp-4]
    cmp eax, 2
    je .fail
    cmp ebx, [ebp-8]
    je .fail
    imul edi, ebx, player_t_size
    add edi, players
    cmp dword [edi+player_t.health], 0
    jle .next
    mov edi, [edi+player_t.mo]
    ccall P_CheckSight, esi, edi
    test eax, eax
    jz .next
    cmp dword [ebp+12], 0
    jne .found
    ccall R_PointToAngle2, dword [esi+mobj_t.x], dword [esi+mobj_t.y], dword [edi+mobj_t.x], dword [edi+mobj_t.y]
    sub eax, [esi+mobj_t.angle]
    cmp eax, ANG90
    jbe .found
    cmp eax, ANG270
    jae .found
    mov eax, [edi+mobj_t.x]
    sub eax, [esi+mobj_t.x]
    mov edx, [edi+mobj_t.y]
    sub edx, [esi+mobj_t.y]
    ccall P_AproxDistance, eax, edx
    cmp eax, MELEERANGE
    jg .next
.found:
    mov [esi+mobj_t.target], edi
    mov eax, 1
    jmp .ret
.fail:
    xor eax, eax
.ret:
    EPILOGUE

; cb_othersalive(mo): eax = 1 if another mobj of the same type has health > 0
cb_othersalive:
    push esi
    push edi
    mov esi, [esp+12]
    mov edi, [thinkercap+thinker_t.next]
.l:
    cmp edi, thinkercap
    je .none
    cmp dword [edi+thinker_t.function], P_MobjThinker
    jne .n
    cmp edi, esi
    je .n
    mov eax, [edi+mobj_t.type]
    cmp eax, [esi+mobj_t.type]
    jne .n
    cmp dword [edi+mobj_t.health], 0
    jle .n
    mov eax, 1
    jmp .r
.n:
    mov edi, [edi+thinker_t.next]
    jmp .l
.none:
    xor eax, eax
.r:
    pop edi
    pop esi
    ret

; A_KeenDie(mo) - spec 06 §7.1
FUNC A_KeenDie
    PROLOGUE
    mov esi, [ebp+8]
    ccall A_Fall, esi
    ccall cb_othersalive, esi
    test eax, eax
    jnz .ret
    mov dword [cb_junkline+line_t.tag], 666
    ccall EV_DoDoor, cb_junkline, CB_DOOR_OPEN
.ret:
    EPILOGUE

; ---------------------------------------------------------------------------
; A_Look(actor) - spec 06 §2
FUNC A_Look
    PROLOGUE
    mov esi, [ebp+8]
    mov dword [esi+mobj_t.threshold], 0
    mov eax, [esi+mobj_t.subsector]
    mov eax, [eax+subsector_t.sector]
    mov edi, [eax+sector_t.soundtarget]
    test edi, edi
    jz .look
    test dword [edi+mobj_t.flags], MF_SHOOTABLE
    jz .look
    mov [esi+mobj_t.target], edi
    test dword [esi+mobj_t.flags], MF_AMBUSH
    jz .seeyou
    ccall P_CheckSight, esi, edi
    test eax, eax
    jnz .seeyou
.look:
    ccall P_LookForPlayers, esi, 0
    test eax, eax
    jz .ret
.seeyou:
    mov ecx, [esi+mobj_t.info]
    mov ebx, [ecx+mobjinfo_t.seesound]
    test ebx, ebx
    jz .state
    cmp ebx, sfx_posit1
    jb .c2
    cmp ebx, sfx_posit3
    ja .c2
    call P_Random
    xor edx, edx
    mov ecx, 3
    div ecx
    lea ebx, [edx+sfx_posit1]
    jmp .snd
.c2:
    cmp ebx, sfx_bgsit1
    jb .snd
    cmp ebx, sfx_bgsit2
    ja .snd
    call P_Random
    and eax, 1
    lea ebx, [eax+sfx_bgsit1]
.snd:
    mov eax, esi
    cmp dword [esi+mobj_t.type], MT_SPIDER_MASTERMIND
    je .full
    cmp dword [esi+mobj_t.type], MT_CYBERDEMON
    jne .play
.full:
    xor eax, eax
.play:
    ccall S_StartSound, eax, ebx
.state:
    mov ecx, [esi+mobj_t.info]
    ccall P_SetMobjState, esi, dword [ecx+mobjinfo_t.seestate]
.ret:
    EPILOGUE

; A_Chase(actor) - spec 06 §5
FUNC A_Chase
    PROLOGUE
    mov esi, [ebp+8]
    cmp dword [esi+mobj_t.reactiontime], 0
    je .1
    dec dword [esi+mobj_t.reactiontime]
.1:
    cmp dword [esi+mobj_t.threshold], 0
    je .2
    cmp dword [gameversion], exe_doom_1_2
    je .dec
    mov eax, [esi+mobj_t.target]
    test eax, eax
    jz .zero
    cmp dword [eax+mobj_t.health], 0
    jg .dec
.zero:
    mov dword [esi+mobj_t.threshold], 0
    jmp .2
.dec:
    dec dword [esi+mobj_t.threshold]
.2:
    mov eax, [esi+mobj_t.movedir]
    cmp eax, 8
    jge .3
    and dword [esi+mobj_t.angle], 0xE0000000
    mov edx, [esi+mobj_t.angle]
    shl eax, 29
    sub edx, eax
    test edx, edx
    jz .3
    jg .cw
    add dword [esi+mobj_t.angle], ANG45
    jmp .3
.cw:
    sub dword [esi+mobj_t.angle], ANG45
.3:
    mov edi, [esi+mobj_t.target]
    test edi, edi
    jz .look
    test dword [edi+mobj_t.flags], MF_SHOOTABLE
    jnz .4
.look:
    ccall P_LookForPlayers, esi, 1
    test eax, eax
    jnz .ret
    mov ecx, [esi+mobj_t.info]
    ccall P_SetMobjState, esi, dword [ecx+mobjinfo_t.spawnstate]
    jmp .ret
.4:
    test dword [esi+mobj_t.flags], MF_JUSTATTACKED
    jz .5
    and dword [esi+mobj_t.flags], ~MF_JUSTATTACKED
    cmp dword [gameskill], sk_nightmare
    je .ret
    cmp dword [fastparm], 0
    jne .ret
    ccall P_NewChaseDir, esi
    jmp .ret
.5:
    mov ecx, [esi+mobj_t.info]
    cmp dword [ecx+mobjinfo_t.meleestate], 0
    je .6
    ccall P_CheckMeleeRange, esi
    test eax, eax
    jz .6
    mov ecx, [esi+mobj_t.info]
    mov eax, [ecx+mobjinfo_t.attacksound]
    test eax, eax
    jz .5b
    ccall S_StartSound, esi, eax
.5b:
    mov ecx, [esi+mobj_t.info]
    ccall P_SetMobjState, esi, dword [ecx+mobjinfo_t.meleestate]
    jmp .ret
.6:
    mov ecx, [esi+mobj_t.info]
    cmp dword [ecx+mobjinfo_t.missilestate], 0
    je .7
    cmp dword [gameskill], sk_nightmare
    jge .6a
    cmp dword [fastparm], 0
    jne .6a
    cmp dword [esi+mobj_t.movecount], 0
    jne .7
.6a:
    ccall P_CheckMissileRange, esi
    test eax, eax
    jz .7
    mov ecx, [esi+mobj_t.info]
    ccall P_SetMobjState, esi, dword [ecx+mobjinfo_t.missilestate]
    or dword [esi+mobj_t.flags], MF_JUSTATTACKED
    jmp .ret
.7:
    cmp dword [netgame], 0
    je .8
    cmp dword [esi+mobj_t.threshold], 0
    jne .8
    ccall P_CheckSight, esi, dword [esi+mobj_t.target]
    test eax, eax
    jnz .8
    ccall P_LookForPlayers, esi, 1
    test eax, eax
    jnz .ret
.8:
    dec dword [esi+mobj_t.movecount]
    js .nd
    ccall P_Move, esi
    test eax, eax
    jnz .9
.nd:
    ccall P_NewChaseDir, esi
.9:
    mov ecx, [esi+mobj_t.info]
    mov ebx, [ecx+mobjinfo_t.activesound]
    test ebx, ebx
    jz .ret
    call P_Random
    cmp eax, 3
    jge .ret
    ccall S_StartSound, esi, ebx
.ret:
    EPILOGUE

; A_FaceTarget(actor) - spec 06 §6.1
FUNC A_FaceTarget
    PROLOGUE
    mov esi, [ebp+8]
    mov edi, [esi+mobj_t.target]
    test edi, edi
    jz .ret
    and dword [esi+mobj_t.flags], ~MF_AMBUSH
    ccall R_PointToAngle2, dword [esi+mobj_t.x], dword [esi+mobj_t.y], dword [edi+mobj_t.x], dword [edi+mobj_t.y]
    mov [esi+mobj_t.angle], eax
    test dword [edi+mobj_t.flags], MF_SHADOW
    jz .ret
    call cb_spread
    shl eax, 21
    add [esi+mobj_t.angle], eax
.ret:
    EPILOGUE

; ---------------------------------------------------------------------------
; cb_monbullet(actor, angle, slope): spread 20, damage roll 5x3, fire
cb_monbullet:
    PROLOGUE
    call cb_spread
    shl eax, 20
    mov ebx, [ebp+12]
    add ebx, eax
    ccall cb_roll, 5, 3
    ccall P_LineAttack, dword [ebp+8], ebx, MISSILERANGE, dword [ebp+16], eax
    EPILOGUE

; A_PosAttack - zombieman
FUNC A_PosAttack
    PROLOGUE
    mov esi, [ebp+8]
    cmp dword [esi+mobj_t.target], 0
    je .ret
    ccall A_FaceTarget, esi
    mov edi, [esi+mobj_t.angle]
    ccall P_AimLineAttack, esi, edi, MISSILERANGE
    mov ebx, eax
    ccall S_StartSound, esi, sfx_pistol
    ccall cb_monbullet, esi, edi, ebx
.ret:
    EPILOGUE

; A_SPosAttack - shotgun guy: 3 bullets
FUNC A_SPosAttack
    PROLOGUE 4
    mov esi, [ebp+8]
    cmp dword [esi+mobj_t.target], 0
    je .ret
    ccall S_StartSound, esi, sfx_shotgn
    ccall A_FaceTarget, esi
    mov edi, [esi+mobj_t.angle]
    ccall P_AimLineAttack, esi, edi, MISSILERANGE
    mov ebx, eax
    mov dword [ebp-4], 3
.l:
    ccall cb_monbullet, esi, edi, ebx
    dec dword [ebp-4]
    jnz .l
.ret:
    EPILOGUE

; A_CPosAttack - chaingunner / SS: 1 bullet
FUNC A_CPosAttack
    PROLOGUE
    mov esi, [ebp+8]
    cmp dword [esi+mobj_t.target], 0
    je .ret
    ccall S_StartSound, esi, sfx_shotgn
    ccall A_FaceTarget, esi
    mov edi, [esi+mobj_t.angle]
    ccall P_AimLineAttack, esi, edi, MISSILERANGE
    ccall cb_monbullet, esi, edi, eax
.ret:
    EPILOGUE

; cb_refire(actor, chance)
cb_refire:
    PROLOGUE
    mov esi, [ebp+8]
    ccall A_FaceTarget, esi
    call P_Random
    cmp eax, [ebp+12]
    jl .ret
    mov edi, [esi+mobj_t.target]
    test edi, edi
    jz .see
    cmp dword [edi+mobj_t.health], 0
    jle .see
    ccall P_CheckSight, esi, edi
    test eax, eax
    jnz .ret
.see:
    mov ecx, [esi+mobj_t.info]
    ccall P_SetMobjState, esi, dword [ecx+mobjinfo_t.seestate]
.ret:
    EPILOGUE

FUNC A_CPosRefire
    mov eax, [esp+4]
    ccall cb_refire, eax, 40
    ret

FUNC A_SpidRefire
    mov eax, [esp+4]
    ccall cb_refire, eax, 10
    ret

; cb_facemissile(actor, type): if target: face, launch
cb_facemissile:
    push esi
    mov esi, [esp+8]
    cmp dword [esi+mobj_t.target], 0
    je .r
    ccall A_FaceTarget, esi
    mov eax, [esp+12]
    ccall P_SpawnMissile, esi, dword [esi+mobj_t.target], eax
.r:
    pop esi
    ret

FUNC A_BspiAttack
    mov eax, [esp+4]
    ccall cb_facemissile, eax, MT_ARACHNOTRON_SHOT
    ret

FUNC A_CyberAttack
    mov eax, [esp+4]
    ccall cb_facemissile, eax, MT_ROCKET
    ret

; cb_meleeattack(actor, face, sound, mod, mul, missiletype)
; spec 06 §6.3 imp, cacodemon, baron (sound before the roll)
cb_meleeattack:
    PROLOGUE
    mov esi, [ebp+8]
    mov edi, [esi+mobj_t.target]
    test edi, edi
    jz .ret
    cmp dword [ebp+12], 0
    je .nf
    ccall A_FaceTarget, esi
.nf:
    ccall P_CheckMeleeRange, esi
    test eax, eax
    jz .missile
    mov eax, [ebp+16]
    test eax, eax
    jz .ns
    ccall S_StartSound, esi, eax
.ns:
    ccall cb_roll, dword [ebp+20], dword [ebp+24]
    ccall P_DamageMobj, dword [esi+mobj_t.target], esi, esi, eax
    jmp .ret
.missile:
    mov eax, [ebp+28]
    test eax, eax
    jz .ret
    ccall P_SpawnMissile, esi, dword [esi+mobj_t.target], eax
.ret:
    EPILOGUE

FUNC A_TroopAttack
    mov eax, [esp+4]
    ccall cb_meleeattack, eax, 1, sfx_claw, 8, 3, MT_IMP_SHOT
    ret

FUNC A_SargAttack
    PROLOGUE
    mov esi, [ebp+8]
    cmp dword [gameversion], exe_doom_1_2
    je .old
    ccall cb_meleeattack, esi, 1, 0, 10, 4, 0
    jmp .ret
.old:                                   ; 16.5.5: version 1.2 bite
    cmp dword [esi+mobj_t.target], 0
    je .ret
    ccall A_FaceTarget, esi
    ccall cb_roll, 10, 4
    ccall P_LineAttack, esi, dword [esi+mobj_t.angle], MELEERANGE, 0, eax
.ret:
    EPILOGUE

FUNC A_HeadAttack
    mov eax, [esp+4]
    ccall cb_meleeattack, eax, 1, 0, 6, 10, MT_CACODEMON_SHOT
    ret

FUNC A_BruisAttack
    mov eax, [esp+4]
    ccall cb_meleeattack, eax, 0, sfx_claw, 8, 10, MT_BARON_SHOT
    ret

; A_SkelMissile - spec 06 §6.4 launch
FUNC A_SkelMissile
    PROLOGUE
    mov esi, [ebp+8]
    cmp dword [esi+mobj_t.target], 0
    je .ret
    ccall A_FaceTarget, esi
    add dword [esi+mobj_t.z], 16*FRACUNIT
    ccall P_SpawnMissile, esi, dword [esi+mobj_t.target], MT_REVENANT_MISSILE
    sub dword [esi+mobj_t.z], 16*FRACUNIT
    test eax, eax
    jz .ret
    mov ecx, [eax+mobj_t.momx]
    add [eax+mobj_t.x], ecx
    mov ecx, [eax+mobj_t.momy]
    add [eax+mobj_t.y], ecx
    mov ecx, [esi+mobj_t.target]
    mov [eax+mobj_t.tracer], ecx
.ret:
    EPILOGUE

; A_Tracer - spec 06 §6.4 in flight
FUNC A_Tracer
    PROLOGUE
    mov esi, [ebp+8]
    test dword [gametic], 3
    jnz .ret
    ccall P_SpawnPuff, dword [esi+mobj_t.x], dword [esi+mobj_t.y], dword [esi+mobj_t.z]
    mov eax, [esi+mobj_t.x]
    sub eax, [esi+mobj_t.momx]
    mov edx, [esi+mobj_t.y]
    sub edx, [esi+mobj_t.momy]
    ccall P_SpawnMobj, eax, edx, dword [esi+mobj_t.z], MT_SMOKE
    mov ebx, eax
    call P_Random                       ; draw even if the spawn is a stub
    test ebx, ebx
    jz .nosmoke
    mov dword [ebx+mobj_t.momz], FRACUNIT
    and eax, 3
    sub [ebx+mobj_t.tics], eax
    cmp dword [ebx+mobj_t.tics], 1
    jge .nosmoke
    mov dword [ebx+mobj_t.tics], 1
.nosmoke:
    mov edi, [esi+mobj_t.tracer]
    test edi, edi
    jz .ret
    cmp dword [edi+mobj_t.health], 0
    jle .ret
    ccall R_PointToAngle2, dword [esi+mobj_t.x], dword [esi+mobj_t.y], dword [edi+mobj_t.x], dword [edi+mobj_t.y]
    mov edx, [esi+mobj_t.angle]
    cmp eax, edx
    je .mom
    mov ecx, eax
    sub ecx, edx
    cmp ecx, 0x80000000
    jbe .ccw
    sub edx, TRACEANGLE
    mov ecx, eax
    sub ecx, edx
    cmp ecx, 0x80000000
    jae .st
    mov edx, eax
    jmp .st
.ccw:
    add edx, TRACEANGLE
    mov ecx, eax
    sub ecx, edx
    cmp ecx, 0x80000000
    jbe .st
    mov edx, eax
.st:
    mov [esi+mobj_t.angle], edx
.mom:
    mov ebx, edx
    shr ebx, ANGLETOFINESHIFT
    mov ecx, [esi+mobj_t.info]
    mov ecx, [ecx+mobjinfo_t.speed]
    mov eax, ecx
    imul dword [finecosine+ebx*4]
    shrd eax, edx, 16
    mov [esi+mobj_t.momx], eax
    mov eax, ecx
    imul dword [finesine+ebx*4]
    shrd eax, edx, 16
    mov [esi+mobj_t.momy], eax
    mov eax, [edi+mobj_t.x]
    sub eax, [esi+mobj_t.x]
    mov edx, [edi+mobj_t.y]
    sub edx, [esi+mobj_t.y]
    ccall P_AproxDistance, eax, edx
    mov ecx, [esi+mobj_t.info]
    cdq
    idiv dword [ecx+mobjinfo_t.speed]
    cmp eax, 1
    jge .d1
    mov eax, 1
.d1:
    mov ecx, eax
    mov eax, [edi+mobj_t.z]
    add eax, 40*FRACUNIT
    sub eax, [esi+mobj_t.z]
    cdq
    idiv ecx
    cmp eax, [esi+mobj_t.momz]
    jge .up
    sub dword [esi+mobj_t.momz], FRACUNIT/8
    jmp .ret
.up:
    add dword [esi+mobj_t.momz], FRACUNIT/8
.ret:
    EPILOGUE

FUNC A_SkelWhoosh
    push esi
    mov esi, [esp+8]
    cmp dword [esi+mobj_t.target], 0
    je .r
    ccall A_FaceTarget, esi
    ccall S_StartSound, esi, sfx_skeswg
.r:
    pop esi
    ret

; A_SkelFist: roll, then sound, then damage
FUNC A_SkelFist
    PROLOGUE
    mov esi, [ebp+8]
    cmp dword [esi+mobj_t.target], 0
    je .ret
    ccall A_FaceTarget, esi
    ccall P_CheckMeleeRange, esi
    test eax, eax
    jz .ret
    ccall cb_roll, 10, 6
    mov ebx, eax
    ccall S_StartSound, esi, sfx_skepch
    ccall P_DamageMobj, dword [esi+mobj_t.target], esi, esi, ebx
.ret:
    EPILOGUE

; ---------------------------------------------------------------------------
; PIT_VileCheck(thing) - spec 06 §6.6 raising the dead
FUNC PIT_VileCheck
    PROLOGUE
    mov esi, [ebp+8]
    mov eax, 1
    test dword [esi+mobj_t.flags], MF_CORPSE
    jz .ret
    cmp dword [esi+mobj_t.tics], -1
    jne .ret
    mov ecx, [esi+mobj_t.info]
    cmp dword [ecx+mobjinfo_t.raisestate], 0
    je .ret
    mov edx, [ecx+mobjinfo_t.radius]
    add edx, [mobjinfo+MT_ARCH_VILE*mobjinfo_t_size+mobjinfo_t.radius]
    mov ecx, [esi+mobj_t.x]
    sub ecx, [cb_viletryx]
    mov ebx, ecx
    sar ebx, 31
    xor ecx, ebx
    sub ecx, ebx
    cmp ecx, edx
    jg .ret
    mov ecx, [esi+mobj_t.y]
    sub ecx, [cb_viletryy]
    mov ebx, ecx
    sar ebx, 31
    xor ecx, ebx
    sub ecx, ebx
    cmp ecx, edx
    jg .ret
    mov [cb_corpsehit], esi
    mov dword [esi+mobj_t.momx], 0
    mov dword [esi+mobj_t.momy], 0
    shl dword [esi+mobj_t.height], 2
    ccall P_CheckPosition, esi, dword [esi+mobj_t.x], dword [esi+mobj_t.y]
    sar dword [esi+mobj_t.height], 2
    test eax, eax
    setz al
    movzx eax, al
.ret:
    EPILOGUE

; A_VileChase(actor); locals xl -4, xh -8, yl -12, yh -16
FUNC A_VileChase
    PROLOGUE 16
    mov esi, [ebp+8]
    mov ebx, [esi+mobj_t.movedir]
    cmp ebx, DI_NODIR
    je .chase
    mov ecx, [esi+mobj_t.info]
    mov ecx, [ecx+mobjinfo_t.speed]
    mov eax, [cb_xspeed+ebx*4]
    imul eax, ecx
    add eax, [esi+mobj_t.x]
    mov [cb_viletryx], eax
    mov edx, [cb_yspeed+ebx*4]
    imul edx, ecx
    add edx, [esi+mobj_t.y]
    mov [cb_viletryy], edx
    sub eax, [bmaporgx]
    lea ecx, [eax-MAXRADIUS*2]
    sar ecx, MAPBLOCKSHIFT
    mov [ebp-4], ecx
    lea ecx, [eax+MAXRADIUS*2]
    sar ecx, MAPBLOCKSHIFT
    mov [ebp-8], ecx
    sub edx, [bmaporgy]
    lea ecx, [edx-MAXRADIUS*2]
    sar ecx, MAPBLOCKSHIFT
    mov [ebp-12], ecx
    lea ecx, [edx+MAXRADIUS*2]
    sar ecx, MAPBLOCKSHIFT
    mov [ebp-16], ecx
    mov [cb_vileobj], esi
    mov ebx, [ebp-4]
.bx:
    cmp ebx, [ebp-8]
    jg .chase
    mov edi, [ebp-12]
.by:
    cmp edi, [ebp-16]
    jg .nbx
    ccall P_BlockThingsIterator, ebx, edi, PIT_VileCheck
    test eax, eax
    jz .found
    inc edi
    jmp .by
.nbx:
    inc ebx
    jmp .bx
.found:
    mov edi, [cb_corpsehit]
    push dword [esi+mobj_t.target]
    mov [esi+mobj_t.target], edi
    ccall A_FaceTarget, esi
    pop dword [esi+mobj_t.target]
    ccall P_SetMobjState, esi, S_ARCH_VILE_HEAL_1
    ccall S_StartSound, edi, sfx_slop
    mov ebx, [edi+mobj_t.info]
    ccall P_SetMobjState, edi, dword [ebx+mobjinfo_t.raisestate]
    shl dword [edi+mobj_t.height], 2
    mov eax, [ebx+mobjinfo_t.flags]
    mov [edi+mobj_t.flags], eax
    mov eax, [ebx+mobjinfo_t.spawnhealth]
    mov [edi+mobj_t.health], eax
    mov dword [edi+mobj_t.target], 0
    jmp .ret
.chase:
    ccall A_Chase, esi
.ret:
    EPILOGUE

FUNC A_VileStart
    mov eax, [esp+4]
    ccall S_StartSound, eax, sfx_vilatk
    ret

FUNC A_StartFire
    push esi
    mov esi, [esp+8]
    ccall S_StartSound, esi, sfx_flamst
    ccall A_Fire, esi
    pop esi
    ret

FUNC A_FireCrackle
    push esi
    mov esi, [esp+8]
    ccall S_StartSound, esi, sfx_flame
    ccall A_Fire, esi
    pop esi
    ret

; A_Fire(actor): keep the fire in front of the victim
FUNC A_Fire
    PROLOGUE
    mov esi, [ebp+8]
    mov edi, [esi+mobj_t.tracer]
    test edi, edi
    jz .ret
    ccall P_CheckSight, dword [esi+mobj_t.target], edi
    test eax, eax
    jz .ret
    mov ebx, [edi+mobj_t.angle]
    shr ebx, ANGLETOFINESHIFT
    ccall P_UnsetThingPosition, esi
    mov eax, 24*FRACUNIT
    imul dword [finecosine+ebx*4]
    shrd eax, edx, 16
    add eax, [edi+mobj_t.x]
    mov [esi+mobj_t.x], eax
    mov eax, 24*FRACUNIT
    imul dword [finesine+ebx*4]
    shrd eax, edx, 16
    add eax, [edi+mobj_t.y]
    mov [esi+mobj_t.y], eax
    mov eax, [edi+mobj_t.z]
    mov [esi+mobj_t.z], eax
    ccall P_SetThingPosition, esi
.ret:
    EPILOGUE

; A_VileTarget: fire at (target x, target x) - original mistake kept
FUNC A_VileTarget
    PROLOGUE
    mov esi, [ebp+8]
    cmp dword [esi+mobj_t.target], 0
    je .ret
    ccall A_FaceTarget, esi
    mov edi, [esi+mobj_t.target]
    ccall P_SpawnMobj, dword [edi+mobj_t.x], dword [edi+mobj_t.x], dword [edi+mobj_t.z], MT_ARCH_VILE_FIRE
    test eax, eax
    jz .ret
    mov [esi+mobj_t.tracer], eax
    mov [eax+mobj_t.target], esi
    mov [eax+mobj_t.tracer], edi
    ccall A_Fire, eax
.ret:
    EPILOGUE

; A_VileAttack - the blast
FUNC A_VileAttack
    PROLOGUE
    mov esi, [ebp+8]
    cmp dword [esi+mobj_t.target], 0
    je .ret
    ccall A_FaceTarget, esi
    ccall P_CheckSight, esi, dword [esi+mobj_t.target]
    test eax, eax
    jz .ret
    ccall S_StartSound, esi, sfx_barexp
    ccall P_DamageMobj, dword [esi+mobj_t.target], esi, esi, 20
    mov edi, [esi+mobj_t.target]
    mov ecx, [edi+mobj_t.info]
    mov eax, 1000*FRACUNIT
    cdq
    idiv dword [ecx+mobjinfo_t.mass]
    mov [edi+mobj_t.momz], eax
    mov ebx, [esi+mobj_t.angle]
    shr ebx, ANGLETOFINESHIFT
    mov ecx, [esi+mobj_t.tracer]
    test ecx, ecx
    jz .ret
    mov eax, 24*FRACUNIT
    imul dword [finecosine+ebx*4]
    shrd eax, edx, 16
    mov edx, [edi+mobj_t.x]
    sub edx, eax
    mov [ecx+mobj_t.x], edx
    mov eax, 24*FRACUNIT
    imul dword [finesine+ebx*4]
    shrd eax, edx, 16
    mov edx, [edi+mobj_t.y]
    sub edx, eax
    mov [ecx+mobj_t.y], edx
    ccall P_RadiusAttack, ecx, esi, 70
.ret:
    EPILOGUE

; ---------------------------------------------------------------------------
; Mancubus - spec 06 §6.5
FUNC A_FatRaise
    push esi
    mov esi, [esp+8]
    ccall A_FaceTarget, esi
    ccall S_StartSound, esi, sfx_manatk
    pop esi
    ret

; cb_fatmissile(actor, delta, doturn)
cb_fatmissile:
    PROLOGUE
    mov esi, [ebp+8]
    mov eax, [esi+mobj_t.target]
    test eax, eax
    jnz .t
    mov eax, cb_nullmobj
.t:
    ccall P_SpawnMissile, esi, eax, MT_MANCUBUS_SHOT
    test eax, eax
    jz .ret
    cmp dword [ebp+16], 0
    je .ret
    mov edi, eax
    mov eax, [ebp+12]
    add [edi+mobj_t.angle], eax
    mov ebx, [edi+mobj_t.angle]
    shr ebx, ANGLETOFINESHIFT
    mov ecx, [edi+mobj_t.info]
    mov ecx, [ecx+mobjinfo_t.speed]
    mov eax, ecx
    imul dword [finecosine+ebx*4]
    shrd eax, edx, 16
    mov [edi+mobj_t.momx], eax
    mov eax, ecx
    imul dword [finesine+ebx*4]
    shrd eax, edx, 16
    mov [edi+mobj_t.momy], eax
.ret:
    EPILOGUE

FUNC A_FatAttack1
    push esi
    mov esi, [esp+8]
    ccall A_FaceTarget, esi
    add dword [esi+mobj_t.angle], FATSPREAD
    ccall cb_fatmissile, esi, 0, 0
    ccall cb_fatmissile, esi, FATSPREAD, 1
    pop esi
    ret

FUNC A_FatAttack2
    push esi
    mov esi, [esp+8]
    ccall A_FaceTarget, esi
    sub dword [esi+mobj_t.angle], FATSPREAD
    ccall cb_fatmissile, esi, 0, 0
    ccall cb_fatmissile, esi, -FATSPREAD*2, 1
    pop esi
    ret

FUNC A_FatAttack3
    push esi
    mov esi, [esp+8]
    ccall A_FaceTarget, esi
    ccall cb_fatmissile, esi, -(FATSPREAD/2), 1
    ccall cb_fatmissile, esi, FATSPREAD/2, 1
    pop esi
    ret

; ---------------------------------------------------------------------------
; A_SkullAttack - spec 06 §6.7
FUNC A_SkullAttack
    PROLOGUE
    mov esi, [ebp+8]
    mov edi, [esi+mobj_t.target]
    test edi, edi
    jz .ret
    or dword [esi+mobj_t.flags], MF_SKULLFLY
    mov ecx, [esi+mobj_t.info]
    ccall S_StartSound, esi, dword [ecx+mobjinfo_t.attacksound]
    ccall A_FaceTarget, esi
    mov ebx, [esi+mobj_t.angle]
    shr ebx, ANGLETOFINESHIFT
    mov eax, SKULLSPEED
    imul dword [finecosine+ebx*4]
    shrd eax, edx, 16
    mov [esi+mobj_t.momx], eax
    mov eax, SKULLSPEED
    imul dword [finesine+ebx*4]
    shrd eax, edx, 16
    mov [esi+mobj_t.momy], eax
    mov eax, [edi+mobj_t.x]
    sub eax, [esi+mobj_t.x]
    mov edx, [edi+mobj_t.y]
    sub edx, [esi+mobj_t.y]
    ccall P_AproxDistance, eax, edx
    cdq
    mov ecx, SKULLSPEED
    idiv ecx
    cmp eax, 1
    jge .d
    mov eax, 1
.d:
    mov ecx, eax
    mov eax, [edi+mobj_t.height]
    sar eax, 1
    add eax, [edi+mobj_t.z]
    sub eax, [esi+mobj_t.z]
    cdq
    idiv ecx
    mov [esi+mobj_t.momz], eax
.ret:
    EPILOGUE

; A_PainShootSkull(actor, angle) - spec 06 §6.8; locals x -4, y -8
FUNC A_PainShootSkull
    PROLOGUE 8
    mov esi, [ebp+8]
    xor ebx, ebx
    mov edi, [thinkercap+thinker_t.next]
.l:
    cmp edi, thinkercap
    je .c
    cmp dword [edi+thinker_t.function], P_MobjThinker
    jne .n
    cmp dword [edi+mobj_t.type], MT_LOST_SOUL
    jne .n
    inc ebx
.n:
    mov edi, [edi+thinker_t.next]
    jmp .l
.c:
    cmp ebx, 20
    jg .ret
    mov ebx, [ebp+12]
    shr ebx, ANGLETOFINESHIFT
    mov ecx, [esi+mobj_t.info]
    mov eax, [ecx+mobjinfo_t.radius]
    add eax, [mobjinfo+MT_LOST_SOUL*mobjinfo_t_size+mobjinfo_t.radius]
    imul eax, eax, 3
    cdq
    sub eax, edx
    sar eax, 1
    add eax, 4*FRACUNIT
    mov edi, eax                ; prestep
    imul dword [finecosine+ebx*4]
    shrd eax, edx, 16
    add eax, [esi+mobj_t.x]
    mov [ebp-4], eax
    mov eax, edi
    imul dword [finesine+ebx*4]
    shrd eax, edx, 16
    add eax, [esi+mobj_t.y]
    mov [ebp-8], eax
    mov eax, [esi+mobj_t.z]
    add eax, 8*FRACUNIT
    ccall P_SpawnMobj, dword [ebp-4], dword [ebp-8], eax, MT_LOST_SOUL
    test eax, eax
    jz .ret
    mov edi, eax
    ccall P_TryMove, edi, dword [edi+mobj_t.x], dword [edi+mobj_t.y]
    test eax, eax
    jnz .ok
    ccall P_DamageMobj, edi, esi, esi, 10000
    jmp .ret
.ok:
    mov eax, [esi+mobj_t.target]
    mov [edi+mobj_t.target], eax
    ccall A_SkullAttack, edi
.ret:
    EPILOGUE

FUNC A_PainAttack
    push esi
    mov esi, [esp+8]
    cmp dword [esi+mobj_t.target], 0
    je .r
    ccall A_FaceTarget, esi
    ccall A_PainShootSkull, esi, dword [esi+mobj_t.angle]
.r:
    pop esi
    ret

FUNC A_PainDie
    push esi
    mov esi, [esp+8]
    ccall A_Fall, esi
    mov eax, [esi+mobj_t.angle]
    add eax, ANG90
    ccall A_PainShootSkull, esi, eax
    mov eax, [esi+mobj_t.angle]
    add eax, ANG180
    ccall A_PainShootSkull, esi, eax
    mov eax, [esi+mobj_t.angle]
    add eax, ANG270
    ccall A_PainShootSkull, esi, eax
    pop esi
    ret

; ---------------------------------------------------------------------------
; Pain and death - spec 06 §7
FUNC A_Scream
    PROLOGUE
    mov esi, [ebp+8]
    mov ecx, [esi+mobj_t.info]
    mov ebx, [ecx+mobjinfo_t.deathsound]
    test ebx, ebx
    jz .ret
    cmp ebx, sfx_podth1
    jb .c2
    cmp ebx, sfx_podth3
    ja .c2
    call P_Random
    xor edx, edx
    mov ecx, 3
    div ecx
    lea ebx, [edx+sfx_podth1]
    jmp .snd
.c2:
    cmp ebx, sfx_bgdth1
    jb .snd
    cmp ebx, sfx_bgdth2
    ja .snd
    call P_Random
    and eax, 1
    lea ebx, [eax+sfx_bgdth1]
.snd:
    mov eax, esi
    cmp dword [esi+mobj_t.type], MT_SPIDER_MASTERMIND
    je .full
    cmp dword [esi+mobj_t.type], MT_CYBERDEMON
    jne .play
.full:
    xor eax, eax
.play:
    ccall S_StartSound, eax, ebx
.ret:
    EPILOGUE

FUNC A_XScream
    mov eax, [esp+4]
    ccall S_StartSound, eax, sfx_slop
    ret

FUNC A_Pain
    mov eax, [esp+4]
    mov ecx, [eax+mobj_t.type]
    mov ecx, [cb_painsound+ecx*4]
    test ecx, ecx
    jz .r
    ccall S_StartSound, eax, ecx
.r:
    ret

FUNC A_Fall
    mov eax, [esp+4]
    and dword [eax+mobj_t.flags], ~MF_SOLID
    ret

FUNC A_Explode
    mov eax, [esp+4]
    ccall P_RadiusAttack, eax, dword [eax+mobj_t.target], 128
    ret

FUNC A_PlayerScream
    mov eax, [esp+4]
    mov ecx, sfx_pldeth
    cmp dword [gamemode], commercial
    jne .p
    cmp dword [eax+mobj_t.health], -50
    jge .p
    mov ecx, sfx_pdiehi
.p:
    ccall S_StartSound, eax, ecx
    ret

FUNC A_Hoof
    push esi
    mov esi, [esp+8]
    ccall S_StartSound, esi, sfx_hoof
    ccall A_Chase, esi
    pop esi
    ret

FUNC A_Metal
    push esi
    mov esi, [esp+8]
    ccall S_StartSound, esi, sfx_metal
    ccall A_Chase, esi
    pop esi
    ret

FUNC A_BabyMetal
    push esi
    mov esi, [esp+8]
    ccall S_StartSound, esi, sfx_bspwlk
    ccall A_Chase, esi
    pop esi
    ret

; A_BossDeath(mo) - spec 06 §7.1, 16 §16.5.2
FUNC A_BossDeath
    PROLOGUE
    mov esi, [ebp+8]
    mov ebx, [esi+mobj_t.type]
    cmp dword [gamemode], commercial
    jne .doom
    cmp dword [gamemap], 7
    jne .ret
    cmp ebx, MT_MANCUBUS
    je .check
    cmp ebx, MT_ARACHNOTRON
    je .check
    jmp .ret
.doom:
    cmp dword [gameversion], exe_ultimate
    jl .old
    mov eax, [gameepisode]
    mov edx, [gamemap]
    cmp eax, 1
    jne .e2
    cmp edx, 8
    jne .ret
    cmp ebx, MT_BARON
    jne .ret
    jmp .check
.e2:
    cmp eax, 2
    jne .e3
    cmp edx, 8
    jne .ret
    cmp ebx, MT_CYBERDEMON
    jne .ret
    jmp .check
.e3:
    cmp eax, 3
    jne .e4
    cmp edx, 8
    jne .ret
    cmp ebx, MT_SPIDER_MASTERMIND
    jne .ret
    jmp .check
.e4:
    cmp eax, 4
    jne .edef
    cmp edx, 6
    jne .e48
    cmp ebx, MT_CYBERDEMON
    jne .ret
    jmp .check
.e48:
    cmp edx, 8
    jne .ret
    cmp ebx, MT_SPIDER_MASTERMIND
    jne .ret
    jmp .check
.edef:
    cmp edx, 8
    jne .ret
    jmp .check
.old:
    cmp dword [gamemap], 8
    jne .ret
    cmp ebx, MT_BARON
    jne .check
    cmp dword [gameepisode], 1
    jne .ret
.check:
    xor ecx, ecx
.pl:
    cmp ecx, MAXPLAYERS
    je .ret
    cmp dword [playeringame+ecx*4], 0
    je .pn
    imul eax, ecx, player_t_size
    cmp dword [players+eax+player_t.health], 0
    jg .alive
.pn:
    inc ecx
    jmp .pl
.alive:
    ccall cb_othersalive, esi
    test eax, eax
    jnz .ret
    mov dword [cb_junkline+line_t.tag], 666
    cmp dword [gamemode], commercial
    jne .dv
    cmp dword [gamemap], 7
    jne .exit
    cmp ebx, MT_MANCUBUS
    jne .baby
    ccall EV_DoFloor, cb_junkline, CB_FLOOR_LOWERTOLOWEST
    jmp .ret
.baby:
    cmp ebx, MT_ARACHNOTRON
    jne .exit
    mov dword [cb_junkline+line_t.tag], 667
    ccall EV_DoFloor, cb_junkline, CB_FLOOR_RAISETOTEXTURE
    jmp .ret
.dv:
    mov eax, [gameepisode]
    cmp eax, 1
    jne .v4
    ccall EV_DoFloor, cb_junkline, CB_FLOOR_LOWERTOLOWEST
    jmp .ret
.v4:
    cmp eax, 4
    jne .exit
    cmp dword [gamemap], 6
    jne .v48
    ccall EV_DoDoor, cb_junkline, CB_DOOR_BLAZEOPEN
    jmp .ret
.v48:
    cmp dword [gamemap], 8
    jne .exit
    ccall EV_DoFloor, cb_junkline, CB_FLOOR_LOWERTOLOWEST
    jmp .ret
.exit:
    call G_ExitLevel
.ret:
    EPILOGUE

; ---------------------------------------------------------------------------
; Icon of Sin - spec 06 §8
FUNC A_BrainAwake
    push edi
    mov dword [numbraintargets], 0
    mov dword [braintargeton], 0
    mov edi, [thinkercap+thinker_t.next]
.l:
    cmp edi, thinkercap
    je .d
    cmp dword [edi+thinker_t.function], P_MobjThinker
    jne .n
    cmp dword [edi+mobj_t.type], MT_CUBE_TARGET
    jne .n
    mov eax, [numbraintargets]
    cmp eax, CB_MAXBRAINTARGETS
    jae .n
    mov [braintargets+eax*4], edi
    inc dword [numbraintargets]
.n:
    mov edi, [edi+thinker_t.next]
    jmp .l
.d:
    ccall S_StartSound, 0, sfx_bossit
    pop edi
    ret

FUNC A_BrainPain
    ccall S_StartSound, 0, sfx_bospn
    ret

; cb_brainexplosion(x, y): one explosion (height draw, rocket, momz draw, state, tics draw)
cb_brainexplosion:
    PROLOGUE
    call P_Random
    shl eax, 17                 ; draw * 2 units
    add eax, 128
    ccall P_SpawnMobj, dword [ebp+8], dword [ebp+12], eax, MT_ROCKET
    mov esi, eax
    call P_Random
    shl eax, 9
    test esi, esi
    jz .ret
    mov [esi+mobj_t.momz], eax
    ccall P_SetMobjState, esi, S_ICON_EXPLOSION_1
    call P_Random
    and eax, 7
    sub [esi+mobj_t.tics], eax
    cmp dword [esi+mobj_t.tics], 1
    jge .ret
    mov dword [esi+mobj_t.tics], 1
.ret:
    EPILOGUE

FUNC A_BrainScream
    PROLOGUE
    mov esi, [ebp+8]
    mov ebx, [esi+mobj_t.x]
    sub ebx, 196*FRACUNIT
.l:
    mov eax, [esi+mobj_t.x]
    add eax, 320*FRACUNIT
    cmp ebx, eax
    jge .d
    mov eax, [esi+mobj_t.y]
    sub eax, 320*FRACUNIT
    ccall cb_brainexplosion, ebx, eax
    add ebx, 8*FRACUNIT
    jmp .l
.d:
    ccall S_StartSound, 0, sfx_bosdth
    EPILOGUE

FUNC A_BrainExplode
    PROLOGUE
    mov esi, [ebp+8]
    call cb_spread
    shl eax, 11
    add eax, [esi+mobj_t.x]
    ccall cb_brainexplosion, eax, dword [esi+mobj_t.y]
    EPILOGUE

FUNC A_BrainDie
    call G_ExitLevel
    ret

FUNC A_BrainSpit
    PROLOGUE
    mov esi, [ebp+8]
    xor dword [cb_easy], 1
    cmp dword [gameskill], sk_easy
    jg .go
    cmp dword [cb_easy], 0
    je .ret
.go:
    mov ecx, [numbraintargets]
    test ecx, ecx
    jle .ret
    mov eax, [braintargeton]
    mov edi, [braintargets+eax*4]
    inc eax
    cdq
    idiv ecx
    mov [braintargeton], edx
    ccall P_SpawnMissile, esi, edi, MT_SPAWN_CUBE
    mov ebx, eax
    test ebx, ebx
    jz .snd
    mov [ebx+mobj_t.target], edi
    mov eax, [edi+mobj_t.y]
    sub eax, [esi+mobj_t.y]
    mov ecx, [ebx+mobj_t.momy]
    test ecx, ecx
    jz .z
    cdq
    idiv ecx
    mov ecx, [ebx+mobj_t.state]
    mov ecx, [ecx+state_t.tics]
    test ecx, ecx
    jz .z
    cdq
    idiv ecx
    mov [ebx+mobj_t.reactiontime], eax
    jmp .snd
.z:
    mov dword [ebx+mobj_t.reactiontime], 0      ; undefined in the spec
.snd:
    ccall S_StartSound, 0, sfx_bospit
.ret:
    EPILOGUE

FUNC A_SpawnSound
    push esi
    mov esi, [esp+8]
    ccall S_StartSound, esi, sfx_boscub
    ccall A_SpawnFly, esi
    pop esi
    ret

FUNC A_SpawnFly
    PROLOGUE
    mov esi, [ebp+8]
    dec dword [esi+mobj_t.reactiontime]
    jnz .ret
    mov edi, [esi+mobj_t.target]
    test edi, edi
    jnz .t
    mov edi, cb_nullmobj
.t:
    ccall P_SpawnMobj, dword [edi+mobj_t.x], dword [edi+mobj_t.y], dword [edi+mobj_t.z], MT_SPAWN_FIRE
    ccall S_StartSound, eax, sfx_telept
    call P_Random
    mov ecx, cb_flytable
.f:
    cmp eax, [ecx]
    jl .got
    add ecx, 8
    jmp .f
.got:
    ccall P_SpawnMobj, dword [edi+mobj_t.x], dword [edi+mobj_t.y], dword [edi+mobj_t.z], dword [ecx+4]
    mov ebx, eax
    test ebx, ebx
    jz .rm
    ccall P_LookForPlayers, ebx, 1
    test eax, eax
    jz .tele
    mov ecx, [ebx+mobj_t.info]
    ccall P_SetMobjState, ebx, dword [ecx+mobjinfo_t.seestate]
.tele:
    ccall P_TeleportMove, ebx, dword [ebx+mobj_t.x], dword [ebx+mobj_t.y]
.rm:
    ccall P_RemoveMobj, esi
.ret:
    EPILOGUE

section .text
