; =====================================================================
; enemy.asm -- p_enemy.c part 1: noise, looking, reach, walking, chasing
; (module p2_, spec chapter 06 and chapter 16 §16.5.2-§16.5.5)
; =====================================================================

; ---------------- module constants ----------------
%define p2_DI_NODIR      8
%define p2_MT_PLAYER     0
%define p2_MT_VILE       3
%define p2_MT_FIRE       4
%define p2_MT_UNDEAD     5
%define p2_MT_TRACER     6
%define p2_MT_SMOKE      7
%define p2_MT_FATSO      8
%define p2_MT_FATSHOT    9
%define p2_MT_TROOP      11
%define p2_MT_SERGEANT   12
%define p2_MT_SHADOWS    13
%define p2_MT_HEAD       14
%define p2_MT_BRUISER    15
%define p2_MT_BRUISERSHOT 16
%define p2_MT_KNIGHT     17
%define p2_MT_SKULL      18
%define p2_MT_SPIDER     19
%define p2_MT_BABY       20
%define p2_MT_CYBORG     21
%define p2_MT_PAIN       22
%define p2_MT_BOSSTARGET 27
%define p2_MT_SPAWNSHOT  28
%define p2_MT_SPAWNFIRE  29
%define p2_MT_TROOPSHOT  31
%define p2_MT_HEADSHOT   32
%define p2_MT_ROCKET     33
%define p2_MT_ARACHPLAZ  36

%define p2_S_VILE_HEAL1     266
%define p2_S_BRAINEXPLODE1  799

%define p2_sfx_pistol  1
%define p2_sfx_shotgn  2
%define p2_sfx_slop    31
%define p2_sfx_telept  35
%define p2_sfx_posit1  36
%define p2_sfx_posit3  38
%define p2_sfx_bgsit1  39
%define p2_sfx_bgsit2  40
%define p2_sfx_skepch  53
%define p2_sfx_vilatk  54
%define p2_sfx_claw    55
%define p2_sfx_skeswg  56
%define p2_sfx_pldeth  57
%define p2_sfx_pdiehi  58
%define p2_sfx_podth1  59
%define p2_sfx_podth3  61
%define p2_sfx_bgdth1  62
%define p2_sfx_bgdth2  63
%define p2_sfx_bspwlk  79
%define p2_sfx_barexp  82
%define p2_sfx_hoof    84
%define p2_sfx_metal   85
%define p2_sfx_flame   91
%define p2_sfx_flamst  92
%define p2_sfx_bospit  94
%define p2_sfx_boscub  95
%define p2_sfx_bossit  96
%define p2_sfx_bospn   97
%define p2_sfx_bosdth  98
%define p2_sfx_manatk  99

; floor_e / vldoor_e (linuxdoom p_spec.h order)
%define p2_FLOOR_lowerFloorToLowest 1
%define p2_FLOOR_raiseToTexture     5
%define p2_DOOR_open                3
%define p2_DOOR_blazeOpen           6

%define p2_FLOATSPEED   (4*FRACUNIT)
%define p2_SKULLSPEED   (20*FRACUNIT)
%define p2_TRACEANGLE   0x0c000000
%define p2_FATSPREAD    (ANG90/8)
%define p2_MAXBRAINTARGETS 256
%define p2_FINECOS      (finesine+2048*4)

; abs of a 32-bit register (C abs: abs(MININT) = MININT), using a temp register
%macro P2_ABS 2
        mov     %2, %1
        neg     %2
        cmovns  %1, %2
%endmacro

section .data
align 4
p2_xspeed:      dd 65536, 47000, 0, -47000, -65536, -47000, 0, 47000
p2_yspeed:      dd 0, 47000, 65536, 47000, 0, -47000, -65536, -47000
p2_opposite:    dd 4, 5, 6, 7, 0, 1, 2, 3, 8
p2_diags:       dd 3, 1, 5, 7           ; NW, NE, SW, SE
p2_brain_easy:  dd 0                    ; A_BrainSpit toggle, never reset
p2_str_weird:   db 'Weird actor->movedir!', 0
p2_str_nochase: db 'P_NewChaseDir: called with no target', 0

section .bss
alignb 16
p2_soundtarget:  resd 1
p2_corpsehit:    resd 1
p2_vileobj:      resd 1
p2_viletryx:     resd 1
p2_viletryy:     resd 1
numbraintargets: resd 1
braintargeton:   resd 1
braintargets:    resd p2_MAXBRAINTARGETS
alignb 16
p2_junkline:     resb line_size       ; fake line for EV_DoFloor / EV_DoDoor
alignb 16
p2_nulltarget:   resb mobj_size       ; stands for a missing target (x 0, y 0, z 0, unshadowed)

section .text

; ---------------------------------------------------------------------
; p2_Div(edi, esi) -> eax = edi / esi, C division; divisor 0 gives 0
; (undefined in the spec), MININT / -1 wraps.
; ---------------------------------------------------------------------
p2_Div:
        test    esi, esi
        jz      .zero
        cmp     esi, -1
        jne     .div
        mov     eax, edi
        neg     eax
        ret
.div:   mov     eax, edi
        cdq
        idiv    esi
        ret
.zero:  xor     eax, eax
        ret

; p2_Spread() -> eax = P_Random() - P_Random() (first minus second)
p2_Spread:
        call    P_Random
        push    rax
        call    P_Random
        mov     ecx, eax
        pop     rax
        sub     eax, ecx
        ret

; ---------------------------------------------------------------------
; P_RecursiveSound(rdi = sector, esi = soundblocks)
; ---------------------------------------------------------------------
P_RecursiveSound:
        push    rbx
        push    r12
        push    r13
        push    r14
        mov     rbx, rdi
        mov     r12d, esi
        mov     eax, [validcount]
        lea     ecx, [r12+1]
        cmp     [rbx+sector.validcount], eax
        jne     .go
        cmp     [rbx+sector.soundtraversed], ecx
        jle     .done
.go:    mov     [rbx+sector.validcount], eax
        mov     [rbx+sector.soundtraversed], ecx
        mov     eax, [p2_soundtarget]
        mov     [rbx+sector.soundtarget], eax
        xor     r13d, r13d
.loop:  cmp     r13d, [rbx+sector.linecount]
        jge     .done
        mov     eax, [rbx+sector.lines]
        mov     r14d, [rax+r13*4]
        inc     r13d
        test    dword [r14+line.flags], ML_TWOSIDED
        jz      .loop
        mov     rdi, r14
        call    P_LineOpening
        cmp     dword [openrange], 0
        jle     .loop
        mov     eax, [r14+line.frontsector]
        cmp     eax, ebx
        jne     .other
        mov     eax, [r14+line.backsector]
.other: mov     edi, eax
        test    dword [r14+line.flags], ML_SOUNDBLOCK
        jz      .plain
        test    r12d, r12d
        jnz     .loop
        mov     esi, 1
        call    P_RecursiveSound
        jmp     .loop
.plain: mov     esi, r12d
        call    P_RecursiveSound
        jmp     .loop
.done:  pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; P_NoiseAlert(rdi = target, rsi = emmiter)
; ---------------------------------------------------------------------
P_NoiseAlert:
        mov     [p2_soundtarget], edi
        inc     dword [validcount]
        mov     eax, [rsi+mobj.subsector]
        mov     edi, [rax+subsector.sector]
        xor     esi, esi
        jmp     P_RecursiveSound

; ---------------------------------------------------------------------
; P_CheckMeleeRange(rdi = actor) -> eax
; ---------------------------------------------------------------------
P_CheckMeleeRange:
        push    rbx
        push    r12
        mov     rbx, rdi
        mov     r12d, [rbx+mobj.target]
        test    r12d, r12d
        jz      .no
        mov     edi, [r12+mobj.x]
        sub     edi, [rbx+mobj.x]
        mov     esi, [r12+mobj.y]
        sub     esi, [rbx+mobj.y]
        call    P_AproxDistance
        mov     ecx, MELEERANGE
        cmp     dword [gameversion], exe_doom_1_5
        jl      .cmp
        mov     ecx, [r12+mobj.info]
        mov     ecx, [rcx+mobjinfo_t.radius]
        add     ecx, MELEERANGE-20*FRACUNIT
.cmp:   cmp     eax, ecx
        jge     .no
        mov     rdi, rbx
        mov     rsi, r12
        call    P_CheckSight
        test    eax, eax
        setnz   al
        movzx   eax, al
        jmp     .ret
.no:    xor     eax, eax
.ret:   pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; P_CheckMissileRange(rdi = actor) -> eax
; ---------------------------------------------------------------------
P_CheckMissileRange:
        push    rbx
        push    r12
        mov     rbx, rdi
        mov     r12d, [rbx+mobj.target]
        mov     rdi, rbx
        mov     rsi, r12
        call    P_CheckSight
        test    eax, eax
        jz      .no
        mov     eax, [rbx+mobj.flags]
        test    eax, MF_JUSTHIT
        jz      .nojust
        and     eax, ~MF_JUSTHIT
        mov     [rbx+mobj.flags], eax
        jmp     .yes
.nojust:
        cmp     dword [rbx+mobj.reactiontime], 0
        jne     .no
        mov     edi, [rbx+mobj.x]
        sub     edi, [r12+mobj.x]
        mov     esi, [rbx+mobj.y]
        sub     esi, [r12+mobj.y]
        call    P_AproxDistance
        sub     eax, 64*FRACUNIT
        mov     ecx, [rbx+mobj.info]
        cmp     dword [rcx+mobjinfo_t.meleestate], 0
        jne     .m
        sub     eax, 128*FRACUNIT
.m:     sar     eax, FRACBITS
        mov     ecx, [rbx+mobj.type]
        cmp     ecx, p2_MT_VILE
        jne     .nvile
        cmp     eax, 14*64
        jg      .no
        jmp     .cap
.nvile: cmp     ecx, p2_MT_UNDEAD
        jne     .nund
        cmp     eax, 196
        jl      .no
        sar     eax, 1
        jmp     .cap
.nund:  cmp     ecx, p2_MT_CYBORG
        je      .half
        cmp     ecx, p2_MT_SPIDER
        je      .half
        cmp     ecx, p2_MT_SKULL
        jne     .cap
.half:  sar     eax, 1
.cap:   cmp     eax, 200
        jle     .c2
        mov     eax, 200
.c2:    cmp     ecx, p2_MT_CYBORG
        jne     .c3
        cmp     eax, 160
        jle     .c3
        mov     eax, 160
.c3:    mov     r12d, eax
        call    P_Random
        cmp     eax, r12d
        jl      .no
.yes:   mov     eax, 1
        jmp     .ret
.no:    xor     eax, eax
.ret:   pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; P_Move(rdi = actor) -> eax
; ---------------------------------------------------------------------
P_Move:
        push    rbx
        push    r12
        mov     rbx, rdi
        mov     eax, [rbx+mobj.movedir]
        cmp     eax, p2_DI_NODIR
        je      .fail
        cmp     eax, 8
        jae     .weird
        mov     ecx, [rbx+mobj.info]
        mov     ecx, [rcx+mobjinfo_t.speed]
        mov     esi, ecx
        imul    esi, [p2_xspeed+rax*4]
        add     esi, [rbx+mobj.x]
        mov     edx, ecx
        imul    edx, [p2_yspeed+rax*4]
        add     edx, [rbx+mobj.y]
        mov     rdi, rbx
        call    P_TryMove
        test    eax, eax
        jz      .blocked
        and     dword [rbx+mobj.flags], ~MF_INFLOAT
        test    dword [rbx+mobj.flags], MF_FLOAT
        jnz     .ok
        mov     eax, [rbx+mobj.floorz]
        mov     [rbx+mobj.z], eax
.ok:    mov     eax, 1
        jmp     .ret
.blocked:
        test    dword [rbx+mobj.flags], MF_FLOAT
        jz      .nofloat
        cmp     dword [floatok], 0
        je      .nofloat
        mov     eax, [rbx+mobj.z]
        cmp     eax, [tmfloorz]
        jge     .down
        add     eax, p2_FLOATSPEED
        jmp     .st
.down:  sub     eax, p2_FLOATSPEED
.st:    mov     [rbx+mobj.z], eax
        or      dword [rbx+mobj.flags], MF_INFLOAT
        jmp     .ok
.nofloat:
        cmp     dword [numspechit], 0
        je      .fail
        mov     dword [rbx+mobj.movedir], p2_DI_NODIR
        xor     r12d, r12d
.uloop: ; while (numspechit--) { ld = spechit[numspechit]; ... }
        mov     eax, [numspechit]
        lea     ecx, [rax-1]
        mov     [numspechit], ecx
        test    eax, eax
        jz      .udone
        js      .uneg               ; negative count: original reads garbage; stop
        mov     esi, [spechit+rcx*4]
        mov     rdi, rbx
        xor     edx, edx
        call    P_UseSpecialLine
        test    eax, eax
        jz      .uloop
        mov     r12d, 1
        jmp     .uloop
.uneg:  mov     dword [numspechit], -1
.udone: mov     eax, r12d
        jmp     .ret
.fail:  xor     eax, eax
.ret:   pop     r12
        pop     rbx
        ret
.weird: mov     edi, p2_str_weird
        call    I_Error

; ---------------------------------------------------------------------
; P_TryWalk(rdi = actor) -> eax
; ---------------------------------------------------------------------
P_TryWalk:
        push    rbx
        mov     rbx, rdi
        call    P_Move
        test    eax, eax
        jz      .ret
        call    P_Random
        and     eax, 15
        mov     [rbx+mobj.movecount], eax
        mov     eax, 1
.ret:   pop     rbx
        ret

; ---------------------------------------------------------------------
; P_NewChaseDir(rdi = actor)
; rbx actor, r12 olddir, r13 turnaround, r14 d1, r15 d2, ebp deltax,
; [rsp] deltay
; ---------------------------------------------------------------------
P_NewChaseDir:
        push    rbx
        push    rbp
        push    r12
        push    r13
        push    r14
        push    r15
        sub     rsp, 8
        mov     rbx, rdi
        mov     eax, [rbx+mobj.target]
        test    eax, eax
        jz      .err
        mov     r12d, [rbx+mobj.movedir]
        mov     r13d, p2_DI_NODIR
        cmp     r12d, 8
        ja      .t
        mov     r13d, [p2_opposite+r12*4]
.t:     mov     ebp, [rax+mobj.x]
        sub     ebp, [rbx+mobj.x]
        mov     ecx, [rax+mobj.y]
        sub     ecx, [rbx+mobj.y]
        mov     [rsp], ecx
        mov     r14d, p2_DI_NODIR
        cmp     ebp, 10*FRACUNIT
        jle     .x1
        mov     r14d, 0                 ; east
        jmp     .x2
.x1:    cmp     ebp, -10*FRACUNIT
        jge     .x2
        mov     r14d, 4                 ; west
.x2:    mov     r15d, p2_DI_NODIR
        cmp     ecx, -10*FRACUNIT
        jge     .y1
        mov     r15d, 6                 ; south
        jmp     .y2
.y1:    cmp     ecx, 10*FRACUNIT
        jle     .y2
        mov     r15d, 2                 ; north
.y2:    ; try direct route
        cmp     r14d, p2_DI_NODIR
        je      .straight
        cmp     r15d, p2_DI_NODIR
        je      .straight
        xor     eax, eax
        test    ecx, ecx
        sets    al
        add     eax, eax
        xor     edx, edx
        test    ebp, ebp
        setg    dl
        add     eax, edx
        mov     eax, [p2_diags+rax*4]
        mov     [rbx+mobj.movedir], eax
        cmp     eax, r13d
        je      .straight
        mov     rdi, rbx
        call    P_TryWalk
        test    eax, eax
        jnz     .out
.straight:
        call    P_Random
        cmp     eax, 200
        jg      .swap
        mov     eax, [rsp]
        P2_ABS  eax, edx
        mov     ecx, ebp
        P2_ABS  ecx, edx
        cmp     eax, ecx
        jle     .noswap
.swap:  xchg    r14d, r15d
.noswap:
        cmp     r14d, r13d
        jne     .a
        mov     r14d, p2_DI_NODIR
.a:     cmp     r15d, r13d
        jne     .b
        mov     r15d, p2_DI_NODIR
.b:     cmp     r14d, p2_DI_NODIR
        je      .c
        mov     [rbx+mobj.movedir], r14d
        mov     rdi, rbx
        call    P_TryWalk
        test    eax, eax
        jnz     .out
.c:     cmp     r15d, p2_DI_NODIR
        je      .d
        mov     [rbx+mobj.movedir], r15d
        mov     rdi, rbx
        call    P_TryWalk
        test    eax, eax
        jnz     .out
.d:     ; there is no direct path to the player, so pick another direction
        cmp     r12d, p2_DI_NODIR
        je      .e
        mov     [rbx+mobj.movedir], r12d
        mov     rdi, rbx
        call    P_TryWalk
        test    eax, eax
        jnz     .out
.e:     call    P_Random
        test    eax, 1
        jz      .downw
        xor     r14d, r14d
.uplp:  cmp     r14d, r13d
        je      .upn
        mov     [rbx+mobj.movedir], r14d
        mov     rdi, rbx
        call    P_TryWalk
        test    eax, eax
        jnz     .out
.upn:   inc     r14d
        cmp     r14d, 7
        jle     .uplp
        jmp     .f
.downw: mov     r14d, 7
.dnlp:  cmp     r14d, r13d
        je      .dnn
        mov     [rbx+mobj.movedir], r14d
        mov     rdi, rbx
        call    P_TryWalk
        test    eax, eax
        jnz     .out
.dnn:   dec     r14d
        jns     .dnlp
.f:     cmp     r13d, p2_DI_NODIR
        je      .g
        mov     [rbx+mobj.movedir], r13d
        mov     rdi, rbx
        call    P_TryWalk
        test    eax, eax
        jnz     .out
.g:     mov     dword [rbx+mobj.movedir], p2_DI_NODIR
.out:   add     rsp, 8
        pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbp
        pop     rbx
        ret
.err:   mov     edi, p2_str_nochase
        call    I_Error

; ---------------------------------------------------------------------
; P_LookForPlayers(rdi = actor, esi = allaround) -> eax
; ---------------------------------------------------------------------
P_LookForPlayers:
        push    rbx
        push    rbp
        push    r12
        push    r13
        push    r14
        mov     rbx, rdi
        mov     r14d, esi
        xor     ebp, ebp                ; c
        mov     eax, [rbx+mobj.lastlook]
        dec     eax
        and     eax, 3
        mov     r13d, eax               ; stop
        jmp     .body
.next:  mov     eax, [rbx+mobj.lastlook]
        inc     eax
        and     eax, 3
        mov     [rbx+mobj.lastlook], eax
.body:  mov     eax, [rbx+mobj.lastlook]
        cmp     eax, MAXPLAYERS
        jae     .next                   ; (cannot happen: lastlook is 0..3)
        cmp     dword [playeringame+rax*4], 0
        je      .next
        mov     ecx, ebp
        inc     ebp
        cmp     ecx, 2
        je      .fail
        cmp     eax, r13d
        je      .fail
        imul    eax, eax, player_size
        lea     r12, [players+rax]
        cmp     dword [r12+player.health], 0
        jle     .next
        mov     rdi, rbx
        mov     esi, [r12+player.mo]
        call    P_CheckSight
        test    eax, eax
        jz      .next
        test    r14d, r14d
        jnz     .found
        mov     ecx, [r12+player.mo]
        mov     edi, [rbx+mobj.x]
        mov     esi, [rbx+mobj.y]
        mov     edx, [rcx+mobj.x]
        mov     ecx, [rcx+mobj.y]
        call    R_PointToAngle2
        sub     eax, [rbx+mobj.angle]
        cmp     eax, ANG90
        jbe     .found
        cmp     eax, ANG270
        jae     .found
        ; behind back: only if really close
        mov     ecx, [r12+player.mo]
        mov     edi, [rcx+mobj.x]
        sub     edi, [rbx+mobj.x]
        mov     esi, [rcx+mobj.y]
        sub     esi, [rbx+mobj.y]
        call    P_AproxDistance
        cmp     eax, MELEERANGE
        jg      .next
.found: mov     eax, [r12+player.mo]
        mov     [rbx+mobj.target], eax
        mov     eax, 1
        jmp     .ret
.fail:  xor     eax, eax
.ret:   pop     r14
        pop     r13
        pop     r12
        pop     rbp
        pop     rbx
        ret

; ---------------------------------------------------------------------
; p2_PlayVariant(rdi = actor, esi = sound, edx = first of 3 variants,
;                ecx = first of 2 variants)
; Plays a see/death sound with the zombie/imp variant draws; spider
; mastermind and cyberdemon are heard everywhere.
; ---------------------------------------------------------------------
p2_PlayVariant:
        push    rbx
        push    r12
        push    r13
        mov     rbx, rdi
        mov     r12d, esi
        mov     r13d, ecx
        cmp     r12d, edx
        jb      .two
        lea     eax, [rdx+2]
        cmp     r12d, eax
        ja      .two
        mov     r13d, edx
        call    P_Random
        xor     edx, edx
        mov     ecx, 3
        div     ecx
        lea     r12d, [r13+rdx]
        jmp     .play
.two:   cmp     r12d, r13d
        jb      .play
        lea     eax, [r13+1]
        cmp     r12d, eax
        ja      .play
        call    P_Random
        and     eax, 1
        lea     r12d, [r13+rax]
.play:  mov     eax, [rbx+mobj.type]
        xor     edi, edi
        cmp     eax, p2_MT_SPIDER
        je      .s
        cmp     eax, p2_MT_CYBORG
        je      .s
        mov     rdi, rbx
.s:     mov     esi, r12d
        call    S_StartSound
        pop     r13
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; A_Look(rdi = actor)
; ---------------------------------------------------------------------
A_Look:
        push    rbx
        push    r12
        mov     rbx, rdi
        mov     dword [rbx+mobj.threshold], 0      ; any shot will wake up
        mov     eax, [rbx+mobj.subsector]
        mov     eax, [rax+subsector.sector]
        mov     r12d, [rax+sector.soundtarget]
        test    r12d, r12d
        jz      .look
        test    dword [r12+mobj.flags], MF_SHOOTABLE
        jz      .look
        mov     [rbx+mobj.target], r12d
        test    dword [rbx+mobj.flags], MF_AMBUSH
        jz      .see
        mov     rdi, rbx
        mov     rsi, r12
        call    P_CheckSight
        test    eax, eax
        jnz     .see
.look:  mov     rdi, rbx
        xor     esi, esi
        call    P_LookForPlayers
        test    eax, eax
        jz      .ret
.see:   mov     eax, [rbx+mobj.info]
        mov     esi, [rax+mobjinfo_t.seesound]
        test    esi, esi
        jz      .state
        mov     rdi, rbx
        mov     edx, p2_sfx_posit1
        mov     ecx, p2_sfx_bgsit1
        call    p2_PlayVariant
.state: mov     eax, [rbx+mobj.info]
        mov     esi, [rax+mobjinfo_t.seestate]
        mov     rdi, rbx
        call    P_SetMobjState
.ret:   pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; A_Chase(rdi = actor)
; ---------------------------------------------------------------------
A_Chase:
        push    rbx
        push    r12
        mov     rbx, rdi
        mov     eax, [rbx+mobj.reactiontime]
        test    eax, eax
        jz      .1
        dec     eax
        mov     [rbx+mobj.reactiontime], eax
.1:     ; modify target threshold
        mov     eax, [rbx+mobj.threshold]
        test    eax, eax
        jz      .2
        cmp     dword [gameversion], exe_doom_1_5
        jl      .dec
        mov     ecx, [rbx+mobj.target]
        test    ecx, ecx
        jz      .zero
        cmp     dword [rcx+mobj.health], 0
        jg      .dec
.zero:  mov     dword [rbx+mobj.threshold], 0
        jmp     .2
.dec:   dec     eax
        mov     [rbx+mobj.threshold], eax
.2:     ; turn towards movement direction if not there yet
        mov     eax, [rbx+mobj.movedir]
        cmp     eax, 8
        jge     .3
        mov     ecx, [rbx+mobj.angle]
        and     ecx, 0xe0000000
        shl     eax, 29
        mov     edx, ecx
        sub     edx, eax
        test    edx, edx
        jg      .cw
        jl      .ccw
        jmp     .st
.cw:    sub     ecx, ANG45
        jmp     .st
.ccw:   add     ecx, ANG45
.st:    mov     [rbx+mobj.angle], ecx
.3:     mov     r12d, [rbx+mobj.target]
        test    r12d, r12d
        jz      .lost
        test    dword [r12+mobj.flags], MF_SHOOTABLE
        jnz     .4
.lost:  ; look for a new target
        mov     rdi, rbx
        mov     esi, 1
        call    P_LookForPlayers
        test    eax, eax
        jnz     .ret
        mov     eax, [rbx+mobj.info]
        mov     esi, [rax+mobjinfo_t.spawnstate]
        mov     rdi, rbx
        call    P_SetMobjState
        jmp     .ret
.4:     ; do not attack twice in a row
        mov     eax, [rbx+mobj.flags]
        test    eax, MF_JUSTATTACKED
        jz      .5
        and     eax, ~MF_JUSTATTACKED
        mov     [rbx+mobj.flags], eax
        cmp     dword [gameskill], sk_nightmare
        je      .ret
        cmp     dword [fastparm], 0
        jne     .ret
        mov     rdi, rbx
        call    P_NewChaseDir
        jmp     .ret
.5:     ; check for melee attack
        mov     eax, [rbx+mobj.info]
        cmp     dword [rax+mobjinfo_t.meleestate], 0
        je      .6
        mov     rdi, rbx
        call    P_CheckMeleeRange
        test    eax, eax
        jz      .6
        mov     eax, [rbx+mobj.info]
        mov     esi, [rax+mobjinfo_t.attacksound]
        test    esi, esi
        jz      .5b
        mov     rdi, rbx
        call    S_StartSound
.5b:    mov     eax, [rbx+mobj.info]
        mov     esi, [rax+mobjinfo_t.meleestate]
        mov     rdi, rbx
        call    P_SetMobjState
        jmp     .ret
.6:     ; check for missile attack
        mov     eax, [rbx+mobj.info]
        cmp     dword [rax+mobjinfo_t.missilestate], 0
        je      .nomissile
        cmp     dword [gameskill], sk_nightmare
        jge     .6a
        cmp     dword [fastparm], 0
        jne     .6a
        cmp     dword [rbx+mobj.movecount], 0
        jne     .nomissile
.6a:    mov     rdi, rbx
        call    P_CheckMissileRange
        test    eax, eax
        jz      .nomissile
        mov     eax, [rbx+mobj.info]
        mov     esi, [rax+mobjinfo_t.missilestate]
        mov     rdi, rbx
        call    P_SetMobjState
        or      dword [rbx+mobj.flags], MF_JUSTATTACKED
        jmp     .ret
.nomissile:
        ; possibly choose another target
        cmp     dword [netgame], 0
        je      .9
        cmp     dword [rbx+mobj.threshold], 0
        jne     .9
        mov     rdi, rbx
        mov     esi, [rbx+mobj.target]
        call    P_CheckSight
        test    eax, eax
        jnz     .9
        mov     rdi, rbx
        mov     esi, 1
        call    P_LookForPlayers
        test    eax, eax
        jnz     .ret
.9:     ; chase towards player
        mov     eax, [rbx+mobj.movecount]
        dec     eax
        mov     [rbx+mobj.movecount], eax
        js      .newdir
        mov     rdi, rbx
        call    P_Move
        test    eax, eax
        jnz     .10
.newdir:
        mov     rdi, rbx
        call    P_NewChaseDir
.10:    ; make active sound
        mov     eax, [rbx+mobj.info]
        cmp     dword [rax+mobjinfo_t.activesound], 0
        je      .ret
        call    P_Random
        cmp     eax, 3
        jge     .ret
        mov     eax, [rbx+mobj.info]
        mov     esi, [rax+mobjinfo_t.activesound]
        mov     rdi, rbx
        call    S_StartSound
.ret:   pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; A_FaceTarget(rdi = actor)
; ---------------------------------------------------------------------
A_FaceTarget:
        push    rbx
        push    r12
        mov     rbx, rdi
        mov     r12d, [rbx+mobj.target]
        test    r12d, r12d
        jz      .ret
        and     dword [rbx+mobj.flags], ~MF_AMBUSH
        mov     edi, [rbx+mobj.x]
        mov     esi, [rbx+mobj.y]
        mov     edx, [r12+mobj.x]
        mov     ecx, [r12+mobj.y]
        call    R_PointToAngle2
        mov     [rbx+mobj.angle], eax
        test    dword [r12+mobj.flags], MF_SHADOW
        jz      .ret
        call    p2_Spread
        shl     eax, 21
        add     [rbx+mobj.angle], eax
.ret:   pop     r12
        pop     rbx
        ret

; A_Hoof / A_Metal / A_BabyMetal: footstep sound, then chase
A_Hoof:
        mov     esi, p2_sfx_hoof
        jmp     p2_SoundChase
A_Metal:
        mov     esi, p2_sfx_metal
        jmp     p2_SoundChase
A_BabyMetal:
        mov     esi, p2_sfx_bspwlk
p2_SoundChase:
        push    rbx
        mov     rbx, rdi
        call    S_StartSound
        mov     rdi, rbx
        pop     rbx
        jmp     A_Chase
