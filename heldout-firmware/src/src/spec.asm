; =====================================================================
; spec.asm -- p4_: p_spec.c, p_switch.c, p_telept.c
; (movers are in spec_movers.asm)
; =====================================================================

; ---------------- private constants ----------------
%define p4_MAXANIMS      32
%define p4_MAXBUTTONS    16
%define p4_BUTTONTIME    35
%define p4_MAXSWITCHES   50
%define p4_MAXLINEANIMS  64
%define p4_MAXCEILINGS   30
%define p4_MAXPLATS      30

; sound numbers (sounds.json)
%define p4_sfx_pstart 18
%define p4_sfx_pstop  19
%define p4_sfx_doropn 20
%define p4_sfx_dorcls 21
%define p4_sfx_stnmov 22
%define p4_sfx_swtchn 23
%define p4_sfx_swtchx 24
%define p4_sfx_oof    34
%define p4_sfx_telept 35
%define p4_sfx_bdopn  88
%define p4_sfx_bdcls  89

; object types (things.json)
%define p4_MT_BRUISERSHOT  16
%define p4_MT_TROOPSHOT    31
%define p4_MT_HEADSHOT     32
%define p4_MT_ROCKET       33
%define p4_MT_PLASMA       34
%define p4_MT_BFG          35
%define p4_MT_TFOG         39
%define p4_MT_TELEPORTMAN  41

; door types (vldoor_e)
%define p4_dr_normal          0
%define p4_dr_close30ThenOpen 1
%define p4_dr_close           2
%define p4_dr_open            3
%define p4_dr_raiseIn5Mins    4
%define p4_dr_blazeRaise      5
%define p4_dr_blazeOpen       6
%define p4_dr_blazeClose      7
; floor types (floor_e)
%define p4_fl_lowerFloor           0
%define p4_fl_lowerFloorToLowest   1
%define p4_fl_turboLower           2
%define p4_fl_raiseFloor           3
%define p4_fl_raiseFloorToNearest  4
%define p4_fl_raiseToTexture       5
%define p4_fl_lowerAndChange       6
%define p4_fl_raiseFloor24         7
%define p4_fl_raiseFloor24AndChange 8
%define p4_fl_raiseFloorCrush      9
%define p4_fl_raiseFloorTurbo      10
%define p4_fl_donutRaise           11
%define p4_fl_raiseFloor512        12
; ceiling types
%define p4_ce_lowerToFloor        0
%define p4_ce_raiseToHighest      1
%define p4_ce_lowerAndCrush       2
%define p4_ce_crushAndRaise       3
%define p4_ce_fastCrushAndRaise   4
%define p4_ce_silentCrushAndRaise 5
; plat types / status
%define p4_pl_perpetualRaise 0
%define p4_pl_downWaitUpStay 1
%define p4_pl_raiseAndChange 2
%define p4_pl_raiseToNearestAndChange 3
%define p4_pl_blazeDWUS 4
%define p4_ps_up 0
%define p4_ps_down 1
%define p4_ps_waiting 2
%define p4_ps_in_stasis 3

; button_t.  The returning-switch sound origin of place i is &buttonlist[i+1]
; viewed as a mobj: its x (offset 12) is the next place's btimer and its
; y (offset 16) the always-zero field (13.2 #29).
struc p4_button
  .line:     resd 1
  .where:    resd 1
  .btexture: resd 1
  .btimer:   resd 1
  .zero:     resd 1
  .soundorg: resd 1
  .pad:      resd 2
endstruc

struc p4_anim
  .istexture: resd 1
  .picnum:    resd 1
  .basepic:   resd 1
  .numpics:   resd 1
  .speed:     resd 1
endstruc

; play a sound from the middle of a sector (reg = sector pointer, 64-bit)
%macro P4_SECSND 2
  lea rdi, [%1+sector.soundorg]
  mov esi, %2
  call S_StartSound
%endmacro

; eax = neighbor of sector %2 (reg32) across line %1 (reg64), or 0
%macro P4_NEXTSEC 2
  xor eax, eax
  test byte [%1+line.flags], ML_TWOSIDED
  jz %%done
  mov eax, [%1+line.frontsector]
  cmp eax, %2
  jne %%done
  mov eax, [%1+line.backsector]
%%done:
%endmacro

; copy 8-char name at %1 into p4_namebuf (zero-terminated), rdi = buffer
%macro P4_NAME 1
  mov rax, [%1]
  mov [p4_namebuf], rax
  mov byte [p4_namebuf+8], 0
  lea rdi, [p4_namebuf]
%endmacro

; ---------------- data ----------------
section .data
p4_str_timer:   db '-timer', 0
p4_str_avg:     db '-avg', 0
p4_err_cycle:   db 'P_InitPicAnims: bad cycle', 0
p4_err_special: db 'P_PlayerInSpecialSector: unknown special', 0
p4_err_button:  db 'P_StartButton: no button slots left!', 0
p4_err_scroll:  db 'Too many scrolling wall linedefs', 0
p4_err_adj:     db 'Sector with more than 22 adjoining sectors', 0
p4_err_door1s:  db 'EV_VerticalDoor: DR special type on 1-sided linedef', 0
p4_err_noplats: db 'P_AddActivePlat: no more plats!', 0
p4_err_findplat: db "P_RemoveActivePlat: can't find plat!", 0

; crossing table: special, kind, arg, once, 0  (terminated by 0xff)
%define p4_xk_door 1
%define p4_xk_floor 2
%define p4_xk_ceil 3
%define p4_xk_plat 4
%define p4_xk_stairs 5
%define p4_xk_light 6
%define p4_xk_strobe 7
%define p4_xk_lightsoff 8
%define p4_xk_tele 9
%define p4_xk_telemon 10
%define p4_xk_exit 11
%define p4_xk_secret 12
%define p4_xk_stopplat 13
%define p4_xk_crushstop 14
%define p4_xk_sp40 15
p4_crosstab:
  db 2, p4_xk_door, p4_dr_open, 1, 0
  db 3, p4_xk_door, p4_dr_close, 1, 0
  db 4, p4_xk_door, p4_dr_normal, 1, 0
  db 5, p4_xk_floor, p4_fl_raiseFloor, 1, 0
  db 6, p4_xk_ceil, p4_ce_fastCrushAndRaise, 1, 0
  db 8, p4_xk_stairs, 0, 1, 0
  db 10, p4_xk_plat, p4_pl_downWaitUpStay, 1, 0
  db 12, p4_xk_light, 0, 1, 0
  db 13, p4_xk_light, 255, 1, 0
  db 16, p4_xk_door, p4_dr_close30ThenOpen, 1, 0
  db 17, p4_xk_strobe, 0, 1, 0
  db 19, p4_xk_floor, p4_fl_lowerFloor, 1, 0
  db 22, p4_xk_plat, p4_pl_raiseToNearestAndChange, 1, 0
  db 25, p4_xk_ceil, p4_ce_crushAndRaise, 1, 0
  db 30, p4_xk_floor, p4_fl_raiseToTexture, 1, 0
  db 35, p4_xk_light, 35, 1, 0
  db 36, p4_xk_floor, p4_fl_turboLower, 1, 0
  db 37, p4_xk_floor, p4_fl_lowerAndChange, 1, 0
  db 38, p4_xk_floor, p4_fl_lowerFloorToLowest, 1, 0
  db 39, p4_xk_tele, 0, 1, 0
  db 40, p4_xk_sp40, 0, 1, 0
  db 44, p4_xk_ceil, p4_ce_lowerAndCrush, 1, 0
  db 52, p4_xk_exit, 0, 0, 0
  db 53, p4_xk_plat, p4_pl_perpetualRaise, 1, 0
  db 54, p4_xk_stopplat, 0, 1, 0
  db 56, p4_xk_floor, p4_fl_raiseFloorCrush, 1, 0
  db 57, p4_xk_crushstop, 0, 1, 0
  db 58, p4_xk_floor, p4_fl_raiseFloor24, 1, 0
  db 59, p4_xk_floor, p4_fl_raiseFloor24AndChange, 1, 0
  db 104, p4_xk_lightsoff, 0, 1, 0
  db 108, p4_xk_door, p4_dr_blazeRaise, 1, 0
  db 109, p4_xk_door, p4_dr_blazeOpen, 1, 0
  db 100, p4_xk_stairs, 1, 1, 0
  db 110, p4_xk_door, p4_dr_blazeClose, 1, 0
  db 119, p4_xk_floor, p4_fl_raiseFloorToNearest, 1, 0
  db 121, p4_xk_plat, p4_pl_blazeDWUS, 1, 0
  db 124, p4_xk_secret, 0, 0, 0
  db 125, p4_xk_telemon, 0, 1, 0
  db 130, p4_xk_floor, p4_fl_raiseFloorTurbo, 1, 0
  db 141, p4_xk_ceil, p4_ce_silentCrushAndRaise, 1, 0
  ; retriggers
  db 72, p4_xk_ceil, p4_ce_lowerAndCrush, 0, 0
  db 73, p4_xk_ceil, p4_ce_crushAndRaise, 0, 0
  db 74, p4_xk_crushstop, 0, 0, 0
  db 75, p4_xk_door, p4_dr_close, 0, 0
  db 76, p4_xk_door, p4_dr_close30ThenOpen, 0, 0
  db 77, p4_xk_ceil, p4_ce_fastCrushAndRaise, 0, 0
  db 79, p4_xk_light, 35, 0, 0
  db 80, p4_xk_light, 0, 0, 0
  db 81, p4_xk_light, 255, 0, 0
  db 82, p4_xk_floor, p4_fl_lowerFloorToLowest, 0, 0
  db 83, p4_xk_floor, p4_fl_lowerFloor, 0, 0
  db 84, p4_xk_floor, p4_fl_lowerAndChange, 0, 0
  db 86, p4_xk_door, p4_dr_open, 0, 0
  db 87, p4_xk_plat, p4_pl_perpetualRaise, 0, 0
  db 88, p4_xk_plat, p4_pl_downWaitUpStay, 0, 0
  db 89, p4_xk_stopplat, 0, 0, 0
  db 90, p4_xk_door, p4_dr_normal, 0, 0
  db 91, p4_xk_floor, p4_fl_raiseFloor, 0, 0
  db 92, p4_xk_floor, p4_fl_raiseFloor24, 0, 0
  db 93, p4_xk_floor, p4_fl_raiseFloor24AndChange, 0, 0
  db 94, p4_xk_floor, p4_fl_raiseFloorCrush, 0, 0
  db 95, p4_xk_plat, p4_pl_raiseToNearestAndChange, 0, 0
  db 96, p4_xk_floor, p4_fl_raiseToTexture, 0, 0
  db 97, p4_xk_tele, 0, 0, 0
  db 98, p4_xk_floor, p4_fl_turboLower, 0, 0
  db 105, p4_xk_door, p4_dr_blazeRaise, 0, 0
  db 106, p4_xk_door, p4_dr_blazeOpen, 0, 0
  db 107, p4_xk_door, p4_dr_blazeClose, 0, 0
  db 120, p4_xk_plat, p4_pl_blazeDWUS, 0, 0
  db 126, p4_xk_telemon, 0, 0, 0
  db 128, p4_xk_floor, p4_fl_raiseFloorToNearest, 0, 0
  db 129, p4_xk_floor, p4_fl_raiseFloorTurbo, 0, 0
  db 0xff, 0, 0, 0, 0

; use table: special, kind, arg, useAgain, amount
%define p4_uk_vdoor 1
%define p4_uk_door 2
%define p4_uk_floor 3
%define p4_uk_ceil 4
%define p4_uk_plat 5
%define p4_uk_stairs 6
%define p4_uk_donut 7
%define p4_uk_locked 8
%define p4_uk_exit 9
%define p4_uk_secret 10
%define p4_uk_light 11
p4_usetab:
  db 1, p4_uk_vdoor, 0, 0, 0
  db 26, p4_uk_vdoor, 0, 0, 0
  db 27, p4_uk_vdoor, 0, 0, 0
  db 28, p4_uk_vdoor, 0, 0, 0
  db 31, p4_uk_vdoor, 0, 0, 0
  db 32, p4_uk_vdoor, 0, 0, 0
  db 33, p4_uk_vdoor, 0, 0, 0
  db 34, p4_uk_vdoor, 0, 0, 0
  db 117, p4_uk_vdoor, 0, 0, 0
  db 118, p4_uk_vdoor, 0, 0, 0
  ; switches
  db 7, p4_uk_stairs, 0, 0, 0
  db 9, p4_uk_donut, 0, 0, 0
  db 11, p4_uk_exit, 0, 0, 0
  db 14, p4_uk_plat, p4_pl_raiseAndChange, 0, 32
  db 15, p4_uk_plat, p4_pl_raiseAndChange, 0, 24
  db 18, p4_uk_floor, p4_fl_raiseFloorToNearest, 0, 0
  db 20, p4_uk_plat, p4_pl_raiseToNearestAndChange, 0, 0
  db 21, p4_uk_plat, p4_pl_downWaitUpStay, 0, 0
  db 23, p4_uk_floor, p4_fl_lowerFloorToLowest, 0, 0
  db 29, p4_uk_door, p4_dr_normal, 0, 0
  db 41, p4_uk_ceil, p4_ce_lowerToFloor, 0, 0
  db 71, p4_uk_floor, p4_fl_turboLower, 0, 0
  db 49, p4_uk_ceil, p4_ce_crushAndRaise, 0, 0
  db 50, p4_uk_door, p4_dr_close, 0, 0
  db 51, p4_uk_secret, 0, 0, 0
  db 55, p4_uk_floor, p4_fl_raiseFloorCrush, 0, 0
  db 101, p4_uk_floor, p4_fl_raiseFloor, 0, 0
  db 102, p4_uk_floor, p4_fl_lowerFloor, 0, 0
  db 103, p4_uk_door, p4_dr_open, 0, 0
  db 111, p4_uk_door, p4_dr_blazeRaise, 0, 0
  db 112, p4_uk_door, p4_dr_blazeOpen, 0, 0
  db 113, p4_uk_door, p4_dr_blazeClose, 0, 0
  db 122, p4_uk_plat, p4_pl_blazeDWUS, 0, 0
  db 127, p4_uk_stairs, 1, 0, 0
  db 131, p4_uk_floor, p4_fl_raiseFloorTurbo, 0, 0
  db 133, p4_uk_locked, p4_dr_blazeOpen, 0, 0
  db 135, p4_uk_locked, p4_dr_blazeOpen, 0, 0
  db 137, p4_uk_locked, p4_dr_blazeOpen, 0, 0
  db 140, p4_uk_floor, p4_fl_raiseFloor512, 0, 0
  ; buttons
  db 42, p4_uk_door, p4_dr_close, 1, 0
  db 43, p4_uk_ceil, p4_ce_lowerToFloor, 1, 0
  db 45, p4_uk_floor, p4_fl_lowerFloor, 1, 0
  db 60, p4_uk_floor, p4_fl_lowerFloorToLowest, 1, 0
  db 61, p4_uk_door, p4_dr_open, 1, 0
  db 62, p4_uk_plat, p4_pl_downWaitUpStay, 1, 1
  db 63, p4_uk_door, p4_dr_normal, 1, 0
  db 64, p4_uk_floor, p4_fl_raiseFloor, 1, 0
  db 66, p4_uk_plat, p4_pl_raiseAndChange, 1, 24
  db 67, p4_uk_plat, p4_pl_raiseAndChange, 1, 32
  db 65, p4_uk_floor, p4_fl_raiseFloorCrush, 1, 0
  db 68, p4_uk_plat, p4_pl_raiseToNearestAndChange, 1, 0
  db 69, p4_uk_floor, p4_fl_raiseFloorToNearest, 1, 0
  db 70, p4_uk_floor, p4_fl_turboLower, 1, 0
  db 114, p4_uk_door, p4_dr_blazeRaise, 1, 0
  db 115, p4_uk_door, p4_dr_blazeOpen, 1, 0
  db 116, p4_uk_door, p4_dr_blazeClose, 1, 0
  db 123, p4_uk_plat, p4_pl_blazeDWUS, 1, 0
  db 132, p4_uk_floor, p4_fl_raiseFloorTurbo, 1, 0
  db 99, p4_uk_locked, p4_dr_blazeOpen, 1, 0
  db 134, p4_uk_locked, p4_dr_blazeOpen, 1, 0
  db 136, p4_uk_locked, p4_dr_blazeOpen, 1, 0
  db 138, p4_uk_light, 255, 1, 0
  db 139, p4_uk_light, 35, 1, 0
  db 0xff, 0, 0, 0, 0

section .bss
alignb 16
levelTimer:       resd 1
levelTimeCount:   resd 1
numswitches:      resd 1
numlinespecials:  resd 1
linespeciallist:  resd p4_MAXLINEANIMS
activeceilings:   resd p4_MAXCEILINGS
activeplats:      resd p4_MAXPLATS
p4_switchlist:    resd p4_MAXSWITCHES*2+2
p4_lastanim:      resd 1
p4_anims:         resb p4_anim_size*p4_MAXANIMS
p4_namebuf:       resb 16
alignb 16
buttonlist:       resb p4_button_size*(p4_MAXBUTTONS+1)   ; +1: zero sentinel (sound origin)

section .text

; ---------------------------------------------------------------------
; Utilities: getSide, getSector, twoSided, getNextSector
; ---------------------------------------------------------------------
; getSide(currentSector, line, side) -> rax side_t*
getSide:
        imul    eax, edi, sector_size
        add     eax, [sectors]
        mov     eax, [rax+sector.lines]
        mov     esi, esi
        mov     eax, [rax+rsi*4]
        mov     edx, edx
        mov     eax, [rax+line.sidenum+rdx*4]
        imul    eax, eax, side_size
        add     eax, [sides]
        ret

; getSector(currentSector, line, side) -> rax sector_t*
getSector:
        call    getSide
        mov     eax, [rax+side.sector]
        ret

; twoSided(sector, line) -> eax 0/1
twoSided:
        imul    eax, edi, sector_size
        add     eax, [sectors]
        mov     eax, [rax+sector.lines]
        mov     esi, esi
        mov     eax, [rax+rsi*4]
        mov     eax, [rax+line.flags]
        shr     eax, 2
        and     eax, 1
        ret

; getNextSector(line, sec) -> rax sector or 0
getNextSector:
        mov     edi, edi
        P4_NEXTSEC rdi, esi
        ret

; ---------------------------------------------------------------------
; neighbour scans
; p4_scan(rdi=sec, esi=field offset, edx=initial, ecx=0 keep lower / 1 keep higher) -> eax
; ---------------------------------------------------------------------
p4_scan:
        push    rbx
        push    r12
        push    r13
        push    r14
        push    r15
        mov     ebx, edi
        mov     r14d, esi
        mov     r12d, edx
        mov     r15d, ecx
        xor     r13d, r13d
.loop:  cmp     r13d, [rbx+sector.linecount]
        jge     .done
        mov     eax, [rbx+sector.lines]
        mov     edx, [rax+r13*4]
        P4_NEXTSEC rdx, ebx
        test    eax, eax
        jz      .next
        mov     ecx, [rax+r14]
        test    r15d, r15d
        jnz     .hi
        cmp     ecx, r12d
        jge     .next
        mov     r12d, ecx
        jmp     .next
.hi:    cmp     ecx, r12d
        jle     .next
        mov     r12d, ecx
.next:  inc     r13d
        jmp     .loop
.done:  mov     eax, r12d
        pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

P_FindLowestFloorSurrounding:
        mov     edi, edi
        mov     edx, [rdi+sector.floorheight]
        mov     esi, sector.floorheight
        xor     ecx, ecx
        jmp     p4_scan

P_FindHighestFloorSurrounding:
        mov     edx, -500*FRACUNIT
        mov     esi, sector.floorheight
        mov     ecx, 1
        jmp     p4_scan

P_FindLowestCeilingSurrounding:
        mov     edx, MAXINT
        mov     esi, sector.ceilingheight
        xor     ecx, ecx
        jmp     p4_scan

P_FindHighestCeilingSurrounding:
        xor     edx, edx
        mov     esi, sector.ceilingheight
        mov     ecx, 1
        jmp     p4_scan

; P_FindMinSurroundingLight(sector, max)
P_FindMinSurroundingLight:
        mov     edx, esi
        mov     esi, sector.lightlevel
        xor     ecx, ecx
        jmp     p4_scan

; P_FindNextHighestFloor(sec, currentheight) -> eax   (13.2 #9, 16.5.10)
P_FindNextHighestFloor:
        push    rbx
        push    r12
        push    r13
        push    r14
        push    r15
        push    rbp
        mov     ebx, edi
        mov     r12d, esi           ; comparison height
        mov     r14d, esi           ; currentheight
        xor     r13d, r13d          ; i
        xor     ebp, ebp            ; h
        xor     r15d, r15d          ; min
.loop:  cmp     r13d, [rbx+sector.linecount]
        jge     .done
        mov     eax, [rbx+sector.lines]
        mov     edx, [rax+r13*4]
        P4_NEXTSEC rdx, ebx
        test    eax, eax
        jz      .next
        mov     ecx, [rax+sector.floorheight]
        cmp     ecx, r12d
        jle     .next
        cmp     ebp, 21
        jne     .n1
        mov     r12d, ecx
        jmp     .store
.n1:    cmp     ebp, 22
        jne     .store
        lea     rdi, [p4_err_adj]
        call    I_Error
.store: test    ebp, ebp
        jz      .setmin
        cmp     ecx, r15d
        jge     .cnt
.setmin: mov    r15d, ecx
.cnt:   inc     ebp
.next:  inc     r13d
        jmp     .loop
.done:  mov     eax, r15d
        test    ebp, ebp
        jnz     .ret
        mov     eax, r14d
        cmp     dword [gameversion], exe_doom_1_2
        jne     .ret
        xor     eax, eax
.ret:   pop     rbp
        pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; P_FindSectorFromLineTag(line, start) -> eax sector number or -1
P_FindSectorFromLineTag:
        mov     ecx, [rdi+line.tag]
        lea     eax, [rsi+1]
.loop:  cmp     eax, [numsectors]
        jge     .none
        imul    edx, eax, sector_size
        add     edx, [sectors]
        cmp     [rdx+sector.tag], ecx
        je      .ret
        inc     eax
        jmp     .loop
.none:  mov     eax, -1
.ret:   ret

; p4_atoi(rdi=string) -> eax
p4_atoi:
        xor     eax, eax
        xor     ecx, ecx            ; negative flag
        cmp     byte [rdi], '-'
        jne     .pl
        inc     ecx
        inc     rdi
        jmp     .lp
.pl:    cmp     byte [rdi], '+'
        jne     .lp
        inc     rdi
.lp:    movzx   edx, byte [rdi]
        sub     edx, '0'
        cmp     edx, 9
        ja      .end
        imul    eax, eax, 10
        add     eax, edx
        inc     rdi
        jmp     .lp
.end:   test    ecx, ecx
        jz      .r
        neg     eax
.r:     ret

; ---------------------------------------------------------------------
; P_InitPicAnims
; ---------------------------------------------------------------------
P_InitPicAnims:
        push    rbx
        push    r12
        lea     rbx, [animdefs]
        lea     r12, [p4_anims]
.loop:  mov     eax, [rbx]
        cmp     eax, -1
        je      .end
        test    eax, eax
        jz      .flat
        P4_NAME rbx+12
        call    R_CheckTextureNumForName
        cmp     eax, -1
        je      .next
        P4_NAME rbx+4
        call    R_TextureNumForName
        mov     [r12+p4_anim.picnum], eax
        P4_NAME rbx+12
        call    R_TextureNumForName
        mov     [r12+p4_anim.basepic], eax
        jmp     .common
.flat:  P4_NAME rbx+12
        call    W_CheckNumForName
        cmp     eax, -1
        je      .next
        P4_NAME rbx+4
        call    R_FlatNumForName
        mov     [r12+p4_anim.picnum], eax
        P4_NAME rbx+12
        call    R_FlatNumForName
        mov     [r12+p4_anim.basepic], eax
.common:
        mov     eax, [rbx]
        mov     [r12+p4_anim.istexture], eax
        mov     eax, [r12+p4_anim.picnum]
        sub     eax, [r12+p4_anim.basepic]
        inc     eax
        mov     [r12+p4_anim.numpics], eax
        cmp     eax, 2
        jge     .ok
        lea     rdi, [p4_err_cycle]
        call    I_Error
.ok:    mov     eax, [rbx+20]
        mov     [r12+p4_anim.speed], eax
        add     r12, p4_anim_size
.next:  add     rbx, 24
        jmp     .loop
.end:   mov     [p4_lastanim], r12d
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; P_InitSwitchList
; ---------------------------------------------------------------------
P_InitSwitchList:
        push    rbx
        push    r12
        push    r13
        mov     r13d, 1
        mov     eax, [gamemode]
        cmp     eax, registered
        je      .e2
        cmp     eax, retail
        je      .e2
        cmp     eax, commercial
        jne     .go
        mov     r13d, 3
        jmp     .go
.e2:    mov     r13d, 2
.go:    lea     rbx, [switchlist]
        xor     r12d, r12d
.loop:  mov     eax, [rbx+16]
        test    eax, eax
        jz      .end
        cmp     eax, r13d
        jg      .next
        cmp     r12d, p4_MAXSWITCHES*2
        jge     .next
        P4_NAME rbx
        call    R_TextureNumForName
        mov     [p4_switchlist+r12*4], eax
        inc     r12d
        P4_NAME rbx+8
        call    R_TextureNumForName
        mov     [p4_switchlist+r12*4], eax
        inc     r12d
.next:  add     rbx, 20
        jmp     .loop
.end:   mov     eax, r12d
        shr     eax, 1
        mov     [numswitches], eax
        mov     dword [p4_switchlist+r12*4], -1
        pop     r13
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; P_SpawnSpecials
; ---------------------------------------------------------------------
P_SpawnSpecials:
        push    rbx
        push    r12
        push    r13
        ; level timer (-timer n, -avg = 20 minutes, -avg wins)
        mov     dword [levelTimer], 0
        cmp     dword [deathmatch], 0
        je      .notimer
        xor     r13d, r13d
        lea     rdi, [p4_str_timer]
        call    M_CheckParm
        test    eax, eax
        jz      .avg
        inc     eax
        cmp     eax, [myargc]
        jge     .avg
        mov     edi, [myargv+rax*4]
        call    p4_atoi
        mov     r13d, eax
.avg:   lea     rdi, [p4_str_avg]
        call    M_CheckParm
        test    eax, eax
        jz      .tset
        mov     r13d, 20
.tset:  test    r13d, r13d
        jle     .notimer
        imul    eax, r13d, 60*TICRATE
        mov     [levelTimeCount], eax
        mov     dword [levelTimer], 1
.notimer:
        ; sectors
        xor     r12d, r12d
.sl:    cmp     r12d, [numsectors]
        jge     .lines
        imul    ebx, r12d, sector_size
        add     ebx, [sectors]
        mov     eax, [rbx+sector.special]
        mov     edi, ebx
        cmp     eax, 1
        jne     .s2
        call    P_SpawnLightFlash
        jmp     .snext
.s2:    cmp     eax, 2
        jne     .s3
        mov     esi, 15
        xor     edx, edx
        call    P_SpawnStrobeFlash
        jmp     .snext
.s3:    cmp     eax, 3
        jne     .s4
        mov     esi, 35
        xor     edx, edx
        call    P_SpawnStrobeFlash
        jmp     .snext
.s4:    cmp     eax, 4
        jne     .s8
        mov     esi, 15
        xor     edx, edx
        call    P_SpawnStrobeFlash
        mov     dword [rbx+sector.special], 4
        jmp     .snext
.s8:    cmp     eax, 8
        jne     .s9
        call    P_SpawnGlowingLight
        jmp     .snext
.s9:    cmp     eax, 9
        jne     .s10
        inc     dword [totalsecret]
        jmp     .snext
.s10:   cmp     eax, 10
        jne     .s12
        call    P_SpawnDoorCloseIn30
        jmp     .snext
.s12:   cmp     eax, 12
        jne     .s13
        mov     esi, 35
        mov     edx, 1
        call    P_SpawnStrobeFlash
        jmp     .snext
.s13:   cmp     eax, 13
        jne     .s14
        mov     esi, 15
        mov     edx, 1
        call    P_SpawnStrobeFlash
        jmp     .snext
.s14:   cmp     eax, 14
        jne     .s17
        mov     esi, r12d
        call    P_SpawnDoorRaiseIn5Mins
        jmp     .snext
.s17:   cmp     eax, 17
        jne     .snext
        cmp     dword [gameversion], exe_doom_1_2      ; 16.5.12
        je      .snext
        call    P_SpawnFireFlicker
.snext: inc     r12d
        jmp     .sl
        ; scrolling lines
.lines: mov     dword [numlinespecials], 0
        xor     r12d, r12d
.ll:    cmp     r12d, [numlines]
        jge     .clear
        imul    ebx, r12d, line_size
        add     ebx, [lines]
        cmp     dword [rbx+line.special], 48
        jne     .lnext
        mov     eax, [numlinespecials]
        cmp     eax, p4_MAXLINEANIMS
        jl      .lok
        lea     rdi, [p4_err_scroll]
        call    I_Error
.lok:   mov     [linespeciallist+rax*4], ebx
        inc     dword [numlinespecials]
.lnext: inc     r12d
        jmp     .ll
.clear: xor     eax, eax
        lea     rdi, [activeceilings]
        mov     ecx, p4_MAXCEILINGS
        rep     stosd
        lea     rdi, [activeplats]
        mov     ecx, p4_MAXPLATS
        rep     stosd
        lea     rdi, [buttonlist]
        mov     ecx, p4_button_size*(p4_MAXBUTTONS+1)/4
        rep     stosd
        pop     r13
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; P_UpdateSpecials: level timer, animations, scrolling walls, buttons
; ---------------------------------------------------------------------
P_UpdateSpecials:
        push    rbx
        push    r12
        cmp     dword [levelTimer], 0
        je      .anims
        dec     dword [levelTimeCount]
        jnz     .anims
        call    G_ExitLevel
.anims: lea     rbx, [p4_anims]
.al:    cmp     ebx, [p4_lastanim]
        jae     .scroll
        mov     r12d, [rbx+p4_anim.basepic]
.il:    mov     eax, [rbx+p4_anim.basepic]
        add     eax, [rbx+p4_anim.numpics]
        cmp     r12d, eax
        jge     .anext
        mov     eax, [leveltime]
        cdq
        idiv    dword [rbx+p4_anim.speed]
        add     eax, r12d
        cdq
        idiv    dword [rbx+p4_anim.numpics]
        add     edx, [rbx+p4_anim.basepic]
        mov     eax, [flattranslation]
        cmp     dword [rbx+p4_anim.istexture], 0
        je      .st
        mov     eax, [texturetranslation]
.st:    mov     [rax+r12*4], edx
        inc     r12d
        jmp     .il
.anext: add     rbx, p4_anim_size
        jmp     .al
.scroll:
        xor     r12d, r12d
.sc:    cmp     r12d, [numlinespecials]
        jge     .buttons
        mov     eax, [linespeciallist+r12*4]
        cmp     dword [rax+line.special], 48
        jne     .scn
        mov     eax, [rax+line.sidenum]
        imul    eax, eax, side_size
        add     eax, [sides]
        add     dword [rax+side.textureoffset], FRACUNIT
.scn:   inc     r12d
        jmp     .sc
.buttons:
        lea     rbx, [buttonlist]
        xor     r12d, r12d
.bl:    cmp     dword [rbx+p4_button.btimer], 0
        je      .bn
        dec     dword [rbx+p4_button.btimer]
        jnz     .bn
        mov     eax, [rbx+p4_button.line]
        mov     eax, [rax+line.sidenum]
        imul    eax, eax, side_size
        add     eax, [sides]
        mov     ecx, [rbx+p4_button.btexture]
        mov     edx, [rbx+p4_button.where]
        cmp     edx, 0
        jne     .bw1
        mov     [rax+side.toptexture], ecx
        jmp     .bsnd
.bw1:   cmp     edx, 1
        jne     .bw2
        mov     [rax+side.midtexture], ecx
        jmp     .bsnd
.bw2:   cmp     edx, 2
        jne     .bsnd
        mov     [rax+side.bottomtexture], ecx
.bsnd:  lea     rdi, [rbx+p4_button_size]       ; 13.2 #29
        mov     esi, p4_sfx_swtchn
        call    S_StartSound
        xor     eax, eax
        mov     [rbx+p4_button.line], eax
        mov     [rbx+p4_button.where], eax
        mov     [rbx+p4_button.btexture], eax
        mov     [rbx+p4_button.btimer], eax
        mov     [rbx+p4_button.zero], eax
        mov     [rbx+p4_button.soundorg], eax
.bn:    add     rbx, p4_button_size
        inc     r12d
        cmp     r12d, p4_MAXBUTTONS
        jl      .bl
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; P_StartButton(line, w, texture, time)
; ---------------------------------------------------------------------
P_StartButton:
        lea     rax, [buttonlist]
        lea     r8, [buttonlist+p4_button_size*p4_MAXBUTTONS]
.l1:    cmp     dword [rax+p4_button.btimer], 0
        je      .n1
        cmp     [rax+p4_button.line], edi
        je      .ret
.n1:    add     rax, p4_button_size
        cmp     rax, r8
        jb      .l1
        lea     rax, [buttonlist]
.l2:    cmp     dword [rax+p4_button.btimer], 0
        jne     .n2
        mov     [rax+p4_button.line], edi
        mov     [rax+p4_button.where], esi
        mov     [rax+p4_button.btexture], edx
        mov     [rax+p4_button.btimer], ecx
        mov     edi, edi
        mov     edx, [rdi+line.frontsector]
        add     edx, sector.soundorg
        mov     [rax+p4_button.soundorg], edx
.ret:   ret
.n2:    add     rax, p4_button_size
        cmp     rax, r8
        jb      .l2
        lea     rdi, [p4_err_button]
        jmp     I_Error

; ---------------------------------------------------------------------
; P_ChangeSwitchTexture(line, useAgain)
; ---------------------------------------------------------------------
P_ChangeSwitchTexture:
        push    rbx
        push    r12
        push    r13
        push    r14
        push    r15
        push    rbp
        mov     ebx, edi
        mov     r12d, esi
        test    r12d, r12d
        jnz     .keep
        mov     dword [rbx+line.special], 0
.keep:  mov     eax, [rbx+line.sidenum]
        imul    eax, eax, side_size
        add     eax, [sides]
        mov     r13d, eax
        xor     r14d, r14d
.loop:  mov     eax, [numswitches]
        add     eax, eax
        cmp     r14d, eax
        jge     .done
        mov     ecx, [p4_switchlist+r14*4]
        mov     r15d, side.toptexture
        xor     ebp, ebp
        cmp     ecx, [r13+side.toptexture]
        je      .hit
        mov     r15d, side.midtexture
        mov     ebp, 1
        cmp     ecx, [r13+side.midtexture]
        je      .hit
        mov     r15d, side.bottomtexture
        mov     ebp, 2
        cmp     ecx, [r13+side.bottomtexture]
        je      .hit
        inc     r14d
        jmp     .loop
.hit:   mov     edi, [buttonlist+p4_button.soundorg]
        mov     esi, p4_sfx_swtchn
        call    S_StartSound
        mov     eax, r14d
        xor     eax, 1
        mov     eax, [p4_switchlist+rax*4]
        mov     [r13+r15], eax
        test    r12d, r12d
        jz      .done
        mov     edi, ebx
        mov     esi, ebp
        mov     edx, [p4_switchlist+r14*4]
        mov     ecx, p4_BUTTONTIME
        call    P_StartButton
.done:  pop     rbp
        pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; P_PlayerInSpecialSector(player)
; ---------------------------------------------------------------------
P_PlayerInSpecialSector:
        push    rbx
        push    r12
        mov     ebx, edi
        mov     eax, [rbx+player.mo]
        mov     ecx, [rax+mobj.subsector]
        mov     r12d, [rcx+subsector.sector]
        mov     ecx, [rax+mobj.z]
        cmp     ecx, [r12+sector.floorheight]
        jne     .ret
        mov     eax, [r12+sector.special]
        test    eax, eax
        jz      .ret
        cmp     eax, 5
        je      .s5
        cmp     eax, 7
        je      .s7
        cmp     eax, 4
        je      .s4
        cmp     eax, 16
        je      .s4
        cmp     eax, 9
        je      .s9
        cmp     eax, 11
        je      .s11
        lea     rdi, [p4_err_special]
        call    I_Error
.s5:    mov     ecx, 10
        jmp     .suit
.s7:    mov     ecx, 5
.suit:  cmp     dword [rbx+player.powers+pw_ironfeet*4], 0
        jne     .ret
        jmp     .dmg
.s4:    cmp     dword [rbx+player.powers+pw_ironfeet*4], 0
        je      .d20
        call    P_Random
        cmp     eax, 5
        jge     .ret
.d20:   mov     ecx, 20
.dmg:   test    dword [leveltime], 31
        jnz     .ret
        mov     edi, [rbx+player.mo]
        xor     esi, esi
        xor     edx, edx
        call    P_DamageMobj
        jmp     .ret
.s9:    inc     dword [rbx+player.secretcount]
        mov     dword [r12+sector.special], 0
        jmp     .ret
.s11:   and     dword [rbx+player.cheats], ~CF_GODMODE
        test    dword [leveltime], 31
        jnz     .s11b
        mov     edi, [rbx+player.mo]
        xor     esi, esi
        xor     edx, edx
        mov     ecx, 20
        call    P_DamageMobj
.s11b:  cmp     dword [rbx+player.health], 10
        jg      .ret
        call    G_ExitLevel
.ret:   pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; P_CrossSpecialLine(linenum, side, thing)
; ---------------------------------------------------------------------
P_CrossSpecialLine:
        push    rbx
        push    r12
        push    r13
        push    r14
        imul    ebx, edi, line_size
        add     ebx, [lines]
        mov     r12d, esi
        mov     r13d, edx
        call    dbg_cross
        mov     eax, [rbx+line.special]
        cmp     dword [gameversion], exe_doom_1_2      ; 16.5.11
        jne     .v19
        cmp     eax, 98
        jle     .mon
        cmp     eax, 104
        jne     .ret
        jmp     .mon
.v19:   cmp     dword [r13+mobj.player], 0
        jne     .find
        mov     ecx, [r13+mobj.type]
        cmp     ecx, p4_MT_ROCKET
        je      .ret
        cmp     ecx, p4_MT_PLASMA
        je      .ret
        cmp     ecx, p4_MT_BFG
        je      .ret
        cmp     ecx, p4_MT_TROOPSHOT
        je      .ret
        cmp     ecx, p4_MT_HEADSHOT
        je      .ret
        cmp     ecx, p4_MT_BRUISERSHOT
        je      .ret
.mon:   cmp     dword [r13+mobj.player], 0
        jne     .find
        cmp     eax, 39
        je      .find
        cmp     eax, 97
        je      .find
        cmp     eax, 125
        je      .find
        cmp     eax, 126
        je      .find
        cmp     eax, 4
        je      .find
        cmp     eax, 10
        je      .find
        cmp     eax, 88
        je      .find
        jmp     .ret
.find:  lea     r14, [p4_crosstab]
.fl:    movzx   ecx, byte [r14]
        cmp     ecx, 0xff
        je      .ret
        cmp     ecx, eax
        je      .found
        add     r14, 5
        jmp     .fl
.found: movzx   ecx, byte [r14+1]
        mov     edi, ebx
        movzx   esi, byte [r14+2]
        cmp     ecx, p4_xk_door
        jne     .k2
        call    EV_DoDoor
        jmp     .once
.k2:    cmp     ecx, p4_xk_floor
        jne     .k3
        call    EV_DoFloor
        jmp     .once
.k3:    cmp     ecx, p4_xk_ceil
        jne     .k4
        call    EV_DoCeiling
        jmp     .once
.k4:    cmp     ecx, p4_xk_plat
        jne     .k5
        xor     edx, edx
        call    EV_DoPlat
        jmp     .once
.k5:    cmp     ecx, p4_xk_stairs
        jne     .k6
        call    EV_BuildStairs
        jmp     .once
.k6:    cmp     ecx, p4_xk_light
        jne     .k7
        call    EV_LightTurnOn
        jmp     .once
.k7:    cmp     ecx, p4_xk_strobe
        jne     .k8
        call    EV_StartLightStrobing
        jmp     .once
.k8:    cmp     ecx, p4_xk_lightsoff
        jne     .k9
        call    EV_TurnTagLightsOff
        jmp     .once
.k9:    cmp     ecx, p4_xk_tele
        jne     .k10
.tele:  mov     esi, r12d
        mov     edx, r13d
        call    EV_Teleport
        jmp     .once
.k10:   cmp     ecx, p4_xk_telemon
        jne     .k11
        cmp     dword [r13+mobj.player], 0
        jne     .ret
        jmp     .tele
.k11:   cmp     ecx, p4_xk_exit
        jne     .k12
        call    G_ExitLevel
        jmp     .once
.k12:   cmp     ecx, p4_xk_secret
        jne     .k13
        call    G_SecretExitLevel
        jmp     .once
.k13:   cmp     ecx, p4_xk_stopplat
        jne     .k14
        call    EV_StopPlat
        jmp     .once
.k14:   cmp     ecx, p4_xk_crushstop
        jne     .k15
        call    EV_CeilingCrushStop
        jmp     .once
.k15:   mov     esi, p4_ce_raiseToHighest
        call    EV_DoCeiling
        mov     edi, ebx
        mov     esi, p4_fl_lowerFloorToLowest
        call    EV_DoFloor
.once:  cmp     byte [r14+3], 0
        je      .ret
        mov     dword [rbx+line.special], 0
.ret:   pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; P_ShootSpecialLine(thing, line)
; ---------------------------------------------------------------------
P_ShootSpecialLine:
        push    rbx
        mov     ebx, esi
        mov     eax, [rbx+line.special]
        cmp     dword [rdi+mobj.player], 0
        jne     .go
        cmp     eax, 46
        jne     .ret
.go:    cmp     eax, 24
        jne     .s46
        mov     edi, ebx
        mov     esi, p4_fl_raiseFloor
        call    EV_DoFloor
        xor     esi, esi
        jmp     .chg
.s46:   cmp     eax, 46
        jne     .s47
        mov     edi, ebx
        mov     esi, p4_dr_open
        call    EV_DoDoor
        mov     esi, 1
        jmp     .chg
.s47:   cmp     eax, 47
        jne     .ret
        mov     edi, ebx
        mov     esi, p4_pl_raiseToNearestAndChange
        xor     edx, edx
        call    EV_DoPlat
        xor     esi, esi
.chg:   mov     edi, ebx
        call    P_ChangeSwitchTexture
.ret:   pop     rbx
        ret

; ---------------------------------------------------------------------
; P_UseSpecialLine(thing, line, side) -> eax boolean
; ---------------------------------------------------------------------
P_UseSpecialLine:
        push    rbx
        push    r12
        push    r13
        mov     r12d, edi           ; thing
        mov     ebx, esi            ; line
        mov     eax, [rbx+line.special]
        test    edx, edx
        jz      .front
        cmp     eax, 124
        jne     .fail
.front: cmp     dword [r12+mobj.player], 0
        jne     .find
        test    dword [rbx+line.flags], ML_SECRET
        jnz     .fail
        cmp     eax, 1
        je      .find
        cmp     eax, 32
        je      .find
        cmp     eax, 33
        je      .find
        cmp     eax, 34
        je      .find
        jmp     .fail
.find:  lea     r13, [p4_usetab]
.fl:    movzx   ecx, byte [r13]
        cmp     ecx, 0xff
        je      .ok
        cmp     ecx, eax
        je      .found
        add     r13, 5
        jmp     .fl
.found: movzx   ecx, byte [r13+1]
        mov     edi, ebx
        movzx   esi, byte [r13+2]
        cmp     ecx, p4_uk_vdoor
        jne     .k2
        mov     esi, r12d
        call    EV_VerticalDoor
        jmp     .ok
.k2:    cmp     ecx, p4_uk_door
        jne     .k3
        call    EV_DoDoor
        jmp     .sw
.k3:    cmp     ecx, p4_uk_floor
        jne     .k4
        call    EV_DoFloor
        jmp     .sw
.k4:    cmp     ecx, p4_uk_ceil
        jne     .k5
        call    EV_DoCeiling
        jmp     .sw
.k5:    cmp     ecx, p4_uk_plat
        jne     .k6
        movzx   edx, byte [r13+4]
        call    EV_DoPlat
        jmp     .sw
.k6:    cmp     ecx, p4_uk_stairs
        jne     .k7
        call    EV_BuildStairs
        jmp     .sw
.k7:    cmp     ecx, p4_uk_donut
        jne     .k8
        call    EV_DoDonut
        jmp     .sw
.k8:    cmp     ecx, p4_uk_locked
        jne     .k9
        mov     edx, r12d
        call    EV_DoLockedDoor
        jmp     .sw
.k9:    cmp     ecx, p4_uk_exit
        jne     .k10
        xor     esi, esi
        call    P_ChangeSwitchTexture
        call    G_ExitLevel
        jmp     .ok
.k10:   cmp     ecx, p4_uk_secret
        jne     .k11
        xor     esi, esi
        call    P_ChangeSwitchTexture
        call    G_SecretExitLevel
        jmp     .ok
.k11:   call    EV_LightTurnOn
        mov     eax, 1
.sw:    test    eax, eax
        jz      .ok
        mov     edi, ebx
        movzx   esi, byte [r13+3]
        call    P_ChangeSwitchTexture
.ok:    mov     eax, 1
        jmp     .ret
.fail:  xor     eax, eax
.ret:   pop     r13
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; EV_Teleport(line, side, thing) -> eax
; ---------------------------------------------------------------------
EV_Teleport:
        push    rbx
        push    r12
        push    r13
        push    r14
        push    r15
        push    rbp
        sub     rsp, 24
        mov     r12d, edx
        test    dword [r12+mobj.flags], MF_MISSILE
        jnz     .fail
        cmp     esi, 1
        je      .fail
        mov     r13d, [rdi+line.tag]
        xor     r14d, r14d
.sl:    cmp     r14d, [numsectors]
        jge     .fail
        imul    r15d, r14d, sector_size
        add     r15d, [sectors]
        cmp     [r15+sector.tag], r13d
        jne     .sn
        mov     ebx, [thinkercap+thinker.next]
.tl:    cmp     ebx, thinkercap
        je      .sn
        cmp     dword [rbx+thinker.function], P_MobjThinker
        jne     .tn
        cmp     dword [rbx+mobj.type], p4_MT_TELEPORTMAN
        jne     .tn
        mov     eax, [rbx+mobj.subsector]
        cmp     [rax+subsector.sector], r15d
        je      .found
.tn:    mov     ebx, [rbx+thinker.next]
        jmp     .tl
.sn:    inc     r14d
        jmp     .sl
.found: mov     eax, [r12+mobj.x]
        mov     [rsp], eax
        mov     eax, [r12+mobj.y]
        mov     [rsp+4], eax
        mov     eax, [r12+mobj.z]
        mov     [rsp+8], eax
        mov     edi, r12d
        mov     esi, [rbx+mobj.x]
        mov     edx, [rbx+mobj.y]
        call    P_TeleportMove
        test    eax, eax
        jz      .fail
        cmp     dword [gameversion], exe_final         ; 16.5.15
        je      .noz
        mov     eax, [r12+mobj.floorz]
        mov     [r12+mobj.z], eax
.noz:   mov     eax, [r12+mobj.player]
        test    eax, eax
        jz      .fog
        mov     ecx, [r12+mobj.z]
        add     ecx, [rax+player.viewheight]
        mov     [rax+player.viewz], ecx
.fog:   mov     edi, [rsp]
        mov     esi, [rsp+4]
        mov     edx, [rsp+8]
        mov     ecx, p4_MT_TFOG
        call    P_SpawnMobj
        mov     edi, eax
        mov     esi, p4_sfx_telept
        call    S_StartSound
        mov     ebp, [rbx+mobj.angle]
        shr     ebp, ANGLETOFINESHIFT
        imul    edi, [finecosine+rbp*4], 20
        add     edi, [rbx+mobj.x]
        imul    esi, [finesine+rbp*4], 20
        add     esi, [rbx+mobj.y]
        mov     edx, [r12+mobj.z]
        mov     ecx, p4_MT_TFOG
        call    P_SpawnMobj
        mov     edi, eax
        mov     esi, p4_sfx_telept
        call    S_StartSound
        cmp     dword [r12+mobj.player], 0
        je      .ang
        mov     dword [r12+mobj.reactiontime], 18
.ang:   mov     eax, [rbx+mobj.angle]
        mov     [r12+mobj.angle], eax
        xor     eax, eax
        mov     [r12+mobj.momx], eax
        mov     [r12+mobj.momy], eax
        mov     [r12+mobj.momz], eax
        mov     eax, 1
        jmp     .ret
.fail:  xor     eax, eax
.ret:   add     rsp, 24
        pop     rbp
        pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret
