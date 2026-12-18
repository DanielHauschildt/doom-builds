; ===========================================================================
; p_floor.asm - T_MovePlane, floors, stairs. Spec 08 §5.1, §6, 13.2 #26 #32.
; floor_e: 0 lowerFloor 1 lowerFloorToLowest 2 turboLower 3 raiseFloor
;          4 raiseFloorToNearest 5 raiseToTexture 6 lowerAndChange 7 raiseFloor24
;          8 raiseFloor24AndChange 9 raiseFloorCrush 10 raiseFloorTurbo
;          11 donutRaise 12 raiseFloor512
; ===========================================================================

section .text

; result_e T_MovePlane(sector_t* sector, fixed_t speed, fixed_t dest,
;                      boolean crush, int floorOrCeiling, int direction)  (§5.1)
FUNC T_MovePlane
    PROLOGUE 0
    mov esi, [ebp+8]
    mov eax, [ebp+24]
    lea ebx, [esi+eax*4]            ; &floorheight (0) or &ceilingheight (1)
    mov edi, [ebx]                  ; lastpos
    mov ecx, [ebp+12]               ; speed
    mov edx, [ebp+16]               ; dest
    mov eax, [ebp+28]
    cmp eax, -1
    je .down
    cmp eax, 1
    jne .ok
    ; up
    mov eax, edi
    add eax, ecx
    cmp eax, edx
    jg .past
    mov [ebx], eax
    call .change
    test eax, eax
    jz .ok
    cmp dword [ebp+24], 0
    jne .ok                         ; ceiling going up: stays, "moved"
    cmp dword [ebp+20], 1
    je .crushed                     ; floor up, crush == true: stays
    jmp .back
.down:
    mov eax, edi
    sub eax, ecx
    cmp eax, edx
    jl .past
    mov [ebx], eax
    call .change
    test eax, eax
    jz .ok
    cmp dword [ebp+24], 0
    je .back                        ; floor going down: back
    cmp dword [ebp+20], 1
    je .crushed                     ; ceiling down, crush == true
.back:
    mov [ebx], edi
    call .change
.crushed:
    mov eax, res_crushed
    jmp .ret
.past:
    mov [ebx], edx
    call .change
    test eax, eax
    jz .pastret
    mov [ebx], edi
    call .change
.pastret:
    mov eax, res_pastdest
    jmp .ret
.ok:
    xor eax, eax
.ret:
    EPILOGUE
.change:                            ; P_ChangeSector(sector, crush)
    push dword [ebp+20]
    push esi
    call P_ChangeSector
    add esp, 8
    ret

; void T_MoveFloor(floormove_t* floor)  (§6.1)
FUNC T_MoveFloor
    PROLOGUE 0
    mov esi, [ebp+8]
    ccall T_MovePlane, dword [esi+floormove_t.sector], dword [esi+floormove_t.speed], \
          dword [esi+floormove_t.floordestheight], dword [esi+floormove_t.crush], 0, \
          dword [esi+floormove_t.direction]
    mov ebx, eax
    test dword [leveltime], 7
    jnz .nosnd
    mov eax, [esi+floormove_t.sector]
    add eax, sector_t.soundorg
    ccall S_StartSound, eax, sfx_stnmov
.nosnd:
    cmp ebx, res_pastdest
    jne .done
    mov edi, [esi+floormove_t.sector]
    mov dword [edi+sector_t.specialdata], 0
    mov eax, [esi+floormove_t.direction]
    cmp eax, 1
    jne .dn
    cmp dword [esi+floormove_t.type], 11        ; donutRaise
    je .change
    jmp .remove
.dn: cmp eax, -1
    jne .remove
    cmp dword [esi+floormove_t.type], 6         ; lowerAndChange
    jne .remove
.change:
    mov eax, [esi+floormove_t.newspecial]
    mov [edi+sector_t.special], eax
    mov eax, [esi+floormove_t.texture]
    mov [edi+sector_t.floorpic], eax
.remove:
    ccall P_RemoveThinker, esi
    lea eax, [edi+sector_t.soundorg]
    ccall S_StartSound, eax, sfx_pstop
.done:
    EPILOGUE

; internal: new floor mover for sector esi -> eax (zeroed, added, attached)
sp_newfloor:
    ccall Z_Malloc, floormove_t_size, PU_LEVSPEC, 0
    push eax
    ccall P_AddThinker, eax
    pop eax
    mov [esi+sector_t.specialdata], eax
    mov dword [eax+thinker_t.function], T_MoveFloor
    mov [eax+floormove_t.sector], esi
    ret

; int EV_DoFloor(line_t* line, floor_e floortype)  (§6.2)
FUNC EV_DoFloor
    PROLOGUE 16
    mov dword [ebp-4], -1           ; secnum
    mov dword [ebp-8], 0            ; rtn
.next:
    ccall P_FindSectorFromLineTag, dword [ebp+8], dword [ebp-4]
    test eax, eax
    js .done
    mov [ebp-4], eax
    imul eax, eax, sector_t_size
    add eax, [sectors]
    mov esi, eax
    cmp dword [esi+sector_t.specialdata], 0
    jne .next
    mov dword [ebp-8], 1
    call sp_newfloor
    mov edi, eax
    mov eax, [ebp+12]
    mov [edi+floormove_t.type], eax
    mov dword [edi+floormove_t.crush], 0
    cmp eax, 12
    ja .next
    jmp [.jt+eax*4]
.jt: dd .c0, .c1, .c2, .c3, .c4, .c5, .c6, .c7, .c8, .c9, .c10, .next, .c12

.c0:    ; lowerFloor
    mov dword [edi+floormove_t.direction], -1
    mov dword [edi+floormove_t.speed], FRACUNIT
    ccall P_FindHighestFloorSurrounding, esi
    mov [edi+floormove_t.floordestheight], eax
    jmp .next
.c1:    ; lowerFloorToLowest
    mov dword [edi+floormove_t.direction], -1
    mov dword [edi+floormove_t.speed], FRACUNIT
    ccall P_FindLowestFloorSurrounding, esi
    mov [edi+floormove_t.floordestheight], eax
    jmp .next
.c2:    ; turboLower
    mov dword [edi+floormove_t.direction], -1
    mov dword [edi+floormove_t.speed], FRACUNIT*4
    ccall P_FindHighestFloorSurrounding, esi
    cmp eax, [esi+sector_t.floorheight]
    je .c2s
    add eax, 8*FRACUNIT
.c2s:
    mov [edi+floormove_t.floordestheight], eax
    jmp .next
.c9:    ; raiseFloorCrush
    mov dword [edi+floormove_t.crush], 1
.c3:    ; raiseFloor
    mov dword [edi+floormove_t.direction], 1
    mov dword [edi+floormove_t.speed], FRACUNIT
    ccall P_FindLowestCeilingSurrounding, esi
    cmp eax, [esi+sector_t.ceilingheight]
    jle .c3a
    mov eax, [esi+sector_t.ceilingheight]
.c3a:
    cmp dword [ebp+12], 9
    jne .c3b
    sub eax, 8*FRACUNIT
.c3b:
    mov [edi+floormove_t.floordestheight], eax
    jmp .next
.c10:   ; raiseFloorTurbo
    mov dword [edi+floormove_t.direction], 1
    mov dword [edi+floormove_t.speed], FRACUNIT*4
    ccall P_FindNextHighestFloor, esi, dword [esi+sector_t.floorheight]
    mov [edi+floormove_t.floordestheight], eax
    jmp .next
.c4:    ; raiseFloorToNearest
    mov dword [edi+floormove_t.direction], 1
    mov dword [edi+floormove_t.speed], FRACUNIT
    ccall P_FindNextHighestFloor, esi, dword [esi+sector_t.floorheight]
    mov [edi+floormove_t.floordestheight], eax
    jmp .next
.c7:    ; raiseFloor24
    mov eax, 24*FRACUNIT
    jmp .raiseby
.c12:   ; raiseFloor512
    mov eax, 512*FRACUNIT
.raiseby:
    mov dword [edi+floormove_t.direction], 1
    mov dword [edi+floormove_t.speed], FRACUNIT
    add eax, [esi+sector_t.floorheight]
    mov [edi+floormove_t.floordestheight], eax
    jmp .next
.c8:    ; raiseFloor24AndChange
    mov dword [edi+floormove_t.direction], 1
    mov dword [edi+floormove_t.speed], FRACUNIT
    mov eax, [esi+sector_t.floorheight]
    add eax, 24*FRACUNIT
    mov [edi+floormove_t.floordestheight], eax
    mov ecx, [ebp+8]
    mov ecx, [ecx+line_t.frontsector]
    mov eax, [ecx+sector_t.floorpic]
    mov [esi+sector_t.floorpic], eax
    mov eax, [ecx+sector_t.special]
    mov [esi+sector_t.special], eax
    jmp .next
.c5:    ; raiseToTexture (shortest lower texture, texture 0 counts)
    mov dword [edi+floormove_t.direction], 1
    mov dword [edi+floormove_t.speed], FRACUNIT
    mov dword [ebp-12], MAXINT      ; minsize
    xor ebx, ebx
.c5l:
    cmp ebx, [esi+sector_t.linecount]
    jge .c5e
    mov eax, [esi+sector_t.lines]
    mov eax, [eax+ebx*4]
    test dword [eax+line_t.flags], ML_TWOSIDED
    jz .c5n
    mov ecx, [eax+line_t.sidenum]
    call .c5side
    mov ecx, [eax+line_t.sidenum+4]
    call .c5side
.c5n:
    inc ebx
    jmp .c5l
.c5e:
    mov eax, [esi+sector_t.floorheight]
    add eax, [ebp-12]
    mov [edi+floormove_t.floordestheight], eax
    jmp .next
.c5side:                            ; ecx = side number; keeps eax
    cmp ecx, -1
    je .c5r
    imul ecx, ecx, side_t_size
    add ecx, [sides]
    mov ecx, [ecx+side_t.bottomtexture]
    test ecx, ecx
    js .c5r
    mov edx, [textureheight]
    mov edx, [edx+ecx*4]
    cmp edx, [ebp-12]
    jge .c5r
    mov [ebp-12], edx
.c5r: ret
.c6:    ; lowerAndChange (13.2 #32: line count of the last sector looked at)
    mov dword [edi+floormove_t.direction], -1
    mov dword [edi+floormove_t.speed], FRACUNIT
    ccall P_FindLowestFloorSurrounding, esi
    mov [edi+floormove_t.floordestheight], eax
    mov eax, [esi+sector_t.floorpic]
    mov [edi+floormove_t.texture], eax
    ; end of all sector line lists (stored one after another)
    mov eax, [numsectors]
    dec eax
    imul eax, eax, sector_t_size
    add eax, [sectors]
    mov ecx, [eax+sector_t.linecount]
    shl ecx, 2
    add ecx, [eax+sector_t.lines]
    mov [ebp-16], ecx
    mov [ebp-12], esi               ; "sec" whose linecount bounds the loop
    xor ebx, ebx
.c6l:
    mov eax, [ebp-12]
    cmp ebx, [eax+sector_t.linecount]
    jge .next
    mov eax, [esi+sector_t.lines]
    lea eax, [eax+ebx*4]
    cmp eax, [ebp-16]
    jae .next
    mov eax, [eax]                  ; line
    inc ebx
    test dword [eax+line_t.flags], ML_TWOSIDED
    jz .c6l
    mov ecx, [eax+line_t.sidenum]
    imul ecx, ecx, side_t_size
    add ecx, [sides]
    mov ecx, [ecx+side_t.sector]
    cmp ecx, esi
    jne .c6have
    mov ecx, [eax+line_t.sidenum+4]
    cmp ecx, -1
    je .c6l
    imul ecx, ecx, side_t_size
    add ecx, [sides]
    mov ecx, [ecx+side_t.sector]
.c6have:
    mov [ebp-12], ecx
    mov eax, [ecx+sector_t.floorheight]
    cmp eax, [edi+floormove_t.floordestheight]
    jne .c6l
    mov eax, [ecx+sector_t.floorpic]
    mov [edi+floormove_t.texture], eax
    mov eax, [ecx+sector_t.special]
    mov [edi+floormove_t.newspecial], eax
    jmp .next
.done:
    mov eax, [ebp-8]
    EPILOGUE

; int EV_BuildStairs(line_t* line, stair_e type)  (§6.3, 13.2 #26)
; type 0 build8, 1 turbo16
FUNC EV_BuildStairs
    PROLOGUE 24
    mov dword [ebp-4], -1           ; secnum
    mov dword [ebp-8], 0            ; rtn
.next:
    ccall P_FindSectorFromLineTag, dword [ebp+8], dword [ebp-4]
    test eax, eax
    js .done
    mov [ebp-4], eax
    imul eax, eax, sector_t_size
    add eax, [sectors]
    mov esi, eax
    cmp dword [esi+sector_t.specialdata], 0
    jne .next
    mov dword [ebp-8], 1
    mov dword [ebp-12], FRACUNIT/4  ; speed
    mov dword [ebp-16], 8*FRACUNIT  ; stairsize
    cmp dword [ebp+12], 1
    jne .sz
    mov dword [ebp-12], FRACUNIT*4
    mov dword [ebp-16], 16*FRACUNIT
.sz:
    mov eax, [esi+sector_t.floorheight]
    add eax, [ebp-16]
    mov [ebp-20], eax               ; height
    call .step
    mov eax, [esi+sector_t.floorpic]
    mov [ebp-24], eax               ; texture
.do:
    xor ebx, ebx
.lp:
    cmp ebx, [esi+sector_t.linecount]
    jge .next
    mov eax, [esi+sector_t.lines]
    mov eax, [eax+ebx*4]
    inc ebx
    test dword [eax+line_t.flags], ML_TWOSIDED
    jz .lp
    cmp [eax+line_t.frontsector], esi
    jne .lp
    mov ecx, [eax+line_t.backsector]
    test ecx, ecx
    jz .lp
    mov edx, [ecx+sector_t.floorpic]
    cmp edx, [ebp-24]
    jne .lp
    mov edx, [ebp-16]
    add [ebp-20], edx
    cmp dword [ecx+sector_t.specialdata], 0
    jne .lp
    mov esi, ecx
    mov eax, esi
    sub eax, [sectors]
    xor edx, edx
    mov ecx, sector_t_size
    div ecx
    mov [ebp-4], eax                ; search goes on from the last step
    call .step
    jmp .do
.done:
    mov eax, [ebp-8]
    EPILOGUE
.step:                              ; new step on esi with goal [ebp-20]
    call sp_newfloor
    mov dword [eax+floormove_t.direction], 1
    mov edx, [ebp-12]
    mov [eax+floormove_t.speed], edx
    mov edx, [ebp-20]
    mov [eax+floormove_t.floordestheight], edx
    mov dword [eax+floormove_t.type], 0
    mov dword [eax+floormove_t.crush], 10
    ret
