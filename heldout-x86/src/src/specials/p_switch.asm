; ===========================================================================
; p_switch.asm - switch textures, returning buttons, using lines.
; Spec 08 §1.2, §10, 13.2 #10 #29.
; ===========================================================================

section .text

; void P_InitSwitchList(void)  (13.2 #10: shareware group 1, registered and
; Ultimate Doom groups 1-2, Doom II all)
FUNC P_InitSwitchList
    PROLOGUE 12
    mov eax, [gamemode]
    mov ebx, 1
    cmp eax, registered
    je .ep2
    cmp eax, retail
    jne .ep3
.ep2:
    mov ebx, 2
    jmp .go
.ep3:
    cmp eax, commercial
    jne .go
    mov ebx, 3
.go:
    mov esi, switchlist
    xor edi, edi                    ; index
.lp:
    mov eax, [esi+16]
    test eax, eax
    jz .end
    cmp eax, ebx
    jg .next
    ; name1
    ccall memset, sp_namebuf, 0, 12
    ccall memcpy, sp_namebuf, esi, 8
    ccall R_TextureNumForName, sp_namebuf
    mov [sp_switchlist+edi*4], eax
    inc edi
    ccall memset, sp_namebuf, 0, 12
    lea eax, [esi+8]
    ccall memcpy, sp_namebuf, eax, 8
    ccall R_TextureNumForName, sp_namebuf
    mov [sp_switchlist+edi*4], eax
    inc edi
.next:
    add esi, 20
    jmp .lp
.end:
    mov eax, edi
    shr eax, 1
    mov [numswitches], eax
    mov dword [sp_switchlist+edi*4], -1
    EPILOGUE

; void P_StartButton(line_t* line, bwhere_e w, int texture, int time)  (§10)
FUNC P_StartButton
    mov edx, [esp+4]
    mov ecx, buttonlist
.chk:                               ; already returning on this line?
    cmp dword [ecx+bt_timer], 0
    je .c1
    cmp [ecx+bt_line], edx
    je .r
.c1: add ecx, button_size
    cmp ecx, buttonlist + MAXBUTTONS*button_size
    jb .chk
    mov ecx, buttonlist
.find:
    cmp dword [ecx+bt_timer], 0
    je .set
    add ecx, button_size
    cmp ecx, buttonlist + MAXBUTTONS*button_size
    jb .find
    push sp_s_nobutton
    call I_Error
.set:
    mov [ecx+bt_line], edx
    mov eax, [esp+8]
    mov [ecx+bt_where], eax
    mov eax, [esp+12]
    mov [ecx+bt_texture], eax
    mov eax, [esp+16]
    mov [ecx+bt_timer], eax
    mov eax, [edx+line_t.frontsector]
    add eax, sector_t.soundorg
    mov [ecx+bt_soundorg], eax
.r: ret

; void P_ChangeSwitchTexture(line_t* line, int useAgain)  (§10)
FUNC P_ChangeSwitchTexture
    PROLOGUE 0
    mov esi, [ebp+8]
    cmp dword [ebp+12], 0
    jne .keep
    mov dword [esi+line_t.special], 0
.keep:
    mov edi, [esi+line_t.sidenum]
    imul edi, edi, side_t_size
    add edi, [sides]
    mov ecx, [numswitches]
    shl ecx, 1
    xor ebx, ebx
.lp:
    cmp ebx, ecx
    jge .done
    mov eax, [sp_switchlist+ebx*4]
    xor edx, edx                    ; top
    cmp [edi+side_t.toptexture], eax
    je .found
    inc edx                         ; middle
    cmp [edi+side_t.midtexture], eax
    je .found
    inc edx                         ; bottom
    cmp [edi+side_t.bottomtexture], eax
    je .found
    inc ebx
    jmp .lp
.found:
    push edx
    ; 13.2 #29 / §10: sound from the sector stored in the first place
    ccall S_StartSound, dword [buttonlist+bt_soundorg], sfx_swtchn
    pop edx
    mov ecx, [sp_wherefield+edx*4]
    mov eax, ebx
    xor eax, 1
    mov eax, [sp_switchlist+eax*4]
    mov [edi+ecx], eax
    cmp dword [ebp+12], 0
    je .done
    ccall P_StartButton, esi, edx, dword [sp_switchlist+ebx*4], BUTTONTIME
.done:
    EPILOGUE

; boolean P_UseSpecialLine(mobj_t* thing, line_t* line, int side)  (§1.2)
FUNC P_UseSpecialLine
    PROLOGUE 0
    mov edi, [ebp+8]
    mov esi, [ebp+12]
    mov ebx, [esi+line_t.special]
    cmp dword [ebp+16], 0
    je .front
    cmp ebx, 124
    jne .fail
    jmp .ok
.front:
    cmp dword [edi+mobj_t.player], 0
    jne .lookup
    test dword [esi+line_t.flags], ML_SECRET
    jnz .fail
    cmp ebx, 1
    je .lookup
    cmp ebx, 32
    jb .fail
    cmp ebx, 34
    ja .fail
.lookup:
    mov ecx, sp_usetab
.tlp:
    mov eax, [ecx]
    test eax, eax
    jz .ok
    cmp eax, ebx
    je .found
    add ecx, 20
    jmp .tlp
.found:
    mov eax, [ecx+16]               ; mode
    cmp eax, 2
    je .manual
    cmp eax, 3
    jae .locked
    cmp eax, 5
    je .exit
    cmp eax, 6
    je .light
    ; 0/1: switch/button, change texture if something started
    push eax
    ccall [ecx+4], esi, dword [ecx+8], dword [ecx+12]
    pop edx
    test eax, eax
    jz .ok
    ccall P_ChangeSwitchTexture, esi, edx
    jmp .ok
.manual:
    ccall EV_VerticalDoor, esi, edi
    jmp .ok
.locked:
    cmp eax, 5
    je .exit
    cmp eax, 6
    je .light
    sub eax, 3                      ; 0 once, 1 again
    push eax
    ccall EV_DoLockedDoor, esi, dword [ecx+8], edi
    pop edx
    test eax, eax
    jz .ok
    ccall P_ChangeSwitchTexture, esi, edx
    jmp .ok
.exit:
    push dword [ecx+4]
    ccall P_ChangeSwitchTexture, esi, 0
    pop eax
    call eax
    jmp .ok
.light:
    push ecx
    ccall [ecx+4], esi, dword [ecx+8]
    pop ecx
    ccall P_ChangeSwitchTexture, esi, 1
.ok:
    mov eax, 1
    jmp .ret
.fail:
    xor eax, eax
.ret:
    EPILOGUE

section .data
align 4
; use table: special, function, arg2, arg3, mode
; mode 0 switch once, 1 button (again), 2 manual door, 3 locked once,
;      4 locked again, 5 exit (texture first), 6 light (texture always, again)
%macro USE 5
    dd %1, %2, %3, %4, %5
%endmacro
sp_usetab:
    USE 1,   0, 0, 0, 2
    USE 26,  0, 0, 0, 2
    USE 27,  0, 0, 0, 2
    USE 28,  0, 0, 0, 2
    USE 31,  0, 0, 0, 2
    USE 32,  0, 0, 0, 2
    USE 33,  0, 0, 0, 2
    USE 34,  0, 0, 0, 2
    USE 117, 0, 0, 0, 2
    USE 118, 0, 0, 0, 2
    ; switches
    USE 7,   EV_BuildStairs, 0, 0, 0
    USE 9,   EV_DoDonut, 0, 0, 0
    USE 11,  G_ExitLevel, 0, 0, 5
    USE 14,  EV_DoPlat, 2, 32, 0
    USE 15,  EV_DoPlat, 2, 24, 0
    USE 18,  EV_DoFloor, 4, 0, 0
    USE 20,  EV_DoPlat, 3, 0, 0
    USE 21,  EV_DoPlat, 1, 0, 0
    USE 23,  EV_DoFloor, 1, 0, 0
    USE 29,  EV_DoDoor, 0, 0, 0
    USE 41,  EV_DoCeiling, 0, 0, 0
    USE 71,  EV_DoFloor, 2, 0, 0
    USE 49,  EV_DoCeiling, 3, 0, 0
    USE 50,  EV_DoDoor, 2, 0, 0
    USE 51,  G_SecretExitLevel, 0, 0, 5
    USE 55,  EV_DoFloor, 9, 0, 0
    USE 101, EV_DoFloor, 3, 0, 0
    USE 102, EV_DoFloor, 0, 0, 0
    USE 103, EV_DoDoor, 3, 0, 0
    USE 111, EV_DoDoor, 5, 0, 0
    USE 112, EV_DoDoor, 6, 0, 0
    USE 113, EV_DoDoor, 7, 0, 0
    USE 122, EV_DoPlat, 4, 0, 0
    USE 127, EV_BuildStairs, 1, 0, 0
    USE 131, EV_DoFloor, 10, 0, 0
    USE 133, 0, 6, 0, 3
    USE 135, 0, 6, 0, 3
    USE 137, 0, 6, 0, 3
    USE 140, EV_DoFloor, 12, 0, 0
    ; buttons
    USE 42,  EV_DoDoor, 2, 0, 1
    USE 43,  EV_DoCeiling, 0, 0, 1
    USE 45,  EV_DoFloor, 0, 0, 1
    USE 60,  EV_DoFloor, 1, 0, 1
    USE 61,  EV_DoDoor, 3, 0, 1
    USE 62,  EV_DoPlat, 1, 1, 1
    USE 63,  EV_DoDoor, 0, 0, 1
    USE 64,  EV_DoFloor, 3, 0, 1
    USE 66,  EV_DoPlat, 2, 24, 1
    USE 67,  EV_DoPlat, 2, 32, 1
    USE 65,  EV_DoFloor, 9, 0, 1
    USE 68,  EV_DoPlat, 3, 0, 1
    USE 69,  EV_DoFloor, 4, 0, 1
    USE 70,  EV_DoFloor, 2, 0, 1
    USE 99,  0, 6, 0, 4
    USE 134, 0, 6, 0, 4
    USE 136, 0, 6, 0, 4
    USE 114, EV_DoDoor, 5, 0, 1
    USE 115, EV_DoDoor, 6, 0, 1
    USE 116, EV_DoDoor, 7, 0, 1
    USE 123, EV_DoPlat, 4, 0, 1
    USE 132, EV_DoFloor, 10, 0, 1
    USE 138, EV_LightTurnOn, 255, 0, 6
    USE 139, EV_LightTurnOn, 35, 0, 6
    dd 0

sp_s_nobutton: db "P_StartButton: no button slots left!", 0

section .bss
alignb 4
sp_namebuf:     resb 12
sp_switchlist:  resd MAXSWITCHES*2+1
GLOBAL_DATA numswitches
    resd 1
; buttonlist plus 3 zero dwords: the return-sound origin of the last place
; reads x = 0, y = 0 from them (13.2 #29)
GLOBAL_DATA buttonlist
    resb MAXBUTTONS*button_size
sp_buttonpad:   resd 3
section .text
