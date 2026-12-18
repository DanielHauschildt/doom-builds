; ===========================================================================
; p_spec.asm - sector helpers, animations, level start / end-of-tic specials,
; crossing / shooting lines, standing in special sectors, donut.
; Spec chapter 08 (§0.2, §1, §3, §6.4, §11, §12), 13.2 #9 #23.
; ===========================================================================

%define MAXANIMS        32
%define MAXLINEANIMS    64
%define SP_FASTDARK     15
%define SP_SLOWDARK     35

; anim_t (private)
%define an_istexture 0
%define an_picnum    4
%define an_basepic   8
%define an_numpics   12
%define an_speed     16
%define anim_size    20

section .text

; ---------------------------------------------------------------------------
; side_t* getSide(int currentSector, int line, int side)
FUNC getSide
    mov eax, [esp+4]
    imul eax, eax, sector_t_size
    add eax, [sectors]
    mov eax, [eax+sector_t.lines]
    mov ecx, [esp+8]
    mov eax, [eax+ecx*4]
    mov ecx, [esp+12]
    mov eax, [eax+line_t.sidenum+ecx*4]
    imul eax, eax, side_t_size
    add eax, [sides]
    ret

; sector_t* getSector(int currentSector, int line, int side)
FUNC getSector
    mov eax, [esp+4]
    imul eax, eax, sector_t_size
    add eax, [sectors]
    mov eax, [eax+sector_t.lines]
    mov ecx, [esp+8]
    mov eax, [eax+ecx*4]
    mov ecx, [esp+12]
    mov eax, [eax+line_t.sidenum+ecx*4]
    imul eax, eax, side_t_size
    add eax, [sides]
    mov eax, [eax+side_t.sector]
    ret

; int twoSided(int sector, int line)
FUNC twoSided
    mov eax, [esp+4]
    imul eax, eax, sector_t_size
    add eax, [sectors]
    mov eax, [eax+sector_t.lines]
    mov ecx, [esp+8]
    mov eax, [eax+ecx*4]
    mov eax, [eax+line_t.flags]
    and eax, ML_TWOSIDED
    ret

; sector_t* getNextSector(line_t* line, sector_t* sec)   (§0.1 neighbor)
FUNC getNextSector
    mov ecx, [esp+4]
    mov edx, [esp+8]
    xor eax, eax
    test dword [ecx+line_t.flags], ML_TWOSIDED
    jz .r
    mov eax, [ecx+line_t.backsector]
    cmp [ecx+line_t.frontsector], edx
    je .r
    mov eax, [ecx+line_t.frontsector]
.r: ret

; internal: esi = sector, ebx = line index -> eax = neighbor or 0 (clobbers ecx)
sp_neighbor:
    mov eax, [esi+sector_t.lines]
    mov ecx, [eax+ebx*4]
    xor eax, eax
    test dword [ecx+line_t.flags], ML_TWOSIDED
    jz .r
    mov eax, [ecx+line_t.backsector]
    cmp [ecx+line_t.frontsector], esi
    je .r
    mov eax, [ecx+line_t.frontsector]
.r: ret

; fixed_t P_FindLowestFloorSurrounding(sector_t* sec)
FUNC P_FindLowestFloorSurrounding
    PROLOGUE 0
    mov esi, [ebp+8]
    mov edi, [esi+sector_t.floorheight]
    xor ebx, ebx
.lp: cmp ebx, [esi+sector_t.linecount]
    jge .done
    call sp_neighbor
    inc ebx
    test eax, eax
    jz .lp
    mov eax, [eax+sector_t.floorheight]
    cmp eax, edi
    jge .lp
    mov edi, eax
    jmp .lp
.done:
    mov eax, edi
    EPILOGUE

; fixed_t P_FindHighestFloorSurrounding(sector_t* sec)
FUNC P_FindHighestFloorSurrounding
    PROLOGUE 0
    mov esi, [ebp+8]
    mov edi, -500*FRACUNIT
    xor ebx, ebx
.lp: cmp ebx, [esi+sector_t.linecount]
    jge .done
    call sp_neighbor
    inc ebx
    test eax, eax
    jz .lp
    mov eax, [eax+sector_t.floorheight]
    cmp eax, edi
    jle .lp
    mov edi, eax
    jmp .lp
.done:
    mov eax, edi
    EPILOGUE

; fixed_t P_FindNextHighestFloor(sector_t* sec, int currentheight)
; 13.2 #9: the 22nd collected floor becomes the new limit, a 23rd is fatal.
FUNC P_FindNextHighestFloor
    PROLOGUE 8
    mov esi, [ebp+8]
    mov edi, [ebp+12]           ; limit ("height")
    mov dword [ebp-4], 0        ; h
    mov dword [ebp-8], 0        ; min
    xor ebx, ebx
.lp: cmp ebx, [esi+sector_t.linecount]
    jge .done
    call sp_neighbor
    inc ebx
    test eax, eax
    jz .lp
    mov eax, [eax+sector_t.floorheight]
    cmp eax, edi
    jle .lp
    mov ecx, [ebp-4]
    cmp ecx, 21
    jne .n21
    mov edi, eax
    jmp .store
.n21: cmp ecx, 22
    jne .store
    ccall I_Error, sp_s_nexthigh
.store:
    test ecx, ecx
    jz .setmin
    cmp eax, [ebp-8]
    jge .inc
.setmin:
    mov [ebp-8], eax
.inc:
    inc dword [ebp-4]
    jmp .lp
.done:
    mov eax, [ebp+12]
    cmp dword [ebp-4], 0
    je .r
    mov eax, [ebp-8]
.r: EPILOGUE

; fixed_t P_FindLowestCeilingSurrounding(sector_t* sec)
FUNC P_FindLowestCeilingSurrounding
    PROLOGUE 0
    mov esi, [ebp+8]
    mov edi, MAXINT
    xor ebx, ebx
.lp: cmp ebx, [esi+sector_t.linecount]
    jge .done
    call sp_neighbor
    inc ebx
    test eax, eax
    jz .lp
    mov eax, [eax+sector_t.ceilingheight]
    cmp eax, edi
    jge .lp
    mov edi, eax
    jmp .lp
.done:
    mov eax, edi
    EPILOGUE

; fixed_t P_FindHighestCeilingSurrounding(sector_t* sec)
FUNC P_FindHighestCeilingSurrounding
    PROLOGUE 0
    mov esi, [ebp+8]
    xor edi, edi
    xor ebx, ebx
.lp: cmp ebx, [esi+sector_t.linecount]
    jge .done
    call sp_neighbor
    inc ebx
    test eax, eax
    jz .lp
    mov eax, [eax+sector_t.ceilingheight]
    cmp eax, edi
    jle .lp
    mov edi, eax
    jmp .lp
.done:
    mov eax, edi
    EPILOGUE

; int P_FindMinSurroundingLight(sector_t* sector, int max)
FUNC P_FindMinSurroundingLight
    PROLOGUE 0
    mov esi, [ebp+8]
    mov edi, [ebp+12]
    xor ebx, ebx
.lp: cmp ebx, [esi+sector_t.linecount]
    jge .done
    call sp_neighbor
    inc ebx
    test eax, eax
    jz .lp
    mov eax, [eax+sector_t.lightlevel]
    cmp eax, edi
    jge .lp
    mov edi, eax
    jmp .lp
.done:
    mov eax, edi
    EPILOGUE

; int P_FindSectorFromLineTag(line_t* line, int start)
FUNC P_FindSectorFromLineTag
    mov ecx, [esp+4]
    mov edx, [ecx+line_t.tag]
    mov eax, [esp+8]
    inc eax
    mov ecx, eax
    imul ecx, ecx, sector_t_size
    add ecx, [sectors]
.lp: cmp eax, [numsectors]
    jge .none
    cmp [ecx+sector_t.tag], edx
    je .r
    inc eax
    add ecx, sector_t_size
    jmp .lp
.none:
    mov eax, -1
.r: ret

; ---------------------------------------------------------------------------
; P_InitPicAnims - from the generated animdefs table (§11.1)
FUNC P_InitPicAnims
    PROLOGUE 0
    mov esi, animdefs
    mov edi, sp_anims
.lp:
    mov eax, [esi]
    cmp eax, -1
    je .done
    test eax, eax
    jz .flat
    lea eax, [esi+13]
    ccall R_CheckTextureNumForName, eax
    cmp eax, -1
    je .next
    lea eax, [esi+4]
    ccall R_TextureNumForName, eax
    mov [edi+an_picnum], eax
    lea eax, [esi+13]
    ccall R_TextureNumForName, eax
    mov [edi+an_basepic], eax
    jmp .common
.flat:
    lea eax, [esi+13]
    ccall W_CheckNumForName, eax
    cmp eax, -1
    je .next
    lea eax, [esi+4]
    ccall R_FlatNumForName, eax
    mov [edi+an_picnum], eax
    lea eax, [esi+13]
    ccall R_FlatNumForName, eax
    mov [edi+an_basepic], eax
.common:
    mov eax, [esi]
    mov [edi+an_istexture], eax
    mov eax, [edi+an_picnum]
    sub eax, [edi+an_basepic]
    inc eax
    mov [edi+an_numpics], eax
    cmp eax, 2
    jge .ok
    lea eax, [esi+4]
    lea ecx, [esi+13]
    ccall I_Error, sp_s_badcycle, ecx, eax
.ok:
    mov eax, [esi+24]
    mov [edi+an_speed], eax
    add edi, anim_size
    cmp edi, sp_anims + MAXANIMS*anim_size
    jb .next
    ccall I_Error, sp_s_maxanims
.next:
    add esi, 28
    jmp .lp
.done:
    mov [sp_lastanim], edi
    EPILOGUE

; ---------------------------------------------------------------------------
; P_SpawnSpecials - start of a level (§12)
FUNC P_SpawnSpecials
    PROLOGUE 0
    ; 1. level timer (deathmatch with a time limit, 01 §5.2)
    mov dword [levelTimer], 0
    cmp dword [deathmatch], 0
    je .sectors
    mov eax, [timelimit]
    test eax, eax
    jle .sectors
    imul eax, eax, 60*35
    mov [levelTimeCount], eax
    mov dword [levelTimer], 1
.sectors:
    ; 2. sector specials in map order (§3.1)
    mov esi, [sectors]
    xor ebx, ebx
.slp:
    cmp ebx, [numsectors]
    jge .lines
    mov eax, [esi+sector_t.special]
    cmp eax, 1
    jne .s2
    ccall P_SpawnLightFlash, esi
    jmp .snext
.s2: cmp eax, 2
    jne .s3
    ccall P_SpawnStrobeFlash, esi, SP_FASTDARK, 0
    jmp .snext
.s3: cmp eax, 3
    jne .s4
    ccall P_SpawnStrobeFlash, esi, SP_SLOWDARK, 0
    jmp .snext
.s4: cmp eax, 4
    jne .s8
    ccall P_SpawnStrobeFlash, esi, SP_FASTDARK, 0
    mov dword [esi+sector_t.special], 4
    jmp .snext
.s8: cmp eax, 8
    jne .s9
    ccall P_SpawnGlowingLight, esi
    jmp .snext
.s9: cmp eax, 9
    jne .s10
    inc dword [totalsecret]
    jmp .snext
.s10: cmp eax, 10
    jne .s12
    ccall P_SpawnDoorCloseIn30, esi
    jmp .snext
.s12: cmp eax, 12
    jne .s13
    ccall P_SpawnStrobeFlash, esi, SP_SLOWDARK, 1
    jmp .snext
.s13: cmp eax, 13
    jne .s14
    ccall P_SpawnStrobeFlash, esi, SP_FASTDARK, 1
    jmp .snext
.s14: cmp eax, 14
    jne .s17
    ccall P_SpawnDoorRaiseIn5Mins, esi, ebx
    jmp .snext
.s17: cmp eax, 17
    jne .snext
    ccall P_SpawnFireFlicker, esi
.snext:
    add esi, sector_t_size
    inc ebx
    jmp .slp
.lines:
    ; 3. scrolling walls (§11.2)
    mov dword [numlinespecials], 0
    mov esi, [lines]
    xor ebx, ebx
.llp:
    cmp ebx, [numlines]
    jge .misc
    cmp dword [esi+line_t.special], 48
    jne .lnext
    mov eax, [numlinespecials]
    cmp eax, MAXLINEANIMS
    jl .lstore
    ccall I_Error, sp_s_linespecials
.lstore:
    mov [linespeciallist+eax*4], esi
    inc dword [numlinespecials]
.lnext:
    add esi, line_t_size
    inc ebx
    jmp .llp
.misc:
    ; 4. lists of ceilings, lifts and returning switches
    ccall memset, activeceilings, 0, MAXCEILINGS*4
    ccall memset, activeplats, 0, MAXPLATS*4
    ccall memset, buttonlist, 0, MAXBUTTONS*button_size
    EPILOGUE

; ---------------------------------------------------------------------------
; P_UpdateSpecials - end of the tic (§1 step 3)
FUNC P_UpdateSpecials
    PROLOGUE 0
    ; level timer
    cmp dword [levelTimer], 1
    jne .anims
    dec dword [levelTimeCount]
    jnz .anims
    call G_ExitLevel
.anims:
    ; animated textures and flats (§11.1)
    mov esi, sp_anims
.alp:
    cmp esi, [sp_lastanim]
    jae .scroll
    mov edi, [texturetranslation]
    cmp dword [esi+an_istexture], 0
    jne .gottab
    mov edi, [flattranslation]
.gottab:
    test edi, edi
    jz .anext
    mov ebx, [esi+an_basepic]
.ilp:
    mov eax, [esi+an_basepic]
    add eax, [esi+an_numpics]
    cmp ebx, eax
    jge .anext
    mov eax, [leveltime]
    cdq
    idiv dword [esi+an_speed]
    add eax, ebx
    cdq
    idiv dword [esi+an_numpics]
    add edx, [esi+an_basepic]
    mov [edi+ebx*4], edx
    inc ebx
    jmp .ilp
.anext:
    add esi, anim_size
    jmp .alp
.scroll:
    ; scrolling walls (§11.2)
    xor ebx, ebx
.slp:
    cmp ebx, [numlinespecials]
    jge .buttons
    mov eax, [linespeciallist+ebx*4]
    cmp dword [eax+line_t.special], 48
    jne .snext
    mov eax, [eax+line_t.sidenum]
    imul eax, eax, side_t_size
    add eax, [sides]
    add dword [eax+side_t.textureoffset], FRACUNIT
.snext:
    inc ebx
    jmp .slp
.buttons:
    ; switches that return (§10)
    mov esi, buttonlist
.blp:
    cmp esi, buttonlist + MAXBUTTONS*button_size
    jae .done
    cmp dword [esi+bt_timer], 0
    je .bnext
    dec dword [esi+bt_timer]
    jnz .bnext
    mov eax, [esi+bt_line]
    mov eax, [eax+line_t.sidenum]
    imul eax, eax, side_t_size
    add eax, [sides]
    mov ecx, [esi+bt_where]
    mov ecx, [sp_wherefield+ecx*4]
    mov edx, [esi+bt_texture]
    mov [eax+ecx], edx
    ; 13.2 #29: origin overlaps the next place (x = its timer, y = 0)
    lea eax, [esi+button_size-12]
    ccall S_StartSound, eax, sfx_swtchn
    mov dword [esi+bt_timer], 0
    mov dword [esi+bt_zero], 0
    mov dword [esi+bt_line], 0
    mov dword [esi+bt_where], 0
    mov dword [esi+bt_texture], 0
    mov dword [esi+bt_soundorg], 0
.bnext:
    add esi, button_size
    jmp .blp
.done:
    EPILOGUE

; ---------------------------------------------------------------------------
; void P_PlayerInSpecialSector(player_t* player)  (§3.2)
FUNC P_PlayerInSpecialSector
    PROLOGUE 0
    mov edi, [ebp+8]
    mov eax, [edi+player_t.mo]
    mov esi, [eax+mobj_t.subsector]
    mov esi, [esi+subsector_t.sector]
    mov ecx, [eax+mobj_t.z]
    cmp ecx, [esi+sector_t.floorheight]
    jne .done
    mov eax, [esi+sector_t.special]
    test eax, eax
    jz .done
    cmp eax, 5
    jne .s7
    cmp dword [edi+player_t.powers+pw_ironfeet*4], 0
    jne .done
    mov edx, 10
    jmp .damage32
.s7: cmp eax, 7
    jne .s4
    cmp dword [edi+player_t.powers+pw_ironfeet*4], 0
    jne .done
    mov edx, 5
    jmp .damage32
.s4: cmp eax, 4
    je .nukage
    cmp eax, 16
    jne .s9
.nukage:
    cmp dword [edi+player_t.powers+pw_ironfeet*4], 0
    je .hurt20
    call P_Random
    cmp eax, 5
    jge .done
.hurt20:
    mov edx, 20
.damage32:
    test dword [leveltime], 0x1f
    jnz .done
    mov eax, [edi+player_t.mo]
    ccall P_DamageMobj, eax, 0, 0, edx
    jmp .done
.s9: cmp eax, 9
    jne .s11
    inc dword [edi+player_t.secretcount]
    mov dword [esi+sector_t.special], 0
    jmp .done
.s11: cmp eax, 11
    jne .bad
    and dword [edi+player_t.cheats], ~CF_GODMODE
    test dword [leveltime], 0x1f
    jnz .s11b
    mov eax, [edi+player_t.mo]
    ccall P_DamageMobj, eax, 0, 0, 20
.s11b:
    cmp dword [edi+player_t.health], 10
    jg .done
    call G_ExitLevel
    jmp .done
.bad:
    ccall I_Error, sp_s_unknownsec, eax
.done:
    EPILOGUE

; ---------------------------------------------------------------------------
; void P_CrossSpecialLine(int linenum, int side, mobj_t* thing)  (§1.1, §2)
FUNC P_CrossSpecialLine
    PROLOGUE 0
    mov esi, [ebp+8]
    imul esi, esi, line_t_size
    add esi, [lines]
    mov edi, [ebp+16]
    mov ebx, [esi+line_t.special]
    cmp dword [edi+mobj_t.player], 0
    jne .player
    ; other objects (§1.1)
    mov eax, [edi+mobj_t.type]
    cmp eax, MT_ROCKET
    je .done
    cmp eax, MT_PLASMA_SHOT
    je .done
    cmp eax, MT_BFG_SHOT
    je .done
    cmp eax, MT_IMP_SHOT
    je .done
    cmp eax, MT_CACODEMON_SHOT
    je .done
    cmp eax, MT_BARON_SHOT
    je .done
    cmp ebx, 39
    je .player
    cmp ebx, 97
    je .player
    cmp ebx, 125
    je .player
    cmp ebx, 126
    je .player
    cmp ebx, 4
    je .player
    cmp ebx, 10
    je .player
    cmp ebx, 88
    jne .done
.player:
    ; specials that need extra arguments
    cmp ebx, 39
    jne .n97
    ccall EV_Teleport, esi, dword [ebp+12], edi
    mov dword [esi+line_t.special], 0
    jmp .done
.n97: cmp ebx, 97
    jne .n125
.tele:
    ccall EV_Teleport, esi, dword [ebp+12], edi
    jmp .done
.n125: cmp ebx, 125
    jne .n126
    cmp dword [edi+mobj_t.player], 0
    jne .done
    ccall EV_Teleport, esi, dword [ebp+12], edi
    mov dword [esi+line_t.special], 0
    jmp .done
.n126: cmp ebx, 126
    jne .n40
    cmp dword [edi+mobj_t.player], 0
    jne .done
    jmp .tele
.n40: cmp ebx, 40
    jne .table
    ccall EV_DoCeiling, esi, 1          ; raiseToHighest
    ccall EV_DoFloor, esi, 1            ; lowerFloorToLowest (§2.3: never starts)
    mov dword [esi+line_t.special], 0
    jmp .done
.table:
    mov ecx, sp_crosstab
.tlp:
    mov eax, [ecx]
    test eax, eax
    jz .done
    cmp eax, ebx
    je .found
    add ecx, 20
    jmp .tlp
.found:
    push dword [ecx+16]
    push dword [ecx+12]
    push dword [ecx+8]
    push esi
    call [ecx+4]
    add esp, 12
    pop ecx
    test ecx, ecx
    jz .done
    mov dword [esi+line_t.special], 0
.done:
    EPILOGUE

; ---------------------------------------------------------------------------
; void P_ShootSpecialLine(mobj_t* thing, line_t* line)  (§1.3)
FUNC P_ShootSpecialLine
    PROLOGUE 0
    mov edi, [ebp+8]
    mov esi, [ebp+12]
    mov ebx, [esi+line_t.special]
    cmp dword [edi+mobj_t.player], 0
    jne .go
    cmp ebx, 46
    jne .done
.go:
    cmp ebx, 24
    jne .n46
    ccall EV_DoFloor, esi, 3            ; raiseFloor
    ccall P_ChangeSwitchTexture, esi, 0
    jmp .done
.n46: cmp ebx, 46
    jne .n47
    ccall EV_DoDoor, esi, 3             ; open
    ccall P_ChangeSwitchTexture, esi, 1
    jmp .done
.n47: cmp ebx, 47
    jne .done
    ccall EV_DoPlat, esi, 3, 0          ; raiseToNearestAndChange
    ccall P_ChangeSwitchTexture, esi, 0
.done:
    EPILOGUE

; ---------------------------------------------------------------------------
; int EV_DoDonut(line_t* line)  (§6.4, 13.2 #23)
FUNC EV_DoDonut
    PROLOGUE 12
    mov dword [ebp-4], -1           ; secnum
    mov dword [ebp-8], 0            ; rtn
.next:
    ccall P_FindSectorFromLineTag, dword [ebp+8], dword [ebp-4]
    test eax, eax
    js .done
    mov [ebp-4], eax
    imul eax, eax, sector_t_size
    add eax, [sectors]
    mov esi, eax                    ; s1 (hole)
    cmp dword [esi+sector_t.specialdata], 0
    jne .next
    mov dword [ebp-8], 1
    mov eax, [esi+sector_t.lines]
    ccall getNextSector, dword [eax], esi
    test eax, eax
    jz .done                        ; 13.2 #23: rule ends here
    mov edi, eax                    ; s2 (ring)
    xor ebx, ebx
.llp:
    cmp ebx, [edi+sector_t.linecount]
    jge .next
    mov eax, [edi+sector_t.lines]
    mov eax, [eax+ebx*4]
    inc ebx
    mov ecx, [eax+line_t.backsector]
    cmp ecx, esi
    je .llp
    ; model s3 = ecx (may be 0 -> height 0, flat 22)
    mov edx, 0
    mov eax, 22
    test ecx, ecx
    jz .gotmodel
    mov edx, [ecx+sector_t.floorheight]
    mov eax, [ecx+sector_t.floorpic]
.gotmodel:
    mov [ebp-12], edx               ; goal
    mov ebx, eax                    ; flat
    ; rising ring
    ccall Z_Malloc, floormove_t_size, PU_LEVSPEC, 0
    push eax
    ccall P_AddThinker, eax
    pop eax
    mov [edi+sector_t.specialdata], eax
    mov dword [eax+thinker_t.function], T_MoveFloor
    mov dword [eax+floormove_t.type], 11        ; donutRaise
    mov dword [eax+floormove_t.crush], 0
    mov dword [eax+floormove_t.direction], 1
    mov [eax+floormove_t.sector], edi
    mov dword [eax+floormove_t.speed], FRACUNIT/2
    mov [eax+floormove_t.texture], ebx
    mov dword [eax+floormove_t.newspecial], 0
    mov edx, [ebp-12]
    mov [eax+floormove_t.floordestheight], edx
    ; lowering hole
    ccall Z_Malloc, floormove_t_size, PU_LEVSPEC, 0
    push eax
    ccall P_AddThinker, eax
    pop eax
    mov [esi+sector_t.specialdata], eax
    mov dword [eax+thinker_t.function], T_MoveFloor
    mov dword [eax+floormove_t.type], 0         ; lowerFloor
    mov dword [eax+floormove_t.crush], 0
    mov dword [eax+floormove_t.direction], -1
    mov [eax+floormove_t.sector], esi
    mov dword [eax+floormove_t.speed], FRACUNIT/2
    mov edx, [ebp-12]
    mov [eax+floormove_t.floordestheight], edx
    jmp .next
.done:
    mov eax, [ebp-8]
    EPILOGUE

section .data
align 4
; side_t field offsets for bwhere_e top(0), middle(1), bottom(2)
sp_wherefield: dd side_t.toptexture, side_t.midtexture, side_t.bottomtexture

; crossing table: special, function, arg2, arg3, once
%macro CROSS 5
    dd %1, %2, %3, %4, %5
%endmacro
sp_crosstab:
    ; once (TRIGGERS)
    CROSS 2,   EV_DoDoor, 3, 0, 1
    CROSS 3,   EV_DoDoor, 2, 0, 1
    CROSS 4,   EV_DoDoor, 0, 0, 1
    CROSS 5,   EV_DoFloor, 3, 0, 1
    CROSS 6,   EV_DoCeiling, 4, 0, 1
    CROSS 8,   EV_BuildStairs, 0, 0, 1
    CROSS 10,  EV_DoPlat, 1, 0, 1
    CROSS 12,  EV_LightTurnOn, 0, 0, 1
    CROSS 13,  EV_LightTurnOn, 255, 0, 1
    CROSS 16,  EV_DoDoor, 1, 0, 1
    CROSS 17,  EV_StartLightStrobing, 0, 0, 1
    CROSS 19,  EV_DoFloor, 0, 0, 1
    CROSS 22,  EV_DoPlat, 3, 0, 1
    CROSS 25,  EV_DoCeiling, 3, 0, 1
    CROSS 30,  EV_DoFloor, 5, 0, 1
    CROSS 35,  EV_LightTurnOn, 35, 0, 1
    CROSS 36,  EV_DoFloor, 2, 0, 1
    CROSS 37,  EV_DoFloor, 6, 0, 1
    CROSS 38,  EV_DoFloor, 1, 0, 1
    CROSS 44,  EV_DoCeiling, 2, 0, 1
    CROSS 52,  G_ExitLevel, 0, 0, 0
    CROSS 53,  EV_DoPlat, 0, 0, 1
    CROSS 54,  EV_StopPlat, 0, 0, 1
    CROSS 56,  EV_DoFloor, 9, 0, 1
    CROSS 57,  EV_CeilingCrushStop, 0, 0, 1
    CROSS 58,  EV_DoFloor, 7, 0, 1
    CROSS 59,  EV_DoFloor, 8, 0, 1
    CROSS 104, EV_TurnTagLightsOff, 0, 0, 1
    CROSS 108, EV_DoDoor, 5, 0, 1
    CROSS 109, EV_DoDoor, 6, 0, 1
    CROSS 100, EV_BuildStairs, 1, 0, 1
    CROSS 110, EV_DoDoor, 7, 0, 1
    CROSS 119, EV_DoFloor, 4, 0, 1
    CROSS 121, EV_DoPlat, 4, 0, 1
    CROSS 124, G_SecretExitLevel, 0, 0, 0
    CROSS 130, EV_DoFloor, 10, 0, 1
    CROSS 141, EV_DoCeiling, 5, 0, 1
    ; again (RETRIGGERS)
    CROSS 72,  EV_DoCeiling, 2, 0, 0
    CROSS 73,  EV_DoCeiling, 3, 0, 0
    CROSS 74,  EV_CeilingCrushStop, 0, 0, 0
    CROSS 75,  EV_DoDoor, 2, 0, 0
    CROSS 76,  EV_DoDoor, 1, 0, 0
    CROSS 77,  EV_DoCeiling, 4, 0, 0
    CROSS 79,  EV_LightTurnOn, 35, 0, 0
    CROSS 80,  EV_LightTurnOn, 0, 0, 0
    CROSS 81,  EV_LightTurnOn, 255, 0, 0
    CROSS 82,  EV_DoFloor, 1, 0, 0
    CROSS 83,  EV_DoFloor, 0, 0, 0
    CROSS 84,  EV_DoFloor, 6, 0, 0
    CROSS 86,  EV_DoDoor, 3, 0, 0
    CROSS 87,  EV_DoPlat, 0, 0, 0
    CROSS 88,  EV_DoPlat, 1, 0, 0
    CROSS 89,  EV_StopPlat, 0, 0, 0
    CROSS 90,  EV_DoDoor, 0, 0, 0
    CROSS 91,  EV_DoFloor, 3, 0, 0
    CROSS 92,  EV_DoFloor, 7, 0, 0
    CROSS 93,  EV_DoFloor, 8, 0, 0
    CROSS 94,  EV_DoFloor, 9, 0, 0
    CROSS 95,  EV_DoPlat, 3, 0, 0
    CROSS 96,  EV_DoFloor, 5, 0, 0
    CROSS 98,  EV_DoFloor, 2, 0, 0
    CROSS 105, EV_DoDoor, 5, 0, 0
    CROSS 106, EV_DoDoor, 6, 0, 0
    CROSS 107, EV_DoDoor, 7, 0, 0
    CROSS 120, EV_DoPlat, 4, 0, 0
    CROSS 128, EV_DoFloor, 4, 0, 0
    CROSS 129, EV_DoFloor, 10, 0, 0
    dd 0

sp_s_nexthigh:     db "Sector with more than 22 adjoining sectors. Vanilla will crash here", 0
sp_s_badcycle:     db "P_InitPicAnims: bad cycle from %s to %s", 0
sp_s_maxanims:     db "P_InitPicAnims: too many animations", 0
sp_s_linespecials: db "Too many scrolling wall linedefs! (Vanilla limit is 64)", 0
sp_s_unknownsec:   db "P_PlayerInSpecialSector: unknown special %i", 0

align 4
GLOBAL_DATA timelimit       ; deathmatch time limit in minutes (-timer n / -avg = 20), set by game
    dd 0
GLOBAL_DATA levelTimer
    dd 0
GLOBAL_DATA levelTimeCount
    dd 0

section .bss
alignb 4
sp_anims:        resb MAXANIMS*anim_size
sp_lastanim:     resd 1
GLOBAL_DATA numlinespecials
    resd 1
GLOBAL_DATA linespeciallist
    resd MAXLINEANIMS

section .text
