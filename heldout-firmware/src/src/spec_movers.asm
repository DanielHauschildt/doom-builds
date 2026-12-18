; =====================================================================
; spec_movers.asm -- p4_: p_floor.c (T_MovePlane, floors, stairs, donut),
; p_doors.c, p_ceilng.c, p_plats.c, p_lights.c
; Constants and macros come from spec.asm (same translation unit, included earlier
; in alphabetical order: spec.asm < spec_movers.asm).
; =====================================================================

; allocate a mover: rax = rbp = new thinker, added to the thinker list
%macro P4_NEWMOVER 0
  mov edi, MAXTHINKERSIZE
  call Z_MallocLevel
  mov ebp, eax
  mov edi, eax
  call P_AddThinker
%endmacro

%macro P4_PUSHALL 0
  push rbx
  push r12
  push r13
  push r14
  push r15
  push rbp
%endmacro
%macro P4_POPALL 0
  pop rbp
  pop r15
  pop r14
  pop r13
  pop r12
  pop rbx
%endmacro

section .text

; ---------------------------------------------------------------------
; T_MovePlane(sector, speed, dest, crush, floorOrCeiling, direction)
;   -> eax 0 ok, 1 crushed, 2 pastdest
; ---------------------------------------------------------------------
T_MovePlane:
        P4_PUSHALL
        mov     ebx, edi
        mov     r12d, esi           ; speed
        mov     r13d, edx           ; dest
        mov     r14d, ecx           ; crush
        xor     ebp, ebp            ; field: floorheight
        test    r8d, r8d
        jz      .fld
        cmp     r8d, 1
        jne     .ok
        mov     ebp, sector.ceilingheight
.fld:   mov     r15d, [rbx+rbp]     ; lastpos
        cmp     r9d, -1
        je      .down
        cmp     r9d, 1
        je      .up
        jmp     .ok
.down:  mov     eax, r15d
        sub     eax, r12d
        cmp     eax, r13d
        jl      .past
        mov     [rbx+rbp], eax
        call    .change
        test    eax, eax
        jz      .ok
        test    ebp, ebp
        jz      .revert             ; floor going down
        jmp     .crushchk           ; ceiling going down
.up:    mov     eax, r15d
        add     eax, r12d
        cmp     eax, r13d
        jg      .past
        mov     [rbx+rbp], eax
        call    .change
        test    eax, eax
        jz      .ok
        test    ebp, ebp
        jnz     .ok                 ; ceiling going up: stays, ok
.crushchk:
        cmp     r14d, 1
        je      .crushed
.revert:
        mov     [rbx+rbp], r15d
        call    .change
.crushed:
        mov     eax, 1
        jmp     .ret
.past:  mov     [rbx+rbp], r13d
        call    .change
        test    eax, eax
        jz      .pd
        mov     [rbx+rbp], r15d
        call    .change
.pd:    mov     eax, 2
        jmp     .ret
.ok:    xor     eax, eax
.ret:   P4_POPALL
        ret
.change:
        mov     edi, ebx
        mov     esi, r14d
        jmp     P_ChangeSector

; =====================================================================
; DOORS
; =====================================================================
; T_VerticalDoor(door)
T_VerticalDoor:
        push    rbx
        push    r12
        mov     ebx, edi
        mov     r12d, [rbx+vldoor_t.sector]
        mov     eax, [rbx+vldoor_t.direction]
        cmp     eax, 0
        je      .wait
        cmp     eax, 2
        je      .initwait
        cmp     eax, -1
        je      .down
        cmp     eax, 1
        je      .up
        jmp     .ret
.wait:  dec     dword [rbx+vldoor_t.topcountdown]
        jnz     .ret
        mov     eax, [rbx+vldoor_t.type]
        cmp     eax, p4_dr_blazeRaise
        jne     .w1
        mov     dword [rbx+vldoor_t.direction], -1
        P4_SECSND r12, p4_sfx_bdcls
        jmp     .ret
.w1:    cmp     eax, p4_dr_normal
        jne     .w2
        mov     dword [rbx+vldoor_t.direction], -1
        P4_SECSND r12, p4_sfx_dorcls
        jmp     .ret
.w2:    cmp     eax, p4_dr_close30ThenOpen
        jne     .ret
        mov     dword [rbx+vldoor_t.direction], 1
        P4_SECSND r12, p4_sfx_doropn
        jmp     .ret
.initwait:
        dec     dword [rbx+vldoor_t.topcountdown]
        jnz     .ret
        cmp     dword [rbx+vldoor_t.type], p4_dr_raiseIn5Mins
        jne     .ret
        mov     dword [rbx+vldoor_t.direction], 1
        mov     dword [rbx+vldoor_t.type], p4_dr_normal
        P4_SECSND r12, p4_sfx_doropn
        jmp     .ret
.down:  mov     edi, r12d
        mov     esi, [rbx+vldoor_t.speed]
        mov     edx, [r12+sector.floorheight]
        xor     ecx, ecx
        mov     r8d, 1
        mov     r9d, -1
        call    T_MovePlane
        mov     ecx, [rbx+vldoor_t.type]
        cmp     eax, 2
        je      .dpast
        cmp     eax, 1
        jne     .ret
        ; crushed
        cmp     ecx, p4_dr_blazeClose
        je      .ret
        cmp     ecx, p4_dr_close
        je      .ret
        mov     dword [rbx+vldoor_t.direction], 1
        P4_SECSND r12, p4_sfx_doropn
        jmp     .ret
.dpast: cmp     ecx, p4_dr_blazeRaise
        je      .dblaze
        cmp     ecx, p4_dr_blazeClose
        je      .dblaze
        cmp     ecx, p4_dr_normal
        je      .dend
        cmp     ecx, p4_dr_close
        je      .dend
        cmp     ecx, p4_dr_close30ThenOpen
        jne     .ret
        mov     dword [rbx+vldoor_t.direction], 0
        mov     dword [rbx+vldoor_t.topcountdown], 35*30
        jmp     .ret
.dblaze:
        mov     dword [r12+sector.specialdata], 0
        mov     edi, ebx
        call    P_RemoveThinker
        P4_SECSND r12, p4_sfx_bdcls
        jmp     .ret
.dend:  mov     dword [r12+sector.specialdata], 0
        mov     edi, ebx
        call    P_RemoveThinker
        jmp     .ret
.up:    mov     edi, r12d
        mov     esi, [rbx+vldoor_t.speed]
        mov     edx, [rbx+vldoor_t.topheight]
        xor     ecx, ecx
        mov     r8d, 1
        mov     r9d, 1
        call    T_MovePlane
        cmp     eax, 2
        jne     .ret
        mov     ecx, [rbx+vldoor_t.type]
        cmp     ecx, p4_dr_blazeRaise
        je      .uwait
        cmp     ecx, p4_dr_normal
        je      .uwait
        cmp     ecx, p4_dr_close30ThenOpen
        je      .dend
        cmp     ecx, p4_dr_blazeOpen
        je      .dend
        cmp     ecx, p4_dr_open
        je      .dend
        jmp     .ret
.uwait: mov     dword [rbx+vldoor_t.direction], 0
        mov     eax, [rbx+vldoor_t.topwait]
        mov     [rbx+vldoor_t.topcountdown], eax
.ret:   pop     r12
        pop     rbx
        ret

; EV_DoLockedDoor(line, type, thing) -> eax
EV_DoLockedDoor:
        mov     eax, [rdx+mobj.player]
        test    eax, eax
        jz      .no
        mov     ecx, [rdi+line.special]
        cmp     ecx, 99
        je      .blue
        cmp     ecx, 133
        je      .blue
        cmp     ecx, 134
        je      .red
        cmp     ecx, 135
        je      .red
        cmp     ecx, 136
        je      .yellow
        cmp     ecx, 137
        je      .yellow
        jmp     EV_DoDoor
.blue:  cmp     dword [rax+player.cards+it_bluecard*4], 0
        jne     EV_DoDoor
        cmp     dword [rax+player.cards+it_blueskull*4], 0
        jne     EV_DoDoor
        mov     ecx, [txt_need_blue_key_for_switch]
        jmp     .deny
.red:   cmp     dword [rax+player.cards+it_redcard*4], 0
        jne     EV_DoDoor
        cmp     dword [rax+player.cards+it_redskull*4], 0
        jne     EV_DoDoor
        mov     ecx, [txt_need_red_key_for_switch]
        jmp     .deny
.yellow:
        cmp     dword [rax+player.cards+it_yellowcard*4], 0
        jne     EV_DoDoor
        cmp     dword [rax+player.cards+it_yellowskull*4], 0
        jne     EV_DoDoor
        mov     ecx, [txt_need_yellow_key_for_switch]
.deny:  mov     [rax+player.message], ecx
        xor     edi, edi
        mov     esi, p4_sfx_oof
        call    S_StartSound
.no:    xor     eax, eax
        ret

; EV_DoDoor(line, type) -> eax
EV_DoDoor:
        P4_PUSHALL
        mov     ebx, edi
        mov     r12d, esi
        mov     r13d, -1
        xor     r14d, r14d
.loop:  mov     edi, ebx
        mov     esi, r13d
        call    P_FindSectorFromLineTag
        test    eax, eax
        js      .done
        mov     r13d, eax
        imul    r15d, eax, sector_size
        add     r15d, [sectors]
        cmp     dword [r15+sector.specialdata], 0
        jne     .loop
        mov     r14d, 1
        P4_NEWMOVER
        mov     [r15+sector.specialdata], ebp
        mov     dword [rbp+thinker.function], T_VerticalDoor
        mov     [rbp+vldoor_t.sector], r15d
        mov     [rbp+vldoor_t.type], r12d
        mov     dword [rbp+vldoor_t.topwait], 150
        mov     dword [rbp+vldoor_t.speed], 2*FRACUNIT
        cmp     r12d, p4_dr_blazeClose
        je      .t7
        cmp     r12d, p4_dr_close
        je      .t2
        cmp     r12d, p4_dr_close30ThenOpen
        je      .t1
        cmp     r12d, p4_dr_blazeRaise
        je      .t5
        cmp     r12d, p4_dr_blazeOpen
        je      .t5
        cmp     r12d, p4_dr_normal
        je      .t0
        cmp     r12d, p4_dr_open
        je      .t0
        jmp     .loop
.t7:    call    .lowtop
        mov     dword [rbp+vldoor_t.direction], -1
        mov     dword [rbp+vldoor_t.speed], 8*FRACUNIT
        P4_SECSND r15, p4_sfx_bdcls
        jmp     .loop
.t2:    call    .lowtop
        mov     dword [rbp+vldoor_t.direction], -1
        P4_SECSND r15, p4_sfx_dorcls
        jmp     .loop
.t1:    mov     eax, [r15+sector.ceilingheight]
        mov     [rbp+vldoor_t.topheight], eax
        mov     dword [rbp+vldoor_t.direction], -1
        P4_SECSND r15, p4_sfx_dorcls
        jmp     .loop
.t5:    mov     dword [rbp+vldoor_t.direction], 1
        call    .lowtop
        mov     dword [rbp+vldoor_t.speed], 8*FRACUNIT
        cmp     eax, [r15+sector.ceilingheight]
        je      .loop
        P4_SECSND r15, p4_sfx_bdopn
        jmp     .loop
.t0:    mov     dword [rbp+vldoor_t.direction], 1
        call    .lowtop
        cmp     eax, [r15+sector.ceilingheight]
        je      .loop
        P4_SECSND r15, p4_sfx_doropn
        jmp     .loop
.done:  mov     eax, r14d
        P4_POPALL
        ret
.lowtop:                            ; topheight = lowest ceiling - 4 units; eax = it
        mov     edi, r15d
        call    P_FindLowestCeilingSurrounding
        sub     eax, 4*FRACUNIT
        mov     [rbp+vldoor_t.topheight], eax
        ret

; EV_VerticalDoor(line, thing)
EV_VerticalDoor:
        P4_PUSHALL
        mov     ebx, edi
        mov     r12d, esi
        mov     r13d, [r12+mobj.player]
        mov     eax, [rbx+line.special]
        cmp     eax, 26
        je      .blue
        cmp     eax, 32
        je      .blue
        cmp     eax, 27
        je      .yellow
        cmp     eax, 34
        je      .yellow
        cmp     eax, 28
        je      .red
        cmp     eax, 33
        je      .red
        jmp     .keyok
.blue:  test    r13d, r13d
        jz      .ret
        cmp     dword [r13+player.cards+it_bluecard*4], 0
        jne     .keyok
        cmp     dword [r13+player.cards+it_blueskull*4], 0
        jne     .keyok
        mov     ecx, [txt_need_blue_key_for_door]
        jmp     .deny
.yellow:
        test    r13d, r13d
        jz      .ret
        cmp     dword [r13+player.cards+it_yellowcard*4], 0
        jne     .keyok
        cmp     dword [r13+player.cards+it_yellowskull*4], 0
        jne     .keyok
        mov     ecx, [txt_need_yellow_key_for_door]
        jmp     .deny
.red:   test    r13d, r13d
        jz      .ret
        cmp     dword [r13+player.cards+it_redcard*4], 0
        jne     .keyok
        cmp     dword [r13+player.cards+it_redskull*4], 0
        jne     .keyok
        mov     ecx, [txt_need_red_key_for_door]
.deny:  mov     [r13+player.message], ecx
        xor     edi, edi
        mov     esi, p4_sfx_oof
        call    S_StartSound
        jmp     .ret
.keyok: mov     eax, [rbx+line.sidenum+4]
        cmp     eax, -1
        jne     .twos
        lea     rdi, [p4_err_door1s]
        call    I_Error
.twos:  imul    eax, eax, side_size
        add     eax, [sides]
        mov     r14d, [rax+side.sector]
        mov     eax, [r14+sector.specialdata]
        test    eax, eax
        jz      .new
        mov     ecx, [rbx+line.special]
        cmp     ecx, 1
        je      .reuse
        cmp     ecx, 26
        je      .reuse
        cmp     ecx, 27
        je      .reuse
        cmp     ecx, 28
        je      .reuse
        cmp     ecx, 117
        jne     .new
.reuse: cmp     dword [rax+vldoor_t.direction], -1
        jne     .close
        mov     dword [rax+vldoor_t.direction], 1
        jmp     .ret
.close: test    r13d, r13d
        jz      .ret
        mov     dword [rax+vldoor_t.direction], -1
        jmp     .ret
.new:   mov     esi, p4_sfx_doropn
        mov     ecx, [rbx+line.special]
        cmp     ecx, 117
        je      .bsnd
        cmp     ecx, 118
        jne     .snd
.bsnd:  mov     esi, p4_sfx_bdopn
.snd:   lea     rdi, [r14+sector.soundorg]
        call    S_StartSound
        P4_NEWMOVER
        mov     [r14+sector.specialdata], ebp
        mov     dword [rbp+thinker.function], T_VerticalDoor
        mov     [rbp+vldoor_t.sector], r14d
        mov     dword [rbp+vldoor_t.direction], 1
        mov     dword [rbp+vldoor_t.speed], 2*FRACUNIT
        mov     dword [rbp+vldoor_t.topwait], 150
        mov     ecx, [rbx+line.special]
        cmp     ecx, 31
        jl      .ty0
        cmp     ecx, 34
        jle     .ty3
        cmp     ecx, 117
        je      .ty5
        cmp     ecx, 118
        je      .ty6
.ty0:   mov     dword [rbp+vldoor_t.type], p4_dr_normal
        jmp     .top
.ty3:   mov     dword [rbp+vldoor_t.type], p4_dr_open
        mov     dword [rbx+line.special], 0
        jmp     .top
.ty5:   mov     dword [rbp+vldoor_t.type], p4_dr_blazeRaise
        mov     dword [rbp+vldoor_t.speed], 8*FRACUNIT
        jmp     .top
.ty6:   mov     dword [rbp+vldoor_t.type], p4_dr_blazeOpen
        mov     dword [rbx+line.special], 0
        mov     dword [rbp+vldoor_t.speed], 8*FRACUNIT
.top:   mov     edi, r14d
        call    P_FindLowestCeilingSurrounding
        sub     eax, 4*FRACUNIT
        mov     [rbp+vldoor_t.topheight], eax
.ret:   P4_POPALL
        ret

; P_SpawnDoorCloseIn30(sec)
P_SpawnDoorCloseIn30:
        push    rbx
        push    rbp
        mov     ebx, edi
        P4_NEWMOVER
        mov     [rbx+sector.specialdata], ebp
        mov     dword [rbx+sector.special], 0
        mov     dword [rbp+thinker.function], T_VerticalDoor
        mov     [rbp+vldoor_t.sector], ebx
        mov     dword [rbp+vldoor_t.direction], 0
        mov     dword [rbp+vldoor_t.type], p4_dr_normal
        mov     dword [rbp+vldoor_t.speed], 2*FRACUNIT
        mov     dword [rbp+vldoor_t.topcountdown], 30*35
        pop     rbp
        pop     rbx
        ret

; P_SpawnDoorRaiseIn5Mins(sec, secnum)
P_SpawnDoorRaiseIn5Mins:
        push    rbx
        push    rbp
        mov     ebx, edi
        P4_NEWMOVER
        mov     [rbx+sector.specialdata], ebp
        mov     dword [rbx+sector.special], 0
        mov     dword [rbp+thinker.function], T_VerticalDoor
        mov     [rbp+vldoor_t.sector], ebx
        mov     dword [rbp+vldoor_t.direction], 2
        mov     dword [rbp+vldoor_t.type], p4_dr_raiseIn5Mins
        mov     dword [rbp+vldoor_t.speed], 2*FRACUNIT
        mov     edi, ebx
        call    P_FindLowestCeilingSurrounding
        sub     eax, 4*FRACUNIT
        mov     [rbp+vldoor_t.topheight], eax
        mov     dword [rbp+vldoor_t.topwait], 150
        mov     dword [rbp+vldoor_t.topcountdown], 5*60*35
        pop     rbp
        pop     rbx
        ret

; =====================================================================
; FLOORS
; =====================================================================
; T_MoveFloor(floor)
T_MoveFloor:
        push    rbx
        push    r12
        push    r13
        mov     ebx, edi
        mov     r12d, [rbx+floormove_t.sector]
        mov     edi, r12d
        mov     esi, [rbx+floormove_t.speed]
        mov     edx, [rbx+floormove_t.floordestheight]
        mov     ecx, [rbx+floormove_t.crush]
        xor     r8d, r8d
        mov     r9d, [rbx+floormove_t.direction]
        call    T_MovePlane
        mov     r13d, eax
        test    dword [leveltime], 7
        jnz     .nos
        P4_SECSND r12, p4_sfx_stnmov
.nos:   cmp     r13d, 2
        jne     .ret
        mov     dword [r12+sector.specialdata], 0
        mov     eax, [rbx+floormove_t.direction]
        mov     ecx, [rbx+floormove_t.type]
        cmp     eax, 1
        jne     .dn
        cmp     ecx, p4_fl_donutRaise
        je      .chg
        jmp     .rem
.dn:    cmp     eax, -1
        jne     .rem
        cmp     ecx, p4_fl_lowerAndChange
        jne     .rem
.chg:   mov     eax, [rbx+floormove_t.newspecial]
        mov     [r12+sector.special], eax
        mov     eax, [rbx+floormove_t.texture]
        mov     [r12+sector.floorpic], eax
.rem:   mov     edi, ebx
        call    P_RemoveThinker
        P4_SECSND r12, p4_sfx_pstop
.ret:   pop     r13
        pop     r12
        pop     rbx
        ret

; EV_DoFloor(line, floortype) -> eax
EV_DoFloor:
        P4_PUSHALL
        sub     rsp, 16
        mov     ebx, edi
        mov     r12d, esi
        mov     r13d, -1
        xor     r14d, r14d
.loop:  mov     edi, ebx
        mov     esi, r13d
        call    P_FindSectorFromLineTag
        test    eax, eax
        js      .done
        mov     r13d, eax
        imul    r15d, eax, sector_size
        add     r15d, [sectors]
        cmp     dword [r15+sector.specialdata], 0
        jne     .loop
        mov     r14d, 1
        P4_NEWMOVER
        mov     [r15+sector.specialdata], ebp
        mov     dword [rbp+thinker.function], T_MoveFloor
        mov     [rbp+floormove_t.type], r12d
        mov     dword [rbp+floormove_t.crush], 0
        mov     [rbp+floormove_t.sector], r15d
        mov     dword [rbp+floormove_t.speed], FRACUNIT
        mov     dword [rbp+floormove_t.direction], 1
        mov     edi, r15d
        cmp     r12d, p4_fl_lowerFloor
        je      .t0
        cmp     r12d, p4_fl_lowerFloorToLowest
        je      .t1
        cmp     r12d, p4_fl_turboLower
        je      .t2
        cmp     r12d, p4_fl_raiseFloorCrush
        je      .t9
        cmp     r12d, p4_fl_raiseFloor
        je      .t3
        cmp     r12d, p4_fl_raiseFloorTurbo
        je      .t10
        cmp     r12d, p4_fl_raiseFloorToNearest
        je      .t4
        cmp     r12d, p4_fl_raiseFloor24
        je      .t7
        cmp     r12d, p4_fl_raiseFloor512
        je      .t12
        cmp     r12d, p4_fl_raiseFloor24AndChange
        je      .t8
        cmp     r12d, p4_fl_raiseToTexture
        je      .t5
        cmp     r12d, p4_fl_lowerAndChange
        je      .t6
        jmp     .loop
.t0:    mov     dword [rbp+floormove_t.direction], -1
        call    P_FindHighestFloorSurrounding
        jmp     .setdest
.t1:    mov     dword [rbp+floormove_t.direction], -1
        call    P_FindLowestFloorSurrounding
        jmp     .setdest
.t2:    mov     dword [rbp+floormove_t.direction], -1
        mov     dword [rbp+floormove_t.speed], 4*FRACUNIT
        call    P_FindHighestFloorSurrounding
        cmp     dword [gameversion], exe_doom_1_2      ; 16.5.13
        je      .t2add
        cmp     eax, [r15+sector.floorheight]
        je      .setdest
.t2add: add     eax, 8*FRACUNIT
        jmp     .setdest
.t9:    mov     dword [rbp+floormove_t.crush], 1
.t3:    call    P_FindLowestCeilingSurrounding
        cmp     eax, [r15+sector.ceilingheight]
        jle     .t3a
        mov     eax, [r15+sector.ceilingheight]
.t3a:   cmp     r12d, p4_fl_raiseFloorCrush
        jne     .setdest
        sub     eax, 8*FRACUNIT
        jmp     .setdest
.t10:   mov     dword [rbp+floormove_t.speed], 4*FRACUNIT
.t4:    mov     esi, [r15+sector.floorheight]
        call    P_FindNextHighestFloor
        jmp     .setdest
.t7:    mov     eax, [r15+sector.floorheight]
        add     eax, 24*FRACUNIT
        jmp     .setdest
.t12:   mov     eax, [r15+sector.floorheight]
        add     eax, 512*FRACUNIT
        jmp     .setdest
.t8:    mov     eax, [r15+sector.floorheight]
        add     eax, 24*FRACUNIT
        mov     ecx, [rbx+line.frontsector]
        mov     edx, [rcx+sector.floorpic]
        mov     [r15+sector.floorpic], edx
        mov     edx, [rcx+sector.special]
        mov     [r15+sector.special], edx
        jmp     .setdest
.t5:    ; raise by shortest lower texture
        mov     r8d, MAXINT
        xor     ecx, ecx
.t5l:   cmp     ecx, [r15+sector.linecount]
        jge     .t5d
        mov     eax, [r15+sector.lines]
        mov     eax, [rax+rcx*4]
        test    byte [rax+line.flags], ML_TWOSIDED
        jz      .t5n
        xor     edx, edx
.t5s:   mov     edi, [rax+line.sidenum+rdx*4]
        cmp     edi, -1
        je      .t5ss
        imul    edi, edi, side_size
        add     edi, [sides]
        mov     edi, [rdi+side.bottomtexture]
        mov     esi, [textureheight]
        mov     edi, [rsi+rdi*4]
        cmp     edi, r8d
        jge     .t5ss
        mov     r8d, edi
.t5ss:  inc     edx
        cmp     edx, 2
        jl      .t5s
.t5n:   inc     ecx
        jmp     .t5l
.t5d:   mov     eax, [r15+sector.floorheight]
        add     eax, r8d
        jmp     .setdest
.t6:    ; lower to lowest and change (13.2 #32)
        mov     dword [rbp+floormove_t.direction], -1
        call    P_FindLowestFloorSurrounding
        mov     [rbp+floormove_t.floordestheight], eax
        mov     eax, [r15+sector.floorpic]
        mov     [rbp+floormove_t.texture], eax
        ; end of all line lists (they are stored one after another)
        xor     r9d, r9d
        xor     ecx, ecx
.t6e:   cmp     ecx, [numsectors]
        jge     .t6s
        imul    eax, ecx, sector_size
        add     eax, [sectors]
        mov     edx, [rax+sector.linecount]
        shl     edx, 2
        add     edx, [rax+sector.lines]
        cmp     edx, r9d
        jbe     .t6en
        mov     r9d, edx
.t6en:  inc     ecx
        jmp     .t6e
.t6s:   mov     r10d, [r15+sector.lines]     ; base: moving sector's list
        mov     r11d, r15d                    ; "sec": whose linecount bounds the loop
        xor     ecx, ecx
.t6l:   cmp     ecx, [r11+sector.linecount]
        jge     .loop
        lea     eax, [r10+rcx*4]
        cmp     eax, r9d
        jae     .loop
        mov     eax, [r10+rcx*4]
        test    byte [rax+line.flags], ML_TWOSIDED
        jz      .t6n
        mov     edx, [rax+line.sidenum]
        imul    edx, edx, side_size
        add     edx, [sides]
        mov     edi, [rdx+side.sector]
        cmp     edi, r15d
        jne     .t6x                          ; other sector is side 0's
        mov     edx, [rax+line.sidenum+4]
        cmp     edx, -1
        je      .t6n
        imul    edx, edx, side_size
        add     edx, [sides]
        mov     edi, [rdx+side.sector]
.t6x:   mov     r11d, edi
        cmp     dword [gameversion], exe_doom_1_2      ; 16.5.13: first neighbour
        je      .t6take
        mov     eax, [r11+sector.floorheight]
        cmp     eax, [rbp+floormove_t.floordestheight]
        jne     .t6n
.t6take:
        mov     eax, [r11+sector.floorpic]
        mov     [rbp+floormove_t.texture], eax
        mov     eax, [r11+sector.special]
        mov     [rbp+floormove_t.newspecial], eax
        jmp     .loop
.t6n:   inc     ecx
        jmp     .t6l
.setdest:
        mov     [rbp+floormove_t.floordestheight], eax
        jmp     .loop
.done:  mov     eax, r14d
        add     rsp, 16
        P4_POPALL
        ret

; EV_BuildStairs(line, type)   type 0 = build8, 1 = turbo16
EV_BuildStairs:
        P4_PUSHALL
        sub     rsp, 24
        mov     ebx, edi
        mov     dword [rsp], FRACUNIT/4          ; speed
        mov     dword [rsp+4], 8*FRACUNIT        ; stairsize
        test    esi, esi
        jz      .s0
        mov     dword [rsp], 4*FRACUNIT
        mov     dword [rsp+4], 16*FRACUNIT
.s0:    mov     r13d, -1
        xor     r14d, r14d
.loop:  mov     edi, ebx
        mov     esi, r13d
        call    P_FindSectorFromLineTag
        test    eax, eax
        js      .done
        mov     r13d, eax
        imul    r15d, eax, sector_size
        add     r15d, [sectors]
        cmp     dword [r15+sector.specialdata], 0
        jne     .loop
        mov     r14d, 1
        mov     eax, [r15+sector.floorheight]
        add     eax, [rsp+4]
        mov     [rsp+8], eax                     ; height
        mov     eax, [r15+sector.floorpic]
        mov     [rsp+12], eax                    ; texture
.step:  P4_NEWMOVER
        mov     [r15+sector.specialdata], ebp
        mov     dword [rbp+thinker.function], T_MoveFloor
        mov     dword [rbp+floormove_t.direction], 1
        mov     [rbp+floormove_t.sector], r15d
        mov     eax, [rsp]
        mov     [rbp+floormove_t.speed], eax
        mov     eax, [rsp+8]
        mov     [rbp+floormove_t.floordestheight], eax
        mov     dword [rbp+floormove_t.crush], 10       ; 13.2 #25/#26
        mov     dword [rbp+floormove_t.type], 0
        xor     r12d, r12d                       ; i
.il:    cmp     r12d, [r15+sector.linecount]
        jge     .loop
        mov     eax, [r15+sector.lines]
        mov     eax, [rax+r12*4]
        test    byte [rax+line.flags], ML_TWOSIDED
        jz      .in
        cmp     [rax+line.frontsector], r15d
        jne     .in
        mov     ecx, [rax+line.backsector]
        test    ecx, ecx
        jz      .in
        mov     edx, [rcx+sector.floorpic]
        cmp     edx, [rsp+12]
        jne     .in
        mov     edx, [rsp+4]
        add     [rsp+8], edx
        cmp     dword [rcx+sector.specialdata], 0
        jne     .in
        mov     r15d, ecx
        mov     eax, ecx
        sub     eax, [sectors]
        xor     edx, edx
        mov     ecx, sector_size
        div     ecx
        mov     r13d, eax
        jmp     .step
.in:    inc     r12d
        jmp     .il
.done:  mov     eax, r14d
        add     rsp, 24
        P4_POPALL
        ret

; EV_DoDonut(line) -> eax   (13.2 #23)
EV_DoDonut:
        P4_PUSHALL
        sub     rsp, 8
        mov     ebx, edi
        mov     r13d, -1
        xor     r14d, r14d
.loop:  mov     edi, ebx
        mov     esi, r13d
        call    P_FindSectorFromLineTag
        test    eax, eax
        js      .done
        mov     r13d, eax
        imul    r15d, eax, sector_size           ; s1 (hole)
        add     r15d, [sectors]
        cmp     dword [r15+sector.specialdata], 0
        jne     .loop
        mov     r14d, 1
        mov     eax, [r15+sector.lines]
        mov     edx, [rax]
        P4_NEXTSEC rdx, r15d
        test    eax, eax
        jz      .done
        mov     r12d, eax                        ; s2 (ring)
        xor     ecx, ecx
.il:    cmp     ecx, [r12+sector.linecount]
        jge     .loop
        mov     eax, [r12+sector.lines]
        mov     eax, [rax+rcx*4]
        mov     edx, [rax+line.backsector]
        cmp     edx, r15d
        jne     .found
        inc     ecx
        jmp     .il
.found: xor     eax, eax                         ; s3 missing: height 0, flat 22
        mov     ecx, 22
        test    edx, edx
        jz      .h
        mov     eax, [rdx+sector.floorheight]
        mov     ecx, [rdx+sector.floorpic]
.h:     mov     [rsp], eax
        mov     [rsp+4], ecx
        ; rising ring
        P4_NEWMOVER
        mov     [r12+sector.specialdata], ebp
        mov     dword [rbp+thinker.function], T_MoveFloor
        mov     dword [rbp+floormove_t.type], p4_fl_donutRaise
        mov     dword [rbp+floormove_t.crush], 0
        mov     dword [rbp+floormove_t.direction], 1
        mov     [rbp+floormove_t.sector], r12d
        mov     dword [rbp+floormove_t.speed], FRACUNIT/2
        mov     eax, [rsp+4]
        mov     [rbp+floormove_t.texture], eax
        mov     dword [rbp+floormove_t.newspecial], 0
        mov     eax, [rsp]
        mov     [rbp+floormove_t.floordestheight], eax
        ; lowering hole
        P4_NEWMOVER
        mov     [r15+sector.specialdata], ebp
        mov     dword [rbp+thinker.function], T_MoveFloor
        mov     dword [rbp+floormove_t.type], p4_fl_lowerFloor
        mov     dword [rbp+floormove_t.crush], 0
        mov     dword [rbp+floormove_t.direction], -1
        mov     [rbp+floormove_t.sector], r15d
        mov     dword [rbp+floormove_t.speed], FRACUNIT/2
        mov     eax, [rsp]
        mov     [rbp+floormove_t.floordestheight], eax
        jmp     .loop
.done:  mov     eax, r14d
        add     rsp, 8
        P4_POPALL
        ret

; =====================================================================
; CEILINGS
; =====================================================================
; T_MoveCeiling(ceiling)
T_MoveCeiling:
        push    rbx
        push    r12
        push    r13
        mov     ebx, edi
        mov     r12d, [rbx+ceiling_t.sector]
        mov     eax, [rbx+ceiling_t.direction]
        cmp     eax, 1
        je      .up
        cmp     eax, -1
        je      .down
        jmp     .ret
.up:    mov     edi, r12d
        mov     esi, [rbx+ceiling_t.speed]
        mov     edx, [rbx+ceiling_t.topheight]
        xor     ecx, ecx
        mov     r8d, 1
        mov     r9d, 1
        call    T_MovePlane
        mov     r13d, eax
        call    .stnmov
        cmp     r13d, 2
        jne     .ret
        mov     eax, [rbx+ceiling_t.type]
        cmp     eax, p4_ce_raiseToHighest
        je      .remove
        cmp     eax, p4_ce_silentCrushAndRaise
        jne     .u2
        P4_SECSND r12, p4_sfx_pstop
        jmp     .godown
.u2:    cmp     eax, p4_ce_fastCrushAndRaise
        je      .godown
        cmp     eax, p4_ce_crushAndRaise
        jne     .ret
.godown:
        mov     dword [rbx+ceiling_t.direction], -1
        jmp     .ret
.down:  mov     edi, r12d
        mov     esi, [rbx+ceiling_t.speed]
        mov     edx, [rbx+ceiling_t.bottomheight]
        mov     ecx, [rbx+ceiling_t.crush]
        mov     r8d, 1
        mov     r9d, -1
        call    T_MovePlane
        mov     r13d, eax
        call    .stnmov
        mov     eax, [rbx+ceiling_t.type]
        cmp     r13d, 2
        jne     .dcr
        cmp     eax, p4_ce_silentCrushAndRaise
        jne     .d1
        P4_SECSND r12, p4_sfx_pstop
        jmp     .d2
.d1:    cmp     eax, p4_ce_crushAndRaise
        jne     .d3
.d2:    mov     dword [rbx+ceiling_t.speed], FRACUNIT
        jmp     .goup
.d3:    cmp     eax, p4_ce_fastCrushAndRaise
        je      .goup
        cmp     eax, p4_ce_lowerAndCrush
        je      .remove
        cmp     eax, p4_ce_lowerToFloor
        je      .remove
        jmp     .ret
.goup:  mov     dword [rbx+ceiling_t.direction], 1
        jmp     .ret
.dcr:   cmp     r13d, 1
        jne     .ret
        cmp     eax, p4_ce_silentCrushAndRaise
        je      .slow
        cmp     eax, p4_ce_crushAndRaise
        je      .slow
        cmp     eax, p4_ce_lowerAndCrush
        jne     .ret
.slow:  mov     dword [rbx+ceiling_t.speed], FRACUNIT/8
        jmp     .ret
.remove:
        mov     edi, ebx
        call    P_RemoveActiveCeiling
.ret:   pop     r13
        pop     r12
        pop     rbx
        ret
.stnmov:
        test    dword [leveltime], 7
        jnz     .sr
        cmp     dword [rbx+ceiling_t.type], p4_ce_silentCrushAndRaise
        je      .sr
        P4_SECSND r12, p4_sfx_stnmov
.sr:    ret

; EV_DoCeiling(line, type) -> eax
EV_DoCeiling:
        P4_PUSHALL
        mov     ebx, edi
        mov     r12d, esi
        mov     r13d, -1
        xor     r14d, r14d
        cmp     r12d, p4_ce_crushAndRaise
        jb      .loop
        call    P_ActivateInStasisCeiling        ; types 3,4,5 (rdi = line)
.loop:  mov     edi, ebx
        mov     esi, r13d
        call    P_FindSectorFromLineTag
        test    eax, eax
        js      .done
        mov     r13d, eax
        imul    r15d, eax, sector_size
        add     r15d, [sectors]
        cmp     dword [r15+sector.specialdata], 0
        jne     .loop
        mov     r14d, 1
        P4_NEWMOVER
        mov     [r15+sector.specialdata], ebp
        mov     dword [rbp+thinker.function], T_MoveCeiling
        mov     [rbp+ceiling_t.sector], r15d
        mov     dword [rbp+ceiling_t.crush], 0
        mov     eax, [r15+sector.floorheight]
        cmp     r12d, p4_ce_fastCrushAndRaise
        jne     .c35
        mov     dword [rbp+ceiling_t.crush], 1
        mov     ecx, [r15+sector.ceilingheight]
        mov     [rbp+ceiling_t.topheight], ecx
        add     eax, 8*FRACUNIT
        mov     [rbp+ceiling_t.bottomheight], eax
        mov     dword [rbp+ceiling_t.direction], -1
        mov     dword [rbp+ceiling_t.speed], 2*FRACUNIT
        jmp     .fin
.c35:   cmp     r12d, p4_ce_silentCrushAndRaise
        je      .c3
        cmp     r12d, p4_ce_crushAndRaise
        jne     .c02
.c3:    mov     dword [rbp+ceiling_t.crush], 1
        mov     ecx, [r15+sector.ceilingheight]
        mov     [rbp+ceiling_t.topheight], ecx
        jmp     .low
.c02:   cmp     r12d, p4_ce_lowerToFloor
        je      .low
        cmp     r12d, p4_ce_lowerAndCrush
        jne     .c1
.low:   cmp     r12d, p4_ce_lowerToFloor
        je      .low2
        add     eax, 8*FRACUNIT
.low2:  mov     [rbp+ceiling_t.bottomheight], eax
        mov     dword [rbp+ceiling_t.direction], -1
        mov     dword [rbp+ceiling_t.speed], FRACUNIT
        jmp     .fin
.c1:    cmp     r12d, p4_ce_raiseToHighest
        jne     .fin
        mov     edi, r15d
        call    P_FindHighestCeilingSurrounding
        mov     [rbp+ceiling_t.topheight], eax
        mov     dword [rbp+ceiling_t.direction], 1
        mov     dword [rbp+ceiling_t.speed], FRACUNIT
.fin:   mov     eax, [r15+sector.tag]
        mov     [rbp+ceiling_t.tag], eax
        mov     [rbp+ceiling_t.type], r12d
        mov     edi, ebp
        call    P_AddActiveCeiling
        jmp     .loop
.done:  mov     eax, r14d
        P4_POPALL
        ret

; P_AddActiveCeiling(c)
P_AddActiveCeiling:
        xor     eax, eax
.l:     cmp     dword [activeceilings+rax*4], 0
        je      .put
        inc     eax
        cmp     eax, p4_MAXCEILINGS
        jl      .l
        ret
.put:   mov     [activeceilings+rax*4], edi
        ret

; P_RemoveActiveCeiling(c)
P_RemoveActiveCeiling:
        xor     eax, eax
.l:     cmp     [activeceilings+rax*4], edi
        je      .rem
        inc     eax
        cmp     eax, p4_MAXCEILINGS
        jl      .l
        ret
.rem:   mov     dword [activeceilings+rax*4], 0
        mov     edi, edi
        mov     eax, [rdi+ceiling_t.sector]
        mov     dword [rax+sector.specialdata], 0
        jmp     P_RemoveThinker

; P_ActivateInStasisCeiling(line)
P_ActivateInStasisCeiling:
        mov     ecx, [rdi+line.tag]
        xor     eax, eax
.l:     mov     edx, [activeceilings+rax*4]
        test    edx, edx
        jz      .n
        cmp     [rdx+ceiling_t.tag], ecx
        jne     .n
        cmp     dword [rdx+ceiling_t.direction], 0
        jne     .n
        mov     esi, [rdx+ceiling_t.olddirection]
        mov     [rdx+ceiling_t.direction], esi
        mov     dword [rdx+thinker.function], T_MoveCeiling
.n:     inc     eax
        cmp     eax, p4_MAXCEILINGS
        jl      .l
        ret

; EV_CeilingCrushStop(line) -> eax
EV_CeilingCrushStop:
        mov     ecx, [rdi+line.tag]
        xor     eax, eax
        xor     r8d, r8d
.l:     mov     edx, [activeceilings+r8*4]
        test    edx, edx
        jz      .n
        cmp     [rdx+ceiling_t.tag], ecx
        jne     .n
        mov     esi, [rdx+ceiling_t.direction]
        test    esi, esi
        jz      .n
        mov     [rdx+ceiling_t.olddirection], esi
        mov     dword [rdx+thinker.function], 0
        mov     dword [rdx+ceiling_t.direction], 0
        mov     eax, 1
.n:     inc     r8d
        cmp     r8d, p4_MAXCEILINGS
        jl      .l
        ret

; =====================================================================
; PLATS
; =====================================================================
; T_PlatRaise(plat)
T_PlatRaise:
        push    rbx
        push    r12
        mov     ebx, edi
        mov     r12d, [rbx+plat_t.sector]
        mov     eax, [rbx+plat_t.status]
        cmp     eax, p4_ps_up
        je      .up
        cmp     eax, p4_ps_down
        je      .down
        cmp     eax, p4_ps_waiting
        je      .wait
        jmp     .ret
.up:    mov     edi, r12d
        mov     esi, [rbx+plat_t.speed]
        mov     edx, [rbx+plat_t.high]
        mov     ecx, [rbx+plat_t.crush]
        xor     r8d, r8d
        mov     r9d, 1
        call    T_MovePlane
        push    rax
        push    rax
        mov     ecx, [rbx+plat_t.type]
        cmp     ecx, p4_pl_raiseAndChange
        je      .usnd
        cmp     ecx, p4_pl_raiseToNearestAndChange
        jne     .unos
.usnd:  test    dword [leveltime], 7
        jnz     .unos
        P4_SECSND r12, p4_sfx_stnmov
.unos:  pop     rax
        pop     rax
        cmp     eax, 1
        jne     .upast
        cmp     dword [rbx+plat_t.crush], 0
        jne     .upast
        mov     eax, [rbx+plat_t.wait]
        mov     [rbx+plat_t.count], eax
        mov     dword [rbx+plat_t.status], p4_ps_down
        P4_SECSND r12, p4_sfx_pstart
        jmp     .ret
.upast: cmp     eax, 2
        jne     .ret
        mov     eax, [rbx+plat_t.wait]
        mov     [rbx+plat_t.count], eax
        mov     dword [rbx+plat_t.status], p4_ps_waiting
        P4_SECSND r12, p4_sfx_pstop
        mov     eax, [rbx+plat_t.type]
        cmp     eax, p4_pl_blazeDWUS
        je      .rem
        cmp     eax, p4_pl_downWaitUpStay
        je      .rem
        cmp     eax, p4_pl_raiseAndChange
        je      .rem
        cmp     eax, p4_pl_raiseToNearestAndChange
        jne     .ret
        cmp     dword [gameversion], exe_doom_1_2      ; 16.5.14
        je      .ret
.rem:   mov     edi, ebx
        call    P_RemoveActivePlat
        jmp     .ret
.down:  mov     edi, r12d
        mov     esi, [rbx+plat_t.speed]
        mov     edx, [rbx+plat_t.low]
        xor     ecx, ecx
        xor     r8d, r8d
        mov     r9d, -1
        call    T_MovePlane
        cmp     eax, 2
        jne     .ret
        mov     eax, [rbx+plat_t.wait]
        mov     [rbx+plat_t.count], eax
        mov     dword [rbx+plat_t.status], p4_ps_waiting
        P4_SECSND r12, p4_sfx_pstop
        jmp     .ret
.wait:  dec     dword [rbx+plat_t.count]
        jnz     .ret
        mov     eax, [r12+sector.floorheight]
        mov     ecx, p4_ps_down
        cmp     eax, [rbx+plat_t.low]
        jne     .w1
        mov     ecx, p4_ps_up
.w1:    mov     [rbx+plat_t.status], ecx
        P4_SECSND r12, p4_sfx_pstart
.ret:   pop     r12
        pop     rbx
        ret

; EV_DoPlat(line, type, amount) -> eax
EV_DoPlat:
        P4_PUSHALL
        sub     rsp, 8
        mov     ebx, edi
        mov     r12d, esi
        mov     [rsp], edx
        mov     r13d, -1
        xor     r14d, r14d
        cmp     r12d, p4_pl_perpetualRaise
        jne     .loop
        mov     edi, [rbx+line.tag]
        call    P_ActivateInStasis
.loop:  mov     edi, ebx
        mov     esi, r13d
        call    P_FindSectorFromLineTag
        test    eax, eax
        js      .done
        mov     r13d, eax
        imul    r15d, eax, sector_size
        add     r15d, [sectors]
        cmp     dword [r15+sector.specialdata], 0
        jne     .loop
        mov     r14d, 1
        P4_NEWMOVER
        mov     [rbp+plat_t.type], r12d
        mov     [rbp+plat_t.sector], r15d
        mov     [r15+sector.specialdata], ebp
        mov     dword [rbp+thinker.function], T_PlatRaise
        mov     dword [rbp+plat_t.crush], 0
        mov     eax, [rbx+line.tag]
        mov     [rbp+plat_t.tag], eax
        cmp     r12d, p4_pl_raiseToNearestAndChange
        je      .p3
        cmp     r12d, p4_pl_raiseAndChange
        je      .p2
        cmp     r12d, p4_pl_downWaitUpStay
        je      .p1
        cmp     r12d, p4_pl_blazeDWUS
        je      .p4
        cmp     r12d, p4_pl_perpetualRaise
        je      .p0
        jmp     .add
.p3:    mov     dword [rbp+plat_t.speed], FRACUNIT/2
        mov     eax, [rbx+line.frontsector]
        mov     eax, [rax+sector.floorpic]
        mov     [r15+sector.floorpic], eax
        mov     edi, r15d
        mov     esi, [r15+sector.floorheight]
        call    P_FindNextHighestFloor
        mov     [rbp+plat_t.high], eax
        mov     dword [rbp+plat_t.wait], 0
        mov     dword [rbp+plat_t.status], p4_ps_up
        mov     dword [r15+sector.special], 0
        P4_SECSND r15, p4_sfx_stnmov
        jmp     .add
.p2:    mov     dword [rbp+plat_t.speed], FRACUNIT/2
        mov     eax, [rbx+line.frontsector]
        mov     eax, [rax+sector.floorpic]
        mov     [r15+sector.floorpic], eax
        mov     eax, [rsp]
        shl     eax, FRACBITS
        add     eax, [r15+sector.floorheight]
        mov     [rbp+plat_t.high], eax
        mov     dword [rbp+plat_t.wait], 0
        mov     dword [rbp+plat_t.status], p4_ps_up
        P4_SECSND r15, p4_sfx_stnmov
        jmp     .add
.p1:    mov     dword [rbp+plat_t.speed], 4*FRACUNIT
        jmp     .dwus
.p4:    mov     dword [rbp+plat_t.speed], 8*FRACUNIT
.dwus:  call    .lowset
        mov     eax, [r15+sector.floorheight]
        mov     [rbp+plat_t.high], eax
        mov     dword [rbp+plat_t.wait], 35*3
        mov     dword [rbp+plat_t.status], p4_ps_down
        P4_SECSND r15, p4_sfx_pstart
        jmp     .add
.p0:    mov     dword [rbp+plat_t.speed], FRACUNIT
        call    .lowset
        mov     edi, r15d
        call    P_FindHighestFloorSurrounding
        cmp     eax, [r15+sector.floorheight]
        jge     .p0h
        mov     eax, [r15+sector.floorheight]
.p0h:   mov     [rbp+plat_t.high], eax
        mov     dword [rbp+plat_t.wait], 35*3
        call    P_Random
        and     eax, 1
        mov     [rbp+plat_t.status], eax
        P4_SECSND r15, p4_sfx_pstart
.add:   mov     edi, ebp
        call    P_AddActivePlat
        jmp     .loop
.done:  mov     eax, r14d
        add     rsp, 8
        P4_POPALL
        ret
.lowset:
        mov     edi, r15d
        call    P_FindLowestFloorSurrounding
        cmp     eax, [r15+sector.floorheight]
        jle     .ls
        mov     eax, [r15+sector.floorheight]
.ls:    mov     [rbp+plat_t.low], eax
        ret

; P_ActivateInStasis(tag)
P_ActivateInStasis:
        xor     eax, eax
.l:     mov     edx, [activeplats+rax*4]
        test    edx, edx
        jz      .n
        cmp     [rdx+plat_t.tag], edi
        jne     .n
        cmp     dword [rdx+plat_t.status], p4_ps_in_stasis
        jne     .n
        mov     ecx, [rdx+plat_t.oldstatus]
        mov     [rdx+plat_t.status], ecx
        mov     dword [rdx+thinker.function], T_PlatRaise
.n:     inc     eax
        cmp     eax, p4_MAXPLATS
        jl      .l
        ret

; EV_StopPlat(line)
EV_StopPlat:
        mov     ecx, [rdi+line.tag]
        xor     eax, eax
.l:     mov     edx, [activeplats+rax*4]
        test    edx, edx
        jz      .n
        mov     esi, [rdx+plat_t.status]
        cmp     esi, p4_ps_in_stasis
        je      .n
        cmp     [rdx+plat_t.tag], ecx
        jne     .n
        mov     [rdx+plat_t.oldstatus], esi
        mov     dword [rdx+plat_t.status], p4_ps_in_stasis
        mov     dword [rdx+thinker.function], 0
.n:     inc     eax
        cmp     eax, p4_MAXPLATS
        jl      .l
        ret

; P_AddActivePlat(plat)
P_AddActivePlat:
        xor     eax, eax
.l:     cmp     dword [activeplats+rax*4], 0
        je      .put
        inc     eax
        cmp     eax, p4_MAXPLATS
        jl      .l
        lea     rdi, [p4_err_noplats]
        jmp     I_Error
.put:   mov     [activeplats+rax*4], edi
        ret

; P_RemoveActivePlat(plat)
P_RemoveActivePlat:
        xor     eax, eax
.l:     cmp     [activeplats+rax*4], edi
        je      .rem
        inc     eax
        cmp     eax, p4_MAXPLATS
        jl      .l
        lea     rdi, [p4_err_findplat]
        jmp     I_Error
.rem:   mov     edi, edi
        mov     ecx, [rdi+plat_t.sector]
        mov     dword [rcx+sector.specialdata], 0
        mov     dword [activeplats+rax*4], 0
        jmp     P_RemoveThinker

; =====================================================================
; LIGHTS
; =====================================================================
; T_FireFlicker(flick)
T_FireFlicker:
        push    rbx
        mov     ebx, edi
        dec     dword [rbx+fireflicker_t.count]
        jnz     .ret
        call    P_Random
        and     eax, 3
        shl     eax, 4                           ; amount
        mov     edx, [rbx+fireflicker_t.sector]
        mov     ecx, [rdx+sector.lightlevel]
        sub     ecx, eax
        cmp     ecx, [rbx+fireflicker_t.minlight]
        jge     .max
        mov     ecx, [rbx+fireflicker_t.minlight]
        jmp     .st
.max:   mov     ecx, [rbx+fireflicker_t.maxlight]
        sub     ecx, eax
.st:    movsx   ecx, cx
        mov     [rdx+sector.lightlevel], ecx
        mov     dword [rbx+fireflicker_t.count], 4
.ret:   pop     rbx
        ret

; P_SpawnFireFlicker(sector)
P_SpawnFireFlicker:
        push    rbx
        push    rbp
        mov     ebx, edi
        mov     dword [rbx+sector.special], 0
        P4_NEWMOVER
        mov     dword [rbp+thinker.function], T_FireFlicker
        mov     [rbp+fireflicker_t.sector], ebx
        mov     eax, [rbx+sector.lightlevel]
        mov     [rbp+fireflicker_t.maxlight], eax
        mov     edi, ebx
        mov     esi, eax
        call    P_FindMinSurroundingLight
        add     eax, 16
        mov     [rbp+fireflicker_t.minlight], eax
        mov     dword [rbp+fireflicker_t.count], 4
        pop     rbp
        pop     rbx
        ret

; T_LightFlash(flash)
T_LightFlash:
        push    rbx
        mov     ebx, edi
        dec     dword [rbx+lightflash_t.count]
        jnz     .ret
        mov     edx, [rbx+lightflash_t.sector]
        mov     eax, [rdx+sector.lightlevel]
        cmp     eax, [rbx+lightflash_t.maxlight]
        jne     .bright
        mov     eax, [rbx+lightflash_t.minlight]
        movsx   eax, ax
        mov     [rdx+sector.lightlevel], eax
        call    P_Random
        and     eax, [rbx+lightflash_t.mintime]
        jmp     .cnt
.bright:
        mov     eax, [rbx+lightflash_t.maxlight]
        movsx   eax, ax
        mov     [rdx+sector.lightlevel], eax
        call    P_Random
        and     eax, [rbx+lightflash_t.maxtime]
.cnt:   inc     eax
        mov     [rbx+lightflash_t.count], eax
.ret:   pop     rbx
        ret

; P_SpawnLightFlash(sector)
P_SpawnLightFlash:
        push    rbx
        push    rbp
        mov     ebx, edi
        mov     dword [rbx+sector.special], 0
        P4_NEWMOVER
        mov     dword [rbp+thinker.function], T_LightFlash
        mov     [rbp+lightflash_t.sector], ebx
        mov     eax, [rbx+sector.lightlevel]
        mov     [rbp+lightflash_t.maxlight], eax
        mov     edi, ebx
        mov     esi, eax
        call    P_FindMinSurroundingLight
        mov     [rbp+lightflash_t.minlight], eax
        mov     dword [rbp+lightflash_t.maxtime], 64
        mov     dword [rbp+lightflash_t.mintime], 7
        call    P_Random
        and     eax, 64
        inc     eax
        mov     [rbp+lightflash_t.count], eax
        pop     rbp
        pop     rbx
        ret

; T_StrobeFlash(flash)
T_StrobeFlash:
        mov     edi, edi
        dec     dword [rdi+strobe_t.count]
        jnz     .ret
        mov     edx, [rdi+strobe_t.sector]
        mov     eax, [rdx+sector.lightlevel]
        cmp     eax, [rdi+strobe_t.minlight]
        jne     .notmin
        mov     eax, [rdi+strobe_t.maxlight]
        movsx   eax, ax
        mov     [rdx+sector.lightlevel], eax
        mov     eax, [rdi+strobe_t.brighttime]
        mov     [rdi+strobe_t.count], eax
        ret
.notmin:
        mov     eax, [rdi+strobe_t.minlight]
        movsx   eax, ax
        mov     [rdx+sector.lightlevel], eax
        mov     eax, [rdi+strobe_t.darktime]
        mov     [rdi+strobe_t.count], eax
.ret:   ret

; P_SpawnStrobeFlash(sector, fastOrSlow, inSync)
P_SpawnStrobeFlash:
        push    rbx
        push    rbp
        push    r12
        push    r13
        mov     ebx, edi
        mov     r12d, esi
        mov     r13d, edx
        P4_NEWMOVER
        mov     [rbp+strobe_t.sector], ebx
        mov     [rbp+strobe_t.darktime], r12d
        mov     dword [rbp+strobe_t.brighttime], 5
        mov     dword [rbp+thinker.function], T_StrobeFlash
        mov     eax, [rbx+sector.lightlevel]
        mov     [rbp+strobe_t.maxlight], eax
        mov     edi, ebx
        mov     esi, eax
        call    P_FindMinSurroundingLight
        cmp     eax, [rbp+strobe_t.maxlight]
        jne     .m
        xor     eax, eax
.m:     mov     [rbp+strobe_t.minlight], eax
        mov     dword [rbx+sector.special], 0
        mov     eax, 1
        test    r13d, r13d
        jnz     .c
        call    P_Random
        and     eax, 7
        inc     eax
.c:     mov     [rbp+strobe_t.count], eax
        pop     r13
        pop     r12
        pop     rbp
        pop     rbx
        ret

; EV_StartLightStrobing(line)
EV_StartLightStrobing:
        push    rbx
        push    r12
        mov     ebx, edi
        mov     r12d, -1
.loop:  mov     edi, ebx
        mov     esi, r12d
        call    P_FindSectorFromLineTag
        test    eax, eax
        js      .done
        mov     r12d, eax
        imul    edi, eax, sector_size
        add     edi, [sectors]
        cmp     dword [rdi+sector.specialdata], 0
        jne     .loop
        mov     esi, 35
        xor     edx, edx
        call    P_SpawnStrobeFlash
        jmp     .loop
.done:  pop     r12
        pop     rbx
        ret

; EV_TurnTagLightsOff(line)
EV_TurnTagLightsOff:
        push    rbx
        push    r12
        push    r13
        mov     r13d, [rdi+line.tag]
        xor     r12d, r12d
.loop:  cmp     r12d, [numsectors]
        jge     .done
        imul    ebx, r12d, sector_size
        add     ebx, [sectors]
        cmp     [rbx+sector.tag], r13d
        jne     .n
        mov     edi, ebx
        mov     esi, [rbx+sector.lightlevel]
        call    P_FindMinSurroundingLight
        mov     [rbx+sector.lightlevel], eax
.n:     inc     r12d
        jmp     .loop
.done:  pop     r13
        pop     r12
        pop     rbx
        ret

; EV_LightTurnOn(line, bright)
EV_LightTurnOn:
        push    rbx
        push    r12
        push    r13
        push    r14
        mov     r13d, [rdi+line.tag]
        mov     r14d, esi
        xor     r12d, r12d
.loop:  cmp     r12d, [numsectors]
        jge     .done
        imul    ebx, r12d, sector_size
        add     ebx, [sectors]
        cmp     [rbx+sector.tag], r13d
        jne     .n
        test    r14d, r14d
        jnz     .set
        mov     edi, ebx
        mov     esi, sector.lightlevel
        xor     edx, edx
        mov     ecx, 1
        call    p4_scan                          ; highest neighbour light above 0
        mov     r14d, eax
.set:   mov     eax, r14d
        movsx   eax, ax
        mov     [rbx+sector.lightlevel], eax
.n:     inc     r12d
        jmp     .loop
.done:  pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; T_Glow(g)
T_Glow:
        mov     edi, edi
        mov     edx, [rdi+glow_t.sector]
        mov     eax, [rdx+sector.lightlevel]
        mov     ecx, [rdi+glow_t.direction]
        cmp     ecx, -1
        je      .down
        cmp     ecx, 1
        je      .up
        ret
.down:  sub     eax, 8
        movsx   eax, ax
        cmp     eax, [rdi+glow_t.minlight]
        jg      .st
        add     eax, 8
        movsx   eax, ax
        mov     dword [rdi+glow_t.direction], 1
        jmp     .st
.up:    add     eax, 8
        movsx   eax, ax
        cmp     eax, [rdi+glow_t.maxlight]
        jl      .st
        sub     eax, 8
        movsx   eax, ax
        mov     dword [rdi+glow_t.direction], -1
.st:    mov     [rdx+sector.lightlevel], eax
        ret

; P_SpawnGlowingLight(sector)
P_SpawnGlowingLight:
        push    rbx
        push    rbp
        mov     ebx, edi
        P4_NEWMOVER
        mov     [rbp+glow_t.sector], ebx
        mov     edi, ebx
        mov     esi, [rbx+sector.lightlevel]
        call    P_FindMinSurroundingLight
        mov     [rbp+glow_t.minlight], eax
        mov     eax, [rbx+sector.lightlevel]
        mov     [rbp+glow_t.maxlight], eax
        mov     dword [rbp+thinker.function], T_Glow
        mov     dword [rbp+glow_t.direction], -1
        mov     dword [rbx+sector.special], 0
        pop     rbp
        pop     rbx
        ret
